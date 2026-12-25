use crate::executor::{execute_plan, short_id, ExecuteOptions};
use crate::model::{CleanupPlan, RemoveReport, SafeModeStage};
use crate::platform::SystemAdapter;
use anyhow::Result;
use chrono::Utc;
use std::fs;
use std::path::Path;
use uuid::Uuid;

/// Prepares a Safe Mode cleanup stage from deferred/locked items in a RemoveReport.
/// Builds a fresh hash-sealed CleanupPlan so Safe Mode execution still passes
/// every integrity check.
pub fn build_safemode_plan(prev_remove: &RemoveReport) -> Result<CleanupPlan> {
    if prev_remove.deferred_items.is_empty() {
        anyhow::bail!("上次清理报告中没有被锁定/需要安全模式处理的项目");
    }
    let mut ordered = prev_remove.deferred_items.clone();
    ordered.sort_by_key(|f| (f.kind.removal_phase(), f.id.clone()));
    let selected_ids: Vec<String> = ordered.iter().map(|f| f.id.clone()).collect();
    let base_hash = format!("safemode-from-{}", prev_remove.report_id);
    let plan_hash = CleanupPlan::compute_hash(&base_hash, &selected_ids, &ordered, false, false);

    Ok(CleanupPlan {
        plan_id: Uuid::new_v4().to_string(),
        created_at: Utc::now(),
        scan_report_id: prev_remove.report_id.clone(),
        scan_report_hash: base_hash,
        selected_ids,
        items: ordered,
        run_uninstallers: false, // In Safe Mode, avoid MSI/NSIS services that don't start cleanly
        create_restore_point: false,
        plan_hash,
    })
}

/// Stages a Safe Mode cleanup job and (only when `arm_boot` is true) configures
/// Windows for a ONE-SHOT Safe Mode boot (`safeboot minimal`) with guaranteed revert.
pub fn prepare_safemode_stage(
    adapter: &dyn SystemAdapter,
    prev_remove: &RemoveReport,
    stage_dir: &Path,
    exe_path: &str,
    arm_boot: bool,
) -> Result<SafeModeStage> {
    fs::create_dir_all(stage_dir)?;
    let plan = build_safemode_plan(prev_remove)?;
    let stage_id = Uuid::new_v4().to_string();
    let staged_plan_path = stage_dir.join(format!("safemode-plan-{}.json", short_id(&stage_id)));
    fs::write(&staged_plan_path, serde_json::to_vec_pretty(&plan)?)?;

    let previous_boot_state = adapter.query_boot_state()?;
    let stage_json_path = stage_dir.join("safemode-stage.json");

    let mut stage = SafeModeStage {
        stage_id,
        created_at: Utc::now(),
        staged_plan_path: staged_plan_path.display().to_string(),
        pending_items: plan.items.clone(),
        boot_entry_modified: false,
        completed: false,
        previous_boot_state,
    };

    if arm_boot {
        if !adapter.is_admin() {
            anyhow::bail!("修改安全模式启动项需要管理员权限");
        }
        let resume_cmd = format!(
            "\"{}\" safemode run --stage \"{}\" --confirm",
            exe_path,
            stage_json_path.display()
        );
        // Persist the stage BEFORE arming boot so the RunOnce resume command
        // always finds it, even if the process is interrupted right after bcdedit.
        stage.boot_entry_modified = true;
        fs::write(&stage_json_path, serde_json::to_vec_pretty(&stage)?)?;
        if let Err(e) = adapter.enable_one_shot_safemode(&resume_cmd) {
            stage.boot_entry_modified = false;
            if let Ok(bytes) = serde_json::to_vec_pretty(&stage) {
                if let Err(write_err) = fs::write(&stage_json_path, bytes) {
                    eprintln!("[uproot] 警告：回滚阶段文件写入失败: {write_err}");
                }
            }
            if let Err(disable_err) = adapter.disable_safemode() {
                eprintln!("[uproot] 警告：回滚 safeboot 标志失败: {disable_err}");
            }
            return Err(e);
        }
    } else {
        fs::write(&stage_json_path, serde_json::to_vec_pretty(&stage)?)?;
    }

    Ok(stage)
}

/// Executes a previously staged Safe Mode plan and ALWAYS reverts `safeboot`
/// back to normal boot afterwards so the PC is never trapped in Safe Mode.
pub fn run_safemode_stage(
    adapter: &dyn SystemAdapter,
    stage_path: &Path,
    backup_root: &Path,
    dry_run: bool,
) -> Result<RemoveReport> {
    let raw = match fs::read_to_string(stage_path) {
        Ok(raw) => raw,
        Err(e) => {
            // Even if the stage file is missing/corrupt, never leave the machine
            // armed to boot into Safe Mode forever.
            if !dry_run {
                if let Err(disable_err) = adapter.disable_safemode() {
                    eprintln!("[uproot] 警告：恢复正常启动模式失败: {disable_err}");
                }
            }
            return Err(e.into());
        }
    };
    let mut stage: SafeModeStage = match serde_json::from_str(&raw) {
        Ok(stage) => stage,
        Err(e) => {
            if !dry_run {
                if let Err(disable_err) = adapter.disable_safemode() {
                    eprintln!("[uproot] 警告：恢复正常启动模式失败: {disable_err}");
                }
            }
            return Err(e.into());
        }
    };

    // Revert the boot flag BEFORE destructive work: even if cleanup crashes,
    // panics or is interrupted, the next boot returns to normal Windows.
    let mut revert_error: Option<anyhow::Error> = None;
    if !dry_run && stage.boot_entry_modified {
        match adapter.disable_safemode() {
            Ok(()) => stage.boot_entry_modified = false,
            Err(e) => {
                eprintln!(
                    "[uproot] 警告：恢复正常启动模式失败，请手动运行 `bcdedit /deletevalue {{current}} safeboot`：{:#}",
                    e
                );
                revert_error = Some(e);
            }
        }
    }
    if !dry_run {
        // Persist the reverted boot flag before reading/executing the plan.
        fs::write(stage_path, serde_json::to_vec_pretty(&stage)?)?;
    }

    let plan_raw = fs::read_to_string(&stage.staged_plan_path)?;
    let plan: CleanupPlan = serde_json::from_str(&plan_raw)?;

    let exec_result = execute_plan(
        adapter,
        &plan,
        &ExecuteOptions {
            dry_run,
            backup_root: backup_root.to_path_buf(),
        },
    );

    if !dry_run {
        stage.completed = exec_result.is_ok() && revert_error.is_none();
        fs::write(stage_path, serde_json::to_vec_pretty(&stage)?)?;
    }

    if let Some(e) = revert_error {
        if exec_result.is_ok() {
            return Err(e.context("清理已执行，但恢复正常启动模式失败"));
        }
    }

    exec_result
}

pub fn cancel_safemode(adapter: &dyn SystemAdapter) -> Result<()> {
    adapter.disable_safemode()
}
