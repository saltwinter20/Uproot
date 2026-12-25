use crate::model::{
    ActionStatus, ArtifactKind, RemoveReport, ScanReport, VerifyEntry, VerifyReport, VerifyStatus,
};
use chrono::Utc;
use std::collections::HashSet;

fn key_of(kind: ArtifactKind, target: &str) -> (ArtifactKind, String) {
    (kind, target.to_lowercase().replace('/', "\\"))
}

/// Compares a fresh post-reboot ScanReport against a previous RemoveReport.
/// Explicitly distinguishes: Removed, StillPresent, NewlyAppeared, Unverified
/// (e.g., if running with lower privileges), and ProtectedKept.
pub fn verify_after_removal(prev: &RemoveReport, fresh: &ScanReport) -> VerifyReport {
    let mut entries = Vec::new();

    let fresh_map: HashSet<(ArtifactKind, String)> = fresh
        .findings
        .iter()
        .map(|f| key_of(f.kind, &f.target))
        .collect();

    let mut accounted: HashSet<(ArtifactKind, String)> = HashSet::new();
    let privileged_incomplete = !fresh.is_admin;

    for outcome in &prev.outcomes {
        if !matches!(
            outcome.status,
            ActionStatus::Succeeded
                | ActionStatus::AlreadyGone
                | ActionStatus::DeferredToSafeMode
        ) {
            continue;
        }
        let k = key_of(outcome.kind, &outcome.target);
        accounted.insert(k.clone());

        let needs_admin = matches!(
            outcome.kind,
            ArtifactKind::Service
                | ArtifactKind::Driver
                | ArtifactKind::ScheduledTask
                | ArtifactKind::WmiSubscription
        );

        let (status, detail) = if fresh_map.contains(&k) {
            (
                VerifyStatus::StillPresent,
                "复检仍发现该项目存在（可能未重启、被自保护拦截或已重新生成）".to_string(),
            )
        } else if privileged_incomplete && needs_admin {
            (
                VerifyStatus::Unverified,
                "当前非管理员权限，无法确认该系统级项目是否彻底消失".to_string(),
            )
        } else {
            (VerifyStatus::Removed, "复检确认已不存在".to_string())
        };

        entries.push(VerifyEntry {
            kind: outcome.kind,
            target: outcome.target.clone(),
            product_name: format!("{:?}", outcome.kind),
            status,
            detail,
        });
    }

    for f in &fresh.findings {
        let k = key_of(f.kind, &f.target);
        if accounted.contains(&k) {
            continue;
        }
        if !f.removable {
            entries.push(VerifyEntry {
                kind: f.kind,
                target: f.target.clone(),
                product_name: f.product_name.clone(),
                status: VerifyStatus::ProtectedKept,
                detail: f
                    .protection_reason
                    .as_ref()
                    .map(|r| r.label_zh().to_string())
                    .unwrap_or_else(|| "受保护项，已保留".to_string()),
            });
        } else {
            entries.push(VerifyEntry {
                kind: f.kind,
                target: f.target.clone(),
                product_name: f.product_name.clone(),
                status: VerifyStatus::NewlyAppeared,
                detail: "发现新的可清理目标（可能来自捆绑重装、漏网组件或复活链路）".to_string(),
            });
        }
    }

    let summary_clean = entries.iter().all(|e| {
        matches!(
            e.status,
            VerifyStatus::Removed | VerifyStatus::ProtectedKept
        )
    });

    VerifyReport {
        created_at: Utc::now(),
        previous_remove_report_id: prev.report_id.clone(),
        fresh_scan_report_id: fresh.report_id.clone(),
        entries,
        warnings: fresh.warnings.clone(),
        summary_clean,
    }
}
