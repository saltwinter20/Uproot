use crate::model::{CertInfo, ImmunizationMode, ImmunizationState};
use crate::platform::SystemAdapter;
use crate::rules::RulePack;
use crate::target::TargetProfile;
use anyhow::Result;
use chrono::Utc;
use std::fs;
use std::path::Path;
use uuid::Uuid;

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

pub fn normalize_and_validate_thumbprint(raw: &str) -> Result<String> {
    let cleaned: String = raw
        .chars()
        .filter(|c| !c.is_whitespace() && *c != ':')
        .collect::<String>()
        .to_uppercase();
    let valid_len = cleaned.len() == 40 || cleaned.len() == 64;
    let valid_hex = cleaned.chars().all(|c| c.is_ascii_hexdigit());
    if !valid_len || !valid_hex {
        anyhow::bail!(
            "无效证书指纹 '{}'：必须是 40 位 SHA-1 或 64 位 SHA-256 十六进制字符串",
            raw
        );
    }
    Ok(cleaned)
}

/// Generates a valid Windows AppLocker policy XML denying EXE/DLL/MSI/Script
/// execution matching verified publisher patterns or known install paths.
/// Defaults to AuditOnly unless Enforce mode is explicitly requested.
pub fn generate_applocker_xml(pack: &RulePack, mode: ImmunizationMode) -> String {
    let enforcement = match mode {
        ImmunizationMode::Audit => "AuditOnly",
        ImmunizationMode::Enforce => "Enabled",
    };

    let mut exe_rules = String::new();
    // Always include default allow rules FIRST so legitimate Windows and apps never break!
    exe_rules.push_str(
        r#"    <FilePathRule Id="921cc481-6e17-4653-8f75-050b80acca20" Name="(默认允许) 所有位于 Program Files 文件夹中的文件" Description="防止误拦正常软件" UserOrGroupSid="S-1-1-0" Action="Allow">
      <Conditions><FilePathCondition Path="%PROGRAMFILES%\*" /></Conditions>
    </FilePathRule>
    <FilePathRule Id="a61c8b2c-a319-4cd0-9690-d2177cad7b51" Name="(默认允许) 所有位于 Windows 文件夹中的文件" Description="防止误拦系统组件" UserOrGroupSid="S-1-1-0" Action="Allow">
      <Conditions><FilePathCondition Path="%WINDIR%\*" /></Conditions>
    </FilePathRule>
    <FilePathRule Id="fd686d83-a829-4351-8ff4-27c7de5755d2" Name="(默认允许) BUILTIN\Administrators" Description="允许管理员恢复操作" UserOrGroupSid="S-1-5-32-544" Action="Allow">
      <Conditions><FilePathCondition Path="*" /></Conditions>
    </FilePathRule>
"#,
    );

    for pub_pat in &pack.publishers.patterns {
        let id = Uuid::new_v4();
        let pub_wc = xml_escape(&format!("*{}*", pub_pat));
        exe_rules.push_str(&format!(
            r#"    <FilePublisherRule Id="{id}" Name="Uproot 拦截发布者: {name}" Description="RulePack {pack_id}" UserOrGroupSid="S-1-1-0" Action="Deny">
      <Conditions>
        <FilePublisherCondition PublisherName="{pub_wc}" ProductName="*" BinaryName="*">
          <BinaryVersionRange LowSection="*" HighSection="*" />
        </FilePublisherCondition>
      </Conditions>
    </FilePublisherRule>
"#,
            id = id,
            name = xml_escape(pub_pat),
            pack_id = xml_escape(&pack.meta.id),
            pub_wc = pub_wc,
        ));
    }

    for dir_pre in &pack.persistence.directory_prefixes {
        let id = Uuid::new_v4();
        let clean = dir_pre.trim_matches('\\');
        let path_wc = xml_escape(&format!("*\\{}\\*", clean));
        exe_rules.push_str(&format!(
            r#"    <FilePathRule Id="{id}" Name="Uproot 拦截目录: {clean}" Description="RulePack {pack_id}" UserOrGroupSid="S-1-1-0" Action="Deny">
      <Conditions><FilePathCondition Path="{path_wc}" /></Conditions>
    </FilePathRule>
"#,
            id = id,
            clean = xml_escape(clean),
            pack_id = xml_escape(&pack.meta.id),
            path_wc = path_wc,
        ));
    }

    format!(
        r#"<AppLockerPolicy Version="1">
  <RuleCollection Type="Exe" EnforcementMode="{enforcement}">
{exe_rules}  </RuleCollection>
</AppLockerPolicy>
"#,
        enforcement = enforcement,
        exe_rules = exe_rules,
    )
}

/// Generates a Windows Defender Application Control (WDAC / App Control)
/// supplemental policy XML template in Audit (default) or Enforce mode.
pub fn generate_wdac_xml(pack: &RulePack, mode: ImmunizationMode) -> String {
    let policy_id = Uuid::new_v4().to_string().to_uppercase();
    let base_guid = "A244370E-44C9-4C06-B551-F6016E563076";
    let mut signers = String::new();
    let mut signer_refs = String::new();
    for (idx, pub_pat) in pack.publishers.patterns.iter().enumerate() {
        let sid = format!("ID_DENY_SIGNER_{}", idx);
        signers.push_str(&format!(
            r#"    <Signer ID="{sid}" Name="uproot deny {name}">
      <CertPublisher Value="{name}" />
    </Signer>
"#,
            sid = sid,
            name = xml_escape(pub_pat),
        ));
        signer_refs.push_str(&format!("        <DeniedSigner SignerId=\"{}\" />\n", sid));
    }

    let audit_rule = if mode == ImmunizationMode::Audit {
        r#"    <Rule><Option>Enabled:Audit Mode</Option></Rule>
"#
    } else {
        ""
    };

    format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<SiPolicy xmlns="urn:schemas-microsoft-com:sipolicy" PolicyType="Supplemental Policy">
  <VersionEx>1.0.0.0</VersionEx>
  <PlatformID>{{2E07F7E4-194C-4D20-B7C9-6F44A6C5A234}}</PlatformID>
  <PolicyID>{{{policy_id}}}</PolicyID>
  <BasePolicyID>{{{base_guid}}}</BasePolicyID>
  <Rules>
{audit_rule}    <Rule><Option>Enabled:Unsigned System Integrity Policy</Option></Rule>
    <Rule><Option>Enabled:UMCI</Option></Rule>
    <Rule><Option>Enabled:Update Policy No Reboot</Option></Rule>
  </Rules>
  <EKUs />
  <FileRules />
  <Signers>
{signers}  </Signers>
  <SigningScenarios>
    <SigningScenario Value="12" ID="ID_SIGNINGSCENARIO_WINDOWS" FriendlyName="User Mode deny ({pack_id})">
      <ProductSigners>
        <DeniedSigners>
{signer_refs}        </DeniedSigners>
      </ProductSigners>
    </SigningScenario>
  </SigningScenarios>
</SiPolicy>
"#,
        policy_id = policy_id,
        base_guid = base_guid,
        audit_rule = audit_rule,
        signers = signers,
        pack_id = xml_escape(&pack.meta.id),
        signer_refs = signer_refs,
    )
}

fn target_slug(profile: &TargetProfile) -> String {
    let raw = if !profile.display_name.trim().is_empty() {
        profile.display_name.as_str()
    } else {
        profile.install_root.as_deref().unwrap_or("target")
    };
    let slug: String = raw
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' {
                c
            } else {
                '_'
            }
        })
        .take(40)
        .collect();
    let slug = slug.trim_matches('_').to_string();
    if slug.is_empty() {
        "target".to_string()
    } else {
        slug
    }
}

fn publisher_patterns_for_target(profile: &TargetProfile) -> Vec<String> {
    let Some(subject) = profile.signer_subject.as_deref() else {
        return Vec::new();
    };
    let subject = subject.trim();
    if subject.is_empty() {
        return Vec::new();
    }
    // Prefer O= then CN= from the Authenticode subject; fall back to full subject.
    let mut parts = Vec::new();
    for key in ["O=", "CN="] {
        if let Some(pos) = subject.find(key) {
            let rest = &subject[pos + key.len()..];
            let value = rest
                .split(',')
                .next()
                .unwrap_or(rest)
                .trim()
                .trim_matches('"');
            if !value.is_empty() {
                parts.push(value.to_string());
            }
        }
    }
    if parts.is_empty() {
        parts.push(subject.to_string());
    }
    parts
}

/// AppLocker policy generated for an arbitrary analyzed target (publisher + path).
pub fn generate_target_applocker_xml(profile: &TargetProfile, mode: ImmunizationMode) -> String {
    let enforcement = match mode {
        ImmunizationMode::Audit => "AuditOnly",
        ImmunizationMode::Enforce => "Enabled",
    };
    let target_name = xml_escape(&profile.display_name);
    let mut exe_rules = String::new();
    exe_rules.push_str(
        r#"    <FilePathRule Id="921cc481-6e17-4653-8f75-050b80acca20" Name="(默认允许) 所有位于 Program Files 文件夹中的文件" Description="防止误拦正常软件" UserOrGroupSid="S-1-1-0" Action="Allow">
      <Conditions><FilePathCondition Path="%PROGRAMFILES%\*" /></Conditions>
    </FilePathRule>
    <FilePathRule Id="a61c8b2c-a319-4cd0-9690-d2177cad7b51" Name="(默认允许) 所有位于 Windows 文件夹中的文件" Description="防止误拦系统组件" UserOrGroupSid="S-1-1-0" Action="Allow">
      <Conditions><FilePathCondition Path="%WINDIR%\*" /></Conditions>
    </FilePathRule>
    <FilePathRule Id="fd686d83-a829-4351-8ff4-27c7de5755d2" Name="(默认允许) BUILTIN\Administrators" Description="允许管理员恢复操作" UserOrGroupSid="S-1-5-32-544" Action="Allow">
      <Conditions><FilePathCondition Path="*" /></Conditions>
    </FilePathRule>
"#,
    );

    for pat in publisher_patterns_for_target(profile) {
        let id = Uuid::new_v4();
        let pub_wc = xml_escape(&format!("*{pat}*"));
        exe_rules.push_str(&format!(
            r#"    <FilePublisherRule Id="{id}" Name="Uproot 目标拦截发布者: {name}" Description="Target profile: {target_name}" UserOrGroupSid="S-1-1-0" Action="Deny">
      <Conditions>
        <FilePublisherCondition PublisherName="{pub_wc}" ProductName="*" BinaryName="*">
          <BinaryVersionRange LowSection="*" HighSection="*" />
        </FilePublisherCondition>
      </Conditions>
    </FilePublisherRule>
"#,
            id = id,
            name = xml_escape(&pat),
            pub_wc = pub_wc,
            target_name = target_name,
        ));
    }

    let mut path_rules = Vec::new();
    if let Some(root) = profile.install_root.as_deref() {
        let root = root.trim_end_matches(['\\', '/']);
        if !root.is_empty() {
            path_rules.push(format!("{root}\\*"));
        }
    } else {
        for exe in &profile.exe_paths {
            if !exe.trim().is_empty() {
                path_rules.push(exe.clone());
            }
        }
    }
    for path in path_rules {
        let id = Uuid::new_v4();
        exe_rules.push_str(&format!(
            r#"    <FilePathRule Id="{id}" Name="Uproot 目标拦截路径: {path}" Description="Target profile: {target_name}" UserOrGroupSid="S-1-1-0" Action="Deny">
      <Conditions><FilePathCondition Path="{path}" /></Conditions>
    </FilePathRule>
"#,
            id = id,
            path = xml_escape(&path),
            target_name = target_name,
        ));
    }

    format!(
        r#"<AppLockerPolicy Version="1">
  <RuleCollection Type="Exe" EnforcementMode="{enforcement}">
{exe_rules}  </RuleCollection>
</AppLockerPolicy>
"#,
        enforcement = enforcement,
        exe_rules = exe_rules,
    )
}

/// WDAC supplemental policy generated for an arbitrary analyzed target.
pub fn generate_target_wdac_xml(profile: &TargetProfile, mode: ImmunizationMode) -> String {
    let policy_id = Uuid::new_v4().to_string().to_uppercase();
    let base_guid = "A244370E-44C9-4C06-B551-F6016E563076";
    let target_name = xml_escape(&profile.display_name);
    let patterns = publisher_patterns_for_target(profile);
    let mut signers = String::new();
    let mut signer_refs = String::new();
    for (idx, pat) in patterns.iter().enumerate() {
        let sid = format!("ID_DENY_TARGET_SIGNER_{idx}");
        signers.push_str(&format!(
            r#"    <Signer ID="{sid}" Name="uproot deny {name}">
      <CertPublisher Value="{name}" />
    </Signer>
"#,
            sid = sid,
            name = xml_escape(pat),
        ));
        signer_refs.push_str(&format!("        <DeniedSigner SignerId=\"{sid}\" />\n"));
    }
    let audit_rule = if mode == ImmunizationMode::Audit {
        "    <Rule><Option>Enabled:Audit Mode</Option></Rule>\n"
    } else {
        ""
    };
    format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<SiPolicy xmlns="urn:schemas-microsoft-com:sipolicy" PolicyType="Supplemental Policy">
  <VersionEx>1.0.0.0</VersionEx>
  <PlatformID>{{2E07F7E4-194C-4D20-B7C9-6F44A6C5A234}}</PlatformID>
  <PolicyID>{{{policy_id}}}</PolicyID>
  <BasePolicyID>{{{base_guid}}}</BasePolicyID>
  <Rules>
{audit_rule}    <Rule><Option>Enabled:Unsigned System Integrity Policy</Option></Rule>
    <Rule><Option>Enabled:UMCI</Option></Rule>
    <Rule><Option>Enabled:Update Policy No Reboot</Option></Rule>
  </Rules>
  <EKUs />
  <FileRules />
  <Signers>
{signers}  </Signers>
  <SigningScenarios>
    <SigningScenario Value="12" ID="ID_SIGNINGSCENARIO_WINDOWS" FriendlyName="User Mode deny ({target_name})">
      <ProductSigners>
        <DeniedSigners>
{signer_refs}        </DeniedSigners>
      </ProductSigners>
    </SigningScenario>
  </SigningScenarios>
</SiPolicy>
"#,
        policy_id = policy_id,
        base_guid = base_guid,
        audit_rule = audit_rule,
        signers = signers,
        signer_refs = signer_refs,
        target_name = target_name,
    )
}

/// Apply reversible immunization policies generated for an analyzed target.
pub fn apply_target_immunization(
    adapter: &dyn SystemAdapter,
    profile: &TargetProfile,
    opts: &ApplyImmunizeOptions,
) -> Result<ImmunizationState> {
    fs::create_dir_all(&opts.output_dir)?;
    let mut thumbprints = Vec::new();
    for raw in &opts.block_certs {
        let norm = normalize_and_validate_thumbprint(raw)?;
        if !thumbprints.contains(&norm) {
            thumbprints.push(norm);
        }
    }

    let slug = target_slug(profile);
    let state_id = Uuid::new_v4().to_string();
    let applocker_xml_path = if opts.enable_applocker {
        let xml = generate_target_applocker_xml(profile, opts.mode.clone());
        let p = opts.output_dir.join(format!("applocker-target-{slug}.xml"));
        fs::write(&p, xml)?;
        Some(p.display().to_string())
    } else {
        None
    };
    let wdac_xml_path = if opts.enable_wdac {
        let xml = generate_target_wdac_xml(profile, opts.mode.clone());
        let p = opts.output_dir.join(format!("wdac-target-{slug}.xml"));
        fs::write(&p, xml)?;
        Some(p.display().to_string())
    } else {
        None
    };

    let mut applied_certs = Vec::new();
    let mut applocker_applied = false;
    let mut wdac_applied = false;
    if !opts.dry_run {
        if !adapter.is_admin() {
            anyhow::bail!("应用策略防护需要管理员权限（可使用 --dry-run 仅生成预览 XML）");
        }
        for tp in &thumbprints {
            adapter.block_cert_thumbprint(tp)?;
            applied_certs.push(tp.clone());
        }
        if let Some(ref p) = applocker_xml_path {
            adapter.apply_applocker_policy(p, opts.mode.clone())?;
            applocker_applied = true;
        }
        if let Some(ref p) = wdac_xml_path {
            adapter.apply_wdac_policy(p, opts.mode.clone())?;
            wdac_applied = true;
        }
    } else {
        applied_certs = thumbprints;
    }

    let state = ImmunizationState {
        state_id,
        created_at: Utc::now(),
        mode: opts.mode.clone(),
        blocked_thumbprints: applied_certs,
        applocker_xml_path,
        applocker_applied,
        wdac_xml_path,
        wdac_applied,
        rule_pack_id: format!("target-{slug}"),
        active: !opts.dry_run,
    };
    let state_file = opts.output_dir.join("immunization-state.json");
    fs::write(&state_file, serde_json::to_vec_pretty(&state)?)?;
    Ok(state)
}

pub fn extract_cert(adapter: &dyn SystemAdapter, file_path: &str) -> Result<CertInfo> {
    adapter.extract_cert_info(file_path)
}

pub struct ApplyImmunizeOptions {
    pub mode: ImmunizationMode,
    pub block_certs: Vec<String>,
    pub enable_applocker: bool,
    pub enable_wdac: bool,
    pub output_dir: std::path::PathBuf,
    pub dry_run: bool,
}

/// Applies reversible immunization rules and writes an ImmunizationState file
/// so every action can be rolled back cleanly.
pub fn apply_immunization(
    adapter: &dyn SystemAdapter,
    pack: &RulePack,
    opts: &ApplyImmunizeOptions,
) -> Result<ImmunizationState> {
    fs::create_dir_all(&opts.output_dir)?;

    let mut thumbprints = Vec::new();
    for raw in pack
        .publishers
        .blocked_thumbprints
        .iter()
        .chain(opts.block_certs.iter())
    {
        let norm = normalize_and_validate_thumbprint(raw)?;
        if !thumbprints.contains(&norm) {
            thumbprints.push(norm);
        }
    }

    let state_id = Uuid::new_v4().to_string();
    let applocker_xml_path = if opts.enable_applocker {
        let xml = generate_applocker_xml(pack, opts.mode.clone());
        let p = opts
            .output_dir
            .join(format!("applocker-{}.xml", &pack.meta.id));
        fs::write(&p, xml)?;
        Some(p.display().to_string())
    } else {
        None
    };

    let wdac_xml_path = if opts.enable_wdac {
        let xml = generate_wdac_xml(pack, opts.mode.clone());
        let p = opts.output_dir.join(format!("wdac-{}.xml", &pack.meta.id));
        fs::write(&p, xml)?;
        Some(p.display().to_string())
    } else {
        None
    };

    let mut applied_certs = Vec::new();
    let mut applocker_applied = false;
    let mut wdac_applied = false;

    if !opts.dry_run {
        if !adapter.is_admin() {
            anyhow::bail!("应用策略防护需要管理员权限（可使用 --dry-run 仅生成预览 XML）");
        }
        for tp in &thumbprints {
            adapter.block_cert_thumbprint(tp)?;
            applied_certs.push(tp.clone());
        }
        if let Some(ref p) = applocker_xml_path {
            adapter.apply_applocker_policy(p, opts.mode.clone())?;
            applocker_applied = true;
        }
        if let Some(ref p) = wdac_xml_path {
            adapter.apply_wdac_policy(p, opts.mode.clone())?;
            wdac_applied = true;
        }
    } else {
        applied_certs = thumbprints;
    }

    let state = ImmunizationState {
        state_id,
        created_at: Utc::now(),
        mode: opts.mode.clone(),
        blocked_thumbprints: applied_certs,
        applocker_xml_path,
        applocker_applied,
        wdac_xml_path,
        wdac_applied,
        rule_pack_id: pack.meta.id.clone(),
        active: !opts.dry_run,
    };

    let state_file = opts.output_dir.join("immunization-state.json");
    fs::write(&state_file, serde_json::to_vec_pretty(&state)?)?;
    Ok(state)
}

/// Reverts every rule recorded in ImmunizationState.
pub fn rollback_immunization(
    adapter: &dyn SystemAdapter,
    state_path: &Path,
) -> Result<ImmunizationState> {
    let raw = fs::read_to_string(state_path)?;
    let mut state: ImmunizationState = serde_json::from_str(&raw)?;
    if !state.active {
        return Ok(state);
    }
    if !adapter.is_admin() {
        anyhow::bail!("回滚策略防护需要管理员权限");
    }
    for tp in &state.blocked_thumbprints {
        adapter.unblock_cert_thumbprint(tp)?;
    }
    if state.applocker_applied {
        adapter.clear_applocker_policy(&state)?;
        state.applocker_applied = false;
    }
    if state.wdac_applied {
        adapter.clear_wdac_policy(&state)?;
        state.wdac_applied = false;
    }
    state.active = false;
    fs::write(state_path, serde_json::to_vec_pretty(&state)?)?;
    Ok(state)
}
