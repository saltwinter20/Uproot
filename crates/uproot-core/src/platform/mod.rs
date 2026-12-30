use crate::model::{ArtifactKind, CertInfo, ForensicEvent, ImmunizationMode, ImmunizationState};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::Path;

pub mod mock;
#[cfg(windows)]
pub mod windows;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstalledAppRecord {
    pub display_name: String,
    pub display_version: Option<String>,
    pub publisher: Option<String>,
    pub install_location: Option<String>,
    pub uninstall_string: Option<String>,
    pub registry_key: String,
    pub install_date: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessRecord {
    pub pid: u32,
    pub parent_pid: Option<u32>,
    pub name: String,
    pub executable_path: Option<String>,
    pub command_line: Option<String>,
    pub signer: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceRecord {
    pub name: String,
    pub display_name: String,
    pub state: String,
    pub start_mode: String,
    pub path_name: Option<String>,
    pub signer: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DriverRecord {
    pub name: String,
    pub display_name: String,
    pub state: String,
    pub start_mode: String,
    pub path_name: Option<String>,
    pub signer: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduledTaskRecord {
    pub task_path: String,
    pub task_name: String,
    pub state: String,
    pub actions: Vec<String>,
    pub author: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunKeyRecord {
    pub hive_key: String,
    pub value_name: String,
    pub value_data: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartupFileRecord {
    pub path: String,
    pub target_path: Option<String>,
    pub arguments: Option<String>,
    pub signer: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WmiSubscriptionRecord {
    pub name: String,
    pub filter_query: String,
    pub consumer_name: String,
    pub consumer_command: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComExtensionRecord {
    pub clsid_or_key: String,
    pub name: String,
    pub binary_path: Option<String>,
    pub signer: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShortcutRecord {
    pub path: String,
    pub target_path: Option<String>,
    pub arguments: Option<String>,
    pub icon_location: Option<String>,
    pub signer: Option<String>,
    pub created_at: Option<String>,
    pub is_public_desktop: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DirectoryRecord {
    pub path: String,
    pub size_bytes: Option<u64>,
    pub has_uninstaller: bool,
    pub sample_signer: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheInstallerRecord {
    pub path: String,
    pub filename: String,
    pub size_bytes: Option<u64>,
    pub signer: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegistryLeftoverRecord {
    pub key_path: String,
    pub value_summary: String,
}

/// Result of inspecting a single user-supplied target path (shortcut, exe,
/// directory, etc.) on the host platform.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PathInspection {
    pub input_path: String,
    pub exists: bool,
    pub is_dir: bool,
    pub is_file: bool,
    pub resolved_target: Option<String>,
    pub arguments: Option<String>,
    pub url: Option<String>,
    pub icon_location: Option<String>,
    pub file_name: Option<String>,
    pub parent_dir: Option<String>,
    pub product_name: Option<String>,
    pub company_name: Option<String>,
    pub file_description: Option<String>,
    pub file_version: Option<String>,
    pub signer_subject: Option<String>,
    pub signature_status: Option<String>,
    pub signer_thumbprint: Option<String>,
    pub size_bytes: Option<u64>,
}

/// Hints passed to the platform layer when looking for a target's local
/// installer cache or registry leftovers.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SearchHints {
    pub tokens: Vec<String>,
    pub install_root: Option<String>,
    pub signer_subject: Option<String>,
    pub signer_thumbprint: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct SystemSnapshot {
    pub hostname: String,
    pub is_admin: bool,
    pub is_safemode: bool,
    pub installed_apps: Vec<InstalledAppRecord>,
    pub processes: Vec<ProcessRecord>,
    pub services: Vec<ServiceRecord>,
    pub drivers: Vec<DriverRecord>,
    pub scheduled_tasks: Vec<ScheduledTaskRecord>,
    pub run_keys: Vec<RunKeyRecord>,
    pub startup_files: Vec<StartupFileRecord>,
    pub wmi_subscriptions: Vec<WmiSubscriptionRecord>,
    pub com_extensions: Vec<ComExtensionRecord>,
    pub shortcuts: Vec<ShortcutRecord>,
    pub directories: Vec<DirectoryRecord>,
    pub cache_installers: Vec<CacheInstallerRecord>,
    pub registry_leftovers: Vec<RegistryLeftoverRecord>,
}

#[derive(Debug, Clone)]
pub enum RemovalError {
    AlreadyGone,
    LockedOrAccessDenied(String),
    Other(String),
}

/// Platform abstraction boundary allowing identical scanner/planner/executor/
/// verifier/safemode/immunize logic to be fully unit- and integration-tested
/// on Linux via MockSystemAdapter while running natively on Windows.
pub trait SystemAdapter {
    fn hostname(&self) -> String;
    fn is_admin(&self) -> bool;
    fn is_safemode(&self) -> bool;

    fn collect_snapshot(&self) -> Result<(SystemSnapshot, Vec<String>)>;

    // Backup helpers
    fn create_restore_point(&self, description: &str) -> Result<bool>;
    fn backup_artifact(
        &self,
        kind: ArtifactKind,
        target: &str,
        backup_dir: &Path,
    ) -> Result<Option<String>>;
    /// True only when data was actually restored; false for record-only backups.
    fn restore_artifact(&self, kind: ArtifactKind, target: &str, backup_file: &str)
        -> Result<bool>;

    // Removal actions
    fn remove_artifact(
        &self,
        kind: ArtifactKind,
        target: &str,
        uninstall_cmd: Option<&str>,
        run_uninstallers: bool,
    ) -> std::result::Result<String, RemovalError>;

    // Safe Mode BCD orchestration
    fn query_boot_state(&self) -> Result<String>;
    fn enable_one_shot_safemode(&self, resume_command: &str) -> Result<()>;
    fn disable_safemode(&self) -> Result<()>;

    // Immunization
    fn extract_cert_info(&self, file_path: &str) -> Result<CertInfo>;
    fn block_cert_thumbprint(&self, thumbprint: &str) -> Result<()>;
    fn unblock_cert_thumbprint(&self, thumbprint: &str) -> Result<()>;
    fn apply_applocker_policy(&self, xml_path: &str, mode: ImmunizationMode) -> Result<()>;
    fn clear_applocker_policy(&self, state: &ImmunizationState) -> Result<()>;
    fn apply_wdac_policy(&self, xml_path: &str, mode: ImmunizationMode) -> Result<()>;
    fn clear_wdac_policy(&self, state: &ImmunizationState) -> Result<()>;

    // Forensics / Resurrection monitoring
    fn collect_forensic_events(&self, since_minutes: u64) -> Result<Vec<ForensicEvent>>;
    fn watch_desktop_and_processes(
        &self,
        duration_secs: u64,
        poll_interval_ms: u64,
    ) -> Result<Vec<ForensicEvent>>;

    // Generic target analysis helpers
    fn inspect_path(&self, path: &str) -> Result<PathInspection> {
        anyhow::bail!("当前平台不支持目标路径检查: {}", path)
    }

    fn find_installer_candidates(&self, _hints: &SearchHints) -> Result<Vec<CacheInstallerRecord>> {
        Ok(Vec::new())
    }

    fn find_registry_leftovers(&self, _hints: &SearchHints) -> Result<Vec<RegistryLeftoverRecord>> {
        Ok(Vec::new())
    }
}

#[cfg(windows)]
pub fn default_adapter() -> Box<dyn SystemAdapter> {
    Box::new(windows::WindowsAdapter::new())
}

#[cfg(not(windows))]
pub fn default_adapter() -> Box<dyn SystemAdapter> {
    if std::env::var("UPROOT_MOCK")
        .map(|v| v.eq_ignore_ascii_case("rogue"))
        .unwrap_or(false)
    {
        Box::new(mock::MockSystemAdapter::rogue_demo_environment())
    } else {
        Box::new(mock::MockSystemAdapter::demo_qihoo_environment())
    }
}
