use anyhow::Result;
use std::path::{Path, PathBuf};
use uproot_core::model::ScanReport;

pub fn is_yes(input: &str) -> bool {
    matches!(
        input.trim().to_ascii_lowercase().as_str(),
        "y" | "yes" | "是"
    )
}

/// Resolve `--ids` tokens. Accepts either full finding IDs or 1-based indices
/// into the scan report's findings list.
pub fn resolve_ids(report: &ScanReport, raw_ids: Vec<String>) -> Result<Vec<String>> {
    let total = report.findings.len();
    let mut resolved: Vec<String> = Vec::new();
    for raw in raw_ids {
        let tok = raw.trim().trim_start_matches('#');
        if tok.is_empty() {
            continue;
        }
        let id = if let Some(f) = report
            .findings
            .iter()
            .find(|f| f.id.eq_ignore_ascii_case(tok))
        {
            f.id.clone()
        } else if let Ok(n) = tok.parse::<usize>() {
            if let Some(f) = n.checked_sub(1).and_then(|idx| report.findings.get(idx)) {
                f.id.clone()
            } else {
                anyhow::bail!(
                    "编号 {n} 超出范围（可用序号 1..={total}，或完整编号如 qihoo-360-0008）"
                );
            }
        } else {
            anyhow::bail!("找不到编号: {tok}（可用序号 1..={total}，或完整编号如 qihoo-360-0008）");
        };
        if !resolved.contains(&id) {
            resolved.push(id);
        }
    }
    if resolved.is_empty() {
        anyhow::bail!(
            "未选择任何项目。请在 plan 中使用 --all-removable 或 --ids 1,3,8；交互式可选择 guide。"
        );
    }
    Ok(resolved)
}

/// Find the newest `manifest.json` under `./uproot-backups`.
pub fn find_latest_manifest() -> Result<PathBuf> {
    fn collect(dir: &Path, found: &mut Vec<(std::time::SystemTime, PathBuf)>) {
        let Ok(rd) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in rd.flatten() {
            let path = entry.path();
            if path.is_dir() {
                collect(&path, found);
            } else if path.file_name().and_then(|n| n.to_str()) == Some("manifest.json") {
                let modified = entry
                    .metadata()
                    .and_then(|m| m.modified())
                    .unwrap_or(std::time::UNIX_EPOCH);
                found.push((modified, path));
            }
        }
    }

    let root = Path::new("./uproot-backups");
    if !root.exists() {
        anyhow::bail!("未找到备份目录 ./uproot-backups；请用 --manifest 指定备份清单路径");
    }
    let mut found = Vec::new();
    collect(root, &mut found);
    found.sort_by_key(|(modified, _)| *modified);
    found.pop().map(|(_, path)| path).ok_or_else(|| {
        anyhow::anyhow!("在 ./uproot-backups 下未找到 manifest.json；请用 --manifest 指定路径")
    })
}
