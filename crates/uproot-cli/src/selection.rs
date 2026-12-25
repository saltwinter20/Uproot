use crate::render;
use anyhow::Result;
use uproot_core::model::{Finding, ScanReport};

/// Prompt the user to select removable findings from a scan report.
/// Returns `Ok(None)` when the user cancels (Q or EOF).
pub fn select_removable(
    report: &ScanReport,
    removable: &[(usize, &Finding)],
) -> Result<Option<Vec<String>>> {
    render::info(&format!(
        "共发现 {} 项可清理目标（受保护项不会被选择，可直接输入扫描报告中的序号）。",
        removable.len()
    ));
    render::info("A = 全选可清理项    M = 手动输入序号/编号    Q = 取消并返回");

    loop {
        let Some(choice) = render::ask_optional("请选择 [A/M/Q]（默认 A）")? else {
            return Ok(None);
        };
        match choice.trim().to_ascii_uppercase().as_str() {
            "" | "A" | "ALL" => {
                return Ok(Some(removable.iter().map(|(_, f)| f.id.clone()).collect()));
            }
            "M" | "MANUAL" => {
                render::info("可清理项目列表:");
                for (idx, f) in removable {
                    render::guide_removable_item(*idx, f.kind.label_zh(), &f.display_name);
                }
                let Some(line) = render::ask_optional("输入序号或完整编号（如 1,3,8；留空返回）")?
                else {
                    return Ok(None);
                };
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
                        if let Some(f) = n.checked_sub(1).and_then(|idx| report.findings.get(idx)) {
                            Some((n, f))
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
                return Ok(Some(ids));
            }
            "Q" | "QUIT" | "EXIT" => {
                return Ok(None);
            }
            _ => {
                render::warn("无效输入，请输入 A（全选）、M（手动）或 Q（取消）。");
            }
        }
    }
}
