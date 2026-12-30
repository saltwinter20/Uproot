mod checkup;
mod icons;
mod startup;

use uproot_core::backup::{backup_availability, BackupAvailability};
#[cfg(windows)]
use uproot_core::executor::short_id;
use uproot_core::executor::{execute_plan, restore_from_manifest, ExecuteOptions, RestoreSummary};
use uproot_core::immunize::{
    apply_immunization, apply_target_immunization, extract_cert, generate_applocker_xml,
    generate_target_applocker_xml, generate_target_wdac_xml, generate_wdac_xml,
    normalize_and_validate_thumbprint, rollback_immunization, ApplyImmunizeOptions,
};
use uproot_core::model::{
    BackupManifest, CertInfo, CleanupPlan, Confidence, ForensicEvent, ImmunizationMode,
    ImmunizationState, RemoveReport, ScanReport, VerifyReport,
};
use uproot_core::planner::{build_plan, PlanOptions};
use uproot_core::platform::{
    default_adapter, InstalledAppRecord, ProcessRecord, ShortcutRecord,
};
use uproot_core::report::{read_json, write_json};
use uproot_core::rules::{load_rule_packs, RulePack};
use uproot_core::safemode::{cancel_safemode as core_cancel_safemode, prepare_safemode_stage};
use uproot_core::scanner::scan_system;
use uproot_core::target::{
    analyze_target, classify_target_events, scan_target, TargetAnalysis, TargetProfile, TargetSeed,
};
use uproot_core::verifier::verify_after_removal;
use uproot_core::watch::{inspect_recent_forensics, monitor_live};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Serialize)]
struct SystemStatus {
    hostname: String,
    is_admin: bool,
    is_safemode: bool,
    boot_state: String,
    os: String,
    runtime_mode: String,
    cli_sidecar_path: Option<String>,
}

#[derive(Serialize)]
struct RulePackSummary {
    id: String,
    name: String,
    version: String,
    description: String,
    products_count: usize,
    services_count: usize,
    drivers_count: usize,
    blocked_thumbprints_count: usize,
    publishers: Vec<String>,
    exclude_patterns: Vec<String>,
    product_names: Vec<String>,
    services: Vec<String>,
    drivers: Vec<String>,
    task_patterns: Vec<String>,
    shortcut_ad_patterns: Vec<String>,
    global_excludes: Vec<String>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
struct BackupItemSummary {
    product_name: Option<String>,
    backup_file: Option<String>,
    availability: BackupAvailability,
    restore_error: Option<String>,
    kind: uproot_core::model::ArtifactKind,
    target: String,
    display_name: Option<String>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
struct BackupSummary {
    manifest_id: String,
    manifest_path: String,
    backup_dir: String,
    created_at: String,
    restore_point_created: bool,
    items_count: usize,
    items: Vec<BackupItemSummary>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
struct RestoreResult {
    #[serde(flatten)]
    summary: RestoreSummary,
    used_uac_worker: bool,
}

fn build_rule_pack_summary(p: RulePack) -> RulePackSummary {
    let product_names = p.products.iter().map(|prod| prod.display_name.clone()).collect();
    RulePackSummary {
        id: p.meta.id,
        name: p.meta.name,
        version: p.meta.version,
        description: p.meta.description,
        products_count: p.products.len(),
        services_count: p.persistence.services.len(),
        drivers_count: p.persistence.drivers.len(),
        blocked_thumbprints_count: p.publishers.blocked_thumbprints.len(),
        publishers: p.publishers.patterns,
        exclude_patterns: p.publishers.exclude_patterns,
        product_names,
        services: p.persistence.services,
        drivers: p.persistence.drivers,
        task_patterns: p.persistence.task_patterns,
        shortcut_ad_patterns: p.persistence.shortcut_ad_patterns,
        global_excludes: p.persistence.global_excludes,
    }
}

fn list_backup_summaries(backup_root: &Path) -> Vec<BackupSummary> {
    let Ok(entries) = std::fs::read_dir(backup_root) else {
        return Vec::new();
    };
    let mut manifests: Vec<(String, BackupSummary)> = Vec::new();
    for entry in entries.flatten() {
        let dir = entry.path();
        if !dir.is_dir() {
            continue;
        }
        let manifest_path = dir.join("manifest.json");
        if !manifest_path.is_file() {
            continue;
        }
        let Ok(manifest) = read_json::<BackupManifest>(&manifest_path) else {
            continue;
        };
        let sort_key = manifest.created_at.to_rfc3339();
        let items: Vec<BackupItemSummary> = manifest
            .items
            .into_iter()
            .map(|item| {
                let display_name = item
                    .metadata
                    .get("display_name")
                    .and_then(|v| v.as_str())
                    .map(str::to_string);
                let (availability, restore_error) = match backup_availability(&item) {
                    Ok(status) => (status, None),
                    Err(err) => (BackupAvailability::Unavailable, Some(format!("{err:#}"))),
                };
                BackupItemSummary {
                    availability,
                    restore_error,
                    product_name: item
                        .metadata
                        .get("product_name")
                        .and_then(|v| v.as_str())
                        .map(str::to_owned),
                    backup_file: item.backup_file,
                    kind: item.kind,
                    target: item.target,
                    display_name,
                }
            })
            .collect();
        let items_count = items.len();
        manifests.push((
            sort_key.clone(),
            BackupSummary {
                manifest_id: manifest.manifest_id,
                manifest_path: manifest_path.display().to_string(),
                backup_dir: manifest.backup_dir,
                created_at: sort_key,
                restore_point_created: manifest.restore_point_created,
                items_count,
                items,
            },
        ));
    }
    manifests.sort_by(|a, b| b.0.cmp(&a.0));
    manifests.into_iter().map(|(_, summary)| summary).collect()
}

fn clamp_watch_duration(duration_secs: u64) -> u64 {
    duration_secs.clamp(5, 120)
}

#[derive(Serialize)]
struct SafeModePrepareResult {
    staged_plan_path: String,
    pending_count: usize,
    boot_entry_modified: bool,
    used_uac_worker: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum PickKind {
    File,
    Folder,
}

#[cfg(windows)]
fn immunization_mode_arg(mode: &ImmunizationMode) -> &'static str {
    match mode {
        ImmunizationMode::Audit => "audit",
        ImmunizationMode::Enforce => "enforce",
    }
}

fn verify_matches_remove(verify: &VerifyReport, remove: Option<&RemoveReport>) -> bool {
    remove
        .map(|r| r.report_id == verify.previous_remove_report_id)
        .unwrap_or(false)
}

#[derive(Serialize)]
struct ImmunizationPreview {
    mode: ImmunizationMode,
    applocker_xml: Option<String>,
    wdac_xml: Option<String>,
    thumbprints: Vec<String>,
    applied: bool,
    state_path: Option<String>,
    used_uac_worker: bool,
}

#[derive(Serialize)]
struct ImmunizationStateInfo {
    state: ImmunizationState,
    state_path: String,
}

#[derive(Serialize)]
struct TargetCandidateList {
    shortcuts: Vec<ShortcutRecord>,
    installed_apps: Vec<InstalledAppRecord>,
    processes: Vec<ProcessRecord>,
    launches: Vec<startup::LaunchEntry>,
    warnings: Vec<String>,
}

#[derive(Serialize)]
struct LastSession {
    target: Option<TargetAnalysis>,
    scan: Option<ScanReport>,
    plan: Option<CleanupPlan>,
    remove: Option<RemoveReport>,
    verify: Option<VerifyReport>,
}

fn data_dir() -> PathBuf {
    #[cfg(windows)]
    {
        if let Ok(pd) = std::env::var("ProgramData") {
            return PathBuf::from(pd).join("uproot");
        }
    }
    std::env::temp_dir().join("uproot")
}

fn session_path(name: &str) -> PathBuf {
    data_dir().join(name)
}

fn read_session<T: DeserializeOwned>(name: &str) -> Option<T> {
    let path = session_path(name);
    if !path.exists() {
        return None;
    }
    read_json::<T>(&path).ok()
}

fn save_session<T: Serialize>(name: &str, value: &T) -> Result<(), String> {
    write_json(&session_path(name), value).map_err(|e| e.to_string())
}

fn clear_session_files(names: &[&str]) {
    for name in names {
        if let Err(err) = std::fs::remove_file(session_path(name)) {
            if err.kind() != std::io::ErrorKind::NotFound {
                eprintln!("[uproot] 警告：清理会话文件 {name} 失败: {err}");
            }
        }
    }
}

#[tauri::command]
fn clear_session_cmd() -> Result<(), String> {
    clear_session_files(&[
        "target.json",
        "scan.json",
        "plan.json",
        "remove.json",
        "verify.json",
    ]);
    Ok(())
}

#[tauri::command]
fn load_immunization_state() -> Result<Option<ImmunizationStateInfo>, String> {
    let state_path = data_dir().join("immunize").join("immunization-state.json");
    if !state_path.exists() {
        return Ok(None);
    }
    let state = read_json::<ImmunizationState>(&state_path).map_err(|e| e.to_string())?;
    Ok(Some(ImmunizationStateInfo {
        state,
        state_path: state_path.display().to_string(),
    }))
}

fn save_rule_scan_session(report: &ScanReport) -> Result<(), String> {
    save_session("scan.json", report)?;
    clear_session_files(&["target.json", "plan.json", "remove.json", "verify.json"]);
    Ok(())
}

fn save_target_session(analysis: &TargetAnalysis) -> Result<(), String> {
    save_session("target.json", analysis)?;
    save_session("scan.json", &analysis.report)?;
    clear_session_files(&["plan.json", "remove.json", "verify.json"]);
    Ok(())
}

fn save_remove_session(report: &RemoveReport) -> Result<(), String> {
    save_session("remove.json", report)?;
    clear_session_files(&["verify.json"]);
    Ok(())
}

fn save_verify_session(report: &VerifyReport) -> Result<(), String> {
    save_session("verify.json", report)
}

#[tauri::command]
fn load_last_session() -> Result<LastSession, String> {
    let target: Option<TargetAnalysis> =
        read_session::<TargetAnalysis>("target.json").filter(|t| t.report.verify_hash());
    let scan: Option<ScanReport> = if let Some(t) = &target {
        Some(t.report.clone())
    } else {
        read_session::<ScanReport>("scan.json").filter(|s| s.verify_hash())
    };
    let plan: Option<CleanupPlan> = read_session::<CleanupPlan>("plan.json").filter(|p| {
        let hash_ok = uproot_core::planner::verify_plan_integrity(p).is_ok();
        let scan_ok = scan
            .as_ref()
            .map(|s| s.report_id == p.scan_report_id)
            .unwrap_or(true);
        hash_ok && scan_ok
    });
    let remove: Option<RemoveReport> =
        read_session::<RemoveReport>("remove.json").filter(|r| !r.dry_run);
    let verify: Option<VerifyReport> =
        read_session::<VerifyReport>("verify.json").filter(|v| verify_matches_remove(v, remove.as_ref()));
    Ok(LastSession {
        target,
        scan,
        plan,
        remove,
        verify,
    })
}

/// Locates the bundled headless `uproot-cli.exe` sidecar next to the GUI binary.
fn locate_cli_sidecar() -> Option<PathBuf> {
    let exe_dir = std::env::current_exe().ok()?.parent()?.to_path_buf();
    let candidates = [
        exe_dir.join("uproot-cli.exe"),
        exe_dir.join("uproot-cli-x86_64-pc-windows-msvc.exe"),
        exe_dir.join("uproot-cli-x86_64-pc-windows-gnu.exe"),
        exe_dir.join("binaries").join("uproot-cli.exe"),
        exe_dir.join("uproot-cli"),
    ];
    candidates.into_iter().find(|p| p.is_file())
}

#[cfg(windows)]
fn base64_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = u32::from(chunk.first().copied().unwrap_or(0));
        let b1 = u32::from(chunk.get(1).copied().unwrap_or(0));
        let b2 = u32::from(chunk.get(2).copied().unwrap_or(0));
        let triple = (b0 << 16) | (b1 << 8) | b2;
        let encode_sextet = |shift: u32| -> char {
            let idx = usize::try_from((triple >> shift) & 0x3F).ok();
            idx.and_then(|i| TABLE.get(i).copied())
                .map(char::from)
                .unwrap_or('A')
        };
        out.push(encode_sextet(18));
        out.push(encode_sextet(12));
        out.push(if chunk.len() > 1 {
            encode_sextet(6)
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            encode_sextet(0)
        } else {
            '='
        });
    }
    out
}

#[cfg(windows)]
fn escape_ps_single_quoted(s: &str) -> String {
    s.replace('\'', "''")
}

/// Runs `uproot-cli.exe` via Windows UAC (`Start-Process -Verb RunAs -Wait -PassThru`).
/// Passes a JSON job descriptor (with `--color never`) to an elevated PowerShell
/// runner encoded as UTF-16LE Base64, captures stdout/stderr to a UTF-8 log file,
/// and surfaces the exact CLI error back to the desktop UI on failure.
#[cfg(windows)]
fn run_cli_elevated(cli_exe: &Path, args: &[String]) -> Result<(), String> {
    let jobs_dir = data_dir().join("jobs");
    std::fs::create_dir_all(&jobs_dir).map_err(|e| format!("无法创建提权任务目录: {e}"))?;
    let job_id = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let job_path = jobs_dir.join(format!("uac-job-{job_id}.json"));
    let log_path = jobs_dir.join(format!("uac-log-{job_id}.txt"));

    let mut full_args = Vec::with_capacity(args.len() + 2);
    full_args.push("--color".to_string());
    full_args.push("never".to_string());
    full_args.extend(args.iter().cloned());

    let job_payload = serde_json::json!({
        "exe": cli_exe.display().to_string(),
        "args": full_args,
        "log": log_path.display().to_string(),
    });
    write_json(&job_path, &job_payload).map_err(|e| format!("无法写入提权任务文件: {e}"))?;

    let job_path_ps = escape_ps_single_quoted(&job_path.display().to_string());
    let inner_script = format!(
        r#"
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$ErrorActionPreference = 'Continue'
$cfg = Get-Content -LiteralPath '{job_path_ps}' -Raw -Encoding UTF8 | ConvertFrom-Json
try {{
    & $cfg.exe @($cfg.args) *>&1 | Out-File -LiteralPath $cfg.log -Encoding utf8
    $code = if ($null -eq $LASTEXITCODE) {{ 1 }} else {{ [int]$LASTEXITCODE }}
    exit $code
}} catch {{
    ($_ | Out-String) | Out-File -LiteralPath $cfg.log -Encoding utf8 -Append
    exit 1
}}
"#
    );
    let mut inner_utf16 = Vec::with_capacity(inner_script.len() * 2);
    for u in inner_script.encode_utf16() {
        inner_utf16.extend_from_slice(&u.to_le_bytes());
    }
    let inner_b64 = base64_encode(&inner_utf16);

    let outer_script = r#"
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$ErrorActionPreference = 'Stop'
$b64 = $env:UPROOT_INNER_B64
$argList = @('-NoProfile', '-NonInteractive', '-ExecutionPolicy', 'Bypass', '-EncodedCommand', $b64)
$p = Start-Process -FilePath 'powershell.exe' -ArgumentList $argList -Verb RunAs -Wait -PassThru
if ($null -eq $p) { throw 'UAC 提权进程启动失败或被取消' }
if ($p.ExitCode -ne 0) { throw "EXIT:$($p.ExitCode)" }
"#;
    let mut outer_utf16 = Vec::with_capacity(outer_script.len() * 2);
    for u in outer_script.encode_utf16() {
        outer_utf16.extend_from_slice(&u.to_le_bytes());
    }
    let outer_b64 = base64_encode(&outer_utf16);

    let output = std::process::Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-EncodedCommand",
            &outer_b64,
        ])
        .env("UPROOT_INNER_B64", inner_b64)
        .output()
        .map_err(|e| format!("无法启动 PowerShell UAC 提权桥接: {}", e));

    let captured_log = std::fs::read_to_string(&log_path)
        .unwrap_or_default()
        .trim_start_matches('\u{feff}')
        .trim()
        .to_string();
    for tmp_file in [&job_path, &log_path] {
        if let Err(err) = std::fs::remove_file(tmp_file) {
            if err.kind() != std::io::ErrorKind::NotFound {
                eprintln!(
                    "警告: 清理临时提权文件失败 ({}): {}",
                    tmp_file.display(),
                    err
                );
            }
        }
    }

    let output = output?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        if !captured_log.is_empty() {
            let tail: String = captured_log
                .lines()
                .rev()
                .take(12)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect::<Vec<_>>()
                .join("\n");
            return Err(format!("提权任务执行失败：\n{tail}"));
        }
        return Err(if stderr.is_empty() {
            format!("UAC 提权执行失败 ({})", output.status)
        } else {
            stderr
        });
    }
    Ok(())
}

#[tauri::command]
fn get_system_status() -> Result<SystemStatus, String> {
    let adapter = default_adapter();
    let boot_state = adapter
        .query_boot_state()
        .unwrap_or_else(|_| "unknown".to_string());
    Ok(SystemStatus {
        hostname: adapter.hostname(),
        is_admin: adapter.is_admin(),
        is_safemode: adapter.is_safemode(),
        boot_state,
        os: std::env::consts::OS.to_string(),
        runtime_mode: "tauri".to_string(),
        cli_sidecar_path: locate_cli_sidecar().map(|p| p.display().to_string()),
    })
}

#[tauri::command]
fn list_rule_packs() -> Result<Vec<RulePackSummary>, String> {
    let packs = load_rule_packs(&[]).map_err(|e| e.to_string())?;
    Ok(packs.into_iter().map(build_rule_pack_summary).collect())
}

#[tauri::command]
fn list_backups() -> Result<Vec<BackupSummary>, String> {
    Ok(list_backup_summaries(&data_dir().join("backups")))
}

#[tauri::command]
fn relaunch_as_admin() -> Result<bool, String> {
    #[cfg(windows)]
    {
        let exe = std::env::current_exe().map_err(|e| format!("无法获取当前程序路径: {e}"))?;
        let exe_ps = escape_ps_single_quoted(&exe.display().to_string());
        let script = format!(
            "$p = Start-Process -FilePath '{exe_ps}' -Verb RunAs -PassThru; if ($null -eq $p) {{ throw '已取消或无法以管理员身份启动' }}"
        );
        let mut utf16 = Vec::with_capacity(script.len() * 2);
        for u in script.encode_utf16() {
            utf16.extend_from_slice(&u.to_le_bytes());
        }
        let encoded = base64_encode(&utf16);
        let output = std::process::Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-ExecutionPolicy",
                "Bypass",
                "-EncodedCommand",
                &encoded,
            ])
            .output()
            .map_err(|e| format!("无法发起管理员重启: {e}"))?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
            return Err(if stderr.is_empty() {
                "已取消或无法以管理员身份启动".to_string()
            } else {
                stderr
            });
        }
        return Ok(true);
    }
    #[cfg(not(windows))]
    {
        Err("当前平台暂不支持一键以管理员身份重启".to_string())
    }
}

#[tauri::command]
fn run_scan() -> Result<ScanReport, String> {
    let packs = load_rule_packs(&[]).map_err(|e| e.to_string())?;
    let adapter = default_adapter();
    let report = scan_system(adapter.as_ref(), &packs).map_err(|e| e.to_string())?;
    save_rule_scan_session(&report)?;
    Ok(report)
}

#[tauri::command]
fn build_cleanup_plan(
    report: ScanReport,
    selected_ids: Vec<String>,
    run_uninstallers: bool,
    create_restore_point: bool,
) -> Result<CleanupPlan, String> {
    let plan = build_plan(
        &report,
        &PlanOptions {
            select_all_removable: false,
            ids: selected_ids,
            min_confidence: Confidence::Medium,
            run_uninstallers,
            create_restore_point,
            ..Default::default()
        },
    )
    .map_err(|e| e.to_string())?;
    save_session("plan.json", &plan)?;
    Ok(plan)
}

#[tauri::command]
fn execute_cleanup_plan(plan: CleanupPlan, dry_run: bool) -> Result<RemoveReport, String> {
    let adapter = default_adapter();
    let base = data_dir();
    let backup_root = base.join("backups");

    // Least privilege: when executing real destructive cleanup on Windows without
    // admin rights, spawn `uproot-cli.exe` via UAC elevation instead of elevating
    // the entire WebView2 UI process.
    #[cfg(windows)]
    if !dry_run && !adapter.is_admin() {
        let cli_exe = locate_cli_sidecar().ok_or_else(|| {
            "未找到 uproot-cli.exe sidecar，无法发起 UAC 提权清理（请以管理员运行或确保 sidecar 位于同目录）"
                .to_string()
        })?;
        let jobs_dir = base.join("jobs");
        let plan_path = jobs_dir.join(format!("plan-{}.json", short_id(&plan.plan_id)));
        let out_path = jobs_dir.join(format!("remove-{}.json", short_id(&plan.plan_id)));
        write_json(&plan_path, &plan).map_err(|e| e.to_string())?;
        let args = vec![
            "remove".to_string(),
            "--plan".to_string(),
            plan_path.display().to_string(),
            "--out".to_string(),
            out_path.display().to_string(),
            "--backup-dir".to_string(),
            backup_root.display().to_string(),
            "--confirm".to_string(),
        ];
        run_cli_elevated(&cli_exe, &args)?;
        let report = read_json::<RemoveReport>(&out_path).map_err(|e| e.to_string())?;
        save_remove_session(&report)?;
        return Ok(report);
    }

    let report = execute_plan(
        adapter.as_ref(),
        &plan,
        &ExecuteOptions {
            dry_run,
            backup_root,
        },
    )
    .map_err(|e| e.to_string())?;
    if !dry_run {
        save_remove_session(&report)?;
    }
    Ok(report)
}

#[tauri::command]
fn restore_backup(manifest_path: String) -> Result<RestoreResult, String> {
    let adapter = default_adapter();
    #[cfg(windows)]
    if !adapter.is_admin() {
        let cli_exe = locate_cli_sidecar()
            .ok_or_else(|| "未找到 uproot-cli.exe，无法发起 UAC 提权还原".to_string())?;
        let job_id = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_nanos();
        let out_path = data_dir()
            .join("jobs")
            .join(format!("restore-{job_id}.json"));
        let args = vec![
            "restore".to_string(),
            "--manifest".to_string(),
            manifest_path,
            "--out".to_string(),
            out_path.display().to_string(),
            "--confirm".to_string(),
        ];
        run_cli_elevated(&cli_exe, &args)?;
        let summary = read_json(&out_path).map_err(|e| format!("读取提权恢复结果失败: {e}"))?;
        return Ok(RestoreResult {
            summary,
            used_uac_worker: true,
        });
    }
    let summary = restore_from_manifest(adapter.as_ref(), Path::new(&manifest_path))
        .map_err(|e| format!("{e:#}"))?;
    Ok(RestoreResult {
        summary,
        used_uac_worker: false,
    })
}

#[tauri::command]
fn run_verify(previous: RemoveReport) -> Result<VerifyReport, String> {
    let packs = load_rule_packs(&[]).map_err(|e| e.to_string())?;
    let adapter = default_adapter();
    let fresh = scan_system(adapter.as_ref(), &packs).map_err(|e| e.to_string())?;
    let report = verify_after_removal(&previous, &fresh);
    save_verify_session(&report)?;
    Ok(report)
}

#[tauri::command]
fn prepare_safemode(
    previous: RemoveReport,
    arm_boot: bool,
) -> Result<SafeModePrepareResult, String> {
    let adapter = default_adapter();
    let base = data_dir();
    let stage_dir = base.join("safemode");
    let cli_exe = locate_cli_sidecar().unwrap_or_else(|| PathBuf::from("uproot-cli.exe"));

    #[cfg(windows)]
    if arm_boot && !adapter.is_admin() {
        let prev_path = base.join("jobs").join("safemode-prev.json");
        write_json(&prev_path, &previous).map_err(|e| e.to_string())?;
        let args = vec![
            "safemode".to_string(),
            "prepare".to_string(),
            "--previous".to_string(),
            prev_path.display().to_string(),
            "--stage-dir".to_string(),
            stage_dir.display().to_string(),
            "--arm-boot".to_string(),
        ];
        run_cli_elevated(&cli_exe, &args)?;
        return Ok(SafeModePrepareResult {
            staged_plan_path: stage_dir.join("safemode-stage.json").display().to_string(),
            pending_count: previous.deferred_items.len(),
            boot_entry_modified: true,
            used_uac_worker: true,
        });
    }

    let stage = prepare_safemode_stage(
        adapter.as_ref(),
        &previous,
        &stage_dir,
        &cli_exe.display().to_string(),
        arm_boot,
    )
    .map_err(|e| e.to_string())?;
    Ok(SafeModePrepareResult {
        staged_plan_path: stage.staged_plan_path,
        pending_count: stage.pending_items.len(),
        boot_entry_modified: stage.boot_entry_modified,
        used_uac_worker: false,
    })
}

#[tauri::command]
fn cancel_safemode() -> Result<(), String> {
    let adapter = default_adapter();
    #[cfg(windows)]
    if !adapter.is_admin() {
        if let Some(cli_exe) = locate_cli_sidecar() {
            let args = vec!["safemode".to_string(), "cancel".to_string()];
            return run_cli_elevated(&cli_exe, &args);
        }
    }
    core_cancel_safemode(adapter.as_ref()).map_err(|e| e.to_string())
}

#[tauri::command]
fn extract_cert_info(file_path: String) -> Result<CertInfo, String> {
    let adapter = default_adapter();
    extract_cert(adapter.as_ref(), &file_path).map_err(|e| e.to_string())
}

#[tauri::command]
fn preview_immunization(
    rule_pack_id: String,
    mode: ImmunizationMode,
    applocker: bool,
    wdac: bool,
    thumbprints: Vec<String>,
) -> Result<ImmunizationPreview, String> {
    let packs = load_rule_packs(&[]).map_err(|e| e.to_string())?;
    let pack = packs
        .iter()
        .find(|p| p.meta.id == rule_pack_id)
        .ok_or_else(|| format!("找不到规则包: {}", rule_pack_id))?;

    let mut validated_tps = Vec::new();
    for raw in thumbprints {
        validated_tps.push(normalize_and_validate_thumbprint(&raw).map_err(|e| e.to_string())?);
    }

    Ok(ImmunizationPreview {
        mode: mode.clone(),
        applocker_xml: if applocker {
            Some(generate_applocker_xml(pack, mode.clone()))
        } else {
            None
        },
        wdac_xml: if wdac {
            Some(generate_wdac_xml(pack, mode))
        } else {
            None
        },
        thumbprints: validated_tps,
        applied: false,
        state_path: None,
        used_uac_worker: false,
    })
}

#[tauri::command]
fn apply_immunization_cmd(
    rule_pack_id: String,
    mode: ImmunizationMode,
    applocker: bool,
    wdac: bool,
    thumbprints: Vec<String>,
) -> Result<ImmunizationStateInfo, String> {
    let adapter = default_adapter();
    let out_dir = data_dir().join("immunize");
    let state_path = out_dir.join("immunization-state.json");

    let mut validated_tps = Vec::new();
    for raw in thumbprints {
        validated_tps.push(normalize_and_validate_thumbprint(&raw).map_err(|e| e.to_string())?);
    }

    #[cfg(windows)]
    if !adapter.is_admin() {
        let cli_exe = locate_cli_sidecar()
            .ok_or_else(|| "未找到 uproot-cli.exe，无法发起 UAC 提权应用策略防护".to_string())?;
        let mut args = vec![
            "immunize".to_string(),
            "apply".to_string(),
            "--rule-pack".to_string(),
            rule_pack_id,
            "--mode".to_string(),
            immunization_mode_arg(&mode).to_string(),
            "--out-dir".to_string(),
            out_dir.display().to_string(),
            "--confirm".to_string(),
        ];
        if applocker {
            args.push("--applocker".to_string());
        }
        if wdac {
            args.push("--wdac".to_string());
        }
        if !validated_tps.is_empty() {
            args.push("--cert-thumbprints".to_string());
            args.push(validated_tps.join(","));
        }
        run_cli_elevated(&cli_exe, &args)?;
        let state = read_json::<ImmunizationState>(&state_path).map_err(|e| e.to_string())?;
        return Ok(ImmunizationStateInfo {
            state,
            state_path: state_path.display().to_string(),
        });
    }

    let packs = load_rule_packs(&[]).map_err(|e| e.to_string())?;
    let pack = packs
        .iter()
        .find(|p| p.meta.id == rule_pack_id)
        .ok_or_else(|| format!("找不到规则包: {}", rule_pack_id))?;
    let state = apply_immunization(
        adapter.as_ref(),
        pack,
        &ApplyImmunizeOptions {
            mode,
            block_certs: validated_tps,
            enable_applocker: applocker,
            enable_wdac: wdac,
            output_dir: out_dir,
            dry_run: false,
        },
    )
    .map_err(|e| e.to_string())?;
    Ok(ImmunizationStateInfo {
        state,
        state_path: state_path.display().to_string(),
    })
}

#[tauri::command]
fn rollback_immunization_cmd(state_path: String) -> Result<ImmunizationState, String> {
    let adapter = default_adapter();
    #[cfg(windows)]
    if !adapter.is_admin() {
        let cli_exe = locate_cli_sidecar()
            .ok_or_else(|| "未找到 uproot-cli.exe，无法发起 UAC 提权回滚策略防护".to_string())?;
        let args = vec![
            "immunize".to_string(),
            "rollback".to_string(),
            "--state".to_string(),
            state_path.clone(),
            "--confirm".to_string(),
        ];
        run_cli_elevated(&cli_exe, &args)?;
        return read_json::<ImmunizationState>(Path::new(&state_path)).map_err(|e| e.to_string());
    }
    rollback_immunization(adapter.as_ref(), Path::new(&state_path)).map_err(|e| e.to_string())
}

#[tauri::command]
fn collect_forensic_events(
    since_minutes: u64,
    profile: Option<TargetProfile>,
) -> Result<Vec<ForensicEvent>, String> {
    let packs = load_rule_packs(&[]).map_err(|e| e.to_string())?;
    let adapter = default_adapter();
    let mut events = inspect_recent_forensics(adapter.as_ref(), &packs, since_minutes)
        .map_err(|e| e.to_string())?;
    if let Some(ref target_profile) = profile {
        classify_target_events(&mut events, target_profile);
    }
    Ok(events)
}

#[tauri::command]
async fn monitor_live_events(
    duration_secs: u64,
    profile: Option<TargetProfile>,
) -> Result<Vec<ForensicEvent>, String> {
    let clamped = clamp_watch_duration(duration_secs);
    tauri::async_runtime::spawn_blocking(move || {
        let packs = load_rule_packs(&[]).map_err(|e| e.to_string())?;
        let adapter = default_adapter();
        let mut events =
            monitor_live(adapter.as_ref(), &packs, clamped, 500).map_err(|e| e.to_string())?;
        if let Some(ref target_profile) = profile {
            classify_target_events(&mut events, target_profile);
        }
        Ok(events)
    })
    .await
    .map_err(|e| format!("实时监测任务异常终止: {e}"))?
}

#[tauri::command]
fn analyze_target_cmd(path: String) -> Result<TargetAnalysis, String> {
    let adapter = default_adapter();
    let low = path.to_lowercase();
    let seed = if low.ends_with(".lnk") || low.ends_with(".url") {
        TargetSeed::Shortcut { path }
    } else {
        TargetSeed::Path { path }
    };
    let analysis = analyze_target(adapter.as_ref(), seed).map_err(|e| e.to_string())?;
    save_target_session(&analysis)?;
    Ok(analysis)
}

#[tauri::command]
async fn analyze_target_seed_cmd(seed: TargetSeed) -> Result<TargetAnalysis, String> {
    tauri::async_runtime::spawn_blocking(move || analyze_seed(seed))
        .await
        .map_err(|e| format!("目标分析任务异常终止: {e}"))?
}

fn analyze_seed(seed: TargetSeed) -> Result<TargetAnalysis, String> {
    let adapter = default_adapter();
    let analysis = analyze_target(adapter.as_ref(), seed).map_err(|e| e.to_string())?;
    save_target_session(&analysis)?;
    Ok(analysis)
}

#[tauri::command]
async fn list_target_candidates() -> Result<TargetCandidateList, String> {
    tauri::async_runtime::spawn_blocking(collect_candidates)
        .await
        .map_err(|e| format!("读取软件列表失败: {e}"))?
}

fn collect_candidates() -> Result<TargetCandidateList, String> {
    let adapter = default_adapter();
    let (snapshot, warnings) = adapter.collect_snapshot().map_err(|e| e.to_string())?;
    let launches = startup::collect(&snapshot);
    let shortcuts: Vec<ShortcutRecord> = snapshot
        .shortcuts
        .into_iter()
        .filter(|s| {
            let p = s.path.to_lowercase();
            p.ends_with(".lnk") || p.ends_with(".url")
        })
        .collect();
    let mut installed_apps = snapshot.installed_apps;
    installed_apps.sort_by(|a, b| {
        a.display_name
            .to_lowercase()
            .cmp(&b.display_name.to_lowercase())
    });
    let mut processes = snapshot.processes;
    processes.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(TargetCandidateList {
        launches,
        shortcuts,
        installed_apps,
        processes,
        warnings,
    })
}

#[tauri::command]
fn pick_path(
    kind: PickKind,
    title: Option<String>,
    filter: Option<String>,
) -> Result<Option<String>, String> {
    let dialog_title = title.unwrap_or_else(|| match kind {
        PickKind::Folder => "选择文件夹".to_string(),
        PickKind::File => "选择文件".to_string(),
    });

    #[cfg(windows)]
    {
        let script = match kind {
            PickKind::Folder => {
                r#"
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
Add-Type -AssemblyName System.Windows.Forms
$dlg = New-Object System.Windows.Forms.FolderBrowserDialog
$dlg.Description = $env:UPROOT_DLG_TITLE
$dlg.ShowNewFolderButton = $false
if ($dlg.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) {
    Write-Output $dlg.SelectedPath
}
"#
            }
            PickKind::File => {
                r#"
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
Add-Type -AssemblyName System.Windows.Forms
$dlg = New-Object System.Windows.Forms.OpenFileDialog
$dlg.Title = $env:UPROOT_DLG_TITLE
if ($env:UPROOT_DLG_FILTER) {
    $dlg.Filter = $env:UPROOT_DLG_FILTER
}
$dlg.Multiselect = $false
if ($dlg.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) {
    Write-Output $dlg.FileName
}
"#
            }
        };
        let mut utf16 = Vec::with_capacity(script.len() * 2);
        for u in script.encode_utf16() {
            utf16.extend_from_slice(&u.to_le_bytes());
        }
        let encoded = base64_encode(&utf16);
        let mut cmd = std::process::Command::new("powershell.exe");
        cmd.args([
            "-NoProfile",
            "-STA",
            "-ExecutionPolicy",
            "Bypass",
            "-EncodedCommand",
            &encoded,
        ])
        .env("UPROOT_DLG_TITLE", &dialog_title);
        if let Some(ref f) = filter {
            cmd.env("UPROOT_DLG_FILTER", f);
        }
        let output = cmd.output().map_err(|e| format!("无法打开文件选择框: {e}"))?;
        if !output.status.success() {
            return Ok(None);
        }
        let selected = String::from_utf8_lossy(&output.stdout).trim().to_string();
        Ok(if selected.is_empty() {
            None
        } else {
            Some(selected)
        })
    }

    #[cfg(target_os = "macos")]
    {
        let escaped_title = dialog_title.replace('\\', "\\\\").replace('"', "\\\"");
        let script = match kind {
            PickKind::Folder => format!("POSIX path of (choose folder with prompt \"{escaped_title}\")"),
            PickKind::File => format!("POSIX path of (choose file with prompt \"{escaped_title}\")"),
        };
        let _ = filter;
        let output = std::process::Command::new("osascript")
            .args(["-e", &script])
            .output()
            .map_err(|e| format!("无法打开文件选择框: {e}"))?;
        if !output.status.success() {
            return Ok(None);
        }
        let selected = String::from_utf8_lossy(&output.stdout).trim().to_string();
        Ok(if selected.is_empty() {
            None
        } else {
            Some(selected)
        })
    }

    #[cfg(all(not(windows), not(target_os = "macos")))]
    {
        let _ = (kind, dialog_title, filter);
        Err("当前平台暂不支持原生文件选择框，请直接粘贴或拖入路径".to_string())
    }
}

#[tauri::command]
fn run_target_verify(previous: RemoveReport, profile: TargetProfile) -> Result<VerifyReport, String> {
    let adapter = default_adapter();
    let fresh = scan_target(adapter.as_ref(), &profile).map_err(|e| e.to_string())?;
    let report = verify_after_removal(&previous, &fresh);
    save_verify_session(&report)?;
    Ok(report)
}

#[tauri::command]
fn preview_target_immunization(
    profile: TargetProfile,
    mode: ImmunizationMode,
    applocker: bool,
    wdac: bool,
    block_cert: bool,
) -> Result<ImmunizationPreview, String> {
    let applocker_xml = if applocker {
        Some(generate_target_applocker_xml(&profile, mode.clone()))
    } else {
        None
    };
    let wdac_xml = if wdac {
        Some(generate_target_wdac_xml(&profile, mode.clone()))
    } else {
        None
    };
    let thumbprints = if block_cert {
        profile.signer_thumbprint.clone().into_iter().collect()
    } else {
        Vec::new()
    };
    Ok(ImmunizationPreview {
        mode,
        applocker_xml,
        wdac_xml,
        thumbprints,
        applied: false,
        state_path: None,
        used_uac_worker: false,
    })
}

#[tauri::command]
fn apply_target_immunization_cmd(
    profile: TargetProfile,
    mode: ImmunizationMode,
    applocker: bool,
    wdac: bool,
    block_thumbprints: Vec<String>,
) -> Result<ImmunizationStateInfo, String> {
    let adapter = default_adapter();
    let base = data_dir();
    let out_dir = base.join("immunize");
    let state_path = out_dir.join("immunization-state.json");

    let mut validated_tps = Vec::new();
    for raw in block_thumbprints {
        validated_tps.push(normalize_and_validate_thumbprint(&raw).map_err(|e| e.to_string())?);
    }

    #[cfg(windows)]
    if !adapter.is_admin() {
        let cli_exe = locate_cli_sidecar()
            .ok_or_else(|| "未找到 uproot-cli.exe，无法发起 UAC 提权应用目标策略防护".to_string())?;
        let jobs_dir = base.join("jobs");
        let profile_path = jobs_dir.join("target-profile.json");
        write_json(&profile_path, &profile).map_err(|e| e.to_string())?;
        let mut args = vec![
            "immunize".to_string(),
            "apply-target".to_string(),
            "--profile".to_string(),
            profile_path.display().to_string(),
            "--mode".to_string(),
            immunization_mode_arg(&mode).to_string(),
            "--out-dir".to_string(),
            out_dir.display().to_string(),
            "--confirm".to_string(),
        ];
        if applocker {
            args.push("--applocker".to_string());
        }
        if wdac {
            args.push("--wdac".to_string());
        }
        if !validated_tps.is_empty() {
            args.push("--cert-thumbprints".to_string());
            args.push(validated_tps.join(","));
        }
        run_cli_elevated(&cli_exe, &args)?;
        let state = read_json::<ImmunizationState>(&state_path).map_err(|e| e.to_string())?;
        return Ok(ImmunizationStateInfo {
            state,
            state_path: state_path.display().to_string(),
        });
    }

    let state = apply_target_immunization(
        adapter.as_ref(),
        &profile,
        &ApplyImmunizeOptions {
            mode,
            block_certs: validated_tps,
            enable_applocker: applocker,
            enable_wdac: wdac,
            output_dir: out_dir,
            dry_run: false,
        },
    )
    .map_err(|e| e.to_string())?;
    Ok(ImmunizationStateInfo {
        state,
        state_path: state_path.display().to_string(),
    })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    if let Err(err) = tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_system_status,
            list_rule_packs,
            list_backups,
            relaunch_as_admin,
            run_scan,
            build_cleanup_plan,
            execute_cleanup_plan,
            restore_backup,
            run_verify,
            prepare_safemode,
            cancel_safemode,
            extract_cert_info,
            preview_immunization,
            apply_immunization_cmd,
            rollback_immunization_cmd,
            collect_forensic_events,
            monitor_live_events,
            load_last_session,
            clear_session_cmd,
            load_immunization_state,
            analyze_target_cmd,
            analyze_target_seed_cmd,
            list_target_candidates,
            icons::library_icons,
            checkup::prepare_checkup,
            checkup::verify_checkup,
            pick_path,
            run_target_verify,
            preview_target_immunization,
            apply_target_immunization_cmd,
        ])
        .run(tauri::generate_context!())
    {
        eprintln!("[uproot] 启动 Tauri 应用失败: {err}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use uproot_core::executor::short_id;

    #[test]
    fn immunization_mode_rejects_typos() {
        assert_eq!(
            serde_json::from_str::<ImmunizationMode>("\"audit\"").unwrap(),
            ImmunizationMode::Audit
        );
        assert_eq!(
            serde_json::from_str::<ImmunizationMode>("\"enforce\"").unwrap(),
            ImmunizationMode::Enforce
        );
        assert!(serde_json::from_str::<ImmunizationMode>("\"enfoce\"").is_err());
        assert!(serde_json::from_str::<ImmunizationMode>("\"AUDIT\"").is_err());
    }

    #[test]
    fn pick_kind_rejects_unknown_values() {
        assert_eq!(
            serde_json::from_str::<PickKind>("\"file\"").unwrap(),
            PickKind::File
        );
        assert_eq!(
            serde_json::from_str::<PickKind>("\"folder\"").unwrap(),
            PickKind::Folder
        );
        assert!(serde_json::from_str::<PickKind>("\"dir\"").is_err());
    }

    #[test]
    fn short_id_handles_empty_short_and_utf8_ids() {
        assert_eq!(short_id(""), "");
        assert_eq!(short_id("abc"), "abc");
        assert_eq!(short_id("1234567890"), "12345678");
        assert_eq!(short_id("清理计划一二三四五六"), "清理计划一二三四");
    }

    #[test]
    fn verify_session_must_match_remove_report_id() {
        let remove = RemoveReport {
            report_id: "rem-current".to_string(),
            created_at: Utc::now(),
            plan_id: "plan-1".to_string(),
            dry_run: false,
            is_safemode: false,
            backup_manifest_path: None,
            outcomes: Vec::new(),
            deferred_items: Vec::new(),
            reboot_recommended: false,
            safemode_recommended: false,
        };
        let matching = VerifyReport {
            created_at: Utc::now(),
            previous_remove_report_id: "rem-current".to_string(),
            fresh_scan_report_id: "scan-2".to_string(),
            entries: Vec::new(),
            warnings: Vec::new(),
            summary_clean: true,
        };
        let stale = VerifyReport {
            previous_remove_report_id: "rem-old".to_string(),
            ..matching.clone()
        };
        assert!(verify_matches_remove(&matching, Some(&remove)));
        assert!(!verify_matches_remove(&stale, Some(&remove)));
        assert!(!verify_matches_remove(&matching, None));
    }

    #[test]
    fn list_backup_summaries_sorts_newest_first_and_skips_corrupt_manifests() {
        let root = std::env::temp_dir().join(format!(
            "uproot-backup-test-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let older_dir = root.join("backup-old");
        let newer_dir = root.join("backup-new");
        let bad_dir = root.join("backup-bad");
        std::fs::create_dir_all(&older_dir).ok();
        std::fs::create_dir_all(&newer_dir).ok();
        std::fs::create_dir_all(&bad_dir).ok();

        let older = BackupManifest {
            manifest_id: "m-old".to_string(),
            created_at: Utc::now() - chrono::Duration::hours(2),
            backup_dir: older_dir.display().to_string(),
            restore_point_created: false,
            items: vec![uproot_core::model::BackupItem {
                backup_id: "b-1".to_string(),
                kind: uproot_core::model::ArtifactKind::Shortcut,
                target: "C:\\Users\\Alice\\Desktop\\Old.lnk".to_string(),
                backup_file: None,
                metadata: serde_json::json!({ "display_name": "Old.lnk" }),
                created_at: Utc::now() - chrono::Duration::hours(2),
            }],
        };
        let newer = BackupManifest {
            manifest_id: "m-new".to_string(),
            created_at: Utc::now(),
            backup_dir: newer_dir.display().to_string(),
            restore_point_created: true,
            items: Vec::new(),
        };
        assert!(write_json(&older_dir.join("manifest.json"), &older).is_ok());
        assert!(write_json(&newer_dir.join("manifest.json"), &newer).is_ok());
        assert!(std::fs::write(bad_dir.join("manifest.json"), "{corrupt json").is_ok());

        let summaries = list_backup_summaries(&root);
        assert_eq!(summaries.len(), 2);
        assert_eq!(summaries.first().map(|s| s.manifest_id.as_str()), Some("m-new"));
        assert_eq!(summaries.get(1).map(|s| s.manifest_id.as_str()), Some("m-old"));
        assert_eq!(
            summaries
                .get(1)
                .and_then(|s| s.items.first())
                .and_then(|i| i.display_name.as_deref()),
            Some("Old.lnk")
        );
        assert_eq!(
            summaries
                .get(1)
                .and_then(|s| s.items.first())
                .map(|i| i.availability),
            Some(BackupAvailability::RecordOnly)
        );
        assert!(std::fs::remove_dir_all(&root).is_ok());
    }

    #[test]
    fn clamp_watch_duration_bounds_live_monitoring_window() {
        assert_eq!(clamp_watch_duration(0), 5);
        assert_eq!(clamp_watch_duration(30), 30);
        assert_eq!(clamp_watch_duration(999), 120);
    }

    #[test]
    fn build_rule_pack_summary_exposes_exclusions_and_details() {
        let pack = RulePack::default_qihoo_360().ok();
        assert!(pack.is_some());
        if let Some(p) = pack {
            let summary = build_rule_pack_summary(p);
            assert!(!summary.product_names.is_empty());
            assert!(!summary.exclude_patterns.is_empty());
            assert!(!summary.global_excludes.is_empty());
            assert!(summary.global_excludes.iter().any(|g| g.contains("fusion")));
        }
    }
}
