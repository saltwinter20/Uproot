use anyhow::{Context, Result};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

pub const DEFAULT_QIHOO_360_TOML: &str = include_str!("../../../rules/qihoo-360.toml");

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RulePack {
    pub meta: RuleMeta,
    pub publishers: PublisherRules,
    #[serde(default)]
    pub products: Vec<ProductRule>,
    pub persistence: PersistenceRules,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleMeta {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    #[serde(default)]
    pub homepage: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublisherRules {
    #[serde(default)]
    pub patterns: Vec<String>,
    #[serde(default)]
    pub exclude_patterns: Vec<String>,
    #[serde(default)]
    pub blocked_thumbprints: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductRule {
    pub id: String,
    pub display_name: String,
    #[serde(default)]
    pub keywords: Vec<String>,
    #[serde(default)]
    pub install_dirs: Vec<String>,
    #[serde(default)]
    pub processes: Vec<String>,
    #[serde(default)]
    pub uninstall_keys: Vec<String>,
    #[serde(default)]
    pub is_browser: bool,
    #[serde(default)]
    pub protected_data_patterns: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersistenceRules {
    #[serde(default)]
    pub services: Vec<String>,
    #[serde(default)]
    pub drivers: Vec<String>,
    #[serde(default)]
    pub task_patterns: Vec<String>,
    #[serde(default)]
    pub run_value_patterns: Vec<String>,
    #[serde(default)]
    pub wmi_patterns: Vec<String>,
    #[serde(default)]
    pub com_extension_patterns: Vec<String>,
    #[serde(default)]
    pub directory_prefixes: Vec<String>,
    #[serde(default)]
    pub global_excludes: Vec<String>,
    #[serde(default)]
    pub shortcut_ad_patterns: Vec<String>,
    #[serde(default)]
    pub cache_installer_regexes: Vec<String>,
}

impl RulePack {
    pub fn default_qihoo_360() -> Result<Self> {
        Self::from_toml_str(DEFAULT_QIHOO_360_TOML)
    }

    pub fn from_toml_str(raw: &str) -> Result<Self> {
        let pack: RulePack = toml::from_str(raw).context("解析规则包 TOML 失败")?;
        pack.validate()?;
        Ok(pack)
    }

    pub fn from_file(path: &Path) -> Result<Self> {
        let raw = fs::read_to_string(path)
            .with_context(|| format!("读取规则文件失败: {}", path.display()))?;
        Self::from_toml_str(&raw)
    }

    pub fn validate(&self) -> Result<()> {
        if self.meta.id.trim().is_empty() {
            anyhow::bail!("规则包 meta.id 不能为空");
        }
        if self.meta.name.trim().is_empty() {
            anyhow::bail!("规则包 meta.name 不能为空");
        }
        for pat in &self.persistence.cache_installer_regexes {
            Regex::new(&format!("(?i){}", pat))
                .with_context(|| format!("无效的 cache_installer_regex: {}", pat))?;
        }
        for prefix in &self.persistence.directory_prefixes {
            let trimmed = prefix.trim().trim_matches(['\\', '/']);
            if trimmed.is_empty() || trimmed == "." || trimmed == ".." || trimmed.contains("..") {
                anyhow::bail!("无效或过宽的 directory_prefix: '{}'", prefix);
            }
        }
        for tp in &self.publishers.blocked_thumbprints {
            let cleaned = tp.trim().replace(' ', "");
            let valid_len = cleaned.len() == 40 || cleaned.len() == 64;
            let valid_hex = cleaned.chars().all(|c| c.is_ascii_hexdigit());
            if !valid_len || !valid_hex {
                anyhow::bail!(
                    "无效的证书指纹 (必须为 40 位 SHA-1 或 64 位 SHA-256 十六进制): {}",
                    tp
                );
            }
        }
        Ok(())
    }

    pub fn compiled_cache_regexes(&self) -> Vec<Regex> {
        self.persistence
            .cache_installer_regexes
            .iter()
            .filter_map(|p| Regex::new(&format!("(?i){}", p)).ok())
            .collect()
    }

    pub fn is_globally_excluded(&self, text: &str) -> bool {
        let low = text.to_lowercase();
        self.persistence
            .global_excludes
            .iter()
            .any(|ex| low.contains(&ex.to_lowercase()))
    }

    pub fn is_publisher_excluded(&self, signer: &str) -> bool {
        let low = signer.to_lowercase();
        self.publishers
            .exclude_patterns
            .iter()
            .any(|ex| low.contains(&ex.to_lowercase()))
    }

    pub fn matches_publisher(&self, signer: &str) -> bool {
        if self.is_publisher_excluded(signer) {
            return false;
        }
        let low = signer.to_lowercase();
        self.publishers
            .patterns
            .iter()
            .any(|p| low.contains(&p.to_lowercase()))
    }

    pub fn is_protected_browser_data(&self, path: &str) -> Option<&ProductRule> {
        let low = path.to_lowercase().replace('/', "\\");
        self.products.iter().find(|prod| {
            prod.is_browser
                && prod
                    .protected_data_patterns
                    .iter()
                    .any(|p| low.contains(&p.to_lowercase().replace('/', "\\")))
                && (prod
                    .install_dirs
                    .iter()
                    .any(|d| low.contains(&d.to_lowercase().replace('/', "\\")))
                    || prod
                        .keywords
                        .iter()
                        .any(|k| low.contains(&k.to_lowercase())))
        })
    }

    pub fn match_product(&self, text: &str) -> Option<&ProductRule> {
        let low = text.to_lowercase().replace('/', "\\");
        self.products.iter().find(|prod| {
            prod.install_dirs
                .iter()
                .any(|d| low.contains(&d.to_lowercase().replace('/', "\\")))
                || prod.processes.iter().any(|p| {
                    let pl = p.to_lowercase();
                    low == pl || low.ends_with(&format!("\\{}", pl)) || low.contains(&pl)
                })
                || prod
                    .keywords
                    .iter()
                    .any(|k| low.contains(&k.to_lowercase()))
                || prod
                    .uninstall_keys
                    .iter()
                    .any(|u| low.contains(&u.to_lowercase()))
        })
    }
}

pub fn load_rule_packs(extra_paths: &[std::path::PathBuf]) -> Result<Vec<RulePack>> {
    let mut packs = vec![RulePack::default_qihoo_360()?];
    for p in extra_paths {
        if p.is_dir() {
            for entry in
                fs::read_dir(p).with_context(|| format!("读取规则目录失败: {}", p.display()))?
            {
                let entry = entry?;
                let path = entry.path();
                if path.extension().and_then(|e| e.to_str()) == Some("toml") {
                    packs.push(RulePack::from_file(&path)?);
                }
            }
        } else {
            packs.push(RulePack::from_file(p)?);
        }
    }
    Ok(packs)
}
