use crate::{render, selection, util};
use anyhow::Result;
use debundle_core::executor::{execute_plan, ExecuteOptions};
use debundle_core::model::Finding;
use debundle_core::planner::{build_plan, PlanOptions};
use debundle_core::platform::SystemAdapter;
use debundle_core::report::write_json;
use debundle_core::rules::RulePack;
use debundle_core::scanner::scan_system;
use std::path::{Path, PathBuf};

const SCAN_OUT: &str = "debundle-scan.json";
const PLAN_OUT: &str = "debundle-plan.json";
const REMOVE_OUT: &str = "debundle-remove.json";
const BACKUP_DIR: &str = "./debundle-backups";

/// One-shot guided cleanup flow:
/// scan → select → plan → dry-run preview → confirm → execute.
pub fn run(adapter: &dyn SystemAdapter, packs: &[RulePack], verbose: bool) -> Result<()> {
    render::guide_welcome();

    // 1. Read-only scan
    render::step(1, 4, "只读扫描");
    render::progress("正在执行只读扫描（可能需要几十秒，期间不会修改系统）...");
    let report = scan_system(adapter, packs)?;
    let scan_path = Path::new(SCAN_OUT);
    write_json(scan_path, &report)?;
    render::scan_report(&report, scan_path, verbose, false);

    let removable: Vec<(usize, &Finding)> = report
        .findings
        .iter()
        .enumerate()
        .filter(|(_, f)| f.removable)
        .map(|(idx, f)| (idx + 1, f))
        .collect();

    if removable.is_empty() {
        render::info("没有可清理的项目，流程结束。");
        return Ok(());
    }

    // 2. Select targets
    render::step(2, 4, "选择要清理的项目");
    let Some(selected_ids) = selection::select_removable(&report, &removable)? else {
        render::info("已取消，未修改系统。");
        return Ok(());
    };
    render::success(&format!("已选择 {} 项可清理目标。", selected_ids.len()));

    // 3. Build plan + dry-run preview
    render::step(3, 4, "生成清理计划并预览");
    render::progress("正在生成清理计划...");
    let plan = build_plan(
        &report,
        &PlanOptions {
            ids: selected_ids,
            ..PlanOptions::default()
        },
    )?;
    let plan_path = Path::new(PLAN_OUT);
    write_json(plan_path, &plan)?;
    render::plan(&plan, plan_path, false);

    render::progress("正在生成 Dry-Run 预览（不会修改系统）...");
    let dry_report = execute_plan(
        adapter,
        &plan,
        &ExecuteOptions {
            dry_run: true,
            backup_root: PathBuf::from(BACKUP_DIR),
        },
    )?;
    render::remove_report(&dry_report, None, Some(plan_path), "Dry-Run 预览", false);

    let answer = render::ask("是否继续执行真实清理？会先备份并尝试创建系统还原点 [y/N]")?;
    if !util::is_yes(&answer) {
        render::info("已取消真实清理，未修改系统。");
        render::info(&format!(
            "之后可执行: {} remove --plan {PLAN_OUT} --confirm",
            render::bin_name()
        ));
        return Ok(());
    }

    // 4. Execute for real
    render::step(4, 4, "执行清理");
    render::progress("正在执行清理（自动备份并尝试创建系统还原点）...");
    let report_after = execute_plan(
        adapter,
        &plan,
        &ExecuteOptions {
            dry_run: false,
            backup_root: PathBuf::from(BACKUP_DIR),
        },
    )?;
    let remove_path = Path::new(REMOVE_OUT);
    write_json(remove_path, &report_after)?;
    render::remove_report(
        &report_after,
        Some(remove_path),
        Some(plan_path),
        "清理执行结果",
        true,
    );

    Ok(())
}
