use crate::model::{
    ArtifactKind, Confidence, Evidence, EvidenceSource, Finding, ProtectionReason, ScanReport,
    ScanWarning,
};
use crate::platform::{SystemAdapter, SystemSnapshot};
use crate::rules::RulePack;
use anyhow::Result;
use chrono::Utc;
use uuid::Uuid;

fn score_to_confidence(score: u8) -> Confidence {
    if score >= 70 {
        Confidence::High
    } else if score >= 40 {
        Confidence::Medium
    } else {
        Confidence::Low
    }
}

struct FindingDraft {
    product_id: Option<String>,
    product_name: String,
    kind: ArtifactKind,
    target: String,
    display_name: String,
    uninstall_cmd: Option<String>,
    signer: Option<String>,
    evidence: Vec<Evidence>,
    requires_admin: bool,
    likely_needs_safemode: bool,
    parent_folder: Option<String>,
    extra: serde_json::Value,
    forced_protection: Option<ProtectionReason>,
}

fn push_finding(
    findings: &mut Vec<Finding>,
    seq: &mut usize,
    pack: &RulePack,
    draft: FindingDraft,
) {
    let score: u8 = draft
        .evidence
        .iter()
        .map(|e| e.weight as u16)
        .sum::<u16>()
        .min(100) as u8;
    let confidence = score_to_confidence(score);

    let protection_reason = if let Some(p) = draft.forced_protection {
        Some(p)
    } else if confidence == Confidence::Low {
        Some(ProtectionReason::UncertainIdentity)
    } else {
        None
    };

    let removable = protection_reason.is_none();
    *seq += 1;
    let id = format!("{}-{:04}", pack.meta.id, *seq);
    let fingerprint =
        Finding::compute_fingerprint(draft.kind, &draft.target, draft.signer.as_deref());

    findings.push(Finding {
        id,
        rule_pack_id: pack.meta.id.clone(),
        product_id: draft.product_id,
        product_name: draft.product_name,
        kind: draft.kind,
        target: draft.target,
        display_name: draft.display_name,
        uninstall_cmd: draft.uninstall_cmd,
        signer: draft.signer,
        confidence,
        score,
        evidence: draft.evidence,
        removable,
        protection_reason,
        requires_admin: draft.requires_admin,
        likely_needs_safemode: draft.likely_needs_safemode,
        parent_folder: draft.parent_folder,
        extra: draft.extra,
        fingerprint,
    });
}

pub fn scan_system(adapter: &dyn SystemAdapter, packs: &[RulePack]) -> Result<ScanReport> {
    let (snapshot, raw_warnings) = adapter.collect_snapshot()?;
    let mut report = scan_snapshot(&snapshot, packs, raw_warnings);
    report.is_admin = adapter.is_admin();
    report.is_safemode = adapter.is_safemode();
    report.hostname = adapter.hostname();
    report.seal_hash();
    Ok(report)
}

pub fn scan_snapshot(
    snap: &SystemSnapshot,
    packs: &[RulePack],
    raw_warnings: Vec<String>,
) -> ScanReport {
    let mut findings = Vec::new();
    let mut warnings: Vec<ScanWarning> = raw_warnings
        .into_iter()
        .map(|m| ScanWarning {
            layer: "collector".to_string(),
            message: m,
        })
        .collect();
    if !snap.is_admin {
        warnings.push(ScanWarning {
            layer: "privilege".to_string(),
            message:
                "当前非管理员权限，部分服务、内核驱动、计划任务或 WMI 事件订阅可能无法完整查看。"
                    .to_string(),
        });
    }

    let mut seq = 0usize;

    for pack in packs {
        let cache_regexes = pack.compiled_cache_regexes();

        // 1. Installed Apps
        for app in &snap.installed_apps {
            let combined = format!(
                "{} {} {} {}",
                app.display_name,
                app.publisher.as_deref().unwrap_or(""),
                app.install_location.as_deref().unwrap_or(""),
                app.uninstall_string.as_deref().unwrap_or("")
            );
            if pack.is_globally_excluded(&combined) {
                continue;
            }
            if let Some(pub_str) = &app.publisher {
                if pack.is_publisher_excluded(pub_str) {
                    continue;
                }
            }

            let mut ev = Vec::new();
            if let Some(pub_str) = &app.publisher {
                if pack.matches_publisher(pub_str) {
                    ev.push(Evidence {
                        source: EvidenceSource::AuthenticodePublisher,
                        detail: format!("发布者匹配: {}", pub_str),
                        weight: 60,
                    });
                }
            }
            let prod = pack.match_product(&combined);
            if let Some(p) = prod {
                ev.push(Evidence {
                    source: EvidenceSource::ProductNameMatch,
                    detail: format!("匹配已知产品: {}", p.display_name),
                    weight: 45,
                });
            }
            if !ev.is_empty() {
                push_finding(
                    &mut findings,
                    &mut seq,
                    pack,
                    FindingDraft {
                        product_id: prod.map(|p| p.id.clone()),
                        product_name: prod
                            .map(|p| p.display_name.clone())
                            .unwrap_or_else(|| app.display_name.clone()),
                        kind: ArtifactKind::InstalledApp,
                        target: app.registry_key.clone(),
                        display_name: format!(
                            "{} {}",
                            app.display_name,
                            app.display_version.as_deref().unwrap_or("")
                        )
                        .trim()
                        .to_string(),
                        uninstall_cmd: app.uninstall_string.clone(),
                        signer: app.publisher.clone(),
                        evidence: ev,
                        requires_admin: app.registry_key.to_uppercase().starts_with("HKLM"),
                        likely_needs_safemode: false,
                        parent_folder: app.install_location.clone(),
                        extra: serde_json::json!({
                            "install_location": app.install_location,
                            "install_date": app.install_date,
                            "version": app.display_version,
                        }),
                        forced_protection: None,
                    },
                );
            }
        }

        // 2. Processes
        for proc_rec in &snap.processes {
            let exe = proc_rec.executable_path.as_deref().unwrap_or("");
            let combined = format!(
                "{} {} {}",
                proc_rec.name,
                exe,
                proc_rec.command_line.as_deref().unwrap_or("")
            );
            if pack.is_globally_excluded(&combined) {
                continue;
            }
            if let Some(s) = &proc_rec.signer {
                if pack.is_publisher_excluded(s) {
                    continue;
                }
            }
            let mut ev = Vec::new();
            if let Some(s) = &proc_rec.signer {
                if pack.matches_publisher(s) {
                    ev.push(Evidence {
                        source: EvidenceSource::AuthenticodePublisher,
                        detail: format!("数字签名匹配: {}", s),
                        weight: 60,
                    });
                }
            }
            let prod = pack.match_product(&combined);
            if let Some(p) = prod {
                if p.processes
                    .iter()
                    .any(|pn| pn.eq_ignore_ascii_case(&proc_rec.name))
                {
                    ev.push(Evidence {
                        source: EvidenceSource::ProductNameMatch,
                        detail: format!("匹配已知进程: {}", proc_rec.name),
                        weight: 45,
                    });
                }
            }
            if !ev.is_empty() {
                push_finding(
                    &mut findings,
                    &mut seq,
                    pack,
                    FindingDraft {
                        product_id: prod.map(|p| p.id.clone()),
                        product_name: prod
                            .map(|p| p.display_name.clone())
                            .unwrap_or_else(|| "未知目标进程".to_string()),
                        kind: ArtifactKind::Process,
                        target: if exe.is_empty() {
                            format!("{}:{}", proc_rec.pid, proc_rec.name)
                        } else {
                            exe.to_string()
                        },
                        display_name: format!("{} (PID {})", proc_rec.name, proc_rec.pid),
                        uninstall_cmd: None,
                        signer: proc_rec.signer.clone(),
                        evidence: ev,
                        requires_admin: true,
                        likely_needs_safemode: false,
                        parent_folder: None,
                        extra: serde_json::json!({
                            "pid": proc_rec.pid,
                            "parent_pid": proc_rec.parent_pid,
                            "command_line": proc_rec.command_line,
                        }),
                        forced_protection: None,
                    },
                );
            }
        }

        // 3. Services
        for svc in &snap.services {
            let path = svc.path_name.as_deref().unwrap_or("");
            let combined = format!("{} {} {}", svc.name, svc.display_name, path);
            if pack.is_globally_excluded(&combined) {
                continue;
            }
            if let Some(s) = &svc.signer {
                if pack.is_publisher_excluded(s) {
                    continue;
                }
            }
            let mut ev = Vec::new();
            if pack
                .persistence
                .services
                .iter()
                .any(|s| s.eq_ignore_ascii_case(&svc.name))
            {
                ev.push(Evidence {
                    source: EvidenceSource::ExactServiceOrDriverName,
                    detail: format!("匹配已知服务名: {}", svc.name),
                    weight: 55,
                });
            }
            if let Some(s) = &svc.signer {
                if pack.matches_publisher(s) {
                    ev.push(Evidence {
                        source: EvidenceSource::AuthenticodePublisher,
                        detail: format!("数字签名匹配: {}", s),
                        weight: 60,
                    });
                }
            }
            let prod = pack.match_product(&combined);
            if ev.is_empty() && prod.is_some() {
                ev.push(Evidence {
                    source: EvidenceSource::KnownInstallDirectory,
                    detail: format!("服务路径关联产品: {}", path),
                    weight: 40,
                });
            }
            if !ev.is_empty() {
                push_finding(
                    &mut findings,
                    &mut seq,
                    pack,
                    FindingDraft {
                        product_id: prod.map(|p| p.id.clone()),
                        product_name: prod
                            .map(|p| p.display_name.clone())
                            .unwrap_or_else(|| "目标后台服务".to_string()),
                        kind: ArtifactKind::Service,
                        target: svc.name.clone(),
                        display_name: format!("{} ({})", svc.display_name, svc.name),
                        uninstall_cmd: None,
                        signer: svc.signer.clone(),
                        evidence: ev,
                        requires_admin: true,
                        likely_needs_safemode: true,
                        parent_folder: None,
                        extra: serde_json::json!({
                            "state": svc.state,
                            "start_mode": svc.start_mode,
                            "path_name": svc.path_name,
                        }),
                        forced_protection: None,
                    },
                );
            }
        }

        // 4. Kernel Drivers
        for drv in &snap.drivers {
            let path = drv.path_name.as_deref().unwrap_or("");
            let combined = format!("{} {} {}", drv.name, drv.display_name, path);
            if pack.is_globally_excluded(&combined) {
                continue;
            }
            if let Some(s) = &drv.signer {
                if pack.is_publisher_excluded(s) {
                    continue;
                }
            }
            let mut ev = Vec::new();
            if pack
                .persistence
                .drivers
                .iter()
                .any(|d| d.eq_ignore_ascii_case(&drv.name))
            {
                ev.push(Evidence {
                    source: EvidenceSource::ExactServiceOrDriverName,
                    detail: format!("匹配已知驱动名: {}", drv.name),
                    weight: 55,
                });
            }
            if let Some(s) = &drv.signer {
                if pack.matches_publisher(s) {
                    ev.push(Evidence {
                        source: EvidenceSource::AuthenticodePublisher,
                        detail: format!("驱动签名匹配: {}", s),
                        weight: 60,
                    });
                }
            }
            if !ev.is_empty() {
                let prod = pack.match_product(&combined);
                push_finding(
                    &mut findings,
                    &mut seq,
                    pack,
                    FindingDraft {
                        product_id: prod.map(|p| p.id.clone()),
                        product_name: prod
                            .map(|p| p.display_name.clone())
                            .unwrap_or_else(|| "目标内核驱动".to_string()),
                        kind: ArtifactKind::Driver,
                        target: drv.name.clone(),
                        display_name: format!("{} ({})", drv.display_name, drv.name),
                        uninstall_cmd: None,
                        signer: drv.signer.clone(),
                        evidence: ev,
                        requires_admin: true,
                        likely_needs_safemode: true,
                        parent_folder: None,
                        extra: serde_json::json!({
                            "state": drv.state,
                            "start_mode": drv.start_mode,
                            "path_name": drv.path_name,
                        }),
                        forced_protection: None,
                    },
                );
            }
        }

        // 5. Scheduled Tasks
        for task in &snap.scheduled_tasks {
            let full_name = format!("{}{}", task.task_path, task.task_name);
            let action_text = task.actions.join(" ");
            let combined = format!(
                "{} {} {} {}",
                full_name,
                action_text,
                task.author.as_deref().unwrap_or(""),
                task.description.as_deref().unwrap_or("")
            );
            if pack.is_globally_excluded(&combined) {
                continue;
            }
            let low = combined.to_lowercase();
            let mut ev = Vec::new();
            if pack
                .persistence
                .task_patterns
                .iter()
                .any(|p| low.contains(&p.to_lowercase()))
            {
                ev.push(Evidence {
                    source: EvidenceSource::TaskActionMatch,
                    detail: format!("任务名或动作匹配: {}", action_text),
                    weight: 50,
                });
            }
            let prod = pack.match_product(&combined);
            if let Some(p) = prod {
                ev.push(Evidence {
                    source: EvidenceSource::ProductNameMatch,
                    detail: format!("关联产品: {}", p.display_name),
                    weight: 30,
                });
            }
            if !ev.is_empty() {
                push_finding(
                    &mut findings,
                    &mut seq,
                    pack,
                    FindingDraft {
                        product_id: prod.map(|p| p.id.clone()),
                        product_name: prod
                            .map(|p| p.display_name.clone())
                            .unwrap_or_else(|| "目标计划任务".to_string()),
                        kind: ArtifactKind::ScheduledTask,
                        target: full_name.clone(),
                        display_name: full_name,
                        uninstall_cmd: None,
                        signer: task.author.clone(),
                        evidence: ev,
                        requires_admin: true,
                        likely_needs_safemode: false,
                        parent_folder: None,
                        extra: serde_json::json!({
                            "state": task.state,
                            "actions": task.actions,
                        }),
                        forced_protection: None,
                    },
                );
            }
        }

        // 6. Run / RunOnce Registry Keys
        for rk in &snap.run_keys {
            let combined = format!("{} {}", rk.value_name, rk.value_data);
            if pack.is_globally_excluded(&combined) {
                continue;
            }
            let low = combined.to_lowercase();
            let mut ev = Vec::new();
            if pack
                .persistence
                .run_value_patterns
                .iter()
                .any(|p| low.contains(&p.to_lowercase()))
            {
                ev.push(Evidence {
                    source: EvidenceSource::RunValueMatch,
                    detail: format!("开机自启项匹配: {} = {}", rk.value_name, rk.value_data),
                    weight: 55,
                });
            }
            let prod = pack.match_product(&combined);
            if let Some(p) = prod {
                ev.push(Evidence {
                    source: EvidenceSource::ProductNameMatch,
                    detail: format!("关联产品: {}", p.display_name),
                    weight: 25,
                });
            }
            if !ev.is_empty() {
                let target = format!("{}\\{}", rk.hive_key, rk.value_name);
                push_finding(
                    &mut findings,
                    &mut seq,
                    pack,
                    FindingDraft {
                        product_id: prod.map(|p| p.id.clone()),
                        product_name: prod
                            .map(|p| p.display_name.clone())
                            .unwrap_or_else(|| "目标自启项".to_string()),
                        kind: ArtifactKind::RunKey,
                        target,
                        display_name: rk.value_name.clone(),
                        uninstall_cmd: None,
                        signer: None,
                        evidence: ev,
                        requires_admin: rk.hive_key.to_uppercase().starts_with("HKLM"),
                        likely_needs_safemode: false,
                        parent_folder: None,
                        extra: serde_json::json!({ "value_data": rk.value_data }),
                        forced_protection: None,
                    },
                );
            }
        }

        // 7. Startup Folder Files
        for sf in &snap.startup_files {
            let combined = format!(
                "{} {} {}",
                sf.path,
                sf.target_path.as_deref().unwrap_or(""),
                sf.arguments.as_deref().unwrap_or("")
            );
            if pack.is_globally_excluded(&combined) {
                continue;
            }
            if let Some(s) = &sf.signer {
                if pack.is_publisher_excluded(s) {
                    continue;
                }
            }
            let mut ev = Vec::new();
            if let Some(s) = &sf.signer {
                if pack.matches_publisher(s) {
                    ev.push(Evidence {
                        source: EvidenceSource::AuthenticodePublisher,
                        detail: format!("目标签名匹配: {}", s),
                        weight: 60,
                    });
                }
            }
            let prod = pack.match_product(&combined);
            if let Some(p) = prod {
                ev.push(Evidence {
                    source: EvidenceSource::ProductNameMatch,
                    detail: format!("启动项指向: {}", p.display_name),
                    weight: 45,
                });
            }
            if !ev.is_empty() {
                push_finding(
                    &mut findings,
                    &mut seq,
                    pack,
                    FindingDraft {
                        product_id: prod.map(|p| p.id.clone()),
                        product_name: prod
                            .map(|p| p.display_name.clone())
                            .unwrap_or_else(|| "目标启动项".to_string()),
                        kind: ArtifactKind::StartupFile,
                        target: sf.path.clone(),
                        display_name: sf.path.clone(),
                        uninstall_cmd: None,
                        signer: sf.signer.clone(),
                        evidence: ev,
                        requires_admin: sf.path.to_lowercase().contains("\\programdata\\"),
                        likely_needs_safemode: false,
                        parent_folder: None,
                        extra: serde_json::json!({
                            "target_path": sf.target_path,
                            "arguments": sf.arguments,
                        }),
                        forced_protection: None,
                    },
                );
            }
        }

        // 8. WMI Permanent Event Subscriptions
        for wmi in &snap.wmi_subscriptions {
            let combined = format!(
                "{} {} {} {}",
                wmi.name, wmi.filter_query, wmi.consumer_name, wmi.consumer_command
            );
            if pack.is_globally_excluded(&combined) {
                continue;
            }
            let low = combined.to_lowercase();
            let wmi_hit = pack
                .persistence
                .wmi_patterns
                .iter()
                .any(|p| low.contains(&p.to_lowercase()))
                || pack.persistence.directory_prefixes.iter().any(|d| {
                    low.replace('/', "\\")
                        .contains(&d.to_lowercase().replace('/', "\\"))
                });
            let prod = pack.match_product(&combined);
            if wmi_hit || prod.is_some() {
                push_finding(
                    &mut findings,
                    &mut seq,
                    pack,
                    FindingDraft {
                        product_id: prod.map(|p| p.id.clone()),
                        product_name: prod
                            .map(|p| p.display_name.clone())
                            .unwrap_or_else(|| "目标 WMI 事件订阅".to_string()),
                        kind: ArtifactKind::WmiSubscription,
                        target: wmi.name.clone(),
                        display_name: format!("{} -> {}", wmi.name, wmi.consumer_command),
                        uninstall_cmd: None,
                        signer: None,
                        evidence: vec![Evidence {
                            source: EvidenceSource::WmiActionMatch,
                            detail: format!("WMI Consumer 命令匹配: {}", wmi.consumer_command),
                            weight: 70,
                        }],
                        requires_admin: true,
                        likely_needs_safemode: false,
                        parent_folder: None,
                        extra: serde_json::json!({
                            "filter_query": wmi.filter_query,
                            "consumer_name": wmi.consumer_name,
                            "consumer_command": wmi.consumer_command,
                        }),
                        forced_protection: None,
                    },
                );
            }
        }

        // 9. COM / Shell / Browser Extensions
        for com in &snap.com_extensions {
            let combined = format!(
                "{} {} {}",
                com.clsid_or_key,
                com.name,
                com.binary_path.as_deref().unwrap_or("")
            );
            if pack.is_globally_excluded(&combined) {
                continue;
            }
            if let Some(s) = &com.signer {
                if pack.is_publisher_excluded(s) {
                    continue;
                }
            }
            let mut ev = Vec::new();
            if let Some(s) = &com.signer {
                if pack.matches_publisher(s) {
                    ev.push(Evidence {
                        source: EvidenceSource::AuthenticodePublisher,
                        detail: format!("扩展模块签名匹配: {}", s),
                        weight: 60,
                    });
                }
            }
            let low = combined.to_lowercase();
            if pack
                .persistence
                .com_extension_patterns
                .iter()
                .any(|p| low.contains(&p.to_lowercase()))
            {
                ev.push(Evidence {
                    source: EvidenceSource::ComExtensionMatch,
                    detail: format!("COM/Shell 扩展特征匹配: {}", com.name),
                    weight: 45,
                });
            }
            if !ev.is_empty() {
                let prod = pack.match_product(&combined);
                push_finding(
                    &mut findings,
                    &mut seq,
                    pack,
                    FindingDraft {
                        product_id: prod.map(|p| p.id.clone()),
                        product_name: prod
                            .map(|p| p.display_name.clone())
                            .unwrap_or_else(|| "目标 COM/Shell 扩展".to_string()),
                        kind: ArtifactKind::ComOrShellExtension,
                        target: com.clsid_or_key.clone(),
                        display_name: com.name.clone(),
                        uninstall_cmd: None,
                        signer: com.signer.clone(),
                        evidence: ev,
                        requires_admin: com.clsid_or_key.to_uppercase().starts_with("HKLM"),
                        likely_needs_safemode: false,
                        parent_folder: None,
                        extra: serde_json::json!({ "binary_path": com.binary_path }),
                        forced_protection: None,
                    },
                );
            }
        }

        // 10. Desktop / Menu Shortcuts (.lnk / .url)
        for sc in &snap.shortcuts {
            let target_s = sc.target_path.as_deref().unwrap_or("");
            let args_s = sc.arguments.as_deref().unwrap_or("");
            let combined = format!("{} {} {}", sc.path, target_s, args_s);
            if pack.is_globally_excluded(&combined) {
                continue;
            }
            if let Some(s) = &sc.signer {
                if pack.is_publisher_excluded(s) {
                    continue;
                }
            }
            let mut ev = Vec::new();
            if let Some(s) = &sc.signer {
                if pack.matches_publisher(s) {
                    ev.push(Evidence {
                        source: EvidenceSource::AuthenticodePublisher,
                        detail: format!("快捷方式目标签名匹配: {}", s),
                        weight: 60,
                    });
                }
            }
            let target_low = format!("{} {}", target_s, args_s).to_lowercase();
            if pack
                .persistence
                .shortcut_ad_patterns
                .iter()
                .any(|ad| target_low.contains(&ad.to_lowercase()))
            {
                ev.push(Evidence {
                    source: EvidenceSource::ShortcutAdUrlMatch,
                    detail: format!("推广网址/域名匹配: {}", target_s),
                    weight: 65,
                });
            }
            let prod = pack.match_product(&combined);
            if let Some(p) = prod {
                ev.push(Evidence {
                    source: EvidenceSource::ShortcutTargetMatch,
                    detail: format!("快捷方式关联产品: {}", p.display_name),
                    weight: 40,
                });
            }
            if !ev.is_empty() {
                push_finding(
                    &mut findings,
                    &mut seq,
                    pack,
                    FindingDraft {
                        product_id: prod.map(|p| p.id.clone()),
                        product_name: prod
                            .map(|p| p.display_name.clone())
                            .unwrap_or_else(|| "目标快捷方式/推广图标".to_string()),
                        kind: ArtifactKind::Shortcut,
                        target: sc.path.clone(),
                        display_name: sc
                            .path
                            .rsplit(['\\', '/'])
                            .next()
                            .unwrap_or(&sc.path)
                            .to_string(),
                        uninstall_cmd: None,
                        signer: sc.signer.clone(),
                        evidence: ev,
                        requires_admin: sc.is_public_desktop,
                        likely_needs_safemode: false,
                        parent_folder: None,
                        extra: serde_json::json!({
                            "target_path": sc.target_path,
                            "arguments": sc.arguments,
                            "created_at": sc.created_at,
                            "is_public_desktop": sc.is_public_desktop,
                        }),
                        forced_protection: None,
                    },
                );
            }
        }

        // 11. Program & Data Directories (including Protected Browser User Data guard!)
        for dir in &snap.directories {
            if pack.is_globally_excluded(&dir.path) {
                continue;
            }
            if let Some(s) = &dir.sample_signer {
                if pack.is_publisher_excluded(s) {
                    continue;
                }
            }

            if let Some(browser_prod) = pack.is_protected_browser_data(&dir.path) {
                push_finding(
                    &mut findings,
                    &mut seq,
                    pack,
                    FindingDraft {
                        product_id: Some(browser_prod.id.clone()),
                        product_name: browser_prod.display_name.clone(),
                        kind: ArtifactKind::UserProfileData,
                        target: dir.path.clone(),
                        display_name: format!(
                            "{} - 个人资料(书签/历史等)",
                            browser_prod.display_name
                        ),
                        uninstall_cmd: None,
                        signer: dir.sample_signer.clone(),
                        evidence: vec![Evidence {
                            source: EvidenceSource::UserProfileGuard,
                            detail: "命中浏览器个人资料保护规则，默认保留".to_string(),
                            weight: 100,
                        }],
                        requires_admin: false,
                        likely_needs_safemode: false,
                        parent_folder: None,
                        extra: serde_json::json!({ "size_bytes": dir.size_bytes }),
                        forced_protection: Some(ProtectionReason::BrowserUserData),
                    },
                );
                continue;
            }

            let low = dir.path.to_lowercase().replace('/', "\\");
            let mut ev = Vec::new();
            if let Some(s) = &dir.sample_signer {
                if pack.matches_publisher(s) {
                    ev.push(Evidence {
                        source: EvidenceSource::AuthenticodePublisher,
                        detail: format!("目录内样本签名匹配: {}", s),
                        weight: 60,
                    });
                }
            }
            if pack
                .persistence
                .directory_prefixes
                .iter()
                .any(|pre| low.contains(&pre.to_lowercase().replace('/', "\\")))
            {
                ev.push(Evidence {
                    source: EvidenceSource::KnownInstallDirectory,
                    detail: format!("匹配已知安装目录特征: {}", dir.path),
                    weight: 45,
                });
            }
            if !ev.is_empty() {
                let prod = pack.match_product(&dir.path);
                push_finding(
                    &mut findings,
                    &mut seq,
                    pack,
                    FindingDraft {
                        product_id: prod.map(|p| p.id.clone()),
                        product_name: prod
                            .map(|p| p.display_name.clone())
                            .unwrap_or_else(|| "目标残留目录".to_string()),
                        kind: ArtifactKind::ProgramDirectory,
                        target: dir.path.clone(),
                        display_name: dir.path.clone(),
                        uninstall_cmd: None,
                        signer: dir.sample_signer.clone(),
                        evidence: ev,
                        requires_admin: low.contains("\\program files"),
                        likely_needs_safemode: dir.has_uninstaller,
                        parent_folder: None,
                        extra: serde_json::json!({
                            "size_bytes": dir.size_bytes,
                            "has_uninstaller": dir.has_uninstaller,
                        }),
                        forced_protection: None,
                    },
                );
            }
        }

        // 12. Cached Installers in Temp / ProgramData / AppData
        for inst in &snap.cache_installers {
            let combined = format!("{} {}", inst.path, inst.filename);
            if pack.is_globally_excluded(&combined) {
                continue;
            }
            if let Some(s) = &inst.signer {
                if pack.is_publisher_excluded(s) {
                    continue;
                }
            }
            let mut ev = Vec::new();
            if let Some(s) = &inst.signer {
                if pack.matches_publisher(s) {
                    ev.push(Evidence {
                        source: EvidenceSource::AuthenticodePublisher,
                        detail: format!("安装包数字签名匹配: {}", s),
                        weight: 65,
                    });
                }
            }
            if cache_regexes.iter().any(|re| re.is_match(&inst.filename)) {
                ev.push(Evidence {
                    source: EvidenceSource::CacheInstallerFilename,
                    detail: format!("缓存安装包名匹配: {}", inst.filename),
                    weight: 45,
                });
            }
            if !ev.is_empty() {
                let prod = pack.match_product(&combined);
                push_finding(
                    &mut findings,
                    &mut seq,
                    pack,
                    FindingDraft {
                        product_id: prod.map(|p| p.id.clone()),
                        product_name: prod
                            .map(|p| p.display_name.clone())
                            .unwrap_or_else(|| "缓存安装包".to_string()),
                        kind: ArtifactKind::CacheInstaller,
                        target: inst.path.clone(),
                        display_name: inst.filename.clone(),
                        uninstall_cmd: None,
                        signer: inst.signer.clone(),
                        evidence: ev,
                        requires_admin: inst.path.to_lowercase().contains("\\programdata\\"),
                        likely_needs_safemode: false,
                        parent_folder: None,
                        extra: serde_json::json!({ "size_bytes": inst.size_bytes }),
                        forced_protection: None,
                    },
                );
            }
        }

        // 13. Registry Leftovers
        for reg in &snap.registry_leftovers {
            let combined = format!("{} {}", reg.key_path, reg.value_summary);
            if pack.is_globally_excluded(&combined) {
                continue;
            }
            let prod = pack.match_product(&combined);
            let low = reg.key_path.to_lowercase();
            let dir_hit = pack
                .persistence
                .directory_prefixes
                .iter()
                .any(|p| low.contains(&p.to_lowercase().replace("\\", "")));
            if prod.is_some() || dir_hit {
                push_finding(
                    &mut findings,
                    &mut seq,
                    pack,
                    FindingDraft {
                        product_id: prod.map(|p| p.id.clone()),
                        product_name: prod
                            .map(|p| p.display_name.clone())
                            .unwrap_or_else(|| "目标注册表残留".to_string()),
                        kind: ArtifactKind::RegistryLeftover,
                        target: reg.key_path.clone(),
                        display_name: reg.key_path.clone(),
                        uninstall_cmd: None,
                        signer: None,
                        evidence: vec![Evidence {
                            source: EvidenceSource::ProductNameMatch,
                            detail: format!("注册表残留键值: {}", reg.value_summary),
                            weight: 45,
                        }],
                        requires_admin: reg.key_path.to_uppercase().starts_with("HKLM"),
                        likely_needs_safemode: false,
                        parent_folder: None,
                        extra: serde_json::json!({ "values": reg.value_summary }),
                        forced_protection: None,
                    },
                );
            }
        }
    }

    let mut report = ScanReport {
        report_id: Uuid::new_v4().to_string(),
        schema_version: "1.0".to_string(),
        created_at: Utc::now(),
        hostname: snap.hostname.clone(),
        is_admin: snap.is_admin,
        is_safemode: snap.is_safemode,
        rule_packs: packs.iter().map(|p| p.meta.id.clone()).collect(),
        findings,
        warnings,
        report_hash: String::new(),
    };
    report.seal_hash();
    report
}
