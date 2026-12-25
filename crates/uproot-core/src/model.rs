use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum ArtifactKind {
    InstalledApp,
    Process,
    Service,
    Driver,
    ScheduledTask,
    RunKey,
    StartupFile,
    WmiSubscription,
    ComOrShellExtension,
    Shortcut,
    ProgramDirectory,
    CacheInstaller,
    UserProfileData,
    RegistryLeftover,
}

impl ArtifactKind {
    /// Execution order phase during removal (lower runs first).
    /// Stop triggers/persistence BEFORE killing processes and deleting files.
    pub fn removal_phase(self) -> u8 {
        match self {
            ArtifactKind::ScheduledTask => 1,
            ArtifactKind::WmiSubscription => 1,
            ArtifactKind::RunKey => 1,
            ArtifactKind::StartupFile => 1,
            ArtifactKind::Service => 2,
            ArtifactKind::Process => 3,
            ArtifactKind::Driver => 4,
            ArtifactKind::ComOrShellExtension => 5,
            ArtifactKind::InstalledApp => 6,
            ArtifactKind::Shortcut => 7,
            ArtifactKind::CacheInstaller => 8,
            ArtifactKind::ProgramDirectory => 9,
            ArtifactKind::RegistryLeftover => 10,
            ArtifactKind::UserProfileData => 255, // Never removed automatically
        }
    }

    pub fn label_zh(self) -> &'static str {
        match self {
            ArtifactKind::InstalledApp => "已安装程序",
            ArtifactKind::Process => "运行中进程",
            ArtifactKind::Service => "系统服务",
            ArtifactKind::Driver => "内核驱动",
            ArtifactKind::ScheduledTask => "计划任务",
            ArtifactKind::RunKey => "注册表自启",
            ArtifactKind::StartupFile => "启动文件夹项",
            ArtifactKind::WmiSubscription => "WMI 事件订阅",
            ArtifactKind::ComOrShellExtension => "COM/Shell/浏览器扩展",
            ArtifactKind::Shortcut => "桌面/菜单快捷方式",
            ArtifactKind::ProgramDirectory => "程序目录",
            ArtifactKind::CacheInstaller => "缓存安装包",
            ArtifactKind::UserProfileData => "浏览器个人资料",
            ArtifactKind::RegistryLeftover => "注册表残留",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Confidence {
    Low,
    Medium,
    High,
}

impl Confidence {
    pub fn label_zh(self) -> &'static str {
        match self {
            Confidence::Low => "低(疑似)",
            Confidence::Medium => "中(较确定)",
            Confidence::High => "高(确凿)",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceSource {
    AuthenticodePublisher,
    ExactServiceOrDriverName,
    KnownInstallDirectory,
    ProductNameMatch,
    ShortcutTargetMatch,
    ShortcutAdUrlMatch,
    CacheInstallerFilename,
    WmiActionMatch,
    TaskActionMatch,
    RunValueMatch,
    ComExtensionMatch,
    UserProfileGuard,
    GlobalExclusion,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Evidence {
    pub source: EvidenceSource,
    pub detail: String,
    pub weight: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProtectionReason {
    BrowserUserData,
    SystemDriverOrProtected,
    UncertainIdentity,
    RequiresOfficialUninstallFirst,
    OutsideAllowedScope,
}

impl ProtectionReason {
    pub fn label_zh(&self) -> &'static str {
        match self {
            ProtectionReason::BrowserUserData => {
                "不删除：浏览器个人资料（书签/历史/密码），默认保护"
            }
            ProtectionReason::SystemDriverOrProtected => {
                "不删除：涉及系统级驱动或受保护项，请核验后处理"
            }
            ProtectionReason::UncertainIdentity => "不删除：证据不足，无法确认为目标软件",
            ProtectionReason::RequiresOfficialUninstallFirst => {
                "先正常卸载：建议优先调用官方卸载器"
            }
            ProtectionReason::OutsideAllowedScope => "不删除：超出允许清理路径范围",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Finding {
    pub id: String,
    pub rule_pack_id: String,
    pub product_id: Option<String>,
    pub product_name: String,
    pub kind: ArtifactKind,
    pub target: String,
    pub display_name: String,
    pub uninstall_cmd: Option<String>,
    pub signer: Option<String>,
    pub confidence: Confidence,
    pub score: u8,
    pub evidence: Vec<Evidence>,
    pub removable: bool,
    pub protection_reason: Option<ProtectionReason>,
    pub requires_admin: bool,
    pub likely_needs_safemode: bool,
    pub parent_folder: Option<String>,
    pub extra: serde_json::Value,
    pub fingerprint: String,
}

impl Finding {
    pub fn compute_fingerprint(kind: ArtifactKind, target: &str, signer: Option<&str>) -> String {
        let mut hasher = Sha256::new();
        hasher.update(format!(
            "{:?}|{}|{}",
            kind,
            target.to_lowercase(),
            signer.unwrap_or("")
        ));
        hex::encode(hasher.finalize())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanWarning {
    pub layer: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanReport {
    pub report_id: String,
    pub schema_version: String,
    pub created_at: DateTime<Utc>,
    pub hostname: String,
    pub is_admin: bool,
    pub is_safemode: bool,
    pub rule_packs: Vec<String>,
    pub findings: Vec<Finding>,
    pub warnings: Vec<ScanWarning>,
    pub report_hash: String,
}

impl ScanReport {
    pub fn seal_hash(&mut self) {
        self.report_hash.clear();
        let bytes = serde_json::to_vec(&self.findings).unwrap_or_default();
        let mut hasher = Sha256::new();
        hasher.update(self.report_id.as_bytes());
        hasher.update(&bytes);
        self.report_hash = hex::encode(hasher.finalize());
    }

    pub fn verify_hash(&self) -> bool {
        let bytes = serde_json::to_vec(&self.findings).unwrap_or_default();
        let mut hasher = Sha256::new();
        hasher.update(self.report_id.as_bytes());
        hasher.update(&bytes);
        hex::encode(hasher.finalize()) == self.report_hash
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CleanupPlan {
    pub plan_id: String,
    pub created_at: DateTime<Utc>,
    pub scan_report_id: String,
    pub scan_report_hash: String,
    pub selected_ids: Vec<String>,
    pub items: Vec<Finding>,
    pub run_uninstallers: bool,
    pub create_restore_point: bool,
    pub plan_hash: String,
}

impl CleanupPlan {
    pub fn compute_hash(
        scan_report_hash: &str,
        selected_ids: &[String],
        items: &[Finding],
        run_uninstallers: bool,
        create_restore_point: bool,
    ) -> String {
        let mut hasher = Sha256::new();
        hasher.update(scan_report_hash.as_bytes());
        hasher.update(b"|uninstall=");
        hasher.update([run_uninstallers as u8]);
        hasher.update(b"|restore=");
        hasher.update([create_restore_point as u8]);
        for id in selected_ids {
            hasher.update(id.as_bytes());
            hasher.update(b"|");
        }
        // Hash the complete serialized items so every executable/decision field
        // (target, uninstall_cmd, removable, protection_reason, fingerprint, ...)
        // is covered by the tamper-evident seal, not just the fingerprint.
        let items_bytes = serde_json::to_vec(items).unwrap_or_default();
        hasher.update(&items_bytes);
        hex::encode(hasher.finalize())
    }

    pub fn recompute_hash(&self) -> String {
        Self::compute_hash(
            &self.scan_report_hash,
            &self.selected_ids,
            &self.items,
            self.run_uninstallers,
            self.create_restore_point,
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActionStatus {
    Succeeded,
    Skipped,
    Failed,
    DeferredToSafeMode,
    AlreadyGone,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionOutcome {
    pub finding_id: String,
    pub kind: ArtifactKind,
    pub target: String,
    pub status: ActionStatus,
    pub message: String,
    pub backup_ref: Option<String>,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupItem {
    pub backup_id: String,
    pub kind: ArtifactKind,
    pub target: String,
    pub backup_file: Option<String>,
    pub metadata: serde_json::Value,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupManifest {
    pub manifest_id: String,
    pub created_at: DateTime<Utc>,
    pub backup_dir: String,
    pub restore_point_created: bool,
    pub items: Vec<BackupItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemoveReport {
    pub report_id: String,
    pub created_at: DateTime<Utc>,
    pub plan_id: String,
    pub dry_run: bool,
    pub is_safemode: bool,
    pub backup_manifest_path: Option<String>,
    pub outcomes: Vec<ActionOutcome>,
    pub deferred_items: Vec<Finding>,
    pub reboot_recommended: bool,
    pub safemode_recommended: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VerifyStatus {
    Removed,
    StillPresent,
    NewlyAppeared,
    Unverified,
    ProtectedKept,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerifyEntry {
    pub kind: ArtifactKind,
    pub target: String,
    pub product_name: String,
    pub status: VerifyStatus,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerifyReport {
    pub created_at: DateTime<Utc>,
    pub previous_remove_report_id: String,
    pub fresh_scan_report_id: String,
    pub entries: Vec<VerifyEntry>,
    pub warnings: Vec<ScanWarning>,
    pub summary_clean: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SafeModeStage {
    pub stage_id: String,
    pub created_at: DateTime<Utc>,
    pub staged_plan_path: String,
    pub pending_items: Vec<Finding>,
    pub boot_entry_modified: bool,
    pub completed: bool,
    pub previous_boot_state: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImmunizationMode {
    Audit,
    Enforce,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CertInfo {
    pub path: String,
    pub status: String,
    pub subject: String,
    pub issuer: String,
    pub thumbprint: String,
    pub not_before: Option<String>,
    pub not_after: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImmunizationState {
    pub state_id: String,
    pub created_at: DateTime<Utc>,
    pub mode: ImmunizationMode,
    pub blocked_thumbprints: Vec<String>,
    pub applocker_xml_path: Option<String>,
    pub applocker_applied: bool,
    pub wdac_xml_path: Option<String>,
    pub wdac_applied: bool,
    pub rule_pack_id: String,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForensicEvent {
    pub timestamp: DateTime<Utc>,
    pub event_type: String,
    pub path_or_name: String,
    pub detail: String,
    pub actor_pid: Option<u32>,
    pub actor_name: Option<String>,
    pub actor_path: Option<String>,
    pub actor_cmdline: Option<String>,
    pub actor_signer: Option<String>,
    pub parent_pid: Option<u32>,
    pub parent_name: Option<String>,
    pub suspicious_match: bool,
}
