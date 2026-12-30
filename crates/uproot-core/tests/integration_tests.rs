use std::path::Path;
use tempfile::TempDir;
use uproot_core::executor::{execute_plan, restore_from_manifest, ExecuteOptions};
use uproot_core::immunize::{
    apply_immunization, apply_target_immunization, generate_applocker_xml,
    generate_target_applocker_xml, generate_target_wdac_xml, generate_wdac_xml,
    normalize_and_validate_thumbprint, rollback_immunization, ApplyImmunizeOptions,
};
use uproot_core::model::{
    ActionStatus, ArtifactKind, Confidence, ImmunizationMode, ProtectionReason, VerifyStatus,
};
use uproot_core::planner::{build_plan, verify_plan_integrity, PlanOptions};
use uproot_core::platform::mock::MockSystemAdapter;
use uproot_core::platform::SystemAdapter;
use uproot_core::rules::RulePack;
use uproot_core::safemode::{prepare_safemode_stage, run_safemode_stage};
use uproot_core::scanner::scan_system;
use uproot_core::target::{
    analyze_target, classify_target_events, default_selection_for_strength, scan_target,
    PlanStrength, TargetSeed,
};
use uproot_core::verifier::verify_after_removal;
use uproot_core::watch::inspect_recent_forensics;

#[test]
fn test_scan_detects_all_360_layers_and_excludes_false_positives() {
    let adapter = MockSystemAdapter::demo_qihoo_environment();
    let pack = RulePack::default_qihoo_360().unwrap();
    let report = scan_system(&adapter, &[pack]).unwrap();

    assert!(report.verify_hash());

    // Must detect all key layers
    let kinds: Vec<ArtifactKind> = report.findings.iter().map(|f| f.kind).collect();
    assert!(kinds.contains(&ArtifactKind::InstalledApp));
    assert!(kinds.contains(&ArtifactKind::Process));
    assert!(kinds.contains(&ArtifactKind::Service));
    assert!(kinds.contains(&ArtifactKind::Driver));
    assert!(kinds.contains(&ArtifactKind::ScheduledTask));
    assert!(kinds.contains(&ArtifactKind::RunKey));
    assert!(kinds.contains(&ArtifactKind::StartupFile));
    assert!(kinds.contains(&ArtifactKind::WmiSubscription));
    assert!(kinds.contains(&ArtifactKind::ComOrShellExtension));
    assert!(kinds.contains(&ArtifactKind::Shortcut));
    assert!(kinds.contains(&ArtifactKind::ProgramDirectory));
    assert!(kinds.contains(&ArtifactKind::CacheInstaller));
    assert!(kinds.contains(&ArtifactKind::RegistryLeftover));
    assert!(kinds.contains(&ArtifactKind::UserProfileData));

    // Must NOT flag Autodesk Fusion 360, Insta360 Studio, or Xbox 360 xusb22.sys!
    for f in &report.findings {
        let low = format!("{} {}", f.display_name, f.target).to_lowercase();
        assert!(
            !low.contains("fusion 360"),
            "False positive on Fusion 360: {}",
            f.target
        );
        assert!(
            !low.contains("insta360"),
            "False positive on Insta360: {}",
            f.target
        );
        assert!(
            !low.contains("xusb22"),
            "False positive on Xbox 360 driver: {}",
            f.target
        );
    }

    // Browser user data MUST be protected & non-removable
    let ud = report
        .findings
        .iter()
        .find(|f| f.kind == ArtifactKind::UserProfileData)
        .expect("UserProfileData guard finding missing");
    assert!(!ud.removable);
    assert_eq!(
        ud.protection_reason,
        Some(ProtectionReason::BrowserUserData)
    );
}

#[test]
fn test_planner_rejects_protected_and_tampered_reports() {
    let adapter = MockSystemAdapter::demo_qihoo_environment();
    let pack = RulePack::default_qihoo_360().unwrap();
    let mut report = scan_system(&adapter, &[pack]).unwrap();

    let ud_id = report
        .findings
        .iter()
        .find(|f| f.kind == ArtifactKind::UserProfileData)
        .unwrap()
        .id
        .clone();

    let err = build_plan(
        &report,
        &PlanOptions {
            ids: vec![ud_id],
            ..Default::default()
        },
    )
    .unwrap_err();
    assert!(err.to_string().contains("受保护"));

    // Tampering with report must fail hash verification
    report
        .findings
        .first_mut()
        .unwrap()
        .display_name
        .push_str(" TAMPERED");
    let tamper_err = build_plan(
        &report,
        &PlanOptions {
            select_all_removable: true,
            ..Default::default()
        },
    )
    .unwrap_err();
    assert!(tamper_err.to_string().contains("校验哈希"));
}

#[test]
fn test_plan_integrity_covers_uninstall_cmd_and_options() {
    let adapter = MockSystemAdapter::demo_qihoo_environment();
    let pack = RulePack::default_qihoo_360().unwrap();
    let report = scan_system(&adapter, &[pack]).unwrap();

    // Tampering with uninstall_cmd must invalidate plan_hash.
    let mut plan = build_plan(
        &report,
        &PlanOptions {
            select_all_removable: true,
            ..Default::default()
        },
    )
    .unwrap();
    assert!(verify_plan_integrity(&plan).is_ok());
    let app = plan
        .items
        .iter_mut()
        .find(|i| i.kind == ArtifactKind::InstalledApp)
        .expect("InstalledApp finding missing");
    app.uninstall_cmd = Some("cmd.exe /c calc.exe".to_string());
    assert!(verify_plan_integrity(&plan).is_err());

    // Tampering with run_uninstallers / create_restore_point must invalidate plan_hash.
    let mut plan = build_plan(
        &report,
        &PlanOptions {
            select_all_removable: true,
            ..Default::default()
        },
    )
    .unwrap();
    plan.run_uninstallers = !plan.run_uninstallers;
    assert!(verify_plan_integrity(&plan).is_err());

    let mut plan = build_plan(
        &report,
        &PlanOptions {
            select_all_removable: true,
            ..Default::default()
        },
    )
    .unwrap();
    plan.create_restore_point = !plan.create_restore_point;
    assert!(verify_plan_integrity(&plan).is_err());

    // Tampering with removal/decision flags on an item must also fail.
    let mut plan = build_plan(
        &report,
        &PlanOptions {
            select_all_removable: true,
            ..Default::default()
        },
    )
    .unwrap();
    plan.items.first_mut().unwrap().removable = false;
    assert!(verify_plan_integrity(&plan).is_err());
}

#[test]
fn test_planner_blocks_parent_dir_containing_protected_browser_data() {
    let adapter = MockSystemAdapter::empty();
    adapter
        .snapshot
        .borrow_mut()
        .directories
        .push(uproot_core::platform::DirectoryRecord {
            path: "C:\\Users\\Alice\\AppData\\Roaming\\360se6".to_string(),
            size_bytes: Some(500_000),
            has_uninstaller: false,
            sample_signer: Some("CN=Qihu 360 Software Co., Ltd.".to_string()),
        });
    adapter
        .snapshot
        .borrow_mut()
        .directories
        .push(uproot_core::platform::DirectoryRecord {
            path: "C:\\Users\\Alice\\AppData\\Roaming\\360se6\\User Data\\Default".to_string(),
            size_bytes: Some(50_000),
            has_uninstaller: false,
            sample_signer: None,
        });
    let pack = RulePack::default_qihoo_360().unwrap();
    let report = scan_system(&adapter, &[pack]).unwrap();
    let err = build_plan(
        &report,
        &PlanOptions {
            select_all_removable: true,
            ..Default::default()
        },
    )
    .unwrap_err();
    assert!(err.to_string().contains("安全拦截"));
}

#[test]
fn test_full_lifecycle_execute_safemode_verify_and_restore() {
    let tmp = TempDir::new().unwrap();
    let adapter = MockSystemAdapter::demo_qihoo_environment();
    let pack = RulePack::default_qihoo_360().unwrap();

    // 1. Scan & Plan
    let scan = scan_system(&adapter, std::slice::from_ref(&pack)).unwrap();
    let plan = build_plan(
        &scan,
        &PlanOptions {
            select_all_removable: true,
            min_confidence: Confidence::Medium,
            ..Default::default()
        },
    )
    .unwrap();

    // Ensure phase ordering: ScheduledTask / WMI / RunKey run BEFORE Process / Driver / ProgramDirectory
    let phases: Vec<u8> = plan.items.iter().map(|i| i.kind.removal_phase()).collect();
    assert!(
        phases.windows(2).all(|w| w.first() <= w.get(1)),
        "Plan not sorted by removal phase!"
    );

    // 2. Dry-run changes nothing
    let dry_rep = execute_plan(
        &adapter,
        &plan,
        &ExecuteOptions {
            dry_run: true,
            backup_root: tmp.path().join("backups"),
        },
    )
    .unwrap();
    assert!(dry_rep.dry_run);
    assert!(adapter.executed_actions.borrow().is_empty());

    // 3. Real execute: normal items succeed, locked self-protection driver & dir defer to Safe Mode
    let rem_rep = execute_plan(
        &adapter,
        &plan,
        &ExecuteOptions {
            dry_run: false,
            backup_root: tmp.path().join("backups"),
        },
    )
    .unwrap();
    assert!(!rem_rep.deferred_items.is_empty());
    assert!(rem_rep.safemode_recommended);
    assert!(rem_rep.backup_manifest_path.is_some());
    assert!(!adapter.restore_points_created.borrow().is_empty());

    // 4. Stage Safe Mode & verify one-shot boot config
    let stage_dir = tmp.path().join("safemode");
    let stage = prepare_safemode_stage(
        &adapter,
        &rem_rep,
        &stage_dir,
        "C:\\tools\\uproot-cli.exe",
        true,
    )
    .unwrap();
    assert!(stage.boot_entry_modified);
    assert_eq!(adapter.query_boot_state().unwrap(), "safeboot:minimal");

    // 5. Simulate booting into Safe Mode & running stage
    *adapter.is_safemode_flag.borrow_mut() = true;
    let sm_rep = run_safemode_stage(
        &adapter,
        &stage_dir.join("safemode-stage.json"),
        &tmp.path().join("backups"),
        false,
    )
    .unwrap();
    assert!(sm_rep.deferred_items.is_empty());
    assert!(
        sm_rep
            .outcomes
            .iter()
            .all(|o| o.status == ActionStatus::Succeeded),
        "All deferred items should succeed in Safe Mode"
    );
    // Boot entry MUST have been reverted to normal!
    assert_eq!(adapter.query_boot_state().unwrap(), "normal");

    // 6. Reboot & Verify clean
    *adapter.is_safemode_flag.borrow_mut() = false;
    let fresh_scan = scan_system(&adapter, &[pack]).unwrap();
    let verify = verify_after_removal(&rem_rep, &fresh_scan);
    assert!(
        verify.summary_clean,
        "System should be clean after Safe Mode run"
    );
    assert!(verify.entries.iter().any(
        |e| e.status == VerifyStatus::ProtectedKept && e.kind == ArtifactKind::UserProfileData
    ));

    // 7. Restore from backup manifest works
    let manifest_path = rem_rep.backup_manifest_path.unwrap();
    let restored = restore_from_manifest(&adapter, Path::new(&manifest_path)).unwrap();
    assert!(restored.restored_count > 0);
}

#[test]
fn test_verify_detects_newly_appeared_resurrection() {
    let adapter = MockSystemAdapter::demo_qihoo_environment();
    let pack = RulePack::default_qihoo_360().unwrap();
    let scan = scan_system(&adapter, std::slice::from_ref(&pack)).unwrap();
    let plan = build_plan(
        &scan,
        &PlanOptions {
            select_all_removable: true,
            ..Default::default()
        },
    )
    .unwrap();
    let tmp = TempDir::new().unwrap();
    let rem = execute_plan(
        &adapter,
        &plan,
        &ExecuteOptions {
            dry_run: false,
            backup_root: tmp.path().to_path_buf(),
        },
    )
    .unwrap();

    // Simulate a third-party bundler recreating a 360 shortcut after reboot
    adapter
        .snapshot
        .borrow_mut()
        .shortcuts
        .push(uproot_core::platform::ShortcutRecord {
            path: "C:\\Users\\Alice\\Desktop\\360浏览器极速体验.lnk".to_string(),
            target_path: Some("https://se.360.cn/?promo=bundler".to_string()),
            arguments: None,
            icon_location: None,
            signer: None,
            created_at: Some("2026-12-23T08:00:00Z".to_string()),
            is_public_desktop: false,
        });

    let fresh = scan_system(&adapter, &[pack]).unwrap();
    let verify = verify_after_removal(&rem, &fresh);
    assert!(!verify.summary_clean);
    assert!(verify
        .entries
        .iter()
        .any(|e| e.status == VerifyStatus::NewlyAppeared));
}

#[test]
fn test_immunization_xml_cert_validation_and_rollback() {
    let tmp = TempDir::new().unwrap();
    let adapter = MockSystemAdapter::empty();
    let pack = RulePack::default_qihoo_360().unwrap();

    // Reject invalid thumbprint
    assert!(normalize_and_validate_thumbprint("not-a-cert").is_err());
    let valid_tp =
        normalize_and_validate_thumbprint("ab cd:ef 0123456789abcdef0123456789abcdef01").unwrap();
    assert_eq!(valid_tp.len(), 40);

    // Default qihoo-360.toml ships with EMPTY blocked_thumbprints (no fabricated certs)
    assert!(pack.publishers.blocked_thumbprints.is_empty());

    // AppLocker XML includes default allow rules AND publisher deny rules in AuditOnly mode
    let al_xml = generate_applocker_xml(&pack, ImmunizationMode::Audit);
    assert!(al_xml.contains("EnforcementMode=\"AuditOnly\""));
    assert!(al_xml.contains("Action=\"Allow\""));
    assert!(al_xml.contains("Beijing Qihu Technology"));

    // WDAC XML uses Supplemental Policy + Audit Mode
    let wdac_xml = generate_wdac_xml(&pack, ImmunizationMode::Audit);
    assert!(wdac_xml.contains("PolicyType=\"Supplemental Policy\""));
    assert!(wdac_xml.contains("Enabled:Audit Mode"));

    // Apply & rollback
    let state = apply_immunization(
        &adapter,
        &pack,
        &ApplyImmunizeOptions {
            mode: ImmunizationMode::Enforce,
            block_certs: vec![valid_tp.clone()],
            enable_applocker: true,
            enable_wdac: true,
            output_dir: tmp.path().to_path_buf(),
            dry_run: false,
        },
    )
    .unwrap();
    assert!(state.active);
    assert!(adapter.blocked_certs.borrow().contains(&valid_tp));
    assert!(*adapter.applocker_active.borrow());
    assert!(*adapter.wdac_active.borrow());

    let rolled =
        rollback_immunization(&adapter, &tmp.path().join("immunization-state.json")).unwrap();
    assert!(!rolled.active);
    assert!(adapter.blocked_certs.borrow().is_empty());
    assert!(!*adapter.applocker_active.borrow());
    assert!(!*adapter.wdac_active.borrow());
}

#[test]
fn test_forensics_classifies_suspicious_bundler() {
    let adapter = MockSystemAdapter::demo_qihoo_environment();
    let pack = RulePack::default_qihoo_360().unwrap();
    let events = inspect_recent_forensics(&adapter, &[pack], 60).unwrap();
    assert_eq!(events.len(), 1);
    assert!(events.first().unwrap().suspicious_match);
    assert_eq!(
        events.first().unwrap().actor_name.as_deref(),
        Some("SomeDownloader.exe")
    );
}

#[test]
fn test_custom_extensible_rule_pack() {
    let custom_toml = r#"
[meta]
id = "custom-vendor"
name = "Custom Bundleware Pack"
version = "0.1.0"
description = "Test extensibility"

[publishers]
patterns = ["Acme Bundle Co."]

[[products]]
id = "acme-browser"
display_name = "Acme Browser"
keywords = ["AcmeBrowser"]
install_dirs = ["Acme\\Browser"]
processes = ["acmebrowser.exe"]
uninstall_keys = ["Acme Browser"]

[persistence]
services = ["AcmeSvc"]
drivers = []
task_patterns = ["acme"]
run_value_patterns = ["acmebrowser"]
wmi_patterns = []
com_extension_patterns = []
directory_prefixes = ["\\acme\\"]
global_excludes = []
shortcut_ad_patterns = ["acme-promo.example"]
cache_installer_regexes = ["^acme.*setup\\.exe$"]
"#;
    let pack = RulePack::from_toml_str(custom_toml).unwrap();
    let adapter = MockSystemAdapter::empty();
    adapter
        .snapshot
        .borrow_mut()
        .shortcuts
        .push(uproot_core::platform::ShortcutRecord {
            path: "C:\\Users\\Alice\\Desktop\\Acme.url".to_string(),
            target_path: Some("https://acme-promo.example/?id=1".to_string()),
            arguments: None,
            icon_location: None,
            signer: None,
            created_at: None,
            is_public_desktop: false,
        });
    let report = scan_system(&adapter, &[pack]).unwrap();
    assert_eq!(report.findings.len(), 1);
    assert_eq!(
        report.findings.first().unwrap().rule_pack_id,
        "custom-vendor"
    );
}

#[test]
fn same_name_outside_target_is_not_removable() {
    let adapter = MockSystemAdapter::rogue_demo_environment();
    {
        let mut snap = adapter.snapshot.borrow_mut();
        let mut unrelated = snap.services.first().unwrap().clone();
        unrelated.name = "OtherSvc".into();
        unrelated.path_name =
            Some(r"C:\Users\Alice\AppData\Local\RogueBoxOther\RogueBox.exe".into());
        snap.services.push(unrelated);
        let mut unknown = snap.processes.first().unwrap().clone();
        unknown.pid = 123;
        unknown.executable_path = None;
        snap.processes.push(unknown);
    }
    let analysis = analyze_target(
        &adapter,
        TargetSeed::Path {
            path: r"C:\Users\Alice\AppData\Local\RogueBox\RogueBox.exe".into(),
        },
    )
    .unwrap();
    let eligible = |target: &str| {
        analysis
            .report
            .findings
            .iter()
            .any(|f| f.target == target && f.removable)
    };
    assert!(eligible("RogueBoxSvc"));
    assert!(!eligible("OtherSvc"));
    assert!(!eligible("123:RogueBox.exe"));
}

#[test]
fn test_generic_target_analysis_for_unknown_rogue_software() {
    let adapter = MockSystemAdapter::rogue_demo_environment();
    let seed = TargetSeed::Shortcut {
        path: r"C:\Users\Alice\Desktop\RogueBox 工具箱.lnk".to_string(),
    };
    let analysis = analyze_target(&adapter, seed).unwrap();
    assert!(analysis.report.verify_hash());
    assert!(analysis.profile.display_name.contains("RogueBox"));
    assert!(analysis
        .profile
        .install_root
        .as_deref()
        .unwrap()
        .to_lowercase()
        .ends_with("roguebox"));
    assert!(!analysis.quick_shortcut_only);

    let kinds: Vec<ArtifactKind> = analysis.report.findings.iter().map(|f| f.kind).collect();
    for expected in [
        ArtifactKind::InstalledApp,
        ArtifactKind::Process,
        ArtifactKind::Service,
        ArtifactKind::ScheduledTask,
        ArtifactKind::RunKey,
        ArtifactKind::StartupFile,
        ArtifactKind::WmiSubscription,
        ArtifactKind::ComOrShellExtension,
        ArtifactKind::Shortcut,
        ArtifactKind::ProgramDirectory,
        ArtifactKind::CacheInstaller,
        ArtifactKind::RegistryLeftover,
    ] {
        assert!(
            kinds.contains(&expected),
            "missing generic finding: {expected:?}"
        );
    }
    // Same-publisher peer must be listed as a hint, never included as a target finding.
    assert!(
        analysis
            .report
            .findings
            .iter()
            .all(|f| !f.target.contains("RogueBox Notes")
                && !f.display_name.contains("RogueBox Notes")),
        "same-publisher separate product must not be auto-selected"
    );
    assert!(analysis
        .source_candidates
        .iter()
        .any(|s| s.kind == "same_publisher_app"));
    assert!(analysis
        .source_candidates
        .iter()
        .any(|s| s.kind == "cache_installer"));

    let cons = default_selection_for_strength(&analysis.report, PlanStrength::Conservative);
    let std = default_selection_for_strength(&analysis.report, PlanStrength::Standard);
    let thorough = default_selection_for_strength(&analysis.report, PlanStrength::Thorough);
    assert!(cons.len() < std.len());
    assert!(std.len() < thorough.len());
    // Conservative excludes processes/services; thorough includes registry leftovers.
    let cons_kinds: Vec<ArtifactKind> = analysis
        .report
        .findings
        .iter()
        .filter(|f| cons.contains(&f.id))
        .map(|f| f.kind)
        .collect();
    assert!(!cons_kinds.contains(&ArtifactKind::Process));
    assert!(!cons_kinds.contains(&ArtifactKind::Service));
    let thorough_kinds: Vec<ArtifactKind> = analysis
        .report
        .findings
        .iter()
        .filter(|f| thorough.contains(&f.id))
        .map(|f| f.kind)
        .collect();
    assert!(thorough_kinds.contains(&ArtifactKind::RegistryLeftover));

    // Execute the thorough plan and verify via rescanning the same target profile.
    let tmp = TempDir::new().unwrap();
    let plan = build_plan(
        &analysis.report,
        &PlanOptions {
            ids: thorough.clone(),
            ..Default::default()
        },
    )
    .unwrap();
    let rep = execute_plan(
        &adapter,
        &plan,
        &ExecuteOptions {
            dry_run: false,
            backup_root: tmp.path().to_path_buf(),
        },
    )
    .unwrap();
    assert!(rep
        .outcomes
        .iter()
        .all(|o| o.status == ActionStatus::Succeeded));
    let fresh = scan_target(&adapter, &analysis.profile).unwrap();
    let verify = verify_after_removal(&rep, &fresh);
    assert!(
        verify.summary_clean,
        "target should be clean after thorough plan: {:?}",
        verify.entries
    );

    // Target events classification
    let mut events = adapter.collect_forensic_events(60).unwrap();
    assert!(!events.first().unwrap().suspicious_match);
    classify_target_events(&mut events, &analysis.profile);
    assert!(events.first().unwrap().suspicious_match);
}

#[test]
fn test_target_analysis_from_url_shortcut_uses_icon_and_host() {
    let adapter = MockSystemAdapter::rogue_demo_environment();
    let analysis = analyze_target(
        &adapter,
        TargetSeed::Shortcut {
            path: r"C:\Users\Public\Desktop\RogueBox 导航.url".to_string(),
        },
    )
    .unwrap();
    assert!(!analysis.profile.url_hosts.is_empty());
    assert!(analysis.profile.display_name.contains("RogueBox"));
    assert!(analysis
        .report
        .findings
        .iter()
        .any(|f| f.kind == ArtifactKind::Shortcut));
}

#[test]
fn test_target_immunization_xml_and_rollback() {
    let adapter = MockSystemAdapter::rogue_demo_environment();
    let analysis = analyze_target(
        &adapter,
        TargetSeed::Shortcut {
            path: r"C:\Users\Alice\Desktop\RogueBox 工具箱.lnk".to_string(),
        },
    )
    .unwrap();
    let profile = &analysis.profile;

    let applocker = generate_target_applocker_xml(profile, ImmunizationMode::Audit);
    assert!(applocker.contains("EnforcementMode=\"AuditOnly\""));
    assert!(applocker.contains("FilePathRule"));
    assert!(applocker.contains("RogueBox"));
    let wdac = generate_target_wdac_xml(profile, ImmunizationMode::Audit);
    assert!(wdac.contains("Supplemental Policy"));
    assert!(wdac.contains("Enabled:Audit Mode"));

    let tmp = TempDir::new().unwrap();
    let valid_tp = "0123456789ABCDEF0123456789ABCDEF01234567".to_string();
    let state = apply_target_immunization(
        &adapter,
        profile,
        &ApplyImmunizeOptions {
            mode: ImmunizationMode::Enforce,
            block_certs: vec![valid_tp.clone()],
            enable_applocker: true,
            enable_wdac: true,
            output_dir: tmp.path().to_path_buf(),
            dry_run: false,
        },
    )
    .unwrap();
    assert!(state.active);
    assert!(state.rule_pack_id.starts_with("target-"));
    assert!(adapter.blocked_certs.borrow().contains(&valid_tp));
    assert!(*adapter.applocker_active.borrow());
    assert!(*adapter.wdac_active.borrow());

    let rolled =
        rollback_immunization(&adapter, &tmp.path().join("immunization-state.json")).unwrap();
    assert!(!rolled.active);
    assert!(adapter.blocked_certs.borrow().is_empty());
    assert!(!*adapter.applocker_active.borrow());
    assert!(!*adapter.wdac_active.borrow());
}
