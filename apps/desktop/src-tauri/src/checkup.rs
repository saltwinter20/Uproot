use crate::startup::LaunchKind;
use crate::{save_rule_scan_session, save_verify_session, startup};
use serde::Deserialize;
use std::collections::HashSet;
use uproot_core::model::{ArtifactKind, RemoveReport, ScanReport, VerifyReport};
use uproot_core::platform::{default_adapter, SystemAdapter, SystemSnapshot};
use uproot_core::target::{analyze_snapshot, TargetSeed};
use uproot_core::verifier::verify_after_removal;

#[derive(Deserialize)]
pub struct Request {
    seed: TargetSeed,
    path: String,
    host: Option<String>,
    selections: Vec<Selection>,
}

#[derive(Deserialize)]
struct Selection {
    kind: ArtifactKind,
    target: String,
}

fn launch_kind(entry: &startup::LaunchEntry) -> ArtifactKind {
    match entry.kind {
        LaunchKind::Run => ArtifactKind::RunKey,
        LaunchKind::Folder => ArtifactKind::StartupFile,
        LaunchKind::Task => ArtifactKind::ScheduledTask,
        LaunchKind::Service => ArtifactKind::Service,
    }
}

fn matches_record(
    snapshot: &SystemSnapshot,
    launches: &[startup::LaunchEntry],
    request: &Request,
    selection: &Selection,
) -> bool {
    let target = &selection.target;
    match selection.kind {
        ArtifactKind::InstalledApp => snapshot.installed_apps.iter().any(|app| {
            matches!(&request.seed, TargetSeed::InstalledApp {registry_key, display_name, install_location}
              if registry_key == target && &app.registry_key == target && &app.display_name == display_name
              && &app.install_location == install_location)
        }),
        ArtifactKind::Shortcut => snapshot.shortcuts.iter().any(|sc| {
            &sc.path == target && request.path == sc.path && target.to_lowercase().ends_with(".url")
                && sc.target_path.as_deref()
                    .and_then(|url| tauri::Url::parse(url).ok())
                    .is_some_and(|url| matches!(url.scheme(), "http" | "https")
                        && url.host_str().is_some() && url.host_str() == request.host.as_deref())
        }),
        ArtifactKind::Process => snapshot.processes.iter().any(|p| {
            p.executable_path.as_ref() == Some(target) && &request.path == target
        }),
        _ => launches.iter().any(|entry| {
            launch_kind(entry) == selection.kind && &entry.target == target &&
                entry.path.eq_ignore_ascii_case(&request.path)
        }),
    }
}

// Only backend findings from the current snapshot can enter the sealed report.
// The UI supplies identities, never commands or removable/protection flags.
fn collect(adapter: &dyn SystemAdapter, requests: Vec<Request>) -> Result<ScanReport, String> {
    let (snapshot, warnings) = adapter.collect_snapshot().map_err(|e| e.to_string())?;
    let launches = startup::collect(&snapshot);
    let mut base = None;
    let mut selected = Vec::new();
    let mut seen = HashSet::new();
    for request in requests {
        let analysis = analyze_snapshot(adapter, &snapshot, request.seed.clone(), warnings.clone())
            .map_err(|e| e.to_string())?;
        for choice in &request.selections {
            let finding = analysis
                .report
                .findings
                .iter()
                .find(|f| f.kind == choice.kind && f.target == choice.target && f.removable);
            let Some(finding) =
                finding.filter(|_| matches_record(&snapshot, &launches, &request, choice))
            else {
                return Err(format!(
                    "目标已变化或受到保护，请重新体检：{}",
                    choice.target
                ));
            };
            if seen.insert((finding.kind, finding.target.to_lowercase())) {
                let mut item = finding.clone();
                item.id = format!("checkup-{}", selected.len() + 1);
                selected.push(item);
            }
        }
        base.get_or_insert(analysis.report);
    }
    let mut report = base.ok_or("未选择清理项")?;
    report.rule_packs = vec!["checkup".into()];
    report.findings = selected;
    report.seal_hash();
    Ok(report)
}

#[tauri::command]
pub async fn prepare_checkup(requests: Vec<Request>) -> Result<ScanReport, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let report = collect(default_adapter().as_ref(), requests)?;
        save_rule_scan_session(&report)?;
        Ok(report)
    })
    .await
    .map_err(|e| e.to_string())?
}

// A checkup can span unrelated products. Verify the exact original identities,
// not a scan of the built-in vendor pack or of just the last expanded app.
#[tauri::command]
pub async fn verify_checkup(
    previous: RemoveReport,
    mut scan: ScanReport,
) -> Result<VerifyReport, String> {
    tauri::async_runtime::spawn_blocking(move || {
        if !scan.verify_hash() || scan.rule_packs != ["checkup"] {
            return Err("无效的体检报告".into());
        }
        let (snapshot, warnings) = default_adapter()
            .collect_snapshot()
            .map_err(|e| e.to_string())?;
        if !warnings.is_empty() {
            return Err(format!("复检数据不完整：{}", warnings.join("；")));
        }
        scan.is_admin = snapshot.is_admin;
        scan.report_id = format!("checkup-verify-{}", previous.report_id);
        scan.warnings.clear();
        scan.findings.retain(|f| match f.kind {
            ArtifactKind::InstalledApp => snapshot
                .installed_apps
                .iter()
                .any(|a| a.registry_key == f.target),
            ArtifactKind::Shortcut => snapshot.shortcuts.iter().any(|s| s.path == f.target),
            ArtifactKind::Process => snapshot
                .processes
                .iter()
                .any(|p| p.executable_path.as_ref() == Some(&f.target)),
            ArtifactKind::RunKey => snapshot
                .run_keys
                .iter()
                .any(|k| format!("{}\\{}", k.hive_key, k.value_name) == f.target),
            ArtifactKind::ScheduledTask => snapshot
                .scheduled_tasks
                .iter()
                .any(|a| format!("{}{}", a.task_path, a.task_name) == f.target),
            ArtifactKind::Service => snapshot.services.iter().any(|a| a.name == f.target),
            ArtifactKind::StartupFile => snapshot.startup_files.iter().any(|a| a.path == f.target),
            _ => false,
        });
        scan.seal_hash();
        let verification = verify_after_removal(&previous, &scan);
        save_verify_session(&verification)?;
        Ok(verification)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    use uproot_core::platform::mock::MockSystemAdapter;

    #[test]
    fn checkup_selects_exact_records_from_two_seeds() -> Result<(), String> {
        let adapter = MockSystemAdapter::rogue_demo_environment();
        let run = r"HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Run\RogueBox";
        let path = r"C:\Users\Alice\AppData\Local\RogueBox\RogueBox.exe";
        let url = r"C:\Users\Public\Desktop\RogueBox 导航.url";
        let requests = || {
            vec![
                Request {
                    seed: TargetSeed::Path { path: path.into() },
                    path: path.into(),
                    host: None,
                    selections: vec![Selection {
                        kind: ArtifactKind::RunKey,
                        target: run.into(),
                    }],
                },
                Request {
                    seed: TargetSeed::Shortcut { path: url.into() },
                    path: url.into(),
                    host: Some("ads.roguebox.example".into()),
                    selections: vec![Selection {
                        kind: ArtifactKind::Shortcut,
                        target: url.into(),
                    }],
                },
            ]
        };
        let report = collect(&adapter, requests())?;
        assert!(report.verify_hash());
        assert_eq!(report.findings.len(), 2);
        assert_eq!(
            report.findings.first().map(|f| f.target.as_str()),
            Some(run)
        );
        assert_eq!(report.findings.last().map(|f| f.target.as_str()), Some(url));
        adapter
            .snapshot
            .borrow_mut()
            .run_keys
            .first_mut()
            .ok_or("no startup record")?
            .value_data = r"C:\Other\RogueBox.exe".into();
        assert!(collect(&adapter, requests()).is_err());
        Ok(())
    }
}
