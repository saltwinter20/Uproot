mod guide;
mod render;

use anyhow::Result;
use clap::{CommandFactory, Parser, Subcommand, ValueEnum};
use debundle_core::executor::{execute_plan, restore_from_manifest, ExecuteOptions};
use debundle_core::immunize::{
    apply_immunization, extract_cert, rollback_immunization, ApplyImmunizeOptions,
};
use debundle_core::model::{CleanupPlan, Confidence, ImmunizationMode, RemoveReport, ScanReport};
use debundle_core::planner::{build_plan, PlanOptions, DEFAULT_MAX_BATCH};
use debundle_core::platform::default_adapter;
use debundle_core::report::{read_json, write_json};
use debundle_core::rules::load_rule_packs;
use debundle_core::safemode::{cancel_safemode, prepare_safemode_stage, run_safemode_stage};
use debundle_core::scanner::scan_system;
use debundle_core::verifier::verify_after_removal;
use debundle_core::watch::{inspect_recent_forensics, monitor_live};
use std::io::IsTerminal;
use std::path::{Path, PathBuf};

#[derive(Parser)]
#[command(
    name = "debundle-cli",
    version,
    about = "可扩展的 Windows 全家桶/顽固软件根除工具（只读扫描、安全清理备份、安全模式编排、可逆免疫、复活溯源）",
    long_about = "debundle 是可扩展的 Windows 全家桶 / 顽固软件根除工具，首发内置 360 全系列规则包。\n\n首次使用推荐直接运行 `debundle-cli guide`（或直接运行 debundle-cli）进入交互式引导；\n也可以按以下顺序手动执行：\n  1. scan   只读扫描系统，查看证据链与受保护项\n  2. plan   生成带哈希校验的清理计划（支持 --all-removable 或 --ids 1,3,8）\n  3. remove 先 Dry-Run 预览，再加 --confirm 正式清理\n  4. verify 重启后复检，确认是否清除彻底或出现复活",
    after_help = "常用流程:\n  debundle-cli guide                                      # 交互式引导（推荐首次使用）\n  debundle-cli scan --out debundle-scan.json\n  debundle-cli plan --scan debundle-scan.json --all-removable\n  debundle-cli remove --plan debundle-plan.json            # Dry-Run 预览（不修改系统）\n  debundle-cli remove --plan debundle-plan.json --confirm  # 确认后正式清理\n  debundle-cli verify --previous debundle-remove.json\n\n全局选项:\n  --verbose (-v)       显示完整证据链\n  --color <auto|always|never>  控制 ANSI 颜色（默认自动检测，遵循 NO_COLOR）\n  --rules <PATH>       加载自定义 TOML 规则包或目录"
)]
struct Cli {
    /// 额外的自定义 TOML 规则文件或目录路径
    #[arg(long, global = true)]
    rules: Vec<PathBuf>,

    /// 控制 ANSI 颜色输出
    #[arg(long, value_enum, default_value = "auto", global = true)]
    color: ColorArg,

    /// 显示完整证据链等详细信息
    #[arg(long, short, global = true)]
    verbose: bool,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum ColorArg {
    Auto,
    Always,
    Never,
}

impl ColorArg {
    fn apply(self) {
        let choice = match self {
            ColorArg::Auto => anstream::ColorChoice::Auto,
            ColorArg::Always => anstream::ColorChoice::Always,
            ColorArg::Never => anstream::ColorChoice::Never,
        };
        choice.write_global();
    }
}

#[derive(Clone, ValueEnum)]
enum ConfidenceArg {
    Low,
    Medium,
    High,
}

impl From<ConfidenceArg> for Confidence {
    fn from(v: ConfidenceArg) -> Self {
        match v {
            ConfidenceArg::Low => Confidence::Low,
            ConfidenceArg::Medium => Confidence::Medium,
            ConfidenceArg::High => Confidence::High,
        }
    }
}

#[derive(Clone, ValueEnum)]
enum ModeArg {
    Audit,
    Enforce,
}

impl From<ModeArg> for ImmunizationMode {
    fn from(v: ModeArg) -> Self {
        match v {
            ModeArg::Audit => ImmunizationMode::Audit,
            ModeArg::Enforce => ImmunizationMode::Enforce,
        }
    }
}

#[derive(Subcommand)]
enum Commands {
    /// 交互式引导：扫描 → 选择 → 生成计划 → 预览 → 确认清理
    Guide,
    /// 查看已加载的规则包
    Rules,
    /// 第 1 步：只读扫描系统并生成证据链报告（不修改系统）
    Scan {
        /// 输出扫描报告 JSON 路径
        #[arg(long, default_value = "debundle-scan.json")]
        out: PathBuf,
    },
    /// 第 2 步：根据扫描报告生成带哈希校验的清理计划
    Plan {
        #[arg(long, default_value = "debundle-scan.json")]
        scan: PathBuf,
        #[arg(long, default_value = "debundle-plan.json")]
        out: PathBuf,
        /// 选择所有可删除项（跳过受保护项与低于阈值项）
        #[arg(long, conflicts_with = "ids")]
        all_removable: bool,
        /// 指定要删除的编号或序号（逗号分隔，如 1,3,8 或 qihoo-360-0008）
        #[arg(long, value_delimiter = ',')]
        ids: Vec<String>,
        /// 最低置信度门槛
        #[arg(long, value_enum, default_value_t = ConfidenceArg::Medium)]
        min_confidence: ConfidenceArg,
        /// 不调用官方卸载器，直接按规则清理残留
        #[arg(long)]
        skip_uninstallers: bool,
        /// 跳过创建系统还原点
        #[arg(long)]
        no_restore_point: bool,
        #[arg(long, default_value_t = DEFAULT_MAX_BATCH)]
        max_batch: usize,
    },
    /// 第 3 步：预览或执行清理计划（默认 Dry-Run，仅 --confirm 才真实删除）
    Remove {
        #[arg(long, default_value = "debundle-plan.json")]
        plan: PathBuf,
        /// 输出执行报告路径（默认真实清理为 debundle-remove.json，Dry-Run 为 debundle-remove-dryrun.json）
        #[arg(long)]
        out: Option<PathBuf>,
        #[arg(long, default_value = "./debundle-backups")]
        backup_dir: PathBuf,
        /// 显式确认执行真实删除
        #[arg(long)]
        confirm: bool,
    },
    /// 从备份清单恢复已备份项（需要 --confirm）
    Restore {
        /// 备份清单路径（省略时自动查找 ./debundle-backups 下最新的 manifest.json）
        #[arg(long)]
        manifest: Option<PathBuf>,
        #[arg(long)]
        confirm: bool,
    },
    /// 第 4 步：重启后对比上次清理报告，验证是否清除彻底或出现复活
    Verify {
        #[arg(long, default_value = "debundle-remove.json")]
        previous: PathBuf,
        #[arg(long, default_value = "debundle-verify.json")]
        out: PathBuf,
    },
    /// 安全模式编排（处理自保护驱动 / 被锁定文件）
    Safemode {
        #[command(subcommand)]
        action: SafemodeCmd,
    },
    /// 可逆长效免疫（证书黑名单 / AppLocker / WDAC）
    Immunize {
        #[command(subcommand)]
        action: ImmunizeCmd,
    },
    /// 复活溯源监控（排查是谁在往桌面写快捷方式 / 拉起安装器）
    Watch {
        #[command(subcommand)]
        action: WatchCmd,
    },
}

#[derive(Subcommand)]
enum SafemodeCmd {
    /// 基于上次执行报告中被锁定的项生成安全模式阶段任务
    Prepare {
        #[arg(long, default_value = "debundle-remove.json")]
        previous: PathBuf,
        #[arg(long, default_value = "./debundle-safemode")]
        stage_dir: PathBuf,
        /// 真实修改一次性 safeboot 启动项（需要管理员权限）
        #[arg(long)]
        arm_boot: bool,
    },
    /// 执行已暂存的安全模式任务并在结束后自动恢复正常启动
    Run {
        #[arg(long, default_value = "./debundle-safemode/safemode-stage.json")]
        stage: PathBuf,
        #[arg(long, default_value = "./debundle-backups")]
        backup_dir: PathBuf,
        #[arg(long)]
        confirm: bool,
    },
    /// 取消 / 清除 safeboot 启动标志，恢复正常启动
    Cancel,
}

#[derive(Subcommand)]
enum ImmunizeCmd {
    /// 从真实已签名的 .exe / .dll / .sys 提取证书信息与指纹
    ExtractCert {
        file: String,
        /// 以 JSON 形式输出证书信息（便于脚本处理）
        #[arg(long)]
        json: bool,
    },
    /// 生成并可选应用可逆免疫策略（默认 audit 审计模式 + Dry-Run 预览）
    Apply {
        #[arg(long, default_value = "qihoo-360")]
        rule_pack: String,
        #[arg(long, value_enum, default_value_t = ModeArg::Audit)]
        mode: ModeArg,
        /// 额外要加入“不受信任的发布者”的已核验指纹
        #[arg(long, value_delimiter = ',')]
        cert_thumbprints: Vec<String>,
        #[arg(long)]
        applocker: bool,
        #[arg(long)]
        wdac: bool,
        #[arg(long, default_value = "./debundle-immunize")]
        out_dir: PathBuf,
        /// 显式确认将策略写入系统
        #[arg(long)]
        confirm: bool,
        /// 以 JSON 形式输出免疫状态（便于脚本处理）
        #[arg(long)]
        json: bool,
    },
    /// 一键回滚此前应用的免疫策略
    Rollback {
        #[arg(long, default_value = "./debundle-immunize/immunization-state.json")]
        state: PathBuf,
        #[arg(long)]
        confirm: bool,
    },
}

#[derive(Subcommand)]
enum WatchCmd {
    /// 回溯系统日志（计划任务 / 安全日志 / Sysmon）中近期可疑事件
    Events {
        #[arg(long, default_value_t = 1440)]
        since_minutes: u64,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// 实时监听用户桌面与公共桌面新建快捷方式及进程活动
    Live {
        #[arg(long, default_value_t = 60)]
        duration_secs: u64,
        #[arg(long, default_value_t = 1000)]
        poll_ms: u64,
        #[arg(long)]
        out: Option<PathBuf>,
    },
}

fn main() {
    let cli = Cli::parse();
    cli.color.apply();
    if let Err(err) = run(cli) {
        render::error(&err);
        std::process::exit(1);
    }
}

fn run(cli: Cli) -> Result<()> {
    let verbose = cli.verbose;
    let packs = load_rule_packs(&cli.rules)?;
    let adapter = default_adapter();

    let command = match cli.command {
        Some(command) => command,
        None => {
            // Bare invocation: start the guided flow in an interactive terminal,
            // otherwise print help for pipes/CI/scripts.
            if std::io::stdin().is_terminal() && std::io::stdout().is_terminal() {
                return guide::run(adapter.as_ref(), &packs, verbose);
            }
            let mut cmd = Cli::command();
            cmd.print_help()?;
            println!();
            return Ok(());
        }
    };

    match command {
        Commands::Guide => {
            guide::run(adapter.as_ref(), &packs, verbose)?;
        }
        Commands::Rules => {
            render::rules(&packs);
        }
        Commands::Scan { out } => {
            render::progress("正在执行只读扫描（可能需要几十秒，期间不会修改系统）...");
            let report = scan_system(adapter.as_ref(), &packs)?;
            write_json(&out, &report)?;
            render::scan_report(&report, &out, verbose, true);
        }
        Commands::Plan {
            scan,
            out,
            all_removable,
            ids,
            min_confidence,
            skip_uninstallers,
            no_restore_point,
            max_batch,
        } => {
            render::progress("正在校验扫描报告并生成清理计划...");
            let report: ScanReport = read_json(&scan)?;
            let ids = if ids.is_empty() {
                ids
            } else {
                resolve_ids(&report, ids)?
            };
            let plan = build_plan(
                &report,
                &PlanOptions {
                    select_all_removable: all_removable,
                    ids,
                    min_confidence: min_confidence.into(),
                    run_uninstallers: !skip_uninstallers,
                    create_restore_point: !no_restore_point,
                    max_batch,
                },
            )?;
            write_json(&out, &plan)?;
            render::plan(&plan, &out, true);
        }
        Commands::Remove {
            plan,
            out,
            backup_dir,
            confirm,
        } => {
            let out = out.unwrap_or_else(|| {
                PathBuf::from(if confirm {
                    "debundle-remove.json"
                } else {
                    "debundle-remove-dryrun.json"
                })
            });
            let loaded_plan: CleanupPlan = read_json(&plan)?;
            if confirm {
                render::progress("正在执行清理（自动备份并尝试创建系统还原点）...");
            } else {
                render::progress("正在生成 Dry-Run 预览（不会修改系统）...");
            }
            let report = execute_plan(
                adapter.as_ref(),
                &loaded_plan,
                &ExecuteOptions {
                    dry_run: !confirm,
                    backup_root: backup_dir,
                },
            )?;
            write_json(&out, &report)?;
            render::remove_report(&report, Some(&out), Some(&plan), "清理执行结果", true);
        }
        Commands::Restore { manifest, confirm } => {
            let (manifest, auto_found) = match manifest {
                Some(p) => (p, false),
                None => (find_latest_manifest()?, true),
            };
            if !confirm {
                render::header("恢复备份", Some("DRY-RUN · 未修改系统"));
                if auto_found {
                    render::info(&format!(
                        "未指定 --manifest，使用最新备份清单: {}",
                        manifest.display()
                    ));
                }
                render::info("未传入 --confirm，不会修改系统。");
                render::info("确认从备份清单恢复请执行:");
                render::hint_command(&format!(
                    "{} restore --manifest {} --confirm",
                    render::bin_name(),
                    render::path_arg(&manifest)
                ));
                return Ok(());
            }
            render::progress("正在从备份清单恢复...");
            let n = restore_from_manifest(adapter.as_ref(), &manifest)?;
            render::header("恢复备份", None);
            if auto_found {
                render::info(&format!(
                    "未指定 --manifest，使用最新备份清单: {}",
                    manifest.display()
                ));
            }
            render::success(&format!("已尝试从备份清单恢复 {n} 项。"));
        }
        Commands::Verify { previous, out } => {
            let prev: RemoveReport = read_json(&previous)?;
            render::progress("正在重新扫描系统并对比复检结果...");
            let fresh = scan_system(adapter.as_ref(), &packs)?;
            let verify = verify_after_removal(&prev, &fresh);
            write_json(&out, &verify)?;
            render::verify_report(&verify, &out);
        }
        Commands::Safemode { action } => match action {
            SafemodeCmd::Prepare {
                previous,
                stage_dir,
                arm_boot,
            } => {
                let prev: RemoveReport = read_json(&previous)?;
                let exe = std::env::current_exe()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|_| "debundle-cli.exe".to_string());
                render::progress("正在生成安全模式阶段任务...");
                let stage =
                    prepare_safemode_stage(adapter.as_ref(), &prev, &stage_dir, &exe, arm_boot)?;
                let stage_json = stage_dir.join("safemode-stage.json");
                render::safemode_stage(&stage, &stage_json);
            }
            SafemodeCmd::Run {
                stage,
                backup_dir,
                confirm,
            } => {
                if !confirm {
                    render::header("安全模式清理", Some("DRY-RUN · 未修改系统"));
                    render::info("未传入 --confirm，不会执行清理。");
                    render::info("确认执行请加 --confirm:");
                    render::hint_command(&format!(
                        "{} safemode run --stage {} --confirm",
                        render::bin_name(),
                        render::path_arg(&stage)
                    ));
                    return Ok(());
                }
                render::progress("正在安全模式阶段执行清理并恢复普通启动标志...");
                let report =
                    run_safemode_stage(adapter.as_ref(), &stage, &backup_dir, !confirm)?;
                render::remove_report(&report, None, None, "安全模式清理结果", true);
            }
            SafemodeCmd::Cancel => {
                cancel_safemode(adapter.as_ref())?;
                render::header("安全模式", None);
                render::success("已清除安全模式启动标志，恢复正常启动。");
            }
        },
        Commands::Immunize { action } => match action {
            ImmunizeCmd::ExtractCert { file, json } => {
                render::progress("正在读取文件签名证书...");
                let info = extract_cert(adapter.as_ref(), &file)?;
                if json {
                    println!("{}", serde_json::to_string_pretty(&info)?);
                } else {
                    render::cert_info(&info);
                }
            }
            ImmunizeCmd::Apply {
                rule_pack,
                mode,
                cert_thumbprints,
                applocker,
                wdac,
                out_dir,
                confirm,
                json,
            } => {
                let pack = packs
                    .iter()
                    .find(|p| p.meta.id == rule_pack)
                    .ok_or_else(|| anyhow::anyhow!("找不到规则包: {}", rule_pack))?;
                let dry_run = !confirm;
                if dry_run {
                    render::progress("正在生成免疫策略 XML 预览（不会修改系统）...");
                } else {
                    render::progress("正在应用免疫策略并写入系统...");
                }
                let state_path = out_dir.join("immunization-state.json");
                let state = apply_immunization(
                    adapter.as_ref(),
                    pack,
                    &ApplyImmunizeOptions {
                        mode: mode.into(),
                        block_certs: cert_thumbprints,
                        enable_applocker: applocker,
                        enable_wdac: wdac,
                        output_dir: out_dir,
                        dry_run,
                    },
                )?;
                if json {
                    println!("{}", serde_json::to_string_pretty(&state)?);
                } else {
                    render::immunization_state(&state, &state_path, dry_run);
                }
            }
            ImmunizeCmd::Rollback { state, confirm } => {
                if !confirm {
                    render::header("免疫回滚", Some("DRY-RUN · 未修改系统"));
                    render::info("未传入 --confirm，不会修改系统。");
                    render::info("确认回滚请执行:");
                    render::hint_command(&format!(
                        "{} immunize rollback --state {} --confirm",
                        render::bin_name(),
                        render::path_arg(&state)
                    ));
                    return Ok(());
                }
                render::progress("正在回滚免疫策略...");
                let updated = rollback_immunization(adapter.as_ref(), &state)?;
                render::header("免疫回滚", None);
                render::success(&format!(
                    "免疫回滚完成，active = {}。",
                    updated.active
                ));
            }
        },
        Commands::Watch { action } => match action {
            WatchCmd::Events { since_minutes, out } => {
                render::progress(&format!("正在回溯最近 {since_minutes} 分钟的日志事件..."));
                let events = inspect_recent_forensics(adapter.as_ref(), &packs, since_minutes)?;
                if let Some(ref p) = out {
                    write_json(p, &events)?;
                }
                render::forensic_events(&events, out.as_deref());
            }
            WatchCmd::Live {
                duration_secs,
                poll_ms,
                out,
            } => {
                render::progress(&format!(
                    "正在监听桌面 {duration_secs} 秒（每 {poll_ms} ms 轮询）..."
                ));
                let events = monitor_live(adapter.as_ref(), &packs, duration_secs, poll_ms)?;
                if let Some(ref p) = out {
                    write_json(p, &events)?;
                }
                render::forensic_events(&events, out.as_deref());
            }
        },
    }

    Ok(())
}

fn resolve_ids(report: &ScanReport, raw_ids: Vec<String>) -> Result<Vec<String>> {
    let total = report.findings.len();
    let mut resolved: Vec<String> = Vec::new();
    for raw in raw_ids {
        let tok = raw.trim().trim_start_matches('#');
        if tok.is_empty() {
            continue;
        }
        let id = if let Some(f) = report.findings.iter().find(|f| f.id.eq_ignore_ascii_case(tok)) {
            f.id.clone()
        } else if let Ok(n) = tok.parse::<usize>() {
            if n >= 1 && n <= total {
                report.findings[n - 1].id.clone()
            } else {
                anyhow::bail!(
                    "编号 {n} 超出范围（可用序号 1..={total}，或完整编号如 qihoo-360-0008）"
                );
            }
        } else {
            anyhow::bail!(
                "找不到编号: {tok}（可用序号 1..={total}，或完整编号如 qihoo-360-0008）"
            );
        };
        if !resolved.contains(&id) {
            resolved.push(id);
        }
    }
    if resolved.is_empty() {
        anyhow::bail!(
            "未选择任何项目。请在 plan 中使用 --all-removable 或 --ids 1,3,8；交互式可选择 guide。"
        );
    }
    Ok(resolved)
}

fn find_latest_manifest() -> Result<PathBuf> {
    fn collect(dir: &Path, found: &mut Vec<(std::time::SystemTime, PathBuf)>) {
        let Ok(rd) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in rd.flatten() {
            let path = entry.path();
            if path.is_dir() {
                collect(&path, found);
            } else if path.file_name().and_then(|n| n.to_str()) == Some("manifest.json") {
                let modified = entry
                    .metadata()
                    .and_then(|m| m.modified())
                    .unwrap_or(std::time::UNIX_EPOCH);
                found.push((modified, path));
            }
        }
    }

    let root = Path::new("./debundle-backups");
    if !root.exists() {
        anyhow::bail!("未找到备份目录 ./debundle-backups；请用 --manifest 指定备份清单路径");
    }
    let mut found = Vec::new();
    collect(root, &mut found);
    found.sort_by_key(|(modified, _)| *modified);
    found.pop().map(|(_, path)| path).ok_or_else(|| {
        anyhow::anyhow!(
            "在 ./debundle-backups 下未找到 manifest.json；请用 --manifest 指定路径"
        )
    })
}
