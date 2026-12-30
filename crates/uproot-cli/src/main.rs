mod console;
mod guide;
mod i18n;
mod render;
mod selection;
mod util;

use anyhow::Result;
use clap::{CommandFactory, FromArgMatches, Parser, Subcommand, ValueEnum};
use std::io::IsTerminal;
use std::path::PathBuf;
use uproot_core::executor::{execute_plan, restore_from_manifest, ExecuteOptions};
use uproot_core::immunize::{
    apply_immunization, apply_target_immunization, extract_cert, rollback_immunization,
    ApplyImmunizeOptions,
};
use uproot_core::model::{CleanupPlan, Confidence, ImmunizationMode, RemoveReport, ScanReport};
use uproot_core::planner::{build_plan, PlanOptions, DEFAULT_MAX_BATCH};
use uproot_core::platform::default_adapter;
use uproot_core::report::{read_json, write_json};
use uproot_core::rules::load_rule_packs;
use uproot_core::safemode::{cancel_safemode, prepare_safemode_stage, run_safemode_stage};
use uproot_core::scanner::scan_system;
use uproot_core::target::TargetProfile;
use uproot_core::verifier::verify_after_removal;
use uproot_core::watch::{inspect_recent_forensics, monitor_live};
use util::{find_latest_manifest, resolve_ids};

#[derive(Parser)]
#[command(
    name = "uproot-cli",
    version,
    about = "可扩展的 Windows 卸载残留清理与启动项审计工具（只读扫描、备份清理、安全模式编排、可逆策略防护、变更溯源）",
    long_about = "Uproot 是可扩展的 Windows 卸载残留清理工具，首发内置 360 系列规则包，\n同时支持对任意目标软件做通用目标分析。\n\n直接运行 `uproot-cli`（或 `uproot-cli console`）即可进入交互式控制台：\n可拖入/粘贴桌面快捷方式、从桌面快捷方式/已安装程序/运行中进程列表选择目标，\n自动识别目标软件的关联痕迹、本地源头并给出保守/标准/彻底清理方案；\n输入序号即可完成扫描、清理、复检、安全模式、策略防护与变更监测，全程无需记忆参数。\n\n如需一次性线性向导可运行 `uproot-cli guide`；自动化 / 脚本仍可使用子命令：\n  1. scan   只读扫描系统\n  2. plan   生成带哈希校验的清理计划（支持 --all-removable 或 --ids 1,3,8）\n  3. remove 先 Dry-Run 预览，再加 --confirm 正式清理\n  4. verify 重启后复检",
    after_help = "直接运行:\n  uproot-cli                      启动交互式控制台（推荐，支持目标分析）\n  uproot-cli console              同上（别名 tui）\n  uproot-cli guide                一次性线性引导\n\n自动化 / 脚本子命令:\n  uproot-cli scan --out uproot-scan.json\n  uproot-cli plan --scan uproot-scan.json --all-removable\n  uproot-cli remove --plan uproot-plan.json            # Dry-Run 预览（不修改系统）\n  uproot-cli remove --plan uproot-plan.json --confirm  # 确认后正式清理\n  uproot-cli verify --previous uproot-remove.json\n\n全局选项:\n  --verbose (-v)       显示完整证据链\n  --color <auto|always|never>  控制 ANSI 颜色（默认自动检测，遵循 NO_COLOR）\n  --rules <PATH>       加载自定义 TOML 规则包或目录"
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

    /// 界面语言 / Interface language (auto / zh / en)
    #[arg(long, value_enum, default_value = "auto", global = true)]
    lang: LangArg,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum ColorArg {
    Auto,
    Always,
    Never,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum LangArg {
    Auto,
    Zh,
    En,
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
    /// 启动交互式终端控制台（输入序号操作，无需记参数；别名 tui）
    #[command(visible_alias = "tui")]
    Console,
    /// 一次性交互引导：扫描 → 选择 → 生成计划 → 预览 → 确认清理
    Guide,
    /// 查看已加载的规则包
    Rules,
    /// 第 1 步：只读扫描系统并生成证据链报告（不修改系统）
    Scan {
        /// 输出扫描报告 JSON 路径
        #[arg(long, default_value = "uproot-scan.json")]
        out: PathBuf,
    },
    /// 第 2 步：根据扫描报告生成带哈希校验的清理计划
    Plan {
        #[arg(long, default_value = "uproot-scan.json")]
        scan: PathBuf,
        #[arg(long, default_value = "uproot-plan.json")]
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
        #[arg(long, default_value = "uproot-plan.json")]
        plan: PathBuf,
        /// 输出执行报告路径（默认真实清理为 uproot-remove.json，Dry-Run 为 uproot-remove-dryrun.json）
        #[arg(long)]
        out: Option<PathBuf>,
        #[arg(long, default_value = "./uproot-backups")]
        backup_dir: PathBuf,
        /// 显式确认执行真实删除
        #[arg(long)]
        confirm: bool,
    },
    /// 从备份清单恢复已备份项（需要 --confirm）
    Restore {
        /// 备份清单路径（省略时自动查找 ./uproot-backups 下最新的 manifest.json）
        #[arg(long)]
        manifest: Option<PathBuf>,
        /// 输出实际恢复与跳过数量（供桌面端提权调用）
        #[arg(long)]
        out: Option<PathBuf>,
        #[arg(long)]
        confirm: bool,
    },
    /// 第 4 步：重启后对比上次清理报告，验证是否清除彻底或出现复现
    Verify {
        #[arg(long, default_value = "uproot-remove.json")]
        previous: PathBuf,
        #[arg(long, default_value = "uproot-verify.json")]
        out: PathBuf,
    },
    /// 安全模式编排（处理被占用驱动 / 被锁定文件）
    Safemode {
        #[command(subcommand)]
        action: SafemodeCmd,
    },
    /// 可逆策略防护（证书黑名单 / AppLocker / WDAC）
    Immunize {
        #[command(subcommand)]
        action: ImmunizeCmd,
    },
    /// 变更溯源监控（排查是谁在往桌面写快捷方式 / 拉起安装器）
    Watch {
        #[command(subcommand)]
        action: WatchCmd,
    },
}

#[derive(Subcommand)]
enum SafemodeCmd {
    /// 基于上次执行报告中被锁定的项生成安全模式阶段任务
    Prepare {
        #[arg(long, default_value = "uproot-remove.json")]
        previous: PathBuf,
        #[arg(long, default_value = "./uproot-safemode")]
        stage_dir: PathBuf,
        /// 真实修改一次性 safeboot 启动项（需要管理员权限）
        #[arg(long)]
        arm_boot: bool,
    },
    /// 执行已暂存的安全模式任务并在结束后自动恢复正常启动
    Run {
        #[arg(long, default_value = "./uproot-safemode/safemode-stage.json")]
        stage: PathBuf,
        #[arg(long, default_value = "./uproot-backups")]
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
    /// 生成并可选应用可逆策略防护（默认 audit 审计模式 + Dry-Run 预览）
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
        #[arg(long, default_value = "./uproot-immunize")]
        out_dir: PathBuf,
        /// 显式确认将策略写入系统
        #[arg(long)]
        confirm: bool,
        /// 以 JSON 形式输出策略状态（便于脚本处理）
        #[arg(long)]
        json: bool,
    },
    /// 生成并可选应用针对指定目标的可逆策略防护（供桌面端 UAC 提权调用或脚本使用）
    ApplyTarget {
        /// 目标档案 TargetProfile JSON 文件路径
        #[arg(long)]
        profile: PathBuf,
        #[arg(long, value_enum, default_value_t = ModeArg::Audit)]
        mode: ModeArg,
        /// 额外要加入“不受信任的发布者”的已核验指纹
        #[arg(long, value_delimiter = ',')]
        cert_thumbprints: Vec<String>,
        #[arg(long)]
        applocker: bool,
        #[arg(long)]
        wdac: bool,
        #[arg(long, default_value = "./uproot-immunize")]
        out_dir: PathBuf,
        /// 显式确认将策略写入系统
        #[arg(long)]
        confirm: bool,
        /// 以 JSON 形式输出策略状态
        #[arg(long)]
        json: bool,
    },
    /// 一键回滚此前应用的策略防护
    Rollback {
        #[arg(long, default_value = "./uproot-immunize/immunization-state.json")]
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
    let args: Vec<std::ffi::OsString> = std::env::args_os().collect();
    // Resolve language before clap parses so --help can be localized too.
    let mut explicit_lang = None;
    for (idx, arg) in args.iter().enumerate() {
        if let Some(text) = arg.to_str() {
            if text == "--lang" {
                if let Some(value) = args.get(idx + 1).and_then(|v| v.to_str()) {
                    explicit_lang = i18n::parse_lang(value);
                }
            } else if let Some(value) = text.strip_prefix("--lang=") {
                explicit_lang = i18n::parse_lang(value);
            }
        }
    }
    i18n::init_lang(explicit_lang);
    let mut cmd = Cli::command();
    if i18n::is_en() {
        cmd = localize_clap_command(cmd);
    }
    let matches = cmd.get_matches_from(args);
    let cli = Cli::from_arg_matches(&matches).unwrap_or_else(|e| e.exit());
    cli.color.apply();
    if let Err(err) = run(cli) {
        render::error(&err);
        std::process::exit(1);
    }
}

/// Recursively translate clap metadata (about/help/flags) for English mode.
fn localize_clap_command(cmd: clap::Command) -> clap::Command {
    let mut cmd = cmd;
    if let Some(about) = cmd.get_about().map(|s| s.to_string()) {
        cmd = cmd.about(i18n::tr_doc(&about));
    }
    if let Some(long_about) = cmd.get_long_about().map(|s| s.to_string()) {
        cmd = cmd.long_about(i18n::tr_doc(&long_about));
    }
    if let Some(after_help) = cmd.get_after_help().map(|s| s.to_string()) {
        cmd = cmd.after_help(i18n::tr_doc(&after_help));
    }
    let args: Vec<(String, Option<String>, Option<String>)> = cmd
        .get_arguments()
        .map(|a| {
            (
                a.get_id().to_string(),
                a.get_help().map(|s| s.to_string()),
                a.get_long_help().map(|s| s.to_string()),
            )
        })
        .collect();
    for (id, help, long_help) in args {
        cmd = cmd.mut_arg(id, |mut arg| {
            if let Some(help) = help {
                arg = arg.help(i18n::tr_doc(&help));
            }
            if let Some(long_help) = long_help {
                arg = arg.long_help(i18n::tr_doc(&long_help));
            }
            arg
        });
    }
    let subs: Vec<String> = cmd
        .get_subcommands()
        .map(|s| s.get_name().to_string())
        .collect();
    for name in subs {
        cmd = cmd.mut_subcommand(name, localize_clap_command);
    }
    cmd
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
                return console::run(adapter.as_ref(), &packs, verbose);
            }
            let mut cmd = Cli::command();
            cmd.print_help()?;
            println!();
            return Ok(());
        }
    };

    match command {
        Commands::Console => {
            console::run(adapter.as_ref(), &packs, verbose)?;
        }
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
                    "uproot-remove.json"
                } else {
                    "uproot-remove-dryrun.json"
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
        Commands::Restore {
            manifest,
            out,
            confirm,
        } => {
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
            let summary = restore_from_manifest(adapter.as_ref(), &manifest)?;
            if let Some(out) = out {
                write_json(&out, &summary)?;
            }
            render::header("恢复备份", None);
            if auto_found {
                render::info(&format!(
                    "未指定 --manifest，使用最新备份清单: {}",
                    manifest.display()
                ));
            }
            render::info(&format!("已从备份清单恢复 {} 项。", summary.restored_count));
            if summary.skipped_count > 0 {
                render::warn(&format!(
                    "跳过 {} 项仅有记录或不支持恢复的项目。",
                    summary.skipped_count
                ));
            }
        }
        Commands::Verify { previous, out } => {
            let prev: RemoveReport = read_json(&previous)?;
            render::progress("正在重新扫描系统并对比复检结果...");
            let fresh = scan_system(adapter.as_ref(), &packs)?;
            let verify = verify_after_removal(&prev, &fresh);
            write_json(&out, &verify)?;
            render::verify_report(&verify, &out, true);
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
                    .unwrap_or_else(|_| "uproot-cli.exe".to_string());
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
                let report = run_safemode_stage(adapter.as_ref(), &stage, &backup_dir, !confirm)?;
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
                    render::progress("正在生成策略防护 XML 预览（不会修改系统）...");
                } else {
                    render::progress("正在应用策略防护并写入系统...");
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
            ImmunizeCmd::ApplyTarget {
                profile,
                mode,
                cert_thumbprints,
                applocker,
                wdac,
                out_dir,
                confirm,
                json,
            } => {
                let target_profile: TargetProfile = read_json(&profile)?;
                let dry_run = !confirm;
                if dry_run {
                    render::progress("正在生成目标策略防护 XML 预览（不会修改系统）...");
                } else {
                    render::progress("正在应用目标策略防护并写入系统...");
                }
                let state_path = out_dir.join("immunization-state.json");
                let state = apply_target_immunization(
                    adapter.as_ref(),
                    &target_profile,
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
                    render::header("策略防护回滚", Some("DRY-RUN · 未修改系统"));
                    render::info("未传入 --confirm，不会修改系统。");
                    render::info("确认回滚请执行:");
                    render::hint_command(&format!(
                        "{} immunize rollback --state {} --confirm",
                        render::bin_name(),
                        render::path_arg(&state)
                    ));
                    return Ok(());
                }
                render::progress("正在回滚策略防护...");
                let updated = rollback_immunization(adapter.as_ref(), &state)?;
                render::header("策略防护回滚", None);
                render::success(&format!("策略防护回滚完成，active = {}。", updated.active));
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
