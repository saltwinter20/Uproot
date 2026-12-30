use crate::{render, selection, util};
use anyhow::Result;
use std::path::{Path, PathBuf};
use uproot_core::executor::{execute_plan, restore_from_manifest, ExecuteOptions};
use uproot_core::immunize::{
    apply_immunization, apply_target_immunization, extract_cert, rollback_immunization,
    ApplyImmunizeOptions,
};
use uproot_core::model::{
    ActionStatus, CleanupPlan, Finding, ImmunizationMode, RemoveReport, ScanReport,
};
use uproot_core::planner::{build_plan, verify_plan_integrity, PlanOptions};
use uproot_core::platform::SystemAdapter;
use uproot_core::report::{read_json, write_json};
use uproot_core::rules::RulePack;
use uproot_core::safemode::{cancel_safemode, prepare_safemode_stage};
use uproot_core::scanner::scan_system;
use uproot_core::target::{
    analyze_target, classify_target_events, default_selection_for_strength, scan_target,
    PlanStrength, TargetAnalysis, TargetSeed,
};
use uproot_core::verifier::verify_after_removal;
use uproot_core::watch::{inspect_recent_forensics, monitor_live};

const SCAN_PATH: &str = "uproot-scan.json";
const TARGET_PATH: &str = "uproot-target.json";
const PLAN_PATH: &str = "uproot-plan.json";
const REMOVE_PATH: &str = "uproot-remove.json";
const REMOVE_DRYRUN_PATH: &str = "uproot-remove-dryrun.json";
const VERIFY_PATH: &str = "uproot-verify.json";
const BACKUP_DIR: &str = "./uproot-backups";
const IMMUNIZE_DIR: &str = "./uproot-immunize";
const STAGE_DIR: &str = "./uproot-safemode";

struct ConsoleState {
    target: Option<TargetAnalysis>,
    scan: Option<ScanReport>,
    plan: Option<CleanupPlan>,
    remove: Option<RemoveReport>,
    verbose: bool,
    loaded_notes: Vec<String>,
}

impl ConsoleState {
    fn load(verbose: bool) -> Self {
        let mut loaded_notes = Vec::new();

        let target = if Path::new(TARGET_PATH).exists() {
            match read_json::<TargetAnalysis>(Path::new(TARGET_PATH)) {
                Ok(analysis) => {
                    loaded_notes.push(format!(
                        "已加载目标分析: {TARGET_PATH}（{}，关联 {} 项）",
                        analysis.profile.display_name,
                        analysis.report.findings.len()
                    ));
                    Some(analysis)
                }
                Err(err) => {
                    loaded_notes.push(format!("忽略无法解析的目标分析 {TARGET_PATH}: {err}"));
                    None
                }
            }
        } else {
            None
        };

        let scan = if let Some(analysis) = &target {
            Some(analysis.report.clone())
        } else if Path::new(SCAN_PATH).exists() {
            match read_json::<ScanReport>(Path::new(SCAN_PATH)) {
                Ok(report) => {
                    loaded_notes.push(format!(
                        "已加载扫描报告: {SCAN_PATH}（{} 项）",
                        report.findings.len()
                    ));
                    Some(report)
                }
                Err(err) => {
                    loaded_notes.push(format!("忽略无法解析的扫描报告 {SCAN_PATH}: {err}"));
                    None
                }
            }
        } else {
            None
        };

        let plan = if Path::new(PLAN_PATH).exists() {
            match read_json::<CleanupPlan>(Path::new(PLAN_PATH)) {
                Ok(plan) => {
                    let hash_ok = verify_plan_integrity(&plan).is_ok();
                    let scan_ok = scan
                        .as_ref()
                        .map(|s| s.report_id == plan.scan_report_id)
                        .unwrap_or(true);
                    if hash_ok && scan_ok {
                        loaded_notes.push(format!(
                            "已加载清理计划: {PLAN_PATH}（{} 项）",
                            plan.items.len()
                        ));
                        Some(plan)
                    } else {
                        loaded_notes.push(
                            "忽略 uproot-plan.json（哈希校验失败或与当前扫描/目标报告不匹配）"
                                .to_string(),
                        );
                        None
                    }
                }
                Err(err) => {
                    loaded_notes.push(format!("忽略无法解析的清理计划 {PLAN_PATH}: {err}"));
                    None
                }
            }
        } else {
            None
        };

        let remove = if Path::new(REMOVE_PATH).exists() {
            match read_json::<RemoveReport>(Path::new(REMOVE_PATH)) {
                Ok(report) => {
                    loaded_notes.push(format!(
                        "已加载清理报告: {REMOVE_PATH}（{} 项结果）",
                        report.outcomes.len()
                    ));
                    Some(report)
                }
                Err(err) => {
                    loaded_notes.push(format!("忽略无法解析的清理报告 {REMOVE_PATH}: {err}"));
                    None
                }
            }
        } else {
            None
        };

        Self {
            target,
            scan,
            plan,
            remove,
            verbose,
            loaded_notes,
        }
    }
}

pub fn run(adapter: &dyn SystemAdapter, packs: &[RulePack], verbose: bool) -> Result<()> {
    let mut state = ConsoleState::load(verbose);
    let pack_ids = packs
        .iter()
        .map(|p| p.meta.id.as_str())
        .collect::<Vec<_>>()
        .join(", ");

    render::console_welcome();
    render::console_header(
        &adapter.hostname(),
        adapter.is_admin(),
        adapter.is_safemode(),
        &pack_ids,
    );
    for note in &state.loaded_notes {
        render::info(note);
    }

    loop {
        render::console_status(
            state.scan.as_ref(),
            state.plan.as_ref(),
            state.remove.as_ref(),
            state.target.as_ref(),
        );
        render::console_menu(state.verbose);

        let Some(input) = render::ask_optional("请选择操作")? else {
            render::info("已退出控制台。");
            return Ok(());
        };
        let choice = input.trim().to_ascii_lowercase();

        let action_result = match choice.as_str() {
            "" => continue,
            "0" | "q" | "quit" | "exit" => {
                render::info("已退出控制台，未做额外修改。");
                return Ok(());
            }
            "v" | "verbose" => {
                state.verbose = !state.verbose;
                let enabled = state.verbose;
                render::info(if enabled {
                    "完整证据链显示已开启。"
                } else {
                    "完整证据链显示已关闭。"
                });
                continue;
            }
            "l" | "lang" => {
                let next = crate::i18n::toggle_lang();
                render::info(match next {
                    crate::i18n::Lang::En => "已切换界面语言为 English。",
                    crate::i18n::Lang::Zh => "Switched interface language to 简体中文。",
                });
                continue;
            }
            "1" => action_target_input(adapter, &mut state),
            "2" => action_target_desktop(adapter, &mut state),
            "3" => action_target_installed(adapter, &mut state),
            "4" => action_target_process(adapter, &mut state),
            "5" => action_scan(adapter, packs, &mut state),
            "6" => action_plan(&mut state),
            "7" => action_dry_run(adapter, &mut state),
            "8" => action_cleanup(adapter, &mut state),
            "9" => action_verify(adapter, packs, &mut state),
            "10" => action_watch_monitor(adapter, packs, &mut state),
            "11" => action_sources(adapter, &mut state),
            "12" => action_immunize(adapter, packs, &mut state),
            "13" => action_safemode(adapter, &mut state),
            "14" => action_rules_status(adapter, packs, &mut state),
            "15" => action_restore(adapter, &mut state),
            _ => {
                render::warn("无效选择，请输入 0-15、v 或 l。");
                continue;
            }
        };

        // Action errors must never kill the console session.
        if let Err(err) = action_result {
            render::error(&err);
        }
    }
}

fn base_name(path: &str) -> &str {
    path.trim_end_matches(['\\', '/'])
        .rsplit(['\\', '/'])
        .next()
        .unwrap_or(path)
}

// ---------------------------------------------------------------------------
// Generic target analysis actions
// ---------------------------------------------------------------------------

fn action_target_input(adapter: &dyn SystemAdapter, state: &mut ConsoleState) -> Result<()> {
    render::info(
        "可将桌面快捷方式拖入终端窗口（Windows Terminal 会自动粘贴路径），或直接复制路径粘贴。",
    );
    render::info("支持 .lnk / .url / .exe / 文件夹路径；留空返回主菜单。");
    let Some(input) = render::ask_optional("目标路径")? else {
        return Ok(());
    };
    let path = input.trim().trim_matches('"').trim().to_string();
    if path.is_empty() {
        render::info("已返回主菜单。");
        return Ok(());
    }
    let low = path.to_lowercase();
    let seed = if low.ends_with(".lnk") || low.ends_with(".url") {
        TargetSeed::Shortcut { path }
    } else {
        TargetSeed::Path { path }
    };
    start_target_analysis(adapter, seed, state)
}

fn action_target_desktop(adapter: &dyn SystemAdapter, state: &mut ConsoleState) -> Result<()> {
    render::progress("正在枚举桌面快捷方式...");
    let (snapshot, _warnings) = adapter.collect_snapshot()?;
    let shortcuts: Vec<_> = snapshot
        .shortcuts
        .iter()
        .filter(|s| {
            let p = s.path.to_lowercase();
            p.contains("\\desktop\\") && (p.ends_with(".lnk") || p.ends_with(".url"))
        })
        .collect();
    if shortcuts.is_empty() {
        render::info("未在用户桌面或公共桌面发现 .lnk / .url 快捷方式。");
        return Ok(());
    }
    render::info("请选择要分析的桌面快捷方式（输入序号，0 返回主菜单）:");
    for (i, sc) in shortcuts.iter().enumerate() {
        render::choice_item(
            i + 1,
            base_name(&sc.path),
            sc.target_path.as_deref().unwrap_or("无目标路径"),
        );
    }
    let Some(choice) = render::ask_optional("快捷方式序号")? else {
        return Ok(());
    };
    let Ok(index) = choice.trim().parse::<usize>() else {
        if !choice.trim().is_empty() {
            render::warn("无效序号，已返回主菜单。");
        }
        return Ok(());
    };
    if index == 0 {
        return Ok(());
    }
    let Some(sc) = index.checked_sub(1).and_then(|idx| shortcuts.get(idx)) else {
        render::warn("序号超出范围，已返回主菜单。");
        return Ok(());
    };
    let path = sc.path.clone();
    start_target_analysis(adapter, TargetSeed::Shortcut { path }, state)
}

fn action_target_installed(adapter: &dyn SystemAdapter, state: &mut ConsoleState) -> Result<()> {
    render::progress("正在枚举已安装程序...");
    let (snapshot, _warnings) = adapter.collect_snapshot()?;
    let Some(filter) = render::ask_optional("输入名称或发布者关键词过滤（留空显示前 40 项）")?
    else {
        return Ok(());
    };
    let filter_low = filter.trim().to_lowercase();
    let apps: Vec<_> = snapshot
        .installed_apps
        .iter()
        .filter(|a| {
            filter_low.is_empty()
                || a.display_name.to_lowercase().contains(&filter_low)
                || a.publisher
                    .as_deref()
                    .map(|p| p.to_lowercase().contains(&filter_low))
                    .unwrap_or(false)
        })
        .take(40)
        .collect();
    if apps.is_empty() {
        render::info("未找到匹配的已安装程序。");
        return Ok(());
    }
    render::info("请选择要分析的已安装程序（输入序号，0 返回主菜单）:");
    for (i, app) in apps.iter().enumerate() {
        render::choice_item(
            i + 1,
            &app.display_name,
            &format!(
                "{} · {}",
                app.publisher.as_deref().unwrap_or("未知发布者"),
                app.install_location.as_deref().unwrap_or("位置未知")
            ),
        );
    }
    let Some(choice) = render::ask_optional("程序序号")? else {
        return Ok(());
    };
    let Ok(index) = choice.trim().parse::<usize>() else {
        if !choice.trim().is_empty() {
            render::warn("无效序号，已返回主菜单。");
        }
        return Ok(());
    };
    if index == 0 {
        return Ok(());
    }
    let Some(app) = index.checked_sub(1).and_then(|idx| apps.get(idx)) else {
        render::warn("序号超出范围，已返回主菜单。");
        return Ok(());
    };
    start_target_analysis(
        adapter,
        TargetSeed::InstalledApp {
            registry_key: app.registry_key.clone(),
            display_name: app.display_name.clone(),
            install_location: app.install_location.clone(),
        },
        state,
    )
}

fn action_target_process(adapter: &dyn SystemAdapter, state: &mut ConsoleState) -> Result<()> {
    render::progress("正在枚举运行中进程...");
    let (snapshot, _warnings) = adapter.collect_snapshot()?;
    let Some(filter) = render::ask_optional("输入进程名关键词过滤（留空显示前 40 项）")?
    else {
        return Ok(());
    };
    let filter_low = filter.trim().to_lowercase();
    let procs: Vec<_> = snapshot
        .processes
        .iter()
        .filter(|p| filter_low.is_empty() || p.name.to_lowercase().contains(&filter_low))
        .take(40)
        .collect();
    if procs.is_empty() {
        render::info("未找到匹配的进程。");
        return Ok(());
    }
    render::info("请选择要分析的进程（输入序号，0 返回主菜单）:");
    for (i, p) in procs.iter().enumerate() {
        render::choice_item(
            i + 1,
            &format!("{} (PID {})", p.name, p.pid),
            p.executable_path.as_deref().unwrap_or("无法读取路径"),
        );
    }
    let Some(choice) = render::ask_optional("进程序号")? else {
        return Ok(());
    };
    let Ok(index) = choice.trim().parse::<usize>() else {
        if !choice.trim().is_empty() {
            render::warn("无效序号，已返回主菜单。");
        }
        return Ok(());
    };
    if index == 0 {
        return Ok(());
    }
    let Some(proc_rec) = index.checked_sub(1).and_then(|idx| procs.get(idx)) else {
        render::warn("序号超出范围，已返回主菜单。");
        return Ok(());
    };
    start_target_analysis(
        adapter,
        TargetSeed::Process {
            pid: proc_rec.pid,
            name: proc_rec.name.clone(),
            executable_path: proc_rec.executable_path.clone(),
        },
        state,
    )
}

fn start_target_analysis(
    adapter: &dyn SystemAdapter,
    seed: TargetSeed,
    state: &mut ConsoleState,
) -> Result<()> {
    render::progress("正在解析目标并关联系统痕迹（可能需要几秒）...");
    let analysis = analyze_target(adapter, seed)?;
    let target_path = Path::new(TARGET_PATH);
    write_json(target_path, &analysis)?;

    render::target_analysis(&analysis, state.verbose);
    render::scan_report(&analysis.report, target_path, state.verbose, false);

    let quick_only = analysis.quick_shortcut_only;
    state.target = Some(analysis.clone());
    state.scan = Some(analysis.report.clone());
    state.plan = None;
    state.remove = None;

    if quick_only {
        render::submenu(
            "快捷方式快速处理",
            &[
                ("1", "仅清理已识别的快捷方式 / 推广入口（保守方案）"),
                ("2", "稍后在主菜单选择 6 手动选择清理项"),
                ("0", "返回主菜单"),
            ],
        );
        let Some(choice) = render::ask_optional("请选择")? else {
            return Ok(());
        };
        match choice.trim() {
            "1" => generate_target_plan(state, PlanStrength::Conservative)?,
            "2" => render::info("请返回主菜单选择 6 选择清理项并生成计划。"),
            _ => render::info("已保存目标分析结果。"),
        }
        return Ok(());
    }

    render::submenu(
        "选择清理方案强度",
        &[
            ("1", "保守：仅卸载项 / 快捷方式 / 启动项"),
            (
                "2",
                "标准（推荐）：+ 进程 / 服务 / 驱动 / 计划任务 / WMI / COM / 目录 / 已确认源头",
            ),
            ("3", "彻底：+ 注册表残留 / 全部缓存安装包"),
            ("0", "暂不生成，返回主菜单"),
        ],
    );
    let Some(choice) = render::ask_optional("请选择方案强度（默认 2 标准）")? else {
        return Ok(());
    };
    let strength = match choice.trim() {
        "1" => Some(PlanStrength::Conservative),
        "2" | "" => Some(PlanStrength::Standard),
        "3" => Some(PlanStrength::Thorough),
        "0" | "q" | "Q" => None,
        other => {
            render::warn(&format!("无效选项 {other}，未生成计划。"));
            None
        }
    };
    if let Some(strength) = strength {
        generate_target_plan(state, strength)?;
    } else {
        render::info("已保存目标分析结果，可稍后在主菜单选择 6 生成计划。");
    }
    Ok(())
}

fn generate_target_plan(state: &mut ConsoleState, strength: PlanStrength) -> Result<()> {
    let Some(analysis) = state.target.as_ref() else {
        render::warn("尚未分析目标。");
        return Ok(());
    };
    let ids = default_selection_for_strength(&analysis.report, strength);
    if ids.is_empty() {
        render::warn(&format!(
            "“{}”方案下没有可清理项目，可尝试选择更彻底的方案或手动选择。",
            strength.label_zh()
        ));
        return Ok(());
    }
    let plan = build_plan(
        &analysis.report,
        &PlanOptions {
            ids,
            ..PlanOptions::default()
        },
    )?;
    let plan_path = Path::new(PLAN_PATH);
    write_json(plan_path, &plan)?;
    render::plan(&plan, plan_path, false);
    state.plan = Some(plan);
    render::info(&format!(
        "已按“{}”强度生成清理方案；返回主菜单后可选择 7 预览、8 正式清理，或 12 生成策略防护。",
        strength.label_zh()
    ));
    Ok(())
}

// ---------------------------------------------------------------------------
// Rule-pack scan / plan / execute / verify
// ---------------------------------------------------------------------------

fn action_scan(
    adapter: &dyn SystemAdapter,
    packs: &[RulePack],
    state: &mut ConsoleState,
) -> Result<()> {
    render::progress("正在执行只读扫描（可能需要几十秒，期间不会修改系统）...");
    let report = scan_system(adapter, packs)?;
    let scan_path = Path::new(SCAN_PATH);
    write_json(scan_path, &report)?;
    render::scan_report(&report, scan_path, state.verbose, false);
    let had_plan = state.plan.take().is_some();
    let had_target = state.target.take().is_some();
    if had_target {
        if let Err(err) = std::fs::remove_file(TARGET_PATH) {
            if err.kind() != std::io::ErrorKind::NotFound {
                render::warn(&format!("清理旧目标档案失败: {err}"));
            }
        }
    }
    state.scan = Some(report);
    if had_plan {
        render::info("扫描已更新，原清理计划已清除，请重新选择“6 选择 / 调整清理项并生成计划”。");
    } else {
        render::info("扫描完成；返回菜单后选择 6 生成清理计划。");
    }
    Ok(())
}

fn action_plan(state: &mut ConsoleState) -> Result<()> {
    let Some(report) = state.scan.as_ref() else {
        render::warn("尚无扫描结果，请先选择 5 执行规则包扫描，或选择 1-4 分析目标。");
        return Ok(());
    };
    let removable: Vec<(usize, &Finding)> = report
        .findings
        .iter()
        .enumerate()
        .filter(|(_, f)| f.removable)
        .map(|(idx, f)| (idx + 1, f))
        .collect();
    if removable.is_empty() {
        render::info("当前扫描结果中没有可清理项目。");
        return Ok(());
    }
    let Some(ids) = selection::select_removable(report, &removable)? else {
        render::info("已取消，返回主菜单。");
        return Ok(());
    };
    render::progress("正在校验并生成清理计划...");
    let plan = build_plan(
        report,
        &PlanOptions {
            ids,
            ..PlanOptions::default()
        },
    )?;
    let plan_path = Path::new(PLAN_PATH);
    write_json(plan_path, &plan)?;
    render::plan(&plan, plan_path, false);
    state.plan = Some(plan);
    render::info("计划已生成；返回菜单后选择 7 预览，选择 8 正式清理。");
    Ok(())
}

fn action_dry_run(adapter: &dyn SystemAdapter, state: &mut ConsoleState) -> Result<()> {
    let Some(plan) = state.plan.as_ref() else {
        render::warn("尚未生成清理计划，请先选择 6。");
        return Ok(());
    };
    render::progress("正在生成 Dry-Run 预览（不会修改系统）...");
    let report = execute_plan(
        adapter,
        plan,
        &ExecuteOptions {
            dry_run: true,
            backup_root: PathBuf::from(BACKUP_DIR),
        },
    )?;
    let dry_path = Path::new(REMOVE_DRYRUN_PATH);
    write_json(dry_path, &report)?;
    render::remove_report(
        &report,
        Some(dry_path),
        Some(Path::new(PLAN_PATH)),
        "Dry-Run 预览",
        false,
    );
    render::info("以上为预览，未修改系统。确认无误后可在主菜单选择 8 正式清理。");
    Ok(())
}

fn action_cleanup(adapter: &dyn SystemAdapter, state: &mut ConsoleState) -> Result<()> {
    let Some(plan) = state.plan.as_ref() else {
        render::warn("尚未生成清理计划，请先选择 6。");
        return Ok(());
    };
    render::warn(&format!(
        "即将执行真实清理（共 {} 项），会先自动备份并尝试创建系统还原点。",
        plan.items.len()
    ));
    let answer = render::ask("确认执行真实清理? [y/N]")?;
    if !util::is_yes(&answer) {
        render::info("已取消，未修改系统。");
        return Ok(());
    }

    render::progress("正在执行清理（自动备份并尝试创建系统还原点）...");
    let report = execute_plan(
        adapter,
        plan,
        &ExecuteOptions {
            dry_run: false,
            backup_root: PathBuf::from(BACKUP_DIR),
        },
    )?;
    let remove_path = Path::new(REMOVE_PATH);
    write_json(remove_path, &report)?;
    render::remove_report(
        &report,
        Some(remove_path),
        Some(Path::new(PLAN_PATH)),
        "清理执行结果",
        false,
    );

    let deferred = report.deferred_items.len();
    let succeeded = report
        .outcomes
        .iter()
        .filter(|o| o.status == ActionStatus::Succeeded)
        .count();
    let failed = report
        .outcomes
        .iter()
        .filter(|o| o.status == ActionStatus::Failed)
        .count();
    state.remove = Some(report);
    // The plan has been consumed; force a fresh scan before another cleanup so
    // a stale plan cannot be executed twice by accident.
    state.plan = None;

    if deferred > 0 {
        render::info(&format!(
            "有 {deferred} 项需安全模式处理，返回主菜单后可选择 13 进入安全模式编排。"
        ));
    } else if succeeded > 0 {
        render::info("清理完成。建议重启系统后重新打开控制台，选择 9 进行重启复检。");
    } else if failed > 0 {
        render::warn("存在处理失败项，请查看上方失败原因。");
    }
    Ok(())
}

fn ensure_remove_report(state: &mut ConsoleState) -> bool {
    if state.remove.is_some() {
        return true;
    }
    if Path::new(REMOVE_PATH).exists() {
        if let Ok(previous) = read_json::<RemoveReport>(Path::new(REMOVE_PATH)) {
            state.remove = Some(previous);
            render::info(&format!("已加载清理报告: {REMOVE_PATH}"));
            return true;
        }
    }
    false
}

fn action_verify(
    adapter: &dyn SystemAdapter,
    packs: &[RulePack],
    state: &mut ConsoleState,
) -> Result<()> {
    if !ensure_remove_report(state) {
        render::warn("还没有清理报告。请先执行“8 正式清理”，或确认 uproot-remove.json 存在。");
        return Ok(());
    }
    let Some(previous) = state.remove.as_ref() else {
        render::warn("还没有清理报告。请先执行“8 正式清理”，或确认 uproot-remove.json 存在。");
        return Ok(());
    };
    render::progress("正在重新扫描系统并对比复检结果...");
    let fresh = if let Some(analysis) = state.target.as_ref() {
        scan_target(adapter, &analysis.profile)?
    } else {
        scan_system(adapter, packs)?
    };
    let verify = verify_after_removal(previous, &fresh);
    let verify_path = Path::new(VERIFY_PATH);
    write_json(verify_path, &verify)?;
    render::verify_report(&verify, verify_path, false);
    if verify.summary_clean {
        render::success("复检通过，未发现残留或复现项。");
    } else {
        render::info("复检未完全通过：可根据上方明细重新扫描清理，或使用安全模式（13）。");
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Anti-resurrection / source tracing
// ---------------------------------------------------------------------------

fn action_watch_monitor(
    adapter: &dyn SystemAdapter,
    packs: &[RulePack],
    state: &mut ConsoleState,
) -> Result<()> {
    loop {
        render::submenu(
            "变更监测 / 变更溯源",
            &[
                ("1", "实时监听桌面 60 秒（捕获新快捷方式 + 近期进程快照）"),
                ("2", "检索最近 1 小时日志事件"),
                ("3", "检索最近 24 小时日志事件"),
                ("4", "检索最近 7 天日志事件"),
                ("0", "返回主菜单"),
            ],
        );
        if let Some(analysis) = state.target.as_ref() {
            render::info(&format!("当前监测目标: {}", analysis.profile.display_name));
        }
        let Some(choice) = render::ask_optional("请选择")? else {
            return Ok(());
        };
        match choice.trim() {
            "0" | "q" | "Q" => return Ok(()),
            "1" => {
                render::progress("正在监听桌面 60 秒（每 1000 ms 轮询）...");
                let mut events = monitor_live(adapter, packs, 60, 1000)?;
                if let Some(analysis) = state.target.as_ref() {
                    classify_target_events(&mut events, &analysis.profile);
                }
                render::forensic_events(&events, None);
            }
            "2" | "3" | "4" => {
                let minutes: u64 = match choice.trim() {
                    "2" => 60,
                    "3" => 1440,
                    _ => 10080,
                };
                render::progress(&format!("正在回溯最近 {minutes} 分钟的日志事件..."));
                let mut events = inspect_recent_forensics(adapter, packs, minutes)?;
                if let Some(analysis) = state.target.as_ref() {
                    classify_target_events(&mut events, &analysis.profile);
                }
                render::forensic_events(&events, None);
            }
            _ => render::warn("无效选择，请输入 0-4。"),
        }
    }
}

fn action_sources(_adapter: &dyn SystemAdapter, state: &mut ConsoleState) -> Result<()> {
    let mut ask_rebuild = false;
    {
        let Some(analysis) = state.target.as_ref() else {
            render::info("当前没有目标分析结果。请先选择 1-4 分析目标，再排查本地源头。");
            return Ok(());
        };
        render::header("本地源头排查", Some(&analysis.profile.display_name));
        render::target_sources(&analysis.source_candidates, state.verbose);
        if !analysis.source_candidates.is_empty() {
            ask_rebuild = true;
        }
        if !analysis.notes.is_empty() {
            for note in &analysis.notes {
                render::warn(note);
            }
        }
    }
    if ask_rebuild {
        let answer = render::ask_optional(
            "是否按“彻底”强度重新生成清理方案（纳入全部缓存安装包与源头）? [y/N]",
        )?;
        if let Some(ans) = answer {
            if util::is_yes(&ans) {
                generate_target_plan(state, PlanStrength::Thorough)?;
            } else {
                render::info("已保留当前方案。");
            }
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Safe mode
// ---------------------------------------------------------------------------

fn action_safemode(adapter: &dyn SystemAdapter, state: &mut ConsoleState) -> Result<()> {
    loop {
        render::submenu(
            "安全模式编排",
            &[
                ("1", "仅生成阶段任务文件（不修改启动项）"),
                ("2", "写入一次性 safeboot 并生成阶段任务（需管理员）"),
                ("3", "取消 / 清除 safeboot，恢复正常启动"),
                ("0", "返回主菜单"),
            ],
        );
        if let Some(report) = state.remove.as_ref() {
            render::info(&format!(
                "当前清理报告中的待处理锁定项: {} 项",
                report.deferred_items.len()
            ));
        }

        let Some(choice) = render::ask_optional("请选择")? else {
            return Ok(());
        };
        match choice.trim() {
            "0" | "q" | "Q" => return Ok(()),
            "1" | "2" => {
                if !ensure_remove_report(state) {
                    render::warn("没有可用的清理报告，请先执行“8 正式清理”。");
                    continue;
                }
                let Some(previous) = state.remove.as_ref() else {
                    render::warn("没有可用的清理报告，请先执行“8 正式清理”。");
                    continue;
                };
                if previous.deferred_items.is_empty() {
                    render::info("当前清理报告中没有需要安全模式处理的锁定项。");
                    continue;
                }
                let arm = choice.trim() == "2";
                if arm && !adapter.is_admin() {
                    render::warn(
                        "写入 safeboot 启动项需要管理员权限，请以管理员身份重新打开控制台。",
                    );
                    continue;
                }
                if arm {
                    render::warn("即将修改一次性启动项：下次重启会进入安全模式，清理完成后自动恢复正常启动。");
                    let answer = render::ask("确认写入 safeboot 并生成阶段任务? [y/N]")?;
                    if !util::is_yes(&answer) {
                        render::info("已取消。");
                        continue;
                    }
                }
                let exe = std::env::current_exe()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|_| "uproot-cli.exe".to_string());
                render::progress("正在生成安全模式阶段任务...");
                let stage_dir = Path::new(STAGE_DIR);
                let stage = prepare_safemode_stage(adapter, previous, stage_dir, &exe, arm)?;
                let stage_json = stage_dir.join("safemode-stage.json");
                render::safemode_stage(&stage, &stage_json);
                if arm {
                    render::info("请保存好工作后重启系统：shutdown /r /t 0");
                }
            }
            "3" => {
                render::warn("即将清除 safeboot 启动标志，下次启动将恢复正常模式。");
                let answer = render::ask("确认取消安全模式启动标志? [y/N]")?;
                if !util::is_yes(&answer) {
                    render::info("已取消。");
                    continue;
                }
                cancel_safemode(adapter)?;
                render::success("已清除安全模式启动标志，恢复正常启动。");
            }
            _ => render::warn("无效选择，请输入 0-3。"),
        }
    }
}

// ---------------------------------------------------------------------------
// Immunization
// ---------------------------------------------------------------------------

fn choose_pack(packs: &[RulePack]) -> Result<Option<&RulePack>> {
    match packs.first() {
        None => {
            render::warn("未加载任何规则包。");
            Ok(None)
        }
        Some(only) if packs.len() == 1 => Ok(Some(only)),
        Some(_) => {
            render::info("可用规则包:");
            for (i, p) in packs.iter().enumerate() {
                render::info(&format!("{}. {} (v{})", i + 1, p.meta.name, p.meta.version));
            }
            let Some(line) = render::ask_optional("选择规则包序号（默认 1）")? else {
                return Ok(None);
            };
            let idx = line.trim().parse::<usize>().unwrap_or(1);
            if let Some(pack) = idx.checked_sub(1).and_then(|i| packs.get(i)) {
                Ok(Some(pack))
            } else {
                render::warn("无效规则包序号。");
                Ok(None)
            }
        }
    }
}

fn action_immunize(
    adapter: &dyn SystemAdapter,
    packs: &[RulePack],
    state: &mut ConsoleState,
) -> Result<()> {
    loop {
        render::submenu(
            "可逆策略防护",
            &[
                ("1", "按当前目标：生成 Audit 策略 XML 预览（不修改系统）"),
                ("2", "按当前目标：应用策略防护（写入系统，需管理员）"),
                ("3", "规则包策略防护：生成 Audit 策略 XML 预览"),
                ("4", "规则包策略防护：应用策略（写入系统，需管理员）"),
                ("5", "回滚策略防护"),
                ("6", "提取证书指纹"),
                ("0", "返回主菜单"),
            ],
        );
        if let Some(analysis) = state.target.as_ref() {
            render::info(&format!(
                "当前目标: {}（发布者: {} · 签名: {}）",
                analysis.profile.display_name,
                analysis.profile.company_name.as_deref().unwrap_or("未知"),
                analysis.profile.signer_status.as_deref().unwrap_or("未知")
            ));
        } else {
            render::info("当前未分析目标；选项 1-2 需先分析目标（主菜单 1-4）。");
        }

        let Some(choice) = render::ask_optional("请选择")? else {
            return Ok(());
        };
        match choice.trim() {
            "0" | "q" | "Q" => return Ok(()),
            "1" | "2" => {
                let Some(analysis) = state.target.as_ref() else {
                    render::warn("请先分析目标（主菜单 1-4）。");
                    continue;
                };
                let state_path = Path::new(IMMUNIZE_DIR).join("immunization-state.json");
                if choice.trim() == "1" {
                    render::progress("正在生成目标策略防护 XML 预览（不会修改系统）...");
                    let preview = apply_target_immunization(
                        adapter,
                        &analysis.profile,
                        &ApplyImmunizeOptions {
                            mode: ImmunizationMode::Audit,
                            block_certs: Vec::new(),
                            enable_applocker: true,
                            enable_wdac: true,
                            output_dir: PathBuf::from(IMMUNIZE_DIR),
                            dry_run: true,
                        },
                    )?;
                    render::immunization_state(&preview, &state_path, true);
                } else {
                    if !adapter.is_admin() {
                        render::warn("应用策略防护需要管理员权限，请以管理员身份重新打开控制台。");
                        continue;
                    }
                    let mode_answer = render::ask_optional(
                        "执行模式 [A] Audit 审计（推荐）/ [E] Enforce 强制拦截（默认 A）",
                    )?
                    .unwrap_or_default();
                    let mode = match mode_answer.trim().to_ascii_lowercase().as_str() {
                        "e" | "enforce" => ImmunizationMode::Enforce,
                        _ => ImmunizationMode::Audit,
                    };
                    let mut block_certs = Vec::new();
                    if let Some(tp) = &analysis.profile.signer_thumbprint {
                        let answer = render::ask_optional(&format!(
                            "是否同时把目标有效证书指纹 {tp} 加入不受信任发布者黑名单?（影响同发布者软件）[y/N]"
                        ))?
                        .unwrap_or_default();
                        if util::is_yes(&answer) {
                            block_certs.push(tp.clone());
                        }
                    }
                    render::warn("即将按当前目标生成并写入 AppLocker + WDAC 策略防护。");
                    if mode == ImmunizationMode::Enforce {
                        render::warn(
                            "Enforce 强制拦截可能影响正常软件运行，建议先使用 Audit 审计模式验证。",
                        );
                    }
                    let answer = render::ask("确认写入系统? [y/N]")?;
                    if !util::is_yes(&answer) {
                        render::info("已取消，未修改系统。");
                        continue;
                    }
                    render::progress("正在应用目标策略防护...");
                    let imm = apply_target_immunization(
                        adapter,
                        &analysis.profile,
                        &ApplyImmunizeOptions {
                            mode,
                            block_certs,
                            enable_applocker: true,
                            enable_wdac: true,
                            output_dir: PathBuf::from(IMMUNIZE_DIR),
                            dry_run: false,
                        },
                    )?;
                    render::immunization_state(&imm, &state_path, false);
                }
            }
            "3" | "4" => {
                let Some(pack) = choose_pack(packs)? else {
                    continue;
                };
                let state_path = Path::new(IMMUNIZE_DIR).join("immunization-state.json");
                if choice.trim() == "3" {
                    render::progress("正在生成规则包策略防护 XML 预览（不会修改系统）...");
                    let imm_state = apply_immunization(
                        adapter,
                        pack,
                        &ApplyImmunizeOptions {
                            mode: ImmunizationMode::Audit,
                            block_certs: Vec::new(),
                            enable_applocker: true,
                            enable_wdac: true,
                            output_dir: PathBuf::from(IMMUNIZE_DIR),
                            dry_run: true,
                        },
                    )?;
                    render::immunization_state(&imm_state, &state_path, true);
                } else {
                    if !adapter.is_admin() {
                        render::warn("应用策略防护需要管理员权限，请以管理员身份重新打开控制台。");
                        continue;
                    }
                    let mode_answer = render::ask_optional(
                        "执行模式 [A] Audit 审计（推荐）/ [E] Enforce 强制拦截（默认 A）",
                    )?
                    .unwrap_or_default();
                    let mode = match mode_answer.trim().to_ascii_lowercase().as_str() {
                        "e" | "enforce" => ImmunizationMode::Enforce,
                        _ => ImmunizationMode::Audit,
                    };
                    let thumbprints =
                        render::ask_optional("可选：已核验证书指纹（逗号分隔，留空跳过）")?
                            .unwrap_or_default();
                    let certs: Vec<String> = thumbprints
                        .split(|c: char| c == ',' || c == '，' || c.is_whitespace())
                        .filter(|s| !s.trim().is_empty())
                        .map(|s| s.trim().to_string())
                        .collect();
                    render::warn(&format!(
                        "即将按规则包写入 AppLocker + WDAC 策略防护（模式: {}，指纹: {} 个）。",
                        match mode {
                            ImmunizationMode::Audit => "Audit 审计",
                            ImmunizationMode::Enforce => "Enforce 强制拦截",
                        },
                        certs.len()
                    ));
                    let answer = render::ask("确认写入系统? [y/N]")?;
                    if !util::is_yes(&answer) {
                        render::info("已取消，未修改系统。");
                        continue;
                    }
                    render::progress("正在应用策略防护...");
                    let imm_state = apply_immunization(
                        adapter,
                        pack,
                        &ApplyImmunizeOptions {
                            mode,
                            block_certs: certs,
                            enable_applocker: true,
                            enable_wdac: true,
                            output_dir: PathBuf::from(IMMUNIZE_DIR),
                            dry_run: false,
                        },
                    )?;
                    render::immunization_state(&imm_state, &state_path, false);
                }
            }
            "5" => {
                let state_path = Path::new(IMMUNIZE_DIR).join("immunization-state.json");
                if !state_path.exists() {
                    render::warn(
                        "未找到策略状态文件 ./uproot-immunize/immunization-state.json，无法回滚。",
                    );
                    continue;
                }
                render::warn("即将回滚此前应用的策略防护（证书黑名单 / AppLocker / WDAC）。");
                let answer = render::ask("确认回滚? [y/N]")?;
                if !util::is_yes(&answer) {
                    render::info("已取消。");
                    continue;
                }
                render::progress("正在回滚策略防护...");
                let updated = rollback_immunization(adapter, &state_path)?;
                render::success(&format!("策略防护回滚完成，active = {}。", updated.active));
            }
            "6" => {
                let Some(file) = render::ask_optional("输入已签名文件路径（.exe / .dll / .sys）")?
                else {
                    return Ok(());
                };
                if file.trim().is_empty() {
                    render::info("未输入路径。");
                    continue;
                }
                render::progress("正在读取文件签名证书...");
                let info = extract_cert(adapter, file.trim())?;
                render::cert_info(&info);
            }
            _ => render::warn("无效选择，请输入 0-6。"),
        }
    }
}

// ---------------------------------------------------------------------------
// Rules / restore
// ---------------------------------------------------------------------------

fn action_rules_status(
    adapter: &dyn SystemAdapter,
    packs: &[RulePack],
    state: &mut ConsoleState,
) -> Result<()> {
    render::rules(packs);
    let boot = adapter
        .query_boot_state()
        .unwrap_or_else(|_| "未知".to_string());
    render::header("系统状态", None);
    render::info(&format!(
        "主机 {} · 管理员 {} · 安全模式 {} · 启动状态 {}",
        adapter.hostname(),
        if adapter.is_admin() { "是" } else { "否" },
        if adapter.is_safemode() { "是" } else { "否" },
        boot
    ));
    if let Some(analysis) = state.target.as_ref() {
        render::info(&format!(
            "当前目标 {}（识别置信度 {}/100，关联痕迹 {} 项）",
            analysis.profile.display_name,
            analysis.profile.identity_confidence,
            analysis.report.findings.len()
        ));
    } else {
        render::info("当前未选择目标；可按 1-4 指定目标分析。");
    }
    Ok(())
}

fn action_restore(adapter: &dyn SystemAdapter, _state: &mut ConsoleState) -> Result<()> {
    let manifest = util::find_latest_manifest()?;
    render::header("恢复备份", None);
    render::info(&format!("使用最新备份清单: {}", manifest.display()));
    let answer = render::ask("确认从备份清单恢复已备份项? [y/N]")?;
    if !util::is_yes(&answer) {
        render::info("已取消。");
        return Ok(());
    }
    render::progress("正在从备份清单恢复...");
    let summary = restore_from_manifest(adapter, &manifest)?;
    render::info(&format!("已从备份清单恢复 {} 项。", summary.restored_count));
    if summary.skipped_count > 0 {
        render::warn(&format!(
            "跳过 {} 项仅有记录或不支持恢复的项目。",
            summary.skipped_count
        ));
    }
    Ok(())
}
