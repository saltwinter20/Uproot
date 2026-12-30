//! Generic target analysis for arbitrary "rogue software".
//!
//! Unlike the built-in rule packs (e.g. qihoo-360), this module starts from a
//! user-supplied seed (desktop shortcut, `.url`, executable, directory, process
//! or installed-app entry), derives a `TargetProfile`, and correlates that
//! profile with the system snapshot to build a hash-sealed `ScanReport` that
//! the existing planner/executor/verifier can consume.

use crate::model::{
    ArtifactKind, Confidence, Evidence, EvidenceSource, Finding, ForensicEvent, ScanReport,
    ScanWarning,
};
use crate::platform::{
    CacheInstallerRecord, PathInspection, SearchHints, SystemAdapter, SystemSnapshot,
};
use crate::rules::RulePack;
use anyhow::Result;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::HashSet;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TargetSeed {
    Path {
        path: String,
    },
    Shortcut {
        path: String,
    },
    Process {
        pid: u32,
        name: String,
        executable_path: Option<String>,
    },
    InstalledApp {
        registry_key: String,
        display_name: String,
        install_location: Option<String>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TargetProfile {
    pub display_name: String,
    pub product_name: Option<String>,
    pub company_name: Option<String>,
    pub signer_subject: Option<String>,
    pub signer_status: Option<String>,
    pub signer_thumbprint: Option<String>,
    pub install_root: Option<String>,
    pub exe_paths: Vec<String>,
    pub exe_names: Vec<String>,
    pub tokens: Vec<String>,
    pub url_hosts: Vec<String>,
    pub url_patterns: Vec<String>,
    pub seed_paths: Vec<String>,
    pub installed_registry_keys: Vec<String>,
    pub identity_confidence: u8,
    pub identity_evidence: Vec<String>,
    pub quick_only: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TargetCandidate {
    pub label: String,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceCandidate {
    pub kind: String,
    pub target: String,
    pub reason: String,
    pub confidence: u8,
    pub in_standard_plan: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TargetAnalysis {
    pub analysis_id: String,
    pub created_at: chrono::DateTime<Utc>,
    pub seed: TargetSeed,
    pub profile: TargetProfile,
    pub report: ScanReport,
    pub source_candidates: Vec<SourceCandidate>,
    pub alternatives: Vec<TargetCandidate>,
    pub notes: Vec<String>,
    pub quick_shortcut_only: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlanStrength {
    Conservative,
    Standard,
    Thorough,
}

impl PlanStrength {
    pub fn label_zh(self) -> &'static str {
        match self {
            PlanStrength::Conservative => "保守",
            PlanStrength::Standard => "标准",
            PlanStrength::Thorough => "彻底",
        }
    }
}

// ---------------------------------------------------------------------------
// String/path helpers (Windows path aware even when running on macOS/Linux)
// ---------------------------------------------------------------------------

fn norm_path(p: &str) -> String {
    p.trim()
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_lowercase()
}

fn is_under(path: &str, root: &str) -> bool {
    let p = norm_path(path);
    let r = norm_path(root);
    !r.is_empty() && (p == r || p.starts_with(&format!("{r}\\")))
}

fn win_file_name(p: &str) -> Option<&str> {
    p.trim_end_matches(['\\', '/'])
        .rsplit(['\\', '/'])
        .next()
        .filter(|s| !s.is_empty())
}

fn win_parent(p: &str) -> Option<String> {
    let trimmed = p.trim_end_matches(['\\', '/']);
    let (parent, _) = trimmed.rsplit_once(['\\', '/'])?;
    if parent.is_empty() {
        None
    } else if parent.ends_with(':') {
        Some(format!("{parent}\\"))
    } else {
        Some(parent.to_string())
    }
}

fn stem_of(name: &str) -> &str {
    match name.rsplit_once('.') {
        Some((stem, _ext)) if !stem.is_empty() => stem,
        _ => name,
    }
}

fn path_depth(p: &str) -> usize {
    p.split(['\\', '/'])
        .filter(|part| !part.trim().is_empty())
        .count()
}

fn is_unsafe_root(p: &str) -> bool {
    let low = norm_path(p);
    if low.is_empty() || path_depth(&low) < 3 {
        return true;
    }
    let base = low.rsplit('\\').next().unwrap_or("");
    if matches!(
        base,
        "appdata"
            | "local"
            | "roaming"
            | "program files"
            | "program files (x86)"
            | "programdata"
            | "users"
            | "desktop"
            | "downloads"
            | "documents"
            | "temp"
            | "windows"
            | "system32"
            | "start menu"
            | "programs"
            | "startup"
            | "public"
    ) {
        return true;
    }
    low == "c:\\windows"
        || low.starts_with("c:\\windows\\")
        || low.starts_with("c:\\program files\\common files")
}

fn choose_install_root(parent: &str) -> String {
    let p = parent.trim_end_matches(['\\', '/']);
    let base = win_file_name(p).unwrap_or("").to_lowercase();
    if matches!(
        base.as_str(),
        "bin" | "bin64" | "application" | "app" | "program" | "current" | "versions"
    ) {
        if let Some(gp) = win_parent(p) {
            if !is_unsafe_root(&gp) {
                return gp;
            }
        }
    }
    p.to_string()
}

fn tokens_from(corpus: &str) -> Vec<String> {
    const STOP: &[&str] = &[
        "exe",
        "dll",
        "sys",
        "bin",
        "app",
        "application",
        "program",
        "programs",
        "data",
        "local",
        "roaming",
        "users",
        "windows",
        "system32",
        "svchost",
        "lsass",
        "winlogon",
        "csrss",
        "smss",
        "services",
        "spoolsv",
        "programdata",
        "desktop",
        "downloads",
        "temp",
        "setup",
        "installer",
        "install",
        "update",
        "updater",
        "launcher",
        "helper",
        "service",
        "tool",
        "tools",
        "toolbox",
        "uninst",
        "uninstall",
        "microsoft",
        "corporation",
        "software",
        "ltd",
        "limited",
        "inc",
        "the",
        "and",
        "for",
        "with",
        "new",
        "current",
        "version",
        "http",
        "https",
        "www",
        "com",
        "net",
        "org",
        "cn",
        "example",
        "ads",
        "promo",
        "src",
        "code",
        "works",
        "box",
        "not",
        "nots",
        "工具箱",
        "软件",
        "助手",
        "浏览器",
        "安全",
        "清理",
        "工具",
        "导航",
        "极速",
        "推广",
    ];
    let mut out: Vec<String> = Vec::new();
    let mut token = String::new();
    let flush = |token: &mut String, out: &mut Vec<String>| {
        if !token.is_empty() {
            let t = token.to_lowercase();
            let char_len = t.chars().count();
            if (3..=24).contains(&char_len)
                && !STOP.contains(&t.as_str())
                && !out.contains(&t)
                && !t.chars().all(|c| c.is_ascii_digit())
            {
                out.push(t);
            }
            token.clear();
        }
    };
    for c in corpus.chars() {
        if c.is_alphanumeric() {
            token.push(c);
        } else {
            flush(&mut token, &mut out);
        }
    }
    flush(&mut token, &mut out);
    out.truncate(10);
    out
}

fn url_host(u: &str) -> Option<String> {
    let after = u.split("://").nth(1)?;
    let host = after
        .split(['/', '?', '#'])
        .next()?
        .trim()
        .trim_start_matches("www.")
        .to_lowercase();
    if host.is_empty() {
        None
    } else {
        Some(host)
    }
}

fn add_url(profile: &mut TargetProfile, url: &str) {
    let url = url.trim();
    if url.is_empty() {
        return;
    }
    let low = url.to_lowercase();
    if !profile.url_patterns.iter().any(|u| u == &low) {
        profile.url_patterns.push(low);
    }
    if let Some(host) = url_host(url) {
        if !profile.url_hosts.iter().any(|h| h == &host) {
            profile.url_hosts.push(host);
        }
    }
}

// ---------------------------------------------------------------------------
// Profile building
// ---------------------------------------------------------------------------

fn apply_inspection(profile: &mut TargetProfile, insp: &PathInspection) {
    if !insp.input_path.is_empty()
        && !profile
            .seed_paths
            .iter()
            .any(|p| p.eq_ignore_ascii_case(&insp.input_path))
    {
        profile.seed_paths.push(insp.input_path.clone());
    }

    if let Some(fname) = &insp.file_name {
        if !fname.trim().is_empty() {
            let low = fname.to_lowercase();
            if (low.ends_with(".exe") || low.ends_with(".sys") || low.ends_with(".dll"))
                && !profile.exe_names.contains(&low)
            {
                profile.exe_names.push(low);
            }
            if profile.display_name.is_empty() {
                profile.display_name = stem_of(fname).to_string();
            }
        }
    }

    if let Some(product) = &insp.product_name {
        let product = product.trim();
        if !product.is_empty() {
            if profile.product_name.is_none() {
                profile.product_name = Some(product.to_string());
            }
            if profile.display_name.is_empty()
                || insp
                    .file_name
                    .as_deref()
                    .map(|f| profile.display_name.eq_ignore_ascii_case(stem_of(f)))
                    .unwrap_or(false)
            {
                profile.display_name = product.to_string();
            }
        }
    }

    if let Some(company) = &insp.company_name {
        let company = company.trim();
        if !company.is_empty() && profile.company_name.is_none() {
            profile.company_name = Some(company.to_string());
        }
    }

    if let Some(status) = &insp.signature_status {
        profile.signer_status = Some(status.clone());
        if status.eq_ignore_ascii_case("Valid") {
            if let Some(subject) = &insp.signer_subject {
                if !subject.trim().is_empty() {
                    profile.signer_subject = Some(subject.trim().to_string());
                }
            }
            if let Some(tp) = &insp.signer_thumbprint {
                if !tp.trim().is_empty() {
                    profile.signer_thumbprint = Some(tp.trim().to_uppercase());
                }
            }
        }
    }

    if let Some(url) = &insp.url {
        add_url(profile, url);
    }

    if let Some(target) = &insp.resolved_target {
        let low = target.to_lowercase();
        if low.starts_with("http://") || low.starts_with("https://") {
            add_url(profile, target);
        } else if low.ends_with(".exe") || low.ends_with(".sys") || low.ends_with(".dll") {
            if !profile
                .exe_paths
                .iter()
                .any(|e| e.eq_ignore_ascii_case(target))
            {
                profile.exe_paths.push(target.clone());
            }
            if let Some(name) = win_file_name(target) {
                let name_low = name.to_lowercase();
                if !profile.exe_names.contains(&name_low) {
                    profile.exe_names.push(name_low);
                }
            }
            if profile.install_root.is_none() {
                let parent = insp.parent_dir.clone().or_else(|| win_parent(target));
                if let Some(parent) = parent {
                    if !is_unsafe_root(&parent) {
                        profile.install_root = Some(choose_install_root(&parent));
                    }
                }
            }
        }
    }

    if let Some(icon) = &insp.icon_location {
        let icon_path = icon
            .split(',')
            .next()
            .unwrap_or(icon)
            .trim()
            .trim_matches('"');
        let low = icon_path.to_lowercase();
        if low.ends_with(".exe") || low.ends_with(".dll") {
            if let Some(name) = win_file_name(icon_path) {
                let name_low = name.to_lowercase();
                if !profile.exe_names.contains(&name_low) {
                    profile.exe_names.push(name_low);
                }
            }
            if profile.install_root.is_none() {
                if let Some(parent) = win_parent(icon_path) {
                    if !is_unsafe_root(&parent) {
                        profile.install_root = Some(choose_install_root(&parent));
                    }
                }
            }
        }
    }

    if insp.is_dir && profile.install_root.is_none() && !is_unsafe_root(&insp.input_path) {
        profile.install_root = Some(insp.input_path.trim_end_matches(['\\', '/']).to_string());
    }

    let input_low = insp.input_path.to_lowercase();
    if insp.is_file
        && !input_low.ends_with(".lnk")
        && !input_low.ends_with(".url")
        && (input_low.ends_with(".exe")
            || input_low.ends_with(".sys")
            || input_low.ends_with(".dll"))
    {
        if !profile
            .exe_paths
            .iter()
            .any(|e| e.eq_ignore_ascii_case(&insp.input_path))
        {
            profile.exe_paths.push(insp.input_path.clone());
        }
        if let Some(name) = win_file_name(&insp.input_path) {
            let name_low = name.to_lowercase();
            if !profile.exe_names.contains(&name_low) {
                profile.exe_names.push(name_low);
            }
        }
        if profile.install_root.is_none() {
            let parent = insp
                .parent_dir
                .clone()
                .or_else(|| win_parent(&insp.input_path));
            if let Some(parent) = parent {
                if !is_unsafe_root(&parent) {
                    profile.install_root = Some(choose_install_root(&parent));
                }
            }
        }
    }

    if profile.display_name.is_empty() {
        if let Some(fname) = win_file_name(&insp.input_path) {
            profile.display_name = stem_of(fname).to_string();
        }
    }
}

fn finalize_profile(profile: &mut TargetProfile) {
    let mut corpus = String::new();
    if let Some(p) = &profile.product_name {
        corpus.push_str(p);
        corpus.push(' ');
    }
    corpus.push_str(&profile.display_name);
    corpus.push(' ');
    if let Some(c) = &profile.company_name {
        corpus.push_str(c);
        corpus.push(' ');
    }
    for name in &profile.exe_names {
        corpus.push_str(stem_of(name));
        corpus.push(' ');
    }
    if let Some(root) = &profile.install_root {
        if let Some(base) = win_file_name(root) {
            corpus.push_str(base);
            corpus.push(' ');
        }
    }
    for sp in &profile.seed_paths {
        if let Some(base) = win_file_name(sp) {
            corpus.push_str(stem_of(base));
            corpus.push(' ');
        }
    }
    for host in &profile.url_hosts {
        corpus.push_str(host);
        corpus.push(' ');
    }
    profile.tokens = tokens_from(&corpus);
    profile.exe_names.sort();
    profile.exe_names.dedup();
    if profile.display_name.trim().is_empty() {
        profile.display_name = "未知目标".to_string();
    } else {
        profile.display_name = profile.display_name.trim().to_string();
    }
}

type ProfileBuildOutput = (
    TargetProfile,
    Option<PathInspection>,
    Vec<TargetCandidate>,
    Vec<String>,
);

fn build_profile(
    adapter: &dyn SystemAdapter,
    snapshot: &SystemSnapshot,
    seed: &TargetSeed,
) -> Result<ProfileBuildOutput> {
    let mut profile = TargetProfile::default();
    let mut notes: Vec<String> = Vec::new();
    let mut inspection: Option<PathInspection> = None;

    match seed {
        TargetSeed::Path { path } | TargetSeed::Shortcut { path } => {
            let insp = adapter.inspect_path(path)?;
            if !insp.exists && insp.url.is_none() && insp.resolved_target.is_none() {
                anyhow::bail!("目标路径不存在或无法读取: {path}");
            }
            apply_inspection(&mut profile, &insp);
            inspection = Some(insp);
        }
        TargetSeed::Process {
            pid,
            name,
            executable_path,
        } => {
            if let Some(exe) = executable_path {
                let mut insp = adapter.inspect_path(exe).unwrap_or_default();
                if !insp.exists {
                    insp.exists = true;
                    insp.is_file = true;
                    insp.input_path = exe.clone();
                    insp.file_name = win_file_name(exe).map(|s| s.to_string());
                    insp.parent_dir = win_parent(exe);
                }
                apply_inspection(&mut profile, &insp);
                inspection = Some(insp);
            } else {
                profile.display_name = stem_of(name).to_string();
                profile.exe_names.push(name.to_lowercase());
            }
            if profile.display_name.is_empty() {
                profile.display_name = format!("{} (PID {})", name, pid);
            }
        }
        TargetSeed::InstalledApp {
            registry_key,
            display_name,
            install_location,
        } => {
            profile.display_name = display_name.clone();
            profile.installed_registry_keys.push(registry_key.clone());
            if let Some(loc) = install_location {
                if !loc.trim().is_empty() {
                    profile.install_root = Some(loc.trim_end_matches(['\\', '/']).to_string());
                    if let Ok(insp) = adapter.inspect_path(loc) {
                        if insp.exists {
                            apply_inspection(&mut profile, &insp);
                        }
                    }
                    if profile.display_name.is_empty() {
                        profile.display_name = display_name.clone();
                    }
                }
            }
        }
    }

    // Correlate with installed programs to enrich identity information.
    let mut best_app_idx: Option<usize> = None;
    let mut best_score = 0u16;
    for (idx, app) in snapshot.installed_apps.iter().enumerate() {
        let mut score = 0u16;
        if profile
            .installed_registry_keys
            .iter()
            .any(|k| k.eq_ignore_ascii_case(&app.registry_key))
        {
            score += 100;
        }
        if let (Some(root), Some(loc)) = (
            profile.install_root.as_deref(),
            app.install_location.as_deref(),
        ) {
            if !loc.trim().is_empty()
                && !is_unsafe_root(root)
                && (is_under(loc, root) || is_under(root, loc))
            {
                score += 80;
            }
        }
        if !profile.display_name.is_empty()
            && app.display_name.eq_ignore_ascii_case(&profile.display_name)
        {
            score += 60;
        }
        if let (Some(company), Some(publisher)) =
            (profile.company_name.as_deref(), app.publisher.as_deref())
        {
            if !company.is_empty() && publisher.to_lowercase().contains(&company.to_lowercase()) {
                score += 15;
            }
        }
        if score > best_score {
            best_score = score;
            best_app_idx = Some(idx);
        }
    }
    if let Some(app) = best_app_idx.and_then(|idx| snapshot.installed_apps.get(idx)) {
        if !profile
            .installed_registry_keys
            .iter()
            .any(|k| k.eq_ignore_ascii_case(&app.registry_key))
        {
            profile
                .installed_registry_keys
                .push(app.registry_key.clone());
        }
        if profile.install_root.is_none() {
            if let Some(loc) = &app.install_location {
                if !loc.trim().is_empty() {
                    profile.install_root = Some(loc.trim_end_matches(['\\', '/']).to_string());
                }
            }
        }
        if profile.display_name.is_empty() || best_score >= 80 {
            profile.display_name = app.display_name.clone();
            profile.product_name = Some(app.display_name.clone());
        }
        if profile.company_name.is_none() {
            profile.company_name = app.publisher.clone();
        }
    }

    finalize_profile(&mut profile);

    // Identity confidence and notes
    let mut conf = 25u8;
    let mut identity_evidence = Vec::new();
    if !profile.exe_paths.is_empty() {
        conf += 20;
        identity_evidence.push("识别到目标可执行文件路径".to_string());
    }
    if profile.install_root.is_some() && !profile.quick_only {
        conf += 15;
        identity_evidence.push(format!(
            "识别到安装目录: {}",
            profile.install_root.as_deref().unwrap_or("")
        ));
    }
    if !profile.installed_registry_keys.is_empty() {
        conf += 15;
        identity_evidence.push("匹配到已安装程序卸载项".to_string());
    }
    if profile.signer_subject.is_some() {
        conf += 15;
        identity_evidence.push("数字签名有效".to_string());
    }
    if !profile.url_hosts.is_empty() {
        conf += 10;
        identity_evidence.push(format!(
            "识别到推广 URL 域名: {}",
            profile.url_hosts.join(", ")
        ));
    }
    profile.identity_confidence = conf.min(100);
    profile.identity_evidence = identity_evidence;

    profile.quick_only = profile.install_root.is_none() && profile.exe_paths.is_empty();
    if profile.quick_only {
        notes.push(
            "未定位到程序本体，仅能处理快捷方式/推广入口；如需完整清理，请在快捷方式属性中确认目标位置。"
                .to_string(),
        );
    } else if is_unsafe_root(profile.install_root.as_deref().unwrap_or("")) {
        notes.push(
            "安装目录范围过大（如 Program Files / AppData 根目录），已限制为仅处理明确匹配项。"
                .to_string(),
        );
    }

    if profile.signer_subject.is_none() {
        let status = profile
            .signer_status
            .as_deref()
            .unwrap_or("未签名或无法读取");
        notes.push(format!(
            "未检测到有效 Authenticode 签名（状态: {status}）；目标可能为未签名/自签名软件，请核对识别结果后再确认清理。"
        ));
    }

    // Alternative installed-app candidates
    let mut alternatives = Vec::new();
    for app in &snapshot.installed_apps {
        if profile
            .installed_registry_keys
            .iter()
            .any(|k| k.eq_ignore_ascii_case(&app.registry_key))
        {
            continue;
        }
        if let (Some(root), Some(loc)) = (
            profile.install_root.as_deref(),
            app.install_location.as_deref(),
        ) {
            if !is_unsafe_root(root) && (is_under(loc, root) || is_under(root, loc)) {
                continue;
            }
        }
        let name_low = app.display_name.to_lowercase();
        let token_hit = profile
            .tokens
            .iter()
            .any(|t| t.chars().count() >= 4 && name_low.contains(t));
        let pub_hit = profile
            .company_name
            .as_deref()
            .map(|c| {
                !c.is_empty()
                    && app
                        .publisher
                        .as_deref()
                        .map(|p| p.to_lowercase().contains(&c.to_lowercase()))
                        .unwrap_or(false)
            })
            .unwrap_or(false);
        if token_hit || pub_hit {
            alternatives.push(TargetCandidate {
                label: app.display_name.clone(),
                detail: format!(
                    "{} · {} · {}",
                    app.publisher
                        .clone()
                        .unwrap_or_else(|| "未知发布者".to_string()),
                    app.install_location
                        .clone()
                        .unwrap_or_else(|| "位置未知".to_string()),
                    app.registry_key
                ),
            });
        }
    }

    Ok((profile, inspection, alternatives, notes))
}

// ---------------------------------------------------------------------------
// Finding collection
// ---------------------------------------------------------------------------

struct TargetFindingDraft {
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
}

fn push_finding(
    findings: &mut Vec<Finding>,
    seq: &mut usize,
    profile: &TargetProfile,
    draft: TargetFindingDraft,
) {
    let score: u8 = draft
        .evidence
        .iter()
        .map(|e| e.weight as u16)
        .sum::<u16>()
        .min(100) as u8;
    let confidence = if score >= 70 {
        Confidence::High
    } else if score >= 40 {
        Confidence::Medium
    } else {
        Confidence::Low
    };
    let protection_reason = if confidence == Confidence::Low {
        Some(crate::model::ProtectionReason::UncertainIdentity)
    } else {
        None
    };
    let removable = protection_reason.is_none();
    *seq += 1;
    let id = format!("target-{:04}", *seq);
    let fingerprint =
        Finding::compute_fingerprint(draft.kind, &draft.target, draft.signer.as_deref());
    findings.push(Finding {
        id,
        rule_pack_id: "generic-target".to_string(),
        product_id: profile.product_name.clone(),
        product_name: profile.display_name.clone(),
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

fn collect_target_findings(
    adapter: &dyn SystemAdapter,
    snapshot: &SystemSnapshot,
    profile: &TargetProfile,
    synthesize_root_dir: bool,
) -> Result<(Vec<Finding>, Vec<SourceCandidate>)> {
    let mut findings: Vec<Finding> = Vec::new();
    let mut source_candidates: Vec<SourceCandidate> = Vec::new();
    let mut seq = 0usize;
    let mut seen: HashSet<(ArtifactKind, String)> = HashSet::new();

    let root_low = profile
        .install_root
        .as_deref()
        .map(norm_path)
        .filter(|r| !r.is_empty() && !is_unsafe_root(r));
    let exe_names: Vec<String> = profile.exe_names.iter().map(|s| s.to_lowercase()).collect();
    let exe_paths: Vec<String> = profile.exe_paths.iter().map(|s| norm_path(s)).collect();
    let tokens: Vec<String> = profile
        .tokens
        .iter()
        .map(|s| s.to_lowercase())
        .filter(|t| t.chars().count() >= 3)
        .collect();
    let company_low = profile
        .company_name
        .as_deref()
        .map(|s| s.to_lowercase())
        .filter(|s| !s.is_empty());
    let signer_low = profile
        .signer_subject
        .as_deref()
        .map(|s| s.to_lowercase())
        .filter(|s| !s.is_empty());

    let path_in_scope = |path: &str| -> bool {
        root_low
            .as_ref()
            .map(|root| is_under(path, root))
            .unwrap_or(false)
    };
    let path_matches_exe = |path: &str| -> bool {
        let n = norm_path(path);
        exe_paths.iter().any(|e| e == &n)
    };
    let strong_text = |text: &str| -> bool {
        let low = text.to_lowercase().replace('/', "\\");
        // A shared filename or directory prefix is not proof of ownership.
        // Require the actual directory boundary or a complete executable path.
        root_low
            .as_ref()
            .is_some_and(|root| low.contains(&format!("{root}\\")))
            || exe_paths.iter().any(|exe| {
                !exe.is_empty()
                    && low.match_indices(exe).any(|(start, _)| {
                        let rest = &low[start + exe.len()..];
                        rest.is_empty() || rest.starts_with(['"', '\'', ' ', '\t', ','])
                    })
            })
    };
    let token_in = |text: &str| -> bool {
        let low = text.to_lowercase();
        tokens.iter().any(|t| low.contains(t.as_str()))
    };
    let signer_match = |signer: Option<&str>| -> bool {
        match (signer, signer_low.as_deref()) {
            (Some(s), Some(exp)) if !exp.is_empty() => {
                let s = s.to_lowercase();
                s.contains(exp) || exp.contains(&s)
            }
            _ => false,
        }
    };
    // 1. Installed apps
    for app in &snapshot.installed_apps {
        let mut ev = Vec::new();
        if profile
            .installed_registry_keys
            .iter()
            .any(|k| k.eq_ignore_ascii_case(&app.registry_key))
        {
            ev.push(Evidence {
                source: EvidenceSource::ProductNameMatch,
                detail: "匹配目标卸载注册表项".to_string(),
                weight: 70,
            });
        }
        if let (Some(root), Some(loc)) = (root_low.as_deref(), app.install_location.as_deref()) {
            if !loc.trim().is_empty() && is_under(loc, root) {
                ev.push(Evidence {
                    source: EvidenceSource::KnownInstallDirectory,
                    detail: format!("安装目录位于目标范围: {loc}"),
                    weight: 65,
                });
            }
        }
        if !profile.display_name.is_empty()
            && app
                .display_name
                .eq_ignore_ascii_case(profile.display_name.as_str())
        {
            ev.push(Evidence {
                source: EvidenceSource::ProductNameMatch,
                detail: format!("显示名称匹配: {}", app.display_name),
                weight: 45,
            });
        }
        if ev.is_empty() {
            continue;
        }
        let target = app.registry_key.clone();
        let upper = target.to_uppercase();
        let requires_admin = upper.starts_with("HKLM") || upper.starts_with("HKEY_LOCAL_MACHINE");
        let display = format!(
            "{} {}",
            app.display_name,
            app.display_version.as_deref().unwrap_or("")
        )
        .trim()
        .to_string();
        if seen.insert((ArtifactKind::InstalledApp, target.to_lowercase())) {
            push_finding(
                &mut findings,
                &mut seq,
                profile,
                TargetFindingDraft {
                    kind: ArtifactKind::InstalledApp,
                    target,
                    display_name: display,
                    uninstall_cmd: app.uninstall_string.clone(),
                    signer: app.publisher.clone(),
                    evidence: ev,
                    requires_admin,
                    likely_needs_safemode: false,
                    parent_folder: app.install_location.clone(),
                    extra: json!({
                        "install_location": app.install_location,
                        "version": app.display_version,
                        "install_date": app.install_date,
                        "source_candidate": false,
                    }),
                },
            );
        }
    }

    // 2. Processes
    for proc_rec in &snapshot.processes {
        let exe = proc_rec.executable_path.as_deref().unwrap_or("");
        let mut ev = Vec::new();
        if !exe.is_empty() && (path_in_scope(exe) || path_matches_exe(exe)) {
            ev.push(Evidence {
                source: EvidenceSource::ProductNameMatch,
                detail: format!("进程路径匹配目标: {exe}"),
                weight: 60,
            });
        } else if exe.is_empty()
            && exe_names
                .iter()
                .any(|n| n.eq_ignore_ascii_case(&proc_rec.name))
        {
            ev.push(Evidence {
                source: EvidenceSource::ProductNameMatch,
                detail: format!("进程名匹配目标: {}", proc_rec.name),
                weight: 25,
            });
        } else if exe_names
            .iter()
            .any(|n| n.eq_ignore_ascii_case(&proc_rec.name))
            && signer_match(proc_rec.signer.as_deref())
        {
            ev.push(Evidence {
                source: EvidenceSource::AuthenticodePublisher,
                detail: format!("进程名与签名匹配: {}", proc_rec.name),
                weight: 55,
            });
        }
        if ev.is_empty() {
            continue;
        }
        let target = if exe.is_empty() {
            format!("{}:{}", proc_rec.pid, proc_rec.name)
        } else {
            exe.to_string()
        };
        if seen.insert((ArtifactKind::Process, target.to_lowercase())) {
            push_finding(
                &mut findings,
                &mut seq,
                profile,
                TargetFindingDraft {
                    kind: ArtifactKind::Process,
                    target,
                    display_name: format!("{} (PID {})", proc_rec.name, proc_rec.pid),
                    uninstall_cmd: None,
                    signer: proc_rec.signer.clone(),
                    evidence: ev,
                    requires_admin: true,
                    likely_needs_safemode: false,
                    parent_folder: None,
                    extra: json!({
                        "pid": proc_rec.pid,
                        "parent_pid": proc_rec.parent_pid,
                        "command_line": proc_rec.command_line,
                    }),
                },
            );
        }
    }

    // 3. Services
    for svc in &snapshot.services {
        let path = svc.path_name.as_deref().unwrap_or("");
        let mut ev = Vec::new();
        if !path.is_empty() && (path_in_scope(path) || strong_text(path)) {
            ev.push(Evidence {
                source: EvidenceSource::KnownInstallDirectory,
                detail: format!("服务路径位于目标范围: {path}"),
                weight: 60,
            });
        }
        if (token_in(&svc.name) || token_in(&svc.display_name))
            && signer_match(svc.signer.as_deref())
        {
            ev.push(Evidence {
                source: EvidenceSource::AuthenticodePublisher,
                detail: format!("服务名称与签名匹配: {}", svc.name),
                weight: 55,
            });
        }
        if ev.is_empty() {
            continue;
        }
        let target = svc.name.clone();
        if seen.insert((ArtifactKind::Service, target.to_lowercase())) {
            push_finding(
                &mut findings,
                &mut seq,
                profile,
                TargetFindingDraft {
                    kind: ArtifactKind::Service,
                    target,
                    display_name: format!("{} ({})", svc.display_name, svc.name),
                    uninstall_cmd: None,
                    signer: svc.signer.clone(),
                    evidence: ev,
                    requires_admin: true,
                    likely_needs_safemode: true,
                    parent_folder: None,
                    extra: json!({
                        "state": svc.state,
                        "start_mode": svc.start_mode,
                        "path_name": svc.path_name,
                    }),
                },
            );
        }
    }

    // 4. Drivers
    for drv in &snapshot.drivers {
        let path = drv.path_name.as_deref().unwrap_or("");
        let name_low = drv.name.to_lowercase();
        let name_with_sys = format!("{name_low}.sys");
        let mut ev = Vec::new();
        if !path.is_empty() && path_in_scope(path) {
            ev.push(Evidence {
                source: EvidenceSource::KnownInstallDirectory,
                detail: format!("驱动路径位于目标范围: {path}"),
                weight: 60,
            });
        } else if exe_names
            .iter()
            .any(|n| n == &name_with_sys || n == &name_low)
        {
            ev.push(Evidence {
                source: EvidenceSource::ExactServiceOrDriverName,
                detail: format!("驱动文件名匹配目标: {}", drv.name),
                weight: 55,
            });
        }
        if token_in(&drv.name) && signer_match(drv.signer.as_deref()) {
            ev.push(Evidence {
                source: EvidenceSource::AuthenticodePublisher,
                detail: format!("驱动名称与签名匹配: {}", drv.name),
                weight: 55,
            });
        }
        if ev.is_empty() {
            continue;
        }
        let target = drv.name.clone();
        if seen.insert((ArtifactKind::Driver, target.to_lowercase())) {
            push_finding(
                &mut findings,
                &mut seq,
                profile,
                TargetFindingDraft {
                    kind: ArtifactKind::Driver,
                    target,
                    display_name: format!("{} ({})", drv.display_name, drv.name),
                    uninstall_cmd: None,
                    signer: drv.signer.clone(),
                    evidence: ev,
                    requires_admin: true,
                    likely_needs_safemode: true,
                    parent_folder: None,
                    extra: json!({
                        "state": drv.state,
                        "start_mode": drv.start_mode,
                        "path_name": drv.path_name,
                    }),
                },
            );
        }
    }

    // 5. Scheduled tasks
    for task in &snapshot.scheduled_tasks {
        let full_name = format!("{}{}", task.task_path, task.task_name);
        let action_text = task.actions.join(" ");
        let combined = format!(
            "{} {} {} {}",
            full_name,
            action_text,
            task.author.as_deref().unwrap_or(""),
            task.description.as_deref().unwrap_or("")
        );
        let mut ev = Vec::new();
        let strong = strong_text(&combined);
        if strong {
            ev.push(Evidence {
                source: EvidenceSource::TaskActionMatch,
                detail: format!("任务动作或名称引用目标: {}", action_text),
                weight: 55,
            });
        }
        if token_in(&combined) {
            ev.push(Evidence {
                source: EvidenceSource::ProductNameMatch,
                detail: format!("任务名称/动作包含目标标识: {}", task.task_name),
                weight: 25,
            });
        }
        if ev.is_empty() {
            continue;
        }
        let target = full_name.clone();
        if seen.insert((ArtifactKind::ScheduledTask, target.to_lowercase())) {
            push_finding(
                &mut findings,
                &mut seq,
                profile,
                TargetFindingDraft {
                    kind: ArtifactKind::ScheduledTask,
                    target,
                    display_name: full_name.clone(),
                    uninstall_cmd: None,
                    signer: task.author.clone(),
                    evidence: ev,
                    requires_admin: true,
                    likely_needs_safemode: false,
                    parent_folder: None,
                    extra: json!({
                        "state": task.state,
                        "actions": task.actions,
                        "source_candidate": false,
                    }),
                },
            );
        }
        let lower_combined = combined.to_lowercase();
        if strong
            && (lower_combined.contains("updat")
                || lower_combined.contains("reinstall")
                || lower_combined.contains("install")
                || lower_combined.contains("setup"))
        {
            source_candidates.push(SourceCandidate {
                kind: "update_task".to_string(),
                target: full_name,
                reason: "计划任务引用目标更新器/安装器，可能在清理后重建快捷方式或重新安装"
                    .to_string(),
                confidence: 70,
                in_standard_plan: true,
            });
        }
    }

    // 6. Run keys
    for rk in &snapshot.run_keys {
        let combined = format!("{} {}", rk.value_name, rk.value_data);
        let mut ev = Vec::new();
        if strong_text(&combined) {
            ev.push(Evidence {
                source: EvidenceSource::RunValueMatch,
                detail: format!("开机自启项指向目标: {}", rk.value_data),
                weight: 55,
            });
        }
        if token_in(&combined) {
            ev.push(Evidence {
                source: EvidenceSource::ProductNameMatch,
                detail: format!("自启项名称/数据包含目标标识: {}", rk.value_name),
                weight: 25,
            });
        }
        if ev.is_empty() {
            continue;
        }
        let target = format!("{}\\{}", rk.hive_key, rk.value_name);
        let upper = rk.hive_key.to_uppercase();
        if seen.insert((ArtifactKind::RunKey, target.to_lowercase())) {
            push_finding(
                &mut findings,
                &mut seq,
                profile,
                TargetFindingDraft {
                    kind: ArtifactKind::RunKey,
                    target,
                    display_name: rk.value_name.clone(),
                    uninstall_cmd: None,
                    signer: None,
                    evidence: ev,
                    requires_admin: upper.starts_with("HKLM")
                        || upper.starts_with("HKEY_LOCAL_MACHINE"),
                    likely_needs_safemode: false,
                    parent_folder: None,
                    extra: json!({ "value_data": rk.value_data }),
                },
            );
        }
    }

    // 7. Startup folder files
    for sf in &snapshot.startup_files {
        let combined = format!(
            "{} {} {}",
            sf.path,
            sf.target_path.as_deref().unwrap_or(""),
            sf.arguments.as_deref().unwrap_or("")
        );
        let mut ev = Vec::new();
        if strong_text(&combined) {
            ev.push(Evidence {
                source: EvidenceSource::ShortcutTargetMatch,
                detail: format!("启动项指向目标: {}", sf.path),
                weight: 55,
            });
        }
        if token_in(&combined) {
            ev.push(Evidence {
                source: EvidenceSource::ProductNameMatch,
                detail: format!("启动项名称包含目标标识: {}", sf.path),
                weight: 25,
            });
        }
        if signer_match(sf.signer.as_deref()) {
            ev.push(Evidence {
                source: EvidenceSource::AuthenticodePublisher,
                detail: "启动项目标签名匹配".to_string(),
                weight: 20,
            });
        }
        if ev.is_empty() {
            continue;
        }
        let target = sf.path.clone();
        if seen.insert((ArtifactKind::StartupFile, target.to_lowercase())) {
            push_finding(
                &mut findings,
                &mut seq,
                profile,
                TargetFindingDraft {
                    kind: ArtifactKind::StartupFile,
                    target,
                    display_name: sf.path.clone(),
                    uninstall_cmd: None,
                    signer: sf.signer.clone(),
                    evidence: ev,
                    requires_admin: sf.path.to_lowercase().contains("\\programdata\\"),
                    likely_needs_safemode: false,
                    parent_folder: None,
                    extra: json!({
                        "target_path": sf.target_path,
                        "arguments": sf.arguments,
                    }),
                },
            );
        }
    }

    // 8. WMI subscriptions
    for wmi in &snapshot.wmi_subscriptions {
        let combined = format!(
            "{} {} {} {}",
            wmi.name, wmi.filter_query, wmi.consumer_name, wmi.consumer_command
        );
        let mut ev = Vec::new();
        let strong = strong_text(&combined);
        if strong {
            ev.push(Evidence {
                source: EvidenceSource::WmiActionMatch,
                detail: format!("WMI Consumer 命令引用目标: {}", wmi.consumer_command),
                weight: 70,
            });
        } else if token_in(&combined) {
            ev.push(Evidence {
                source: EvidenceSource::WmiActionMatch,
                detail: format!("WMI 订阅名称/命令包含目标标识: {}", wmi.consumer_command),
                weight: 45,
            });
        }
        if ev.is_empty() {
            continue;
        }
        let target = wmi.name.clone();
        if seen.insert((ArtifactKind::WmiSubscription, target.to_lowercase())) {
            push_finding(
                &mut findings,
                &mut seq,
                profile,
                TargetFindingDraft {
                    kind: ArtifactKind::WmiSubscription,
                    target,
                    display_name: format!("{} -> {}", wmi.name, wmi.consumer_command),
                    uninstall_cmd: None,
                    signer: None,
                    evidence: ev,
                    requires_admin: true,
                    likely_needs_safemode: false,
                    parent_folder: None,
                    extra: json!({
                        "filter_query": wmi.filter_query,
                        "consumer_name": wmi.consumer_name,
                        "consumer_command": wmi.consumer_command,
                        "source_candidate": strong,
                    }),
                },
            );
        }
        if strong {
            source_candidates.push(SourceCandidate {
                kind: "wmi_resurrection".to_string(),
                target: wmi.name.clone(),
                reason: format!("WMI 永久订阅可能在后台重建目标: {}", wmi.consumer_command),
                confidence: 75,
                in_standard_plan: true,
            });
        }
    }

    // 9. COM / Shell extensions
    for com in &snapshot.com_extensions {
        let binary = com.binary_path.as_deref().unwrap_or("");
        let mut ev = Vec::new();
        if !binary.is_empty() && (path_in_scope(binary) || strong_text(binary)) {
            ev.push(Evidence {
                source: EvidenceSource::ComExtensionMatch,
                detail: format!("COM/Shell 扩展模块位于目标范围: {binary}"),
                weight: 60,
            });
        }
        if token_in(&com.name) {
            ev.push(Evidence {
                source: EvidenceSource::ComExtensionMatch,
                detail: format!("扩展名称包含目标标识: {}", com.name),
                weight: 45,
            });
        }
        if signer_match(com.signer.as_deref()) {
            ev.push(Evidence {
                source: EvidenceSource::AuthenticodePublisher,
                detail: "扩展模块签名匹配".to_string(),
                weight: 15,
            });
        }
        if ev.is_empty() {
            continue;
        }
        let target = com.clsid_or_key.clone();
        if seen.insert((ArtifactKind::ComOrShellExtension, target.to_lowercase())) {
            push_finding(
                &mut findings,
                &mut seq,
                profile,
                TargetFindingDraft {
                    kind: ArtifactKind::ComOrShellExtension,
                    target,
                    display_name: com.name.clone(),
                    uninstall_cmd: None,
                    signer: com.signer.clone(),
                    evidence: ev,
                    requires_admin: com.clsid_or_key.to_uppercase().starts_with("HKLM"),
                    likely_needs_safemode: false,
                    parent_folder: None,
                    extra: json!({ "binary_path": com.binary_path }),
                },
            );
        }
    }

    // 10. Shortcuts
    for sc in &snapshot.shortcuts {
        let target = sc.target_path.as_deref().unwrap_or("");
        let args = sc.arguments.as_deref().unwrap_or("");
        let combined = format!("{} {} {}", sc.path, target, args);
        let mut ev = Vec::new();
        if profile
            .seed_paths
            .iter()
            .any(|p| p.eq_ignore_ascii_case(&sc.path))
        {
            ev.push(Evidence {
                source: EvidenceSource::ShortcutTargetMatch,
                detail: "用户指定的快捷方式入口".to_string(),
                weight: 80,
            });
        }
        let target_url = target.starts_with("http://") || target.starts_with("https://");
        if target_url {
            if let Some(host) = url_host(target) {
                if profile
                    .url_hosts
                    .iter()
                    .any(|h| h.eq_ignore_ascii_case(&host))
                {
                    ev.push(Evidence {
                        source: EvidenceSource::ShortcutAdUrlMatch,
                        detail: format!("快捷方式命中目标 URL 域名: {host}"),
                        weight: 70,
                    });
                }
            }
            if profile
                .url_patterns
                .iter()
                .any(|u| target.to_lowercase().starts_with(u))
            {
                ev.push(Evidence {
                    source: EvidenceSource::ShortcutAdUrlMatch,
                    detail: format!("快捷方式 URL 匹配目标: {target}"),
                    weight: 65,
                });
            }
        } else if !target.is_empty()
            && (path_in_scope(target) || path_matches_exe(target) || strong_text(target))
        {
            ev.push(Evidence {
                source: EvidenceSource::ShortcutTargetMatch,
                detail: format!("快捷方式指向目标程序: {target}"),
                weight: 65,
            });
        }
        if let Some(icon) = &sc.icon_location {
            let icon_path = icon.split(',').next().unwrap_or(icon);
            if !icon_path.is_empty() && (path_in_scope(icon_path) || strong_text(icon_path)) {
                ev.push(Evidence {
                    source: EvidenceSource::ShortcutTargetMatch,
                    detail: format!("快捷方式图标位于目标目录: {icon_path}"),
                    weight: 55,
                });
            }
        }
        if token_in(&combined) {
            ev.push(Evidence {
                source: EvidenceSource::ShortcutTargetMatch,
                detail: "快捷方式名称/目标包含目标标识".to_string(),
                weight: 35,
            });
        }
        if signer_match(sc.signer.as_deref()) {
            ev.push(Evidence {
                source: EvidenceSource::AuthenticodePublisher,
                detail: "快捷方式目标签名匹配".to_string(),
                weight: 20,
            });
        }
        if ev.is_empty() {
            continue;
        }
        let target_key = sc.path.clone();
        if seen.insert((ArtifactKind::Shortcut, target_key.to_lowercase())) {
            push_finding(
                &mut findings,
                &mut seq,
                profile,
                TargetFindingDraft {
                    kind: ArtifactKind::Shortcut,
                    target: target_key,
                    display_name: win_file_name(&sc.path).unwrap_or(&sc.path).to_string(),
                    uninstall_cmd: None,
                    signer: sc.signer.clone(),
                    evidence: ev,
                    requires_admin: sc.is_public_desktop,
                    likely_needs_safemode: false,
                    parent_folder: None,
                    extra: json!({
                        "target_path": sc.target_path,
                        "arguments": sc.arguments,
                        "created_at": sc.created_at,
                        "is_public_desktop": sc.is_public_desktop,
                    }),
                },
            );
        }
    }

    // 11. Program directories
    let mut directory_targets: Vec<String> = Vec::new();
    for dir in &snapshot.directories {
        let matches = path_in_scope(&dir.path)
            || profile
                .install_root
                .as_deref()
                .map(|r| dir.path.eq_ignore_ascii_case(r))
                .unwrap_or(false);
        if !matches {
            continue;
        }
        let mut ev = vec![Evidence {
            source: EvidenceSource::KnownInstallDirectory,
            detail: format!("目标安装目录: {}", dir.path),
            weight: 60,
        }];
        if signer_match(dir.sample_signer.as_deref()) {
            ev.push(Evidence {
                source: EvidenceSource::AuthenticodePublisher,
                detail: "目录样本签名匹配".to_string(),
                weight: 15,
            });
        }
        let target = dir.path.clone();
        if seen.insert((ArtifactKind::ProgramDirectory, target.to_lowercase())) {
            directory_targets.push(target.clone());
            let low = target.to_lowercase();
            let has_uninstaller = dir.has_uninstaller
                || snapshot.installed_apps.iter().any(|a| {
                    a.install_location
                        .as_deref()
                        .map(|l| is_under(&target, l) || l.eq_ignore_ascii_case(&target))
                        .unwrap_or(false)
                        && a.uninstall_string.is_some()
                });
            push_finding(
                &mut findings,
                &mut seq,
                profile,
                TargetFindingDraft {
                    kind: ArtifactKind::ProgramDirectory,
                    target,
                    display_name: dir.path.clone(),
                    uninstall_cmd: None,
                    signer: dir.sample_signer.clone(),
                    evidence: ev,
                    requires_admin: low.contains("\\program files")
                        || low.contains("\\programdata"),
                    likely_needs_safemode: false,
                    parent_folder: None,
                    extra: json!({
                        "size_bytes": dir.size_bytes,
                        "has_uninstaller": has_uninstaller,
                    }),
                },
            );
        }
    }
    if synthesize_root_dir {
        if let Some(root) = root_low.as_deref() {
            if !directory_targets.iter().any(|d| norm_path(d) == root) {
                let target = profile.install_root.clone().unwrap_or_default();
                if !target.is_empty()
                    && seen.insert((ArtifactKind::ProgramDirectory, target.to_lowercase()))
                {
                    let has_uninstaller = snapshot.installed_apps.iter().any(|a| {
                        a.install_location
                            .as_deref()
                            .map(|l| is_under(l, root) || is_under(root, l))
                            .unwrap_or(false)
                            && a.uninstall_string.is_some()
                    });
                    let low = target.to_lowercase();
                    push_finding(
                        &mut findings,
                        &mut seq,
                        profile,
                        TargetFindingDraft {
                            kind: ArtifactKind::ProgramDirectory,
                            target: target.clone(),
                            display_name: target,
                            uninstall_cmd: None,
                            signer: None,
                            evidence: vec![Evidence {
                                source: EvidenceSource::KnownInstallDirectory,
                                detail: "目标安装目录".to_string(),
                                weight: 60,
                            }],
                            requires_admin: low.contains("\\program files")
                                || low.contains("\\programdata"),
                            likely_needs_safemode: false,
                            parent_folder: None,
                            extra: json!({
                                "size_bytes": null,
                                "has_uninstaller": has_uninstaller,
                            }),
                        },
                    );
                }
            }
        }
    }

    // 12. Cached installers (source candidates)
    let hints = SearchHints {
        tokens: profile.tokens.clone(),
        install_root: profile.install_root.clone(),
        signer_subject: profile.signer_subject.clone(),
        signer_thumbprint: profile.signer_thumbprint.clone(),
    };
    let mut cache_candidates: Vec<CacheInstallerRecord> = adapter
        .find_installer_candidates(&hints)
        .unwrap_or_default();
    for c in &snapshot.cache_installers {
        if !cache_candidates
            .iter()
            .any(|x| x.path.eq_ignore_ascii_case(&c.path))
        {
            cache_candidates.push(c.clone());
        }
    }
    for c in &cache_candidates {
        let name_low = c.filename.to_lowercase();
        let token_hit = tokens.iter().any(|t| name_low.contains(t.as_str()));
        let signer_hit = signer_match(c.signer.as_deref());
        if !token_hit && !signer_hit {
            continue;
        }
        let mut ev = Vec::new();
        if token_hit {
            ev.push(Evidence {
                source: EvidenceSource::CacheInstallerFilename,
                detail: format!("缓存安装包文件名匹配目标标识: {}", c.filename),
                weight: 55,
            });
        }
        if signer_hit {
            ev.push(Evidence {
                source: EvidenceSource::AuthenticodePublisher,
                detail: "缓存安装包签名匹配目标".to_string(),
                weight: 60,
            });
        }
        let target = c.path.clone();
        if seen.insert((ArtifactKind::CacheInstaller, target.to_lowercase())) {
            push_finding(
                &mut findings,
                &mut seq,
                profile,
                TargetFindingDraft {
                    kind: ArtifactKind::CacheInstaller,
                    target: target.clone(),
                    display_name: c.filename.clone(),
                    uninstall_cmd: None,
                    signer: c.signer.clone(),
                    evidence: ev,
                    requires_admin: c.path.to_lowercase().contains("\\programdata\\"),
                    likely_needs_safemode: false,
                    parent_folder: None,
                    extra: json!({
                        "size_bytes": c.size_bytes,
                        "source_candidate": true,
                    }),
                },
            );
            source_candidates.push(SourceCandidate {
                kind: "cache_installer".to_string(),
                target: c.path.clone(),
                reason: format!("疑似安装源/缓存安装包（{}）", c.filename),
                confidence: if token_hit { 70 } else { 55 },
                in_standard_plan: true,
            });
        }
    }

    // 13. Registry leftovers
    let mut reg_leftovers = adapter.find_registry_leftovers(&hints).unwrap_or_default();
    for r in &snapshot.registry_leftovers {
        let key_low = r.key_path.to_lowercase();
        if tokens.iter().any(|t| key_low.contains(t.as_str()))
            && !reg_leftovers
                .iter()
                .any(|x| x.key_path.eq_ignore_ascii_case(&r.key_path))
        {
            reg_leftovers.push(r.clone());
        }
    }
    for reg in &reg_leftovers {
        let key_low = reg.key_path.to_lowercase();
        if !tokens.iter().any(|t| key_low.contains(t.as_str())) {
            continue;
        }
        let target = reg.key_path.clone();
        let upper = target.to_uppercase();
        if seen.insert((ArtifactKind::RegistryLeftover, target.to_lowercase())) {
            push_finding(
                &mut findings,
                &mut seq,
                profile,
                TargetFindingDraft {
                    kind: ArtifactKind::RegistryLeftover,
                    target,
                    display_name: reg.key_path.clone(),
                    uninstall_cmd: None,
                    signer: None,
                    evidence: vec![Evidence {
                        source: EvidenceSource::ProductNameMatch,
                        detail: format!("注册表键名包含目标标识: {}", reg.key_path),
                        weight: 45,
                    }],
                    requires_admin: upper.starts_with("HKLM")
                        || upper.starts_with("HKEY_LOCAL_MACHINE"),
                    likely_needs_safemode: false,
                    parent_folder: None,
                    extra: json!({ "values": reg.value_summary }),
                },
            );
        }
    }

    // 14. Same-publisher peers: only show as source hints, never auto-clean.
    if let Some(company) = company_low.as_deref() {
        if company.chars().count() >= 3 {
            for app in &snapshot.installed_apps {
                if profile
                    .installed_registry_keys
                    .iter()
                    .any(|k| k.eq_ignore_ascii_case(&app.registry_key))
                {
                    continue;
                }
                if let (Some(root), Some(loc)) =
                    (root_low.as_deref(), app.install_location.as_deref())
                {
                    if !loc.trim().is_empty() && (is_under(loc, root) || is_under(root, loc)) {
                        continue;
                    }
                }
                let publisher = app.publisher.as_deref().unwrap_or("").to_lowercase();
                if !publisher.is_empty()
                    && publisher.contains(company)
                    && !source_candidates
                        .iter()
                        .any(|c| c.target.eq_ignore_ascii_case(&app.display_name))
                {
                    source_candidates.push(SourceCandidate {
                        kind: "same_publisher_app".to_string(),
                        target: app.display_name.clone(),
                        reason: format!(
                            "同发布者软件（{}），安装目录独立，默认不清理；如怀疑是捆绑源头可单独分析该程序",
                            app.install_location
                                .clone()
                                .unwrap_or_else(|| "位置未知".to_string())
                        ),
                        confidence: 40,
                        in_standard_plan: false,
                    });
                }
            }
        }
    }

    Ok((findings, source_candidates))
}

fn build_scan_report(
    snapshot: &SystemSnapshot,
    findings: Vec<Finding>,
    warnings: Vec<String>,
) -> ScanReport {
    let mut report = ScanReport {
        report_id: Uuid::new_v4().to_string(),
        schema_version: "1.0".to_string(),
        created_at: Utc::now(),
        hostname: snapshot.hostname.clone(),
        is_admin: snapshot.is_admin,
        is_safemode: snapshot.is_safemode,
        rule_packs: vec!["generic-target".to_string()],
        findings,
        warnings: warnings
            .into_iter()
            .map(|message| ScanWarning {
                layer: "collector".to_string(),
                message,
            })
            .collect(),
        report_hash: String::new(),
    };
    report.seal_hash();
    report
}

/// Analyze an arbitrary user-provided target seed and derive a cleanup report.
pub fn analyze_target(adapter: &dyn SystemAdapter, seed: TargetSeed) -> Result<TargetAnalysis> {
    let (snapshot, raw_warnings) = adapter.collect_snapshot()?;
    analyze_snapshot(adapter, &snapshot, seed, raw_warnings)
}

/// Share a single read-only inventory across multiple targets in one preview.
pub fn analyze_snapshot(
    adapter: &dyn SystemAdapter,
    snapshot: &SystemSnapshot,
    seed: TargetSeed,
    raw_warnings: Vec<String>,
) -> Result<TargetAnalysis> {
    let (profile, inspection, alternatives, notes) = build_profile(adapter, snapshot, &seed)?;

    let synthesize_root_dir = profile
        .install_root
        .as_deref()
        .map(|root| {
            if is_unsafe_root(root) {
                false
            } else if let Some(insp) = &inspection {
                insp.exists
                    || insp.is_dir
                    || insp.resolved_target.is_some()
                    || !profile.installed_registry_keys.is_empty()
            } else {
                true
            }
        })
        .unwrap_or(false);

    let (findings, source_candidates) =
        collect_target_findings(adapter, snapshot, &profile, synthesize_root_dir)?;
    let report = build_scan_report(snapshot, findings, raw_warnings);

    Ok(TargetAnalysis {
        analysis_id: Uuid::new_v4().to_string(),
        created_at: Utc::now(),
        seed,
        profile: profile.clone(),
        report,
        source_candidates,
        alternatives,
        notes,
        quick_shortcut_only: profile.quick_only,
    })
}

/// Re-run generic matching for a stored profile (used by verify after cleanup).
pub fn scan_target(adapter: &dyn SystemAdapter, profile: &TargetProfile) -> Result<ScanReport> {
    let (snapshot, raw_warnings) = adapter.collect_snapshot()?;
    let root_exists = match profile.install_root.as_deref() {
        Some(root) if !is_unsafe_root(root) => adapter
            .inspect_path(root)
            .map(|i| i.exists && i.is_dir)
            .unwrap_or(false),
        _ => false,
    };
    let (findings, _sources) = collect_target_findings(adapter, &snapshot, profile, root_exists)?;
    Ok(build_scan_report(&snapshot, findings, raw_warnings))
}

/// Select default finding IDs for the chosen cleanup strength.
pub fn default_selection_for_strength(report: &ScanReport, strength: PlanStrength) -> Vec<String> {
    report
        .findings
        .iter()
        .filter(|f| f.removable)
        .filter(|f| match strength {
            PlanStrength::Conservative => matches!(
                f.kind,
                ArtifactKind::InstalledApp
                    | ArtifactKind::Shortcut
                    | ArtifactKind::RunKey
                    | ArtifactKind::StartupFile
            ),
            PlanStrength::Standard => {
                f.kind != ArtifactKind::RegistryLeftover
                    && (f.kind != ArtifactKind::CacheInstaller
                        || f.extra
                            .get("source_candidate")
                            .and_then(|v| v.as_bool())
                            .unwrap_or(false))
            }
            PlanStrength::Thorough => true,
        })
        .map(|f| f.id.clone())
        .collect()
}

/// Mark forensic events that look related to the target profile as suspicious.
pub fn classify_target_events(events: &mut [ForensicEvent], profile: &TargetProfile) {
    let root_low = profile
        .install_root
        .as_deref()
        .map(norm_path)
        .filter(|r| !r.is_empty() && !is_unsafe_root(r));
    let exe_names: Vec<String> = profile.exe_names.iter().map(|s| s.to_lowercase()).collect();
    let tokens: Vec<String> = profile
        .tokens
        .iter()
        .map(|s| s.to_lowercase())
        .filter(|t| t.chars().count() >= 4)
        .collect();
    let signer_low = profile.signer_subject.as_deref().map(|s| s.to_lowercase());

    for ev in events {
        let combined = format!(
            "{} {} {} {}",
            ev.path_or_name,
            ev.detail,
            ev.actor_name.as_deref().unwrap_or(""),
            ev.actor_cmdline.as_deref().unwrap_or("")
        );
        let low = combined.to_lowercase().replace('/', "\\");
        let mut hit = false;
        if let Some(root) = &root_low {
            if low.contains(root.as_str()) {
                hit = true;
            }
        }
        if exe_names
            .iter()
            .any(|n| !n.is_empty() && low.contains(n.as_str()))
        {
            hit = true;
        }
        if profile
            .url_hosts
            .iter()
            .any(|h| low.contains(&h.to_lowercase()))
        {
            hit = true;
        }
        if tokens.iter().any(|t| low.contains(t.as_str())) {
            hit = true;
        }
        if let (Some(exp), Some(actual)) = (signer_low.as_deref(), ev.actor_signer.as_deref()) {
            let actual = actual.to_lowercase();
            if !exp.is_empty() && (actual.contains(exp) || exp.contains(&actual)) {
                hit = true;
            }
        }
        if hit {
            ev.suspicious_match = true;
        }
    }
}

/// Convenience helper used by GUI/Tauri layers that only need rule pack IDs.
pub fn target_rule_pack_stub(profile: &TargetProfile) -> RulePack {
    RulePack {
        meta: crate::rules::RuleMeta {
            id: "generic-target".to_string(),
            name: profile.display_name.clone(),
            version: "0.1.0".to_string(),
            description: "Generic target analysis profile".to_string(),
            homepage: None,
        },
        publishers: crate::rules::PublisherRules {
            patterns: profile.signer_subject.clone().into_iter().collect(),
            exclude_patterns: Vec::new(),
            blocked_thumbprints: Vec::new(),
        },
        products: Vec::new(),
        persistence: crate::rules::PersistenceRules {
            services: Vec::new(),
            drivers: Vec::new(),
            task_patterns: Vec::new(),
            run_value_patterns: Vec::new(),
            wmi_patterns: Vec::new(),
            com_extension_patterns: Vec::new(),
            directory_prefixes: Vec::new(),
            global_excludes: Vec::new(),
            shortcut_ad_patterns: Vec::new(),
            cache_installer_regexes: Vec::new(),
        },
    }
}
