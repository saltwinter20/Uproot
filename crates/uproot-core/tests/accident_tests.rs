use anyhow::{bail, Result};
use chrono::Utc;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tempfile::TempDir;
use uproot_core::executor::{execute_plan, restore_from_manifest, short_id, ExecuteOptions};
use uproot_core::model::{
    ActionStatus, ArtifactKind, BackupItem, BackupManifest, CertInfo, CleanupPlan, Confidence,
    Finding, ForensicEvent, ImmunizationMode, ImmunizationState,
};
use uproot_core::planner::build_plan;
use uproot_core::planner::PlanOptions;
use uproot_core::platform::{RemovalError, SystemAdapter, SystemSnapshot};
use uproot_core::rules::RulePack;
use uproot_core::safemode::{prepare_safemode_stage, run_safemode_stage};
use uproot_core::scanner::scan_system;
use uproot_core::target::{analyze_target, TargetSeed};

struct FaultyBackupAdapter {
    remove_called: Arc<AtomicBool>,
    safemode_disabled: Arc<AtomicBool>,
    fail_backup: bool,
    fail_remove: bool,
}

impl Default for FaultyBackupAdapter {
    fn default() -> Self {
        Self {
            remove_called: Arc::new(AtomicBool::new(false)),
            safemode_disabled: Arc::new(AtomicBool::new(false)),
            fail_backup: false,
            fail_remove: false,
        }
    }
}

impl SystemAdapter for FaultyBackupAdapter {
    fn hostname(&self) -> String {
        "ACCIDENT-TEST-HOST".to_string()
    }
    fn is_admin(&self) -> bool {
        true
    }
    fn is_safemode(&self) -> bool {
        false
    }
    fn collect_snapshot(&self) -> Result<(SystemSnapshot, Vec<String>)> {
        Ok((SystemSnapshot::default(), Vec::new()))
    }
    fn create_restore_point(&self, _description: &str) -> Result<bool> {
        Ok(false)
    }
    fn backup_artifact(
        &self,
        _kind: ArtifactKind,
        _target: &str,
        _backup_dir: &Path,
    ) -> Result<Option<String>> {
        if self.fail_backup {
            bail!("disk full during backup");
        }
        Ok(Some("backup-file.bin".to_string()))
    }
    fn restore_artifact(
        &self,
        _kind: ArtifactKind,
        _target: &str,
        backup_file: &str,
    ) -> Result<bool> {
        if !Path::new(backup_file).exists() {
            bail!("backup file missing: {backup_file}");
        }
        Ok(true)
    }
    fn remove_artifact(
        &self,
        _kind: ArtifactKind,
        _target: &str,
        _uninstall_cmd: Option<&str>,
        _run_uninstallers: bool,
    ) -> std::result::Result<String, RemovalError> {
        self.remove_called.store(true, Ordering::SeqCst);
        if self.fail_remove {
            return Err(RemovalError::Other("access denied".to_string()));
        }
        Ok("removed".to_string())
    }
    fn query_boot_state(&self) -> Result<String> {
        Ok("normal".to_string())
    }
    fn enable_one_shot_safemode(&self, _resume_command: &str) -> Result<()> {
        Ok(())
    }
    fn disable_safemode(&self) -> Result<()> {
        self.safemode_disabled.store(true, Ordering::SeqCst);
        Ok(())
    }
    fn extract_cert_info(&self, file_path: &str) -> Result<CertInfo> {
        bail!("unsupported in test: {file_path}")
    }
    fn block_cert_thumbprint(&self, _thumbprint: &str) -> Result<()> {
        Ok(())
    }
    fn unblock_cert_thumbprint(&self, _thumbprint: &str) -> Result<()> {
        Ok(())
    }
    fn apply_applocker_policy(&self, _xml_path: &str, _mode: ImmunizationMode) -> Result<()> {
        Ok(())
    }
    fn clear_applocker_policy(&self, _state: &ImmunizationState) -> Result<()> {
        Ok(())
    }
    fn apply_wdac_policy(&self, _xml_path: &str, _mode: ImmunizationMode) -> Result<()> {
        Ok(())
    }
    fn clear_wdac_policy(&self, _state: &ImmunizationState) -> Result<()> {
        Ok(())
    }
    fn collect_forensic_events(&self, _since_minutes: u64) -> Result<Vec<ForensicEvent>> {
        Ok(Vec::new())
    }
    fn watch_desktop_and_processes(
        &self,
        _duration_secs: u64,
        _poll_interval_ms: u64,
    ) -> Result<Vec<ForensicEvent>> {
        Ok(Vec::new())
    }
}

fn make_single_plan(plan_id: &str) -> CleanupPlan {
    let finding = Finding {
        id: "t-1".to_string(),
        rule_pack_id: "test".to_string(),
        product_id: None,
        product_name: "Test".to_string(),
        kind: ArtifactKind::Shortcut,
        target: r"C:\Users\Alice\Desktop\Test.lnk".to_string(),
        display_name: "Test.lnk".to_string(),
        uninstall_cmd: None,
        signer: None,
        confidence: Confidence::High,
        score: 90,
        evidence: Vec::new(),
        removable: true,
        protection_reason: None,
        requires_admin: false,
        likely_needs_safemode: false,
        parent_folder: None,
        extra: serde_json::json!({}),
        fingerprint: "fp-1".to_string(),
    };
    let selected_ids = vec![finding.id.clone()];
    let items = vec![finding];
    let plan_hash = CleanupPlan::compute_hash("scan-hash", &selected_ids, &items, false, false);
    CleanupPlan {
        plan_id: plan_id.to_string(),
        created_at: Utc::now(),
        scan_report_id: "scan-1".to_string(),
        scan_report_hash: "scan-hash".to_string(),
        selected_ids,
        items,
        run_uninstallers: false,
        create_restore_point: false,
        plan_hash,
    }
}

#[test]
fn backup_failure_aborts_removal_instead_of_deleting_unbacked_item() {
    let tmp = TempDir::new().unwrap();
    let adapter = FaultyBackupAdapter {
        fail_backup: true,
        ..Default::default()
    };
    let plan = make_single_plan("plan-backup-fail-1234");
    let report = execute_plan(
        &adapter,
        &plan,
        &ExecuteOptions {
            dry_run: false,
            backup_root: tmp.path().to_path_buf(),
        },
    )
    .unwrap();

    assert!(
        !adapter.remove_called.load(Ordering::SeqCst),
        "must not delete artifact when backup fails"
    );
    assert_eq!(report.outcomes.len(), 1);
    let outcome = report.outcomes.first().unwrap();
    assert_eq!(outcome.status, ActionStatus::Failed);
    assert!(outcome.message.contains("备份失败"));
}

#[test]
fn short_or_multibyte_plan_id_never_panics() {
    let tmp = TempDir::new().unwrap();
    let adapter = FaultyBackupAdapter::default();

    for id in ["", "a", "中文字节边界测试计划"] {
        let plan = make_single_plan(id);
        let report = execute_plan(
            &adapter,
            &plan,
            &ExecuteOptions {
                dry_run: true,
                backup_root: tmp.path().to_path_buf(),
            },
        )
        .unwrap();
        assert_eq!(report.outcomes.len(), 1);
        assert!(short_id(id).chars().count() <= 8);
    }
}

#[test]
fn invalid_custom_toml_regex_is_rejected() {
    let bad_toml = r#"
[meta]
id = "bad-regex"
name = "Bad Regex"
version = "1.0.0"
description = "test"

[publishers]
patterns = ["BadPub"]

[persistence]
cache_installer_regexes = ["([unclosed"]
"#;
    assert!(RulePack::from_toml_str(bad_toml).is_err());
}

#[test]
fn unsafe_directory_prefix_in_rule_pack_is_rejected() {
    for bad in ["", r"\", "/", "..", r"foo\..\bar"] {
        let toml = format!(
            r#"
[meta]
id = "bad-dir"
name = "Bad Dir"
version = "1.0.0"
description = "test"

[publishers]
patterns = ["BadPub"]

[persistence]
directory_prefixes = ['{bad}']
"#
        );
        assert!(
            RulePack::from_toml_str(&toml).is_err(),
            "expected error for prefix {bad:?}"
        );
    }
}

#[test]
fn safemode_always_clears_safeboot_when_stage_missing_or_corrupt() {
    let tmp = TempDir::new().unwrap();
    let adapter = FaultyBackupAdapter::default();

    // Missing stage file
    let missing = tmp.path().join("missing-stage.json");
    assert!(run_safemode_stage(&adapter, &missing, tmp.path(), false).is_err());
    assert!(adapter.safemode_disabled.load(Ordering::SeqCst));

    // Corrupt stage file
    adapter.safemode_disabled.store(false, Ordering::SeqCst);
    let corrupt = tmp.path().join("corrupt-stage.json");
    fs::write(&corrupt, "{not json").unwrap();
    assert!(run_safemode_stage(&adapter, &corrupt, tmp.path(), false).is_err());
    assert!(adapter.safemode_disabled.load(Ordering::SeqCst));
}

#[test]
fn safemode_clears_safeboot_even_if_removal_fails() {
    let tmp = TempDir::new().unwrap();
    let adapter = FaultyBackupAdapter {
        fail_remove: true,
        ..Default::default()
    };
    let pack = RulePack::default_qihoo_360().unwrap();
    let scan = scan_system(&adapter, &[pack]).unwrap();
    let mut deferred = make_single_plan("base").items;
    if let Some(first) = deferred.first_mut() {
        first.likely_needs_safemode = true;
    }
    let prev = uproot_core::model::RemoveReport {
        report_id: "rem-1".to_string(),
        created_at: Utc::now(),
        plan_id: "plan-1".to_string(),
        dry_run: false,
        is_safemode: false,
        backup_manifest_path: None,
        outcomes: Vec::new(),
        deferred_items: deferred,
        reboot_recommended: false,
        safemode_recommended: true,
    };
    let _ = (scan, build_plan);
    let stage =
        prepare_safemode_stage(&adapter, &prev, tmp.path(), "uproot-cli.exe", true).unwrap();
    let stage_path = tmp.path().join("safemode-stage.json");
    assert!(stage.boot_entry_modified);
    let _ = run_safemode_stage(&adapter, &stage_path, tmp.path(), false).unwrap();
    assert!(adapter.safemode_disabled.load(Ordering::SeqCst));
}

#[test]
fn restore_from_manifest_errors_when_backup_file_missing() {
    let tmp = TempDir::new().unwrap();
    let adapter = FaultyBackupAdapter::default();
    let manifest_path = tmp.path().join("manifest.json");
    let manifest = BackupManifest {
        manifest_id: "m-1".to_string(),
        created_at: Utc::now(),
        backup_dir: tmp.path().display().to_string(),
        restore_point_created: false,
        items: vec![BackupItem {
            backup_id: "b-1".to_string(),
            kind: ArtifactKind::Shortcut,
            target: r"C:\Users\Alice\Desktop\App.lnk".to_string(),
            backup_file: Some(tmp.path().join("gone.bin").display().to_string()),
            metadata: serde_json::json!({}),
            created_at: Utc::now(),
        }],
    };
    fs::write(
        &manifest_path,
        serde_json::to_vec_pretty(&manifest).unwrap(),
    )
    .unwrap();
    assert!(restore_from_manifest(&adapter, &manifest_path).is_err());
}

#[test]
fn restore_counts_real_backups_and_skips_legacy_run_key_records() -> Result<()> {
    let dir = TempDir::new()?;
    let manifest_path = dir.path().join("manifest.json");
    let target = r"HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Run\Example";
    let legacy_file = dir.path().join("legacy.json");
    let valid_file = dir.path().join("valid.json");
    fs::write(
        &legacy_file,
        serde_json::to_vec(&serde_json::json!({
            "kind": "run_key", "target": target, "ts": "2026-12-30T00:00:00Z",
        }))?,
    )?;
    fs::write(
        &valid_file,
        serde_json::to_vec(&serde_json::json!({
            "kind": "run_key", "target": target, "value_kind": "String", "value": "example.exe",
        }))?,
    )?;
    let items = [Some(&legacy_file), None, Some(&valid_file)]
        .into_iter()
        .map(|file| BackupItem {
            backup_id: uuid::Uuid::new_v4().to_string(),
            kind: ArtifactKind::RunKey,
            target: target.to_string(),
            backup_file: file.map(|p| p.display().to_string()),
            metadata: serde_json::json!({}),
            created_at: Utc::now(),
        })
        .collect();
    let manifest = BackupManifest {
        manifest_id: "old-and-new".to_string(),
        created_at: Utc::now(),
        backup_dir: dir.path().display().to_string(),
        restore_point_created: false,
        items,
    };
    fs::write(&manifest_path, serde_json::to_vec(&manifest)?)?;
    let summary = restore_from_manifest(&FaultyBackupAdapter::default(), &manifest_path)?;
    assert_eq!(summary.restored_count, 1);
    assert_eq!(summary.skipped_count, 2);
    Ok(())
}

#[test]
fn tampered_plan_is_rejected_before_execution() {
    let tmp = TempDir::new().unwrap();
    let adapter = FaultyBackupAdapter::default();
    let mut plan = make_single_plan("plan-tampered");
    if let Some(first) = plan.items.first_mut() {
        first.target = r"C:\Windows\System32\kernel32.dll".to_string();
    }
    assert!(execute_plan(
        &adapter,
        &plan,
        &ExecuteOptions {
            dry_run: false,
            backup_root: tmp.path().to_path_buf(),
        },
    )
    .is_err());
    assert!(!adapter.remove_called.load(Ordering::SeqCst));
}

#[test]
fn unsafe_root_directory_does_not_become_removable_target() {
    struct RootSeedAdapter;
    impl SystemAdapter for RootSeedAdapter {
        fn hostname(&self) -> String {
            "ROOT-TEST".to_string()
        }
        fn is_admin(&self) -> bool {
            false
        }
        fn is_safemode(&self) -> bool {
            false
        }
        fn collect_snapshot(&self) -> Result<(SystemSnapshot, Vec<String>)> {
            Ok((SystemSnapshot::default(), Vec::new()))
        }
        fn create_restore_point(&self, _d: &str) -> Result<bool> {
            Ok(false)
        }
        fn backup_artifact(&self, _k: ArtifactKind, _t: &str, _b: &Path) -> Result<Option<String>> {
            Ok(None)
        }
        fn restore_artifact(&self, _k: ArtifactKind, _t: &str, _b: &str) -> Result<bool> {
            Ok(false)
        }
        fn remove_artifact(
            &self,
            _k: ArtifactKind,
            _t: &str,
            _u: Option<&str>,
            _r: bool,
        ) -> std::result::Result<String, RemovalError> {
            Ok("ok".to_string())
        }
        fn query_boot_state(&self) -> Result<String> {
            Ok("normal".to_string())
        }
        fn enable_one_shot_safemode(&self, _c: &str) -> Result<()> {
            Ok(())
        }
        fn disable_safemode(&self) -> Result<()> {
            Ok(())
        }
        fn extract_cert_info(&self, _f: &str) -> Result<CertInfo> {
            bail!("na")
        }
        fn block_cert_thumbprint(&self, _t: &str) -> Result<()> {
            Ok(())
        }
        fn unblock_cert_thumbprint(&self, _t: &str) -> Result<()> {
            Ok(())
        }
        fn apply_applocker_policy(&self, _p: &str, _m: ImmunizationMode) -> Result<()> {
            Ok(())
        }
        fn clear_applocker_policy(&self, _s: &ImmunizationState) -> Result<()> {
            Ok(())
        }
        fn apply_wdac_policy(&self, _p: &str, _m: ImmunizationMode) -> Result<()> {
            Ok(())
        }
        fn clear_wdac_policy(&self, _s: &ImmunizationState) -> Result<()> {
            Ok(())
        }
        fn collect_forensic_events(&self, _m: u64) -> Result<Vec<ForensicEvent>> {
            Ok(Vec::new())
        }
        fn watch_desktop_and_processes(&self, _d: u64, _p: u64) -> Result<Vec<ForensicEvent>> {
            Ok(Vec::new())
        }
        fn inspect_path(&self, path: &str) -> Result<uproot_core::platform::PathInspection> {
            Ok(uproot_core::platform::PathInspection {
                input_path: path.to_string(),
                exists: true,
                is_dir: true,
                ..Default::default()
            })
        }
    }

    let _ = PlanOptions::default();
    let analysis = analyze_target(
        &RootSeedAdapter,
        TargetSeed::Path {
            path: r"C:\Program Files".to_string(),
        },
    )
    .unwrap();
    assert!(analysis
        .report
        .findings
        .iter()
        .all(|f| !(f.kind == ArtifactKind::ProgramDirectory
            && f.target.eq_ignore_ascii_case(r"C:\Program Files")
            && f.removable)));
}
