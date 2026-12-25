use crate::model::{ArtifactKind, CleanupPlan, Confidence, Finding, ScanReport};
use anyhow::Result;
use chrono::Utc;
use std::collections::HashSet;
use uuid::Uuid;

pub const DEFAULT_MAX_BATCH: usize = 128;

#[derive(Debug, Clone)]
pub struct PlanOptions {
    pub select_all_removable: bool,
    pub ids: Vec<String>,
    pub min_confidence: Confidence,
    pub run_uninstallers: bool,
    pub create_restore_point: bool,
    pub max_batch: usize,
}

impl Default for PlanOptions {
    fn default() -> Self {
        Self {
            select_all_removable: false,
            ids: Vec::new(),
            min_confidence: Confidence::Medium,
            run_uninstallers: true,
            create_restore_point: true,
            max_batch: DEFAULT_MAX_BATCH,
        }
    }
}

/// Validates and builds an immutable, hash-sealed CleanupPlan from a ScanReport.
/// Enforces safety invariants:
/// - ScanReport integrity hash must verify.
/// - Protected / non-removable findings can never be added.
/// - Confidence must meet `min_confidence`.
/// - Cannot delete a parent directory containing an unselected Protected child (e.g. browser User Data).
/// - Ordered strictly by ArtifactKind::removal_phase() so triggers stop before files are deleted.
pub fn build_plan(report: &ScanReport, opts: &PlanOptions) -> Result<CleanupPlan> {
    if !report.verify_hash() {
        anyhow::bail!("扫描报告校验哈希不匹配（可能被篡改），拒绝生成清理计划");
    }

    let selected: Vec<Finding> = if opts.select_all_removable {
        report
            .findings
            .iter()
            .filter(|f| f.removable && f.confidence >= opts.min_confidence)
            .cloned()
            .collect()
    } else {
        if opts.ids.is_empty() {
            anyhow::bail!("未选择任何项目。请传入 --ids 或 --all-removable");
        }
        let wanted: HashSet<String> = opts.ids.iter().cloned().collect();
        let mut chosen = Vec::new();
        for id in &opts.ids {
            let f = report
                .findings
                .iter()
                .find(|x| &x.id == id)
                .ok_or_else(|| anyhow::anyhow!("扫描报告中找不到编号: {}", id))?;
            if !f.removable {
                let reason = f
                    .protection_reason
                    .as_ref()
                    .map(|r| r.label_zh())
                    .unwrap_or("受保护项");
                anyhow::bail!("拒绝选择受保护项目 {} ({}): {}", f.id, f.target, reason);
            }
            if f.confidence < opts.min_confidence {
                anyhow::bail!(
                    "项目 {} ({}) 置信度为 {:?}，低于最低阈值 {:?}",
                    f.id,
                    f.target,
                    f.confidence,
                    opts.min_confidence
                );
            }
            if wanted.contains(&f.id) {
                chosen.push(f.clone());
            }
        }
        chosen
    };

    if selected.is_empty() {
        anyhow::bail!("没有符合条件的可删除项目");
    }
    if selected.len() > opts.max_batch {
        anyhow::bail!(
            "单次清理数量 {} 超过安全上限 {}，请分批处理",
            selected.len(),
            opts.max_batch
        );
    }

    // Folder containment safety guard: refuse deleting a directory that is a
    // parent of ANY protected finding (e.g. User Data bookmarks/passwords).
    let protected_paths: Vec<String> = report
        .findings
        .iter()
        .filter(|f| !f.removable && f.kind == ArtifactKind::UserProfileData)
        .map(|f| normalize_path(&f.target))
        .collect();

    for f in &selected {
        if f.kind == ArtifactKind::ProgramDirectory {
            let dir_norm = normalize_path(&f.target);
            for p in &protected_paths {
                if p == &dir_norm || p.starts_with(&format!("{}\\", dir_norm)) {
                    anyhow::bail!(
                        "安全拦截：目录 {} 包含受保护的用户数据 {}，拒绝删除该外层目录",
                        f.target,
                        p
                    );
                }
            }
        }
    }

    let mut ordered = selected;
    ordered.sort_by_key(|f| (f.kind.removal_phase(), f.id.clone()));

    let selected_ids: Vec<String> = ordered.iter().map(|f| f.id.clone()).collect();
    let plan_hash = CleanupPlan::compute_hash(
        &report.report_hash,
        &selected_ids,
        &ordered,
        opts.run_uninstallers,
        opts.create_restore_point,
    );

    Ok(CleanupPlan {
        plan_id: Uuid::new_v4().to_string(),
        created_at: Utc::now(),
        scan_report_id: report.report_id.clone(),
        scan_report_hash: report.report_hash.clone(),
        selected_ids,
        items: ordered,
        run_uninstallers: opts.run_uninstallers,
        create_restore_point: opts.create_restore_point,
        plan_hash,
    })
}

pub fn verify_plan_integrity(plan: &CleanupPlan) -> Result<()> {
    let expected = plan.recompute_hash();
    if expected != plan.plan_hash {
        anyhow::bail!("清理计划哈希校验失败（可能已被修改），拒绝执行");
    }
    if plan.selected_ids.len() != plan.items.len()
        || plan
            .selected_ids
            .iter()
            .zip(plan.items.iter())
            .any(|(id, item)| id != &item.id)
    {
        anyhow::bail!("清理计划条目与选中编号不一致，拒绝执行");
    }
    Ok(())
}

fn normalize_path(p: &str) -> String {
    p.trim()
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_lowercase()
}
