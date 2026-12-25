use crate::{render, selection, util};
use anyhow::Result;
use debundle_core::executor::{execute_plan, restore_from_manifest, ExecuteOptions};
use debundle_core::immunize::{
    apply_immunization, extract_cert, rollback_immunization, ApplyImmunizeOptions,
};
use debundle_core::model::{
    ActionStatus, CleanupPlan, Finding, ImmunizationMode, RemoveReport, ScanReport,
};
use debundle_core::planner::{build_plan, verify_plan_integrity, PlanOptions};
use debundle_core::platform::SystemAdapter;
use debundle_core::report::{read_json, write_json};
use debundle_core::rules::RulePack;
use debundle_core::safemode::{cancel_safemode, prepare_safemode_stage};
use debundle_core::scanner::scan_system;
use debundle_core::verifier::verify_after_removal;
use debundle_core::watch::{inspect_recent_forensics, monitor_live};
use std::path::{Path, PathBuf};

const SCAN_PATH: &str = "debundle-scan.json";
const PLAN_PATH: &str = "debundle-plan.json";
const REMOVE_PATH: &str = "debundle-remove.json";
const REMOVE_DRYRUN_PATH: &str = "debundle-remove-dryrun.json";
const VERIFY_PATH: &str = "debundle-verify.json";
const BACKUP_DIR: &str = "./debundle-backups";
const IMMUNIZE_DIR: &str = "./debundle-immunize";
const STAGE_DIR: &str = "./debundle-safemode";

struct ConsoleState {
    scan: Option<ScanReport>,
    plan: Option<CleanupPlan>,
    remove: Option<RemoveReport>,
    verbose: bool,
    loaded_notes: Vec<String>,
}

impl ConsoleState {
    fn load(verbose: bool) -> Self {
        let mut loaded_notes = Vec::new();

        let scan = if Path::new(SCAN_PATH).exists() {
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
                        loaded_notes
                            .push(format!("已加载清理计划: {PLAN_PATH}（{} 项）", plan.items.len()));
                        Some(plan)
                    } else {
                        loaded_notes.push(
                            "忽略 debundle-plan.json（哈希校验失败或与当前扫描报告不匹配）"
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
            "1" => action_scan(adapter, packs, &mut state),
            "2" => action_plan(&mut state),
            "3" => action_dry_run(adapter, &mut state),
            "4" => action_cleanup(adapter, &mut state),
            "5" => action_verify(adapter, packs, &mut state),
            "6" => action_safemode(adapter, &mut state),
            "7" => action_immunize(adapter, packs, &mut state),
            "8" => action_watch(adapter, packs, &mut state),
            "9" => {
                render::rules(packs);
                Ok(())
            }
            "10" => action_restore(adapter, &mut state),
            _ => {
                render::warn("无效选择，请输入 0-10 或 v。");
                continue;
            }
        };

        // Action errors must never kill the console session.
        if let Err(err) = action_result {
            render::error(&err);
        }
    }
}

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
    state.scan = Some(report);
    if had_plan {
        render::info("扫描已更新，原清理计划已清除，请重新选择“2 选择清理项并生成计划”。");
    } else {
        render::info("扫描完成；返回菜单后选择 2 生成清理计划。");
    }
    Ok(())
}

fn action_plan(state: &mut ConsoleState) -> Result<()> {
    let Some(report) = state.scan.as_ref() else {
        render::warn("尚无扫描结果，请先选择 1 执行只读扫描。");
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
    render::info("计划已生成；返回菜单后选择 3 预览，选择 4 正式清理。");
    Ok(())
}

fn action_dry_run(adapter: &dyn SystemAdapter, state: &mut ConsoleState) -> Result<()> {
    let Some(plan) = state.plan.as_ref() else {
        render::warn("尚未生成清理计划，请先选择 2。");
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
    render::info("以上为预览，未修改系统。确认无误后可在主菜单选择 4 正式清理。");
    Ok(())
}

fn action_cleanup(adapter: &dyn SystemAdapter, state: &mut ConsoleState) -> Result<()> {
    let Some(plan) = state.plan.as_ref() else {
        render::warn("尚未生成清理计划，请先选择 2。");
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
            "有 {deferred} 项需安全模式处理，返回主菜单后可选择 6 进入安全模式编排。"
        ));
    } else if succeeded > 0 {
        render::info("清理完成。建议重启系统后重新打开控制台，选择 5 进行重启复检。");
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
        render::warn("还没有清理报告。请先执行“4 正式清理”，或确认 debundle-remove.json 存在。");
        return Ok(());
    }
    let previous = state.remove.as_ref().expect("checked above");
    render::progress("正在重新扫描系统并对比复检结果...");
    let fresh = scan_system(adapter, packs)?;
    let verify = verify_after_removal(previous, &fresh);
    let verify_path = Path::new(VERIFY_PATH);
    write_json(verify_path, &verify)?;
    render::verify_report(&verify, verify_path, false);
    if verify.summary_clean {
        render::success("复检通过，未发现残留或复活项。");
    } else {
        render::info("复检未完全通过：可根据上方明细重新扫描清理，或使用安全模式（6）。");
    }
    Ok(())
}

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
                    render::warn("没有可用的清理报告，请先执行“4 正式清理”。");
                    continue;
                }
                let previous = state.remove.as_ref().expect("checked above");
                if previous.deferred_items.is_empty() {
                    render::info("当前清理报告中没有需要安全模式处理的锁定项。");
                    continue;
                }
                let arm = choice.trim() == "2";
                if arm && !adapter.is_admin() {
                    render::warn("写入 safeboot 启动项需要管理员权限，请以管理员身份重新打开控制台。");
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
                    .unwrap_or_else(|_| "debundle-cli.exe".to_string());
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

fn choose_pack<'a>(packs: &'a [RulePack]) -> Result<Option<&'a RulePack>> {
    match packs.len() {
        0 => {
            render::warn("未加载任何规则包。");
            Ok(None)
        }
        1 => Ok(Some(&packs[0])),
        _ => {
            render::info("可用规则包:");
            for (i, p) in packs.iter().enumerate() {
                render::info(&format!("{}. {} (v{})", i + 1, p.meta.name, p.meta.version));
            }
            let Some(line) = render::ask_optional("选择规则包序号（默认 1）")? else {
                return Ok(None);
            };
            let idx = line.trim().parse::<usize>().unwrap_or(1);
            if idx >= 1 && idx <= packs.len() {
                Ok(Some(&packs[idx - 1]))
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
    _state: &mut ConsoleState,
) -> Result<()> {
    loop {
        render::submenu(
            "可逆免疫",
            &[
                ("1", "生成 Audit 策略 XML 预览（AppLocker + WDAC）"),
                ("2", "应用免疫策略（写入系统，需管理员）"),
                ("3", "回滚免疫策略"),
                ("4", "从已签名文件提取证书指纹"),
                ("0", "返回主菜单"),
            ],
        );
        let Some(choice) = render::ask_optional("请选择")? else {
            return Ok(());
        };
        match choice.trim() {
            "0" | "q" | "Q" => return Ok(()),
            "1" => {
                let Some(pack) = choose_pack(packs)? else {
                    continue;
                };
                render::progress("正在生成免疫策略 XML 预览（不会修改系统）...");
                let state_path = Path::new(IMMUNIZE_DIR).join("immunization-state.json");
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
            }
            "2" => {
                let Some(pack) = choose_pack(packs)? else {
                    continue;
                };
                let mode_answer = render::ask(
                    "执行模式 [A] Audit 审计（推荐）/ [E] Enforce 强制拦截（默认 A）",
                )?;
                let mode = match mode_answer.trim().to_ascii_lowercase().as_str() {
                    "e" | "enforce" => ImmunizationMode::Enforce,
                    _ => ImmunizationMode::Audit,
                };
                let strat = render::ask_optional(
                    "策略模块: [1] AppLocker  [2] WDAC  [3] 两者（默认 3）",
                )?
                .unwrap_or_default();
                let (enable_applocker, enable_wdac) = match strat.trim() {
                    "1" => (true, false),
                    "2" => (false, true),
                    "" | "3" => (true, true),
                    other => {
                        render::warn(&format!("无效选项 {other}，已取消。"));
                        continue;
                    }
                };
                let thumbprints = render::ask_optional(
                    "可选：已核验证书指纹（逗号分隔，留空跳过）",
                )?
                .unwrap_or_default();
                let certs: Vec<String> = thumbprints
                    .split(|c: char| c == ',' || c == '，' || c.is_whitespace())
                    .filter(|s| !s.trim().is_empty())
                    .map(|s| s.trim().to_string())
                    .collect();
                let mode_label = match mode {
                    ImmunizationMode::Audit => "Audit 审计",
                    ImmunizationMode::Enforce => "Enforce 强制拦截",
                };
                render::warn(&format!(
                    "即将写入免疫策略（模式: {mode_label}，AppLocker: {}，WDAC: {}，指纹: {} 个）。",
                    if enable_applocker { "是" } else { "否" },
                    if enable_wdac { "是" } else { "否" },
                    certs.len()
                ));
                if mode == ImmunizationMode::Enforce {
                    render::warn("Enforce 强制拦截可能影响正常软件运行，建议先使用 Audit 审计模式验证。");
                }
                let answer = render::ask("确认写入系统? [y/N]")?;
                if !util::is_yes(&answer) {
                    render::info("已取消，未修改系统。");
                    continue;
                }
                render::progress("正在应用免疫策略...");
                let state_path = Path::new(IMMUNIZE_DIR).join("immunization-state.json");
                let imm_state = apply_immunization(
                    adapter,
                    pack,
                    &ApplyImmunizeOptions {
                        mode,
                        block_certs: certs,
                        enable_applocker,
                        enable_wdac,
                        output_dir: PathBuf::from(IMMUNIZE_DIR),
                        dry_run: false,
                    },
                )?;
                render::immunization_state(&imm_state, &state_path, false);
            }
            "3" => {
                let state_path = Path::new(IMMUNIZE_DIR).join("immunization-state.json");
                if !state_path.exists() {
                    render::warn("未找到免疫状态文件 ./debundle-immunize/immunization-state.json，无法回滚。");
                    continue;
                }
                render::warn("即将回滚此前应用的免疫策略（证书黑名单 / AppLocker / WDAC）。");
                let answer = render::ask("确认回滚? [y/N]")?;
                if !util::is_yes(&answer) {
                    render::info("已取消。");
                    continue;
                }
                render::progress("正在回滚免疫策略...");
                let updated = rollback_immunization(adapter, &state_path)?;
                render::success(&format!("免疫回滚完成，active = {}。", updated.active));
            }
            "4" => {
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
            _ => render::warn("无效选择，请输入 0-4。"),
        }
    }
}

fn action_watch(
    adapter: &dyn SystemAdapter,
    packs: &[RulePack],
    _state: &mut ConsoleState,
) -> Result<()> {
    loop {
        render::submenu(
            "复活溯源",
            &[
                ("1", "检索最近 1 小时日志事件"),
                ("2", "检索最近 24 小时日志事件"),
                ("3", "检索最近 7 天日志事件"),
                ("4", "实时监听桌面快捷方式 60 秒"),
                ("0", "返回主菜单"),
            ],
        );
        let Some(choice) = render::ask_optional("请选择")? else {
            return Ok(());
        };
        match choice.trim() {
            "0" | "q" | "Q" => return Ok(()),
            "1" | "2" | "3" => {
                let minutes: u64 = match choice.trim() {
                    "1" => 60,
                    "2" => 1440,
                    _ => 10080,
                };
                render::progress(&format!("正在回溯最近 {minutes} 分钟的日志事件..."));
                let events = inspect_recent_forensics(adapter, packs, minutes)?;
                render::forensic_events(&events, None);
            }
            "4" => {
                render::progress("正在监听桌面 60 秒（每 1000 ms 轮询）...");
                let events = monitor_live(adapter, packs, 60, 1000)?;
                render::forensic_events(&events, None);
            }
            _ => render::warn("无效选择，请输入 0-4。"),
        }
    }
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
    let restored = restore_from_manifest(adapter, &manifest)?;
    render::success(&format!("已尝试从备份清单恢复 {restored} 项。"));
    Ok(())
}
