//! Memory Domain management
//!
//! CRUD operations for MUSE memory domains (skills, specs, tests, ...)

use crate::muse::types::{DomainConfigFile, DomainInfo, MemoryDomain, PromotionConfig, Thresholds};
use std::path::PathBuf;

pub struct MemoryDomainManager {
    base_dir: PathBuf,
}

impl MemoryDomainManager {
    pub fn new(base_dir: PathBuf) -> Self {
        Self { base_dir }
    }

    pub fn from_project() -> Self {
        Self {
            base_dir: crate::gido_paths::muse_dir(),
        }
    }

    pub fn create(
        &self,
        name: &str,
        description: &str,
        min_occurrences: usize,
        min_confidence: f64,
    ) -> Result<MemoryDomain, String> {
        let domain_dir = self.base_dir.join("domains").join(name);
        std::fs::create_dir_all(&domain_dir).map_err(|e| e.to_string())?;
        std::fs::create_dir_all(domain_dir.join("skills")).map_err(|e| e.to_string())?;
        std::fs::create_dir_all(domain_dir.join("rules")).map_err(|e| e.to_string())?;

        let config = DomainConfigFile {
            version: 1,
            domain: DomainInfo {
                name: name.to_string(),
                description: description.to_string(),
            },
            thresholds: Thresholds {
                min_occurrences,
                min_confidence,
            },
            promotion: PromotionConfig {
                enabled: true,
                target_key: format!("muse-{}", name),
                sync_on_promote: true,
            },
        };

        let toml_str = toml::to_string_pretty(&config).map_err(|e| e.to_string())?;
        std::fs::write(domain_dir.join("config.toml"), toml_str).map_err(|e| e.to_string())?;

        // Create empty data files (only if they don't exist, for idempotency)
        for file in &[
            "instincts.jsonl",
            "patterns.jsonl",
            "suggestions.jsonl",
            "proposals.jsonl",
        ] {
            let path = domain_dir.join(file);
            if !path.exists() {
                std::fs::write(&path, "").map_err(|e| e.to_string())?;
            }
        }

        // Create/update memory.md
        let memory_content = format!(
            "# MUSE {} Domain Memory\n\n**Created**: {}\n**Description**: {}\n",
            name,
            chrono::Utc::now().format("%Y-%m-%d"),
            description
        );
        std::fs::write(domain_dir.join("memory.md"), memory_content)
            .map_err(|e| e.to_string())?;

        Ok(MemoryDomain {
            name: name.to_string(),
            description: description.to_string(),
            path: domain_dir,
            thresholds: config.thresholds,
            promotion: config.promotion,
        })
    }

    pub fn load(&self, name: &str) -> Result<MemoryDomain, String> {
        let domain_dir = self.base_dir.join("domains").join(name);
        let config_path = domain_dir.join("config.toml");
        let content = std::fs::read_to_string(&config_path)
            .map_err(|e| format!("Cannot read {}: {}", config_path.display(), e))?;
        let config: DomainConfigFile =
            toml::from_str(&content).map_err(|e| format!("Invalid config.toml: {}", e))?;

        Ok(MemoryDomain {
            name: config.domain.name,
            description: config.domain.description,
            path: domain_dir,
            thresholds: config.thresholds,
            promotion: config.promotion,
        })
    }

    pub fn list(&self) -> Result<Vec<MemoryDomain>, String> {
        let domains_dir = self.base_dir.join("domains");
        if !domains_dir.exists() {
            return Ok(Vec::new());
        }
        let mut domains = Vec::new();
        for entry in std::fs::read_dir(&domains_dir).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            if entry.file_type().map_or(false, |t| t.is_dir()) {
                let name = entry.file_name().to_string_lossy().to_string();
                if let Ok(domain) = self.load(&name) {
                    domains.push(domain);
                }
            }
        }
        domains.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(domains)
    }
}
