use uproot_core::executor::{execute_plan, restore_from_manifest, ExecuteOptions};
use uproot_core::immunize::{
    apply_immunization, apply_target_immunization, extract_cert, generate_applocker_xml,
    generate_target_applocker_xml, generate_target_wdac_xml, generate_wdac_xml,
    normalize_and_validate_thumbprint, rollback_immunization, ApplyImmunizeOptions,
};
use uproot_core::model::{
    CertInfo, CleanupPlan, Confidence, ForensicEvent, ImmunizationMode, ImmunizationState,
    RemoveReport, ScanReport, VerifyReport,
};
use uproot_core::planner::{build_plan, PlanOptions};
use uproot_core::platform::default_adapter;
use uproot_core::report::{read_json, write_json};
use uproot_core::rules::load_rule_packs;
use uproot_core::safemode::{cancel_safemode as core_cancel_safemode, prepare_safemode_stage};
use uproot_core::scanner::scan_system;
use uproot_core::target::{
    analyze_target, scan_target, TargetAnalysis, TargetProfile, TargetSeed,
};
use uproot_core::verifier::verify_after_removal;
use uproot_core::watch::inspect_recent_forensics;
use serde::{de::DeserializeOwned, Serialize};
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
}

#[derive(Serialize)]
struct SafeModePrepareResult {
    staged_plan_path: String,
    pending_count: usize,
    boot_entry_modified: bool,
    used_uac_worker: bool,
}

#[derive(Serialize)]
struct ImmunizationPreview {
    mode: String,
    applocker_xml: Option<String>,
    wdac_xml: Option<String>,
    thumbprints: Vec<String>,
    applied: bool,
    state_path: Option<String>,
    used_uac_worker: bool,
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
        let _ = std::fs::remove_file(session_path(name));
    }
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
    let verify: Option<VerifyReport> = read_session::<VerifyReport>("verify.json");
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
    let mut out = String::with_capacity((input.len() + 2) / 3 * 4);
    let mut i = 0;
    while i < input.len() {
        let b0 = input[i] as u32;
        let b1 = if i + 1 < input.len() { input[i + 1] as u32 } else { 0 };
        let b2 = if i + 2 < input.len() { input[i + 2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((triple >> 18) & 0x3F) as usize] as char);
        out.push(TABLE[((triple >> 12) & 0x3F) as usize] as char);
        out.push(if i + 1 < input.len() {
            TABLE[((triple >> 6) & 0x3F) as usize] as char
        } else {
            '='
        });
        out.push(if i + 2 < input.len() {
            TABLE[(triple & 0x3F) as usize] as char
        } else {
            '='
        });
        i += 3;
    }
    out
}

/// Runs `uproot-cli.exe` via Windows UAC (`Start-Process -Verb RunAs -Wait -PassThru`)
/// using UTF-16LE Base64 `-EncodedCommand` and environment variables to prevent
/// quoting or command-injection issues with Unicode/Chinese paths.
#[cfg(windows)]
fn run_cli_elevated(cli_exe: &Path, args: &[String]) -> Result<(), String> {
    let args_json = serde_json::to_string(args).map_err(|e| e.to_string())?;
    let script = r#"
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$ErrorActionPreference = 'Stop'
$exe = $env:UPROOT_CLI_EXE
$argList = @(ConvertFrom-Json $env:UPROOT_CLI_ARGS)
$p = Start-Process -FilePath $exe -ArgumentList $argList -Verb RunAs -Wait -PassThru
if ($null -eq $p) { throw 'UAC 提权进程启动失败或被取消' }
if ($p.ExitCode -ne 0) { throw "uproot-cli 提权任务返回非零退出码: $($p.ExitCode)" }
"#;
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
        .env("UPROOT_CLI_EXE", cli_exe)
        .env("UPROOT_CLI_ARGS", args_json)
        .output()
        .map_err(|e| format!("无法启动 PowerShell UAC 提权桥接: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if stderr.is_empty() {
            format!("UAC 提权执行失败 ({})", output.status)
        } else {
            stderr
        });
    }
    Ok(())
}

#[cfg(not(windows))]
fn run_cli_elevated(_cli_exe: &Path, _args: &[String]) -> Result<(), String> {
    Err("UAC 提权子进程调用仅在 Windows 平台可用".to_string())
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
    Ok(packs
        .into_iter()
        .map(|p| RulePackSummary {
            id: p.meta.id,
            name: p.meta.name,
            version: p.meta.version,
            description: p.meta.description,
            products_count: p.products.len(),
            services_count: p.persistence.services.len(),
            drivers_count: p.persistence.drivers.len(),
            blocked_thumbprints_count: p.publishers.blocked_thumbprints.len(),
            publishers: p.publishers.patterns,
        })
        .collect())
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
        let plan_path = jobs_dir.join(format!("plan-{}.json", &plan.plan_id[..8]));
        let out_path = jobs_dir.join(format!("remove-{}.json", &plan.plan_id[..8]));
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
fn restore_backup(manifest_path: String) -> Result<usize, String> {
    let adapter = default_adapter();
    #[cfg(windows)]
    if !adapter.is_admin() {
        let cli_exe = locate_cli_sidecar()
            .ok_or_else(|| "未找到 uproot-cli.exe，无法发起 UAC 提权还原".to_string())?;
        let args = vec![
            "restore".to_string(),
            "--manifest".to_string(),
            manifest_path,
            "--confirm".to_string(),
        ];
        run_cli_elevated(&cli_exe, &args)?;
        return Ok(1);
    }
    restore_from_manifest(adapter.as_ref(), Path::new(&manifest_path)).map_err(|e| e.to_string())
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
    mode: String,
    applocker: bool,
    wdac: bool,
    thumbprints: Vec<String>,
) -> Result<ImmunizationPreview, String> {
    let packs = load_rule_packs(&[]).map_err(|e| e.to_string())?;
    let pack = packs
        .iter()
        .find(|p| p.meta.id == rule_pack_id)
        .ok_or_else(|| format!("找不到规则包: {}", rule_pack_id))?;

    let imm_mode = if mode == "enforce" {
        ImmunizationMode::Enforce
    } else {
        ImmunizationMode::Audit
    };

    let mut validated_tps = Vec::new();
    for raw in thumbprints {
        validated_tps.push(normalize_and_validate_thumbprint(&raw).map_err(|e| e.to_string())?);
    }

    Ok(ImmunizationPreview {
        mode,
        applocker_xml: if applocker {
            Some(generate_applocker_xml(pack, imm_mode.clone()))
        } else {
            None
        },
        wdac_xml: if wdac {
            Some(generate_wdac_xml(pack, imm_mode))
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
    mode: String,
    applocker: bool,
    wdac: bool,
    thumbprints: Vec<String>,
) -> Result<ImmunizationState, String> {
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
            mode,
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
        return read_json::<ImmunizationState>(&state_path).map_err(|e| e.to_string());
    }

    let packs = load_rule_packs(&[]).map_err(|e| e.to_string())?;
    let pack = packs
        .iter()
        .find(|p| p.meta.id == rule_pack_id)
        .ok_or_else(|| format!("找不到规则包: {}", rule_pack_id))?;
    let imm_mode = if mode == "enforce" {
        ImmunizationMode::Enforce
    } else {
        ImmunizationMode::Audit
    };
    let _ = state_path;
    apply_immunization(
        adapter.as_ref(),
        pack,
        &ApplyImmunizeOptions {
            mode: imm_mode,
            block_certs: validated_tps,
            enable_applocker: applocker,
            enable_wdac: wdac,
            output_dir: out_dir,
            dry_run: false,
        },
    )
    .map_err(|e| e.to_string())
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
fn collect_forensic_events(since_minutes: u64) -> Result<Vec<ForensicEvent>, String> {
    let packs = load_rule_packs(&[]).map_err(|e| e.to_string())?;
    let adapter = default_adapter();
    inspect_recent_forensics(adapter.as_ref(), &packs, since_minutes).map_err(|e| e.to_string())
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
    mode: String,
    applocker: bool,
    wdac: bool,
) -> Result<ImmunizationPreview, String> {
    let imm_mode = if mode == "enforce" {
        ImmunizationMode::Enforce
    } else {
        ImmunizationMode::Audit
    };
    let applocker_xml = if applocker {
        Some(generate_target_applocker_xml(&profile, imm_mode.clone()))
    } else {
        None
    };
    let wdac_xml = if wdac {
        Some(generate_target_wdac_xml(&profile, imm_mode))
    } else {
        None
    };
    Ok(ImmunizationPreview {
        mode,
        applocker_xml,
        wdac_xml,
        thumbprints: profile.signer_thumbprint.clone().into_iter().collect(),
        applied: false,
        state_path: None,
        used_uac_worker: false,
    })
}

#[tauri::command]
fn apply_target_immunization_cmd(
    profile: TargetProfile,
    mode: String,
    applocker: bool,
    wdac: bool,
    block_thumbprints: Vec<String>,
) -> Result<ImmunizationState, String> {
    let adapter = default_adapter();
    let out_dir = data_dir().join("immunize");
    let imm_mode = if mode == "enforce" {
        ImmunizationMode::Enforce
    } else {
        ImmunizationMode::Audit
    };
    apply_target_immunization(
        adapter.as_ref(),
        &profile,
        &ApplyImmunizeOptions {
            mode: imm_mode,
            block_certs: block_thumbprints,
            enable_applocker: applocker,
            enable_wdac: wdac,
            output_dir: out_dir,
            dry_run: false,
        },
    )
    .map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_system_status,
            list_rule_packs,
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
            load_last_session,
            analyze_target_cmd,
            run_target_verify,
            preview_target_immunization,
            apply_target_immunization_cmd,
        ])
        .run(tauri::generate_context!())
        .expect("启动 Tauri 应用失败");
}
