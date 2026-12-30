use crate::model::{ArtifactKind, BackupItem};
use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "value_kind", content = "value")]
pub enum RegistryValue {
    String(String),
    ExpandString(String),
    MultiString(Vec<String>),
    Binary(Vec<u8>),
    DWord(i32),
    QWord(i64),
    None(Vec<u8>),
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RunKeyBackup {
    pub kind: ArtifactKind,
    pub target: String,
    #[serde(flatten)]
    pub data: RegistryValue,
}

/// v0.7.0 and earlier wrote a JSON receipt, not the actual registry value.
/// Such receipts cannot be restored, even when the file exists.
pub fn read_run_key_backup(path: &Path, target: &str) -> Result<Option<RunKeyBackup>> {
    let raw: serde_json::Value = crate::report::read_json(path)
        .with_context(|| format!("无法读取启动项备份: {}", path.display()))?;
    if raw.get("kind").and_then(serde_json::Value::as_str) != Some("run_key") {
        bail!("启动项备份类型不匹配: {}", path.display());
    }
    if raw.get("value_kind").is_none()
        && raw.get("value").is_none()
        && raw.get("ts").is_some_and(serde_json::Value::is_string)
        && raw.get("target").is_some_and(serde_json::Value::is_string)
    {
        return Ok(None);
    }
    let backup: RunKeyBackup =
        serde_json::from_value(raw).context("启动项备份缺少有效的原始值或类型")?;
    if backup.target != target {
        bail!("启动项备份与清单目标不匹配: {target}");
    }
    Ok(Some(backup))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BackupAvailability {
    Restorable,
    RecordOnly,
    Unavailable,
}

/// Inspect backup contents rather than treating every nonempty file path as restorable.
pub fn backup_availability(item: &BackupItem) -> Result<BackupAvailability> {
    let Some(file) = item.backup_file.as_deref() else {
        return Ok(BackupAvailability::RecordOnly);
    };
    let path = Path::new(file);
    if !std::fs::metadata(path)
        .with_context(|| format!("备份文件不可用: {file}"))?
        .is_file()
    {
        bail!("备份路径不是文件: {file}");
    }
    match item.kind {
        ArtifactKind::RunKey => Ok(if read_run_key_backup(path, &item.target)?.is_some() {
            BackupAvailability::Restorable
        } else {
            BackupAvailability::RecordOnly
        }),
        ArtifactKind::ScheduledTask
        | ArtifactKind::Service
        | ArtifactKind::Driver
        | ArtifactKind::InstalledApp
        | ArtifactKind::ComOrShellExtension
        | ArtifactKind::RegistryLeftover
        | ArtifactKind::Shortcut
        | ArtifactKind::StartupFile => Ok(BackupAvailability::Restorable),
        _ => Ok(BackupAvailability::RecordOnly),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn run_key_backup_distinguishes_legacy_and_preserves_typed_values() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("run.json");
        let target = r"HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Run\Example";
        crate::report::write_json(
            &path,
            &json!({ "kind": "run_key", "target": target, "ts": "2026-12-30T00:00:00Z" }),
        )?;
        assert!(read_run_key_backup(&path, target)?.is_none());
        for (value_kind, value) in [
            ("ExpandString", json!(r"%TEMP%\example.exe")),
            ("MultiString", json!(["", "a", "中文"])),
            ("Binary", json!([0, 255])),
            ("DWord", json!(i32::MIN)),
            ("QWord", json!(i64::MAX)),
            ("String", json!("")),
        ] {
            let original = json!({
                "kind": "run_key",
                "target": target,
                "value_kind": value_kind,
                "value": value,
            });
            crate::report::write_json(&path, &original)?;
            let restored = read_run_key_backup(&path, target)?.context("缺少原始值")?;
            assert_eq!(serde_json::to_value(restored)?, original);
            assert!(read_run_key_backup(&path, "different target").is_err());
        }
        crate::report::write_json(
            &path,
            &json!({ "kind": "run_key", "target": target, "value_kind": "String" }),
        )?;
        assert!(read_run_key_backup(&path, target).is_err());
        Ok(())
    }
}
