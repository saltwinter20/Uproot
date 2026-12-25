use anyhow::Result;
use clap::{Parser, Subcommand, ValueEnum};
use debundle_core::executor::{execute_plan, restore_from_manifest, ExecuteOptions};
use debundle_core::immunize::{apply_immunization, extract_cert, rollback_immunization, ApplyImmunizeOptions};
use debundle_core::model::{CleanupPlan, Confidence, ImmunizationMode, RemoveReport, ScanReport};
use debundle_core::planner::{build_plan, PlanOptions, DEFAULT_MAX_BATCH};
use debundle_core::platform::default_adapter;
use debundle_core::report::{
    print_forensic_events, print_plan, print_remove_report, print_scan_report, print_verify_report,
    read_json, write_json,
};
use debundle_core::rules::load_rule_packs;
use debundle_core::safemode::{cancel_safemode, prepare_safemode_stage, run_safemode_stage};
use debundle_core::scanner::scan_system;
use debundle_core::verifier::verify_after_removal;
use debundle_core::watch::{inspect_recent_forensics, monitor_live};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "debundle",
    version,
    about = "可扩展的 Windows 全家桶/顽固软件根除工具（优先支持 360 全系列：只读扫描、安全清理备份、安全模式编排、可逆免疫、复活溯源）"
)]
struct Cli {
    /// 额外的自定义 TOML 规则文件或目录路径
    #[arg(long, global = true)]
    rules: Vec<PathBuf>,

    #[command(subcommand)]
    command: Commands,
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
    /// 查看已加载的规则包
    Rules,
    /// 第 1 步：只读扫描系统并生成证据链报告
    Scan {
        /// 输出扫描报告 JSON 路径
        #[arg(long, default_value = "debundle-scan.json")]
        out: PathBuf,
    },
    /// 第 2 步：根据扫描报告生成带哈希校验的安全清理计划
    Plan {
        #[arg(long, default_value = "debundle-scan.json")]
        scan: PathBuf,
        #[arg(long, default_value = "debundle-plan.json")]
        out: PathBuf,
        /// 选择所有可删除项（跳过受保护项与低于阈值项）
        #[arg(long)]
        all_removable: bool,
        /// 指定要删除的编号（逗号分隔）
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
    /// 第 3 步：执行清理计划（默认 --dry-run，必须显式传入 --confirm 才实际删除）
    Remove {
        #[arg(long, default_value = "debundle-plan.json")]
        plan: PathBuf,
        #[arg(long, default_value = "debundle-remove.json")]
        out: PathBuf,
        #[arg(long, default_value = "./debundle-backups")]
        backup_dir: PathBuf,
        /// 显式确认执行真实删除
        #[arg(long)]
        confirm: bool,
    },
    /// 从备份清单恢复已备份项
    Restore {
        #[arg(long)]
        manifest: PathBuf,
        #[arg(long)]
        confirm: bool,
    },
    /// 第 4 步：重启后对比上次清理报告，验证是否彻底清除或出现复活
    Verify {
        #[arg(long, default_value = "debundle-remove.json")]
        previous: PathBuf,
        #[arg(long, default_value = "debundle-verify.json")]
        out: PathBuf,
    },
    /// 安全模式编排（处理自保护驱动/被锁定文件）
    Safemode {
        #[command(subcommand)]
        action: SafemodeCmd,
    },
    /// 可逆长效免疫（证书黑名单 / AppLocker / WDAC）
    Immunize {
        #[command(subcommand)]
        action: ImmunizeCmd,
    },
    /// 复活溯源监控（排查是谁在往桌面写快捷方式/拉起安装器）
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
    /// 取消/清除 safeboot 启动标志，恢复正常启动
    Cancel,
}

#[derive(Subcommand)]
enum ImmunizeCmd {
    /// 从真实已签名的 .exe/.dll/.sys 提取证书信息与指纹
    ExtractCert {
        file: String,
    },
    /// 生成并可选应用可逆免疫策略（默认 audit 审计模式 + dry-run 预览）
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
    /// 回溯系统日志（计划任务/安全日志/Sysmon）中近期可疑事件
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

fn main() -> Result<()> {
    let cli = Cli::parse();
    let packs = load_rule_packs(&cli.rules)?;
    let adapter = default_adapter();

    match cli.command {
        Commands::Rules => {
            println!("已加载 {} 个规则包:", packs.len());
            for p in &packs {
                println!(
                    "  - {} (v{}): {} | 产品规则 {} 条 | 服务 {} | 驱动 {} | 已配置阻断指纹 {} 个",
                    p.meta.id,
                    p.meta.version,
                    p.meta.name,
                    p.products.len(),
                    p.persistence.services.len(),
                    p.persistence.drivers.len(),
                    p.publishers.blocked_thumbprints.len(),
                );
            }
        }
        Commands::Scan { out } => {
            let report = scan_system(adapter.as_ref(), &packs)?;
            write_json(&out, &report)?;
            print_scan_report(&report);
            println!("\n扫描报告已保存至: {}", out.display());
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
            let report: ScanReport = read_json(&scan)?;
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
            print_plan(&plan);
            println!("\n清理计划已保存至: {}", out.display());
        }
        Commands::Remove {
            plan,
            out,
            backup_dir,
            confirm,
        } => {
            let loaded_plan: CleanupPlan = read_json(&plan)?;
            let report = execute_plan(
                adapter.as_ref(),
                &loaded_plan,
                &ExecuteOptions {
                    dry_run: !confirm,
                    backup_root: backup_dir,
                },
            )?;
            write_json(&out, &report)?;
            print_remove_report(&report);
            println!("\n执行报告已保存至: {}", out.display());
        }
        Commands::Restore { manifest, confirm } => {
            if !confirm {
                println!("[DRY-RUN] 未传入 --confirm，不会修改系统。确认恢复请加 --confirm。");
                return Ok(());
            }
            let n = restore_from_manifest(adapter.as_ref(), &manifest)?;
            println!("已尝试从备份清单恢复 {} 项。", n);
        }
        Commands::Verify { previous, out } => {
            let prev: RemoveReport = read_json(&previous)?;
            let fresh = scan_system(adapter.as_ref(), &packs)?;
            let verify = verify_after_removal(&prev, &fresh);
            write_json(&out, &verify)?;
            print_verify_report(&verify);
            println!("\n复检报告已保存至: {}", out.display());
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
                let stage =
                    prepare_safemode_stage(adapter.as_ref(), &prev, &stage_dir, &exe, arm_boot)?;
                println!(
                    "已生成安全模式阶段任务 ({} 项): {} | 启动项已修改: {}",
                    stage.pending_items.len(),
                    stage.staged_plan_path,
                    stage.boot_entry_modified
                );
            }
            SafemodeCmd::Run {
                stage,
                backup_dir,
                confirm,
            } => {
                let report = run_safemode_stage(adapter.as_ref(), &stage, &backup_dir, !confirm)?;
                print_remove_report(&report);
            }
            SafemodeCmd::Cancel => {
                cancel_safemode(adapter.as_ref())?;
                println!("已清除安全模式启动标志，恢复正常启动。");
            }
        },
        Commands::Immunize { action } => match action {
            ImmunizeCmd::ExtractCert { file } => {
                let info = extract_cert(adapter.as_ref(), &file)?;
                println!("{}", serde_json::to_string_pretty(&info)?);
            }
            ImmunizeCmd::Apply {
                rule_pack,
                mode,
                cert_thumbprints,
                applocker,
                wdac,
                out_dir,
                confirm,
            } => {
                let pack = packs
                    .iter()
                    .find(|p| p.meta.id == rule_pack)
                    .ok_or_else(|| anyhow::anyhow!("找不到规则包: {}", rule_pack))?;
                let state = apply_immunization(
                    adapter.as_ref(),
                    pack,
                    &ApplyImmunizeOptions {
                        mode: mode.into(),
                        block_certs: cert_thumbprints,
                        enable_applocker: applocker,
                        enable_wdac: wdac,
                        output_dir: out_dir,
                        dry_run: !confirm,
                    },
                )?;
                println!("{}", serde_json::to_string_pretty(&state)?);
            }
            ImmunizeCmd::Rollback { state, confirm } => {
                if !confirm {
                    println!("[DRY-RUN] 未传入 --confirm，不会修改系统。确认回滚请加 --confirm。");
                    return Ok(());
                }
                let updated = rollback_immunization(adapter.as_ref(), &state)?;
                println!("免疫回滚完成，active = {}", updated.active);
            }
        },
        Commands::Watch { action } => match action {
            WatchCmd::Events { since_minutes, out } => {
                let events = inspect_recent_forensics(adapter.as_ref(), &packs, since_minutes)?;
                if let Some(p) = out {
                    write_json(&p, &events)?;
                }
                print_forensic_events(&events);
            }
            WatchCmd::Live {
                duration_secs,
                poll_ms,
                out,
            } => {
                let events = monitor_live(adapter.as_ref(), &packs, duration_secs, poll_ms)?;
                if let Some(p) = out {
                    write_json(&p, &events)?;
                }
                print_forensic_events(&events);
            }
        },
    }

    Ok(())
}
