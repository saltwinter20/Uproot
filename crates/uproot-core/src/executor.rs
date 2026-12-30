use crate::backup::{backup_availability, BackupAvailability};
use crate::model::{
    ActionOutcome, ActionStatus, BackupItem, BackupManifest, CleanupPlan, Finding, RemoveReport,
};
use crate::planner::verify_plan_integrity;
use crate::platform::{RemovalError, SystemAdapter};
use anyhow::{Context, Result};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use uuid::Uuid;

/// Returns a safe prefix of up to 8 Unicode scalar values without panicking
/// on short or multi-byte UTF-8 IDs.
pub fn short_id(id: &str) -> String {
    id.chars().take(8).collect()
}

pub struct ExecuteOptions {
    pub dry_run: bool,
    pub backup_root: std::path::PathBuf,
}

/// Executes a verified CleanupPlan strictly in phase order:
/// 1. Backup every target (and optionally create Windows System Restore Point)
/// 2. Execute removals (triggers -> services -> processes -> drivers -> extensions -> apps -> shortcuts -> cache -> dirs -> leftovers)
/// 3. Automatically capture any locked/self-protected items into `deferred_items` for Safe Mode staging.
pub fn execute_plan(
    adapter: &dyn SystemAdapter,
    plan: &CleanupPlan,
    opts: &ExecuteOptions,
) -> Result<RemoveReport> {
    verify_plan_integrity(plan)?;

    let mut outcomes = Vec::new();
    let mut deferred_items: Vec<Finding> = Vec::new();
    let mut backup_items = Vec::new();
    let mut backup_manifest_path: Option<String> = None;
    let mut restore_point_created = false;

    let backup_dir = opts
        .backup_root
        .join(format!("backup-{}", short_id(&plan.plan_id)));

    if !opts.dry_run {
        fs::create_dir_all(&backup_dir)?;
        if plan.create_restore_point {
            match adapter.create_restore_point("uproot before cleanup") {
                Ok(ok) => restore_point_created = ok,
                Err(_) => restore_point_created = false,
            }
        }
    }

    for item in &plan.items {
        if !item.removable {
            outcomes.push(ActionOutcome {
                finding_id: item.id.clone(),
                kind: item.kind,
                target: item.target.clone(),
                status: ActionStatus::Skipped,
                message: "受保护项，跳过".to_string(),
                backup_ref: None,
                timestamp: Utc::now(),
            });
            continue;
        }

        if opts.dry_run {
            outcomes.push(ActionOutcome {
                finding_id: item.id.clone(),
                kind: item.kind,
                target: item.target.clone(),
                status: ActionStatus::Skipped,
                message: format!(
                    "[DRY-RUN] 阶段 {} 将处理 {} ({})",
                    item.kind.removal_phase(),
                    item.kind.label_zh(),
                    item.display_name
                ),
                backup_ref: None,
                timestamp: Utc::now(),
            });
            continue;
        }

        // Backup first: never silently proceed with destructive removal if backup fails.
        let backup_ref = match adapter.backup_artifact(item.kind, &item.target, &backup_dir) {
            Ok(bref) => bref,
            Err(err) => {
                outcomes.push(ActionOutcome {
                    finding_id: item.id.clone(),
                    kind: item.kind,
                    target: item.target.clone(),
                    status: ActionStatus::Failed,
                    message: format!("备份失败，已中止删除以防数据丢失: {err}"),
                    backup_ref: None,
                    timestamp: Utc::now(),
                });
                continue;
            }
        };

        backup_items.push(BackupItem {
            backup_id: Uuid::new_v4().to_string(),
            kind: item.kind,
            target: item.target.clone(),
            backup_file: backup_ref.clone(),
            metadata: serde_json::json!({
                "display_name": item.display_name,
                "product_name": item.product_name,
                "extra": item.extra,
            }),
            created_at: Utc::now(),
        });

        match adapter.remove_artifact(
            item.kind,
            &item.target,
            item.uninstall_cmd.as_deref(),
            plan.run_uninstallers,
        ) {
            Ok(msg) => outcomes.push(ActionOutcome {
                finding_id: item.id.clone(),
                kind: item.kind,
                target: item.target.clone(),
                status: ActionStatus::Succeeded,
                message: msg,
                backup_ref,
                timestamp: Utc::now(),
            }),
            Err(RemovalError::AlreadyGone) => outcomes.push(ActionOutcome {
                finding_id: item.id.clone(),
                kind: item.kind,
                target: item.target.clone(),
                status: ActionStatus::AlreadyGone,
                message: "目标已不存在".to_string(),
                backup_ref,
                timestamp: Utc::now(),
            }),
            Err(RemovalError::LockedOrAccessDenied(reason)) => {
                deferred_items.push(item.clone());
                outcomes.push(ActionOutcome {
                    finding_id: item.id.clone(),
                    kind: item.kind,
                    target: item.target.clone(),
                    status: ActionStatus::DeferredToSafeMode,
                    message: format!("被锁定/拒绝访问（建议安全模式处理）: {}", reason),
                    backup_ref,
                    timestamp: Utc::now(),
                });
            }
            Err(RemovalError::Other(err)) => outcomes.push(ActionOutcome {
                finding_id: item.id.clone(),
                kind: item.kind,
                target: item.target.clone(),
                status: ActionStatus::Failed,
                message: err,
                backup_ref,
                timestamp: Utc::now(),
            }),
        }
    }

    if !opts.dry_run {
        let manifest = BackupManifest {
            manifest_id: Uuid::new_v4().to_string(),
            created_at: Utc::now(),
            backup_dir: backup_dir.display().to_string(),
            restore_point_created,
            items: backup_items,
        };
        let manifest_path = backup_dir.join("manifest.json");
        fs::write(&manifest_path, serde_json::to_vec_pretty(&manifest)?)?;
        backup_manifest_path = Some(manifest_path.display().to_string());
    }

    let safemode_recommended = !deferred_items.is_empty() && !adapter.is_safemode();
    let reboot_recommended = !opts.dry_run
        && outcomes.iter().any(|o| {
            o.status == ActionStatus::Succeeded
                && matches!(
                    o.kind,
                    crate::model::ArtifactKind::Driver
                        | crate::model::ArtifactKind::Service
                        | crate::model::ArtifactKind::ProgramDirectory
                        | crate::model::ArtifactKind::InstalledApp
                )
        });

    Ok(RemoveReport {
        report_id: Uuid::new_v4().to_string(),
        created_at: Utc::now(),
        plan_id: plan.plan_id.clone(),
        dry_run: opts.dry_run,
        is_safemode: adapter.is_safemode(),
        backup_manifest_path,
        outcomes,
        deferred_items,
        reboot_recommended,
        safemode_recommended,
    })
}

#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RestoreSummary {
    pub restored_count: usize,
    pub skipped_count: usize,
}

pub fn restore_from_manifest(
    adapter: &dyn SystemAdapter,
    manifest_path: &Path,
) -> Result<RestoreSummary> {
    let raw = fs::read_to_string(manifest_path)?;
    let manifest: BackupManifest = serde_json::from_str(&raw)?;
    let mut summary = RestoreSummary::default();
    for item in &manifest.items {
        let Some(file) = item.backup_file.as_deref() else {
            summary.skipped_count += 1;
            continue;
        };
        let result = (|| match backup_availability(item)? {
            BackupAvailability::Restorable => {
                adapter.restore_artifact(item.kind, &item.target, file)
            }
            BackupAvailability::RecordOnly => Ok(false),
            BackupAvailability::Unavailable => anyhow::bail!("备份文件不可用: {file}"),
        })()
        .with_context(|| {
            format!(
                "恢复 {} 失败（此前已恢复 {} 项，跳过 {} 项）",
                item.target, summary.restored_count, summary.skipped_count
            )
        })?;
        if result {
            summary.restored_count += 1;
        } else {
            summary.skipped_count += 1;
        }
    }
    Ok(summary)
}
