//! Evolution Generator (Homunculus 영감)
//!
//! 도메인 클러스터에서 스킬/규칙 진화 제안 생성

use crate::muse::domains::{InstinctCategory, InstinctClusterer};
use crate::muse::instincts::Instinct;
use serde::{Deserialize, Serialize};

/// 진화 제안
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvolutionProposal {
    pub domain: InstinctCategory,
    pub instinct_count: usize,
    pub avg_confidence: f64,
    pub suggested_skill_name: String,
    pub suggested_actions: Vec<String>,
    pub instincts: Vec<String>, // instinct IDs
}

impl EvolutionProposal {
    /// 제안 생성
    pub fn new(
        domain: InstinctCategory,
        instincts: &[&Instinct],
        avg_confidence: f64,
    ) -> Self {
        let skill_name = match domain {
            InstinctCategory::Testing => "TDD Testing Skill".to_string(),
            InstinctCategory::CodeStyle => "Code Style Guide Skill".to_string(),
            InstinctCategory::Debugging => "Debugging Workflow Skill".to_string(),
            InstinctCategory::Git => "Git Workflow Skill".to_string(),
            InstinctCategory::Build => "Build System Skill".to_string(),
            InstinctCategory::Documentation => "Documentation Skill".to_string(),
            InstinctCategory::Security => "Security Practice Skill".to_string(),
            InstinctCategory::Performance => "Performance Optimization Skill".to_string(),
            InstinctCategory::SpecDeficiency => "Spec Deficiency Analysis Skill".to_string(),
            InstinctCategory::Other => "Custom Workflow Skill".to_string(),
            _ => format!("{} Skill", domain),
        };

        let suggested_actions: Vec<String> = instincts.iter().map(|i| i.action.clone()).collect();

        let instinct_ids: Vec<String> = instincts.iter().map(|i| i.id.clone()).collect();

        Self {
            domain,
            instinct_count: instincts.len(),
            avg_confidence,
            suggested_skill_name: skill_name,
            suggested_actions,
            instincts: instinct_ids,
        }
    }

    /// 설명 생성
    pub fn description(&self) -> String {
        format!(
            "Domain: {} ({} instincts, {:.2} avg confidence)",
            self.domain, self.instinct_count, self.avg_confidence
        )
    }
}

/// 진화 생성기
pub struct EvolutionGenerator {
    pub clusterer: InstinctClusterer,
}

impl EvolutionGenerator {
    /// 새 생성기
    pub fn new() -> Self {
        Self {
            clusterer: InstinctClusterer::new(),
        }
    }

    /// 진화 제안 생성
    pub fn generate(&self, instincts: &[Instinct]) -> Vec<EvolutionProposal> {
        let mut proposals = Vec::new();

        // Try to load skills domain config for thresholds
        let thresholds = self.load_domain_thresholds();

        // 도메인별 클러스터링
        let clusters = self.clusterer.cluster(instincts);

        // 진화 가능한 도메인 확인
        for domain in self
            .clusterer
            .evolution_ready_domains(instincts, thresholds.as_ref())
        {
            if let Some(domain_instincts) = clusters.get(&domain) {
                // 평균 신뢰도 계산
                let avg_confidence: f64 =
                    domain_instincts.iter().map(|i| i.confidence).sum::<f64>()
                        / domain_instincts.len() as f64;

                let proposal = EvolutionProposal::new(domain, domain_instincts, avg_confidence);
                proposals.push(proposal);
            }
        }

        proposals
    }

    /// Load per-domain thresholds from config.toml (skills domain)
    fn load_domain_thresholds(&self) -> Option<crate::muse::types::Thresholds> {
        let config_path = crate::gido_paths::muse_domain_dir("skills").join("config.toml");
        if config_path.exists() {
            if let Ok(content) = std::fs::read_to_string(&config_path) {
                if let Ok(config) =
                    toml::from_str::<crate::muse::types::DomainConfigFile>(&content)
                {
                    return Some(config.thresholds);
                }
            }
        }
        None // Falls back to hardcoded defaults
    }

    /// 제안을 파일로 저장
    ///
    /// Domain-aware path: tries `muse/domains/skills/proposals.jsonl` first,
    /// falls back to `muse/proposals.jsonl` for backward compat.
    pub async fn save_proposals(&self, proposals: &[EvolutionProposal]) -> Result<(), String> {
        use crate::gido_paths;
        use crate::muse::storage::JsonlStorage;

        let domain_path = gido_paths::muse_domain_dir("skills").join("proposals.jsonl");
        let root_path = gido_paths::muse_dir().join("proposals.jsonl");

        // Use domain dir if it exists or can be created; fall back to root
        let storage_path = if domain_path.parent().is_some_and(|p| p.exists())
            || std::fs::create_dir_all(domain_path.parent().unwrap_or(&domain_path)).is_ok()
        {
            domain_path
        } else {
            root_path
        };

        let storage = JsonlStorage::new(storage_path);

        for proposal in proposals {
            storage.append(proposal).await?;
        }

        Ok(())
    }
}

impl Default for EvolutionGenerator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_proposal_description() {
        let proposal = EvolutionProposal {
            domain: InstinctCategory::Testing,
            instinct_count: 5,
            avg_confidence: 0.75,
            suggested_skill_name: "Test".to_string(),
            suggested_actions: vec![],
            instincts: vec![],
        };

        let desc = proposal.description();
        assert!(desc.contains("testing"));
        assert!(desc.contains("5 instincts"));
    }
}
