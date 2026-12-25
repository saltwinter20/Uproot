use crate::render;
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

/// Interactive guided cleanup flow:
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
    render::info(&format!(
        "共发现 {} 项可清理目标（受保护项不会被选择，可直接输入扫描报告中的序号）。",
        removable.len()
    ));
    render::info("A = 全选可清理项    M = 手动输入序号/编号    Q = 退出");

    let selected_ids: Vec<String> = loop {
        let choice = render::ask("请选择 [A/M/Q]（默认 A）")?;
        match choice.trim().to_ascii_uppercase().as_str() {
            "" | "A" | "ALL" => {
                break removable.iter().map(|(_, f)| f.id.clone()).collect();
            }
            "M" | "MANUAL" => {
                render::info("可清理项目列表:");
                for (idx, f) in &removable {
                    render::guide_removable_item(*idx, f.kind.label_zh(), &f.display_name);
                }
                let line = render::ask("输入序号或完整编号（如 1,3,8；留空返回）")?;
                let tokens: Vec<&str> = line
                    .split(|c: char| c == ',' || c == '，' || c.is_whitespace())
                    .filter(|s| !s.is_empty())
                    .collect();
                if tokens.is_empty() {
                    render::info("未输入任何内容，返回选择。");
                    continue;
                }
                let mut ids: Vec<String> = Vec::new();
                for raw in tokens {
                    let tok = raw.trim().trim_start_matches('#');
                    let finding = if let Ok(n) = tok.parse::<usize>() {
                        if n >= 1 && n <= report.findings.len() {
                            Some((n, &report.findings[n - 1]))
                        } else {
                            render::warn(&format!(
                                "序号 {n} 超出范围（可用 1..={}），已忽略。",
                                report.findings.len()
                            ));
                            None
                        }
                    } else if let Some((n, f)) = report
                        .findings
                        .iter()
                        .enumerate()
                        .find(|(_, f)| f.id.eq_ignore_ascii_case(tok))
                    {
                        Some((n + 1, f))
                    } else {
                        render::warn(&format!("未找到编号: {tok}"));
                        None
                    };

                    match finding {
                        Some((n, f)) if !f.removable => {
                            let reason = f
                                .protection_reason
                                .as_ref()
                                .map(|r| r.label_zh())
                                .unwrap_or("受保护项");
                            render::warn(&format!("#{n:02} 受保护，已跳过（{reason}）"));
                        }
                        Some((_, f)) => {
                            if !ids.contains(&f.id) {
                                ids.push(f.id.clone());
                            }
                        }
                        None => {}
                    }
                }
                if ids.is_empty() {
                    render::warn("没有选中任何可清理项目，请重新选择。");
                    continue;
                }
                break ids;
            }
            "Q" | "QUIT" | "EXIT" => {
                render::info("已退出，未修改系统。");
                return Ok(());
            }
            _ => {
                render::warn("无效输入，请输入 A（全选）、M（手动）或 Q（退出）。");
            }
        }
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
    let confirmed = matches!(answer.trim().to_ascii_lowercase().as_str(), "y" | "yes" | "是");
    if !confirmed {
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
