//! Domain Clustering (Homunculus 영감)
//!
//! 도메인별 본능 클러스터링 및 진화 제안

use crate::muse::instincts::Instinct;
use crate::muse::types::Thresholds;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 진화 임계값 상수
///
/// 스킬 진화는 매우 보수적으로 적용하여 불필요한 스킬 생성을 방지
pub mod evolution_thresholds {
    /// 최소 발생 횟수 (500회 이상 반복된 패턴만 진화)
    pub const MIN_OCCURRENCES: usize = 500;

    /// 최소 신뢰도 (95% 이상만 진화)
    pub const MIN_CONFIDENCE: f64 = 0.95;
}

/// 본능 카테고리 (25 variants)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum InstinctCategory {
    Testing,
    CodeStyle,
    Debugging,
    Git,
    Build,
    Documentation,
    Security,
    Performance,
    SpecDeficiency,
    FileOrg,
    Tooling,
    GidoRules,
    Architecture,
    Frontend,
    Serialization,
    Api,
    Llm,
    Compliance,
    DevOps,
    TemplateDesign,
    AgentDesign,
    Learning,
    StringHandling,
    Hooks,
    Refactoring,
    Other,
}

/// Deprecated: Use `InstinctCategory` instead
#[deprecated(note = "Use InstinctCategory instead")]
pub type Domain = InstinctCategory;

impl InstinctCategory {
    /// 키워드에서 도메인 추론
    pub fn from_keyword(keyword: &str) -> Self {
        let lower = keyword.to_lowercase();

        if lower.contains("test") || lower.contains("spec") || lower.contains("tdd") {
            InstinctCategory::Testing
        } else if lower.contains("style") || lower.contains("format") || lower.contains("lint") {
            InstinctCategory::CodeStyle
        } else if lower.contains("debug") || lower.contains("error") || lower.contains("fix") {
            InstinctCategory::Debugging
        } else if lower.contains("commit") || lower.contains("push") || lower.contains("branch") {
            InstinctCategory::Git
        } else if lower.contains("build") || lower.contains("compile") {
            InstinctCategory::Build
        } else if lower.contains("doc") || lower.contains("readme") {
            InstinctCategory::Documentation
        } else if lower.contains("security") || lower.contains("auth") {
            InstinctCategory::Security
        } else if lower.contains("perf") || lower.contains("optimize") {
            InstinctCategory::Performance
        } else if lower.contains("deficiency")
            || lower.contains("gap")
            || lower.contains("missing requirement")
            || lower.contains("diotima")
        {
            InstinctCategory::SpecDeficiency
        } else if lower.contains("architect") || lower.contains("module") {
            InstinctCategory::Architecture
        } else if lower.contains("frontend") || lower.contains("react") || lower.contains("ui") {
            InstinctCategory::Frontend
        } else if lower.contains("serial") || lower.contains("json") || lower.contains("toml") {
            InstinctCategory::Serialization
        } else if lower.contains("api") || lower.contains("endpoint") {
            InstinctCategory::Api
        } else if lower.contains("llm") || lower.contains("ai model") {
            InstinctCategory::Llm
        } else if lower.contains("compliance") || lower.contains("regulation") {
            InstinctCategory::Compliance
        } else if lower.contains("devops") || lower.contains("deploy") || lower.contains("ci/cd")
        {
            InstinctCategory::DevOps
        } else if lower.contains("template") {
            InstinctCategory::TemplateDesign
        } else if lower.contains("agent") {
            InstinctCategory::AgentDesign
        } else if lower.contains("learn") || lower.contains("muse") {
            InstinctCategory::Learning
        } else if lower.contains("string") || lower.contains("text processing") {
            InstinctCategory::StringHandling
        } else if lower.contains("hook") {
            InstinctCategory::Hooks
        } else if lower.contains("refactor") {
            InstinctCategory::Refactoring
        } else if lower.contains("file org") || lower.contains("file structure") {
            InstinctCategory::FileOrg
        } else if lower.contains("tool") || lower.contains("analysis") {
            InstinctCategory::Tooling
        } else if lower.contains("gido rule") || lower.contains("constitution") {
            InstinctCategory::GidoRules
        } else {
            InstinctCategory::Other
        }
    }

    /// 진화 최소 발생 횟수 (500회 이상)
    pub fn evolution_min_occurrences(&self) -> usize {
        evolution_thresholds::MIN_OCCURRENCES
    }

    /// 진화 최소 신뢰도 (95% 이상)
    pub fn evolution_min_confidence(&self) -> f64 {
        evolution_thresholds::MIN_CONFIDENCE
    }

    /// 도메인별 진화 최소 발생 횟수 (config override 가능)
    pub fn evolution_min_occurrences_for(&self, config: Option<&Thresholds>) -> usize {
        config.map_or(evolution_thresholds::MIN_OCCURRENCES, |t| t.min_occurrences)
    }

    /// 도메인별 진화 최소 신뢰도 (config override 가능)
    pub fn evolution_min_confidence_for(&self, config: Option<&Thresholds>) -> f64 {
        config.map_or(evolution_thresholds::MIN_CONFIDENCE, |t| t.min_confidence)
    }
}

impl std::fmt::Display for InstinctCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            InstinctCategory::Testing => write!(f, "testing"),
            InstinctCategory::CodeStyle => write!(f, "code-style"),
            InstinctCategory::Debugging => write!(f, "debugging"),
            InstinctCategory::Git => write!(f, "git"),
            InstinctCategory::Build => write!(f, "build"),
            InstinctCategory::Documentation => write!(f, "documentation"),
            InstinctCategory::Security => write!(f, "security"),
            InstinctCategory::Performance => write!(f, "performance"),
            InstinctCategory::SpecDeficiency => write!(f, "spec-deficiency"),
            InstinctCategory::FileOrg => write!(f, "file-org"),
            InstinctCategory::Tooling => write!(f, "tooling"),
            InstinctCategory::GidoRules => write!(f, "gido-rules"),
            InstinctCategory::Architecture => write!(f, "architecture"),
            InstinctCategory::Frontend => write!(f, "frontend"),
            InstinctCategory::Serialization => write!(f, "serialization"),
            InstinctCategory::Api => write!(f, "api"),
            InstinctCategory::Llm => write!(f, "llm"),
            InstinctCategory::Compliance => write!(f, "compliance"),
            InstinctCategory::DevOps => write!(f, "devops"),
            InstinctCategory::TemplateDesign => write!(f, "template-design"),
            InstinctCategory::AgentDesign => write!(f, "agent-design"),
            InstinctCategory::Learning => write!(f, "learning"),
            InstinctCategory::StringHandling => write!(f, "string-handling"),
            InstinctCategory::Hooks => write!(f, "hooks"),
            InstinctCategory::Refactoring => write!(f, "refactoring"),
            InstinctCategory::Other => write!(f, "other"),
        }
    }
}

/// 본능 클러스터러
pub struct InstinctClusterer {
    min_confidence: f64,
}

/// Deprecated: Use `InstinctClusterer` instead
#[deprecated(note = "Use InstinctClusterer instead")]
pub type DomainClusterer = InstinctClusterer;

impl InstinctClusterer {
    /// 새 클러스터러 생성
    pub fn new() -> Self {
        Self {
            min_confidence: evolution_thresholds::MIN_CONFIDENCE,
        }
    }

    /// 최소 신뢰도 설정
    pub fn with_min_confidence(mut self, min: f64) -> Self {
        self.min_confidence = min;
        self
    }

    /// 본능을 도메인별로 클러스터링
    pub fn cluster<'a>(
        &self,
        instincts: &'a [Instinct],
    ) -> HashMap<InstinctCategory, Vec<&'a Instinct>> {
        let mut clusters: HashMap<InstinctCategory, Vec<&'a Instinct>> = HashMap::new();

        for instinct in instincts {
            if instinct.confidence >= self.min_confidence {
                let domain = self.parse_domain(&instinct.category);
                clusters.entry(domain).or_default().push(instinct);
            }
        }

        clusters
    }

    /// 도메인 문자열 파싱
    pub fn parse_domain(&self, domain_str: &str) -> InstinctCategory {
        match domain_str {
            "testing" => InstinctCategory::Testing,
            "code-style" | "coding_style" => InstinctCategory::CodeStyle,
            "debugging" | "error_handling" => InstinctCategory::Debugging,
            "git" => InstinctCategory::Git,
            "build" | "cli" => InstinctCategory::Build,
            "documentation" => InstinctCategory::Documentation,
            "security" => InstinctCategory::Security,
            "performance" => InstinctCategory::Performance,
            "spec-deficiency" => InstinctCategory::SpecDeficiency,
            "file-org" | "file_org" => InstinctCategory::FileOrg,
            "tooling" | "code_analysis" => InstinctCategory::Tooling,
            "gido-rules" | "gido_rules" => InstinctCategory::GidoRules,
            "architecture" | "module_organization" => InstinctCategory::Architecture,
            "frontend" => InstinctCategory::Frontend,
            "serialization" => InstinctCategory::Serialization,
            "api" => InstinctCategory::Api,
            "llm" => InstinctCategory::Llm,
            "compliance" => InstinctCategory::Compliance,
            "devops" => InstinctCategory::DevOps,
            "template-design" | "template_design" | "template_processing" => {
                InstinctCategory::TemplateDesign
            }
            "agent-design" | "agent_design" => InstinctCategory::AgentDesign,
            "learning" | "muse" => InstinctCategory::Learning,
            "string-handling" | "string_handling" => InstinctCategory::StringHandling,
            "hooks" => InstinctCategory::Hooks,
            "refactoring" => InstinctCategory::Refactoring,
            _ => InstinctCategory::Other,
        }
    }

    /// 진화 가능 여부 확인
    ///
    /// 조건 (매우 보수적):
    /// - 패턴 발생 횟수 ≥ 500회 (또는 config override)
    /// - 신뢰도 ≥ 95% (또는 config override)
    pub fn is_evolution_ready(
        &self,
        domain: &InstinctCategory,
        clusters: &HashMap<InstinctCategory, Vec<&Instinct>>,
        thresholds: Option<&Thresholds>,
    ) -> bool {
        let instincts = match clusters.get(domain) {
            Some(i) => i,
            None => return false,
        };

        // 각 본능이 진화 임계값을 충족하는지 확인
        for instinct in instincts {
            // 최소 발생 횟수 확인
            if instinct.occurrences < domain.evolution_min_occurrences_for(thresholds) {
                continue;
            }

            // 최소 신뢰도 확인
            if instinct.confidence >= domain.evolution_min_confidence_for(thresholds) {
                return true;
            }
        }

        false
    }

    /// 진화 가능한 도메인 목록
    pub fn evolution_ready_domains(
        &self,
        instincts: &[Instinct],
        thresholds: Option<&Thresholds>,
    ) -> Vec<InstinctCategory> {
        let clusters = self.cluster(instincts);

        clusters
            .keys()
            .filter(|domain| self.is_evolution_ready(domain, &clusters, thresholds))
            .copied()
            .collect()
    }
}

impl Default for InstinctClusterer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_domain_display() {
        assert_eq!(InstinctCategory::Testing.to_string(), "testing");
        assert_eq!(InstinctCategory::CodeStyle.to_string(), "code-style");
    }

    #[test]
    fn test_evolution_thresholds() {
        // 진화 임계값: 500회 이상 발생 + 95% 이상 신뢰도
        assert_eq!(InstinctCategory::Testing.evolution_min_occurrences(), 500);
        assert_eq!(
            InstinctCategory::Debugging.evolution_min_occurrences(),
            500
        );
        assert_eq!(InstinctCategory::Testing.evolution_min_confidence(), 0.95);
    }

    #[test]
    fn test_evolution_thresholds_constants() {
        assert_eq!(evolution_thresholds::MIN_OCCURRENCES, 500);
        assert_eq!(evolution_thresholds::MIN_CONFIDENCE, 0.95);
    }

    #[test]
    fn test_evolution_thresholds_with_config() {
        let config = Thresholds {
            min_occurrences: 100,
            min_confidence: 0.8,
        };
        assert_eq!(
            InstinctCategory::Testing.evolution_min_occurrences_for(Some(&config)),
            100
        );
        assert_eq!(
            InstinctCategory::Testing.evolution_min_confidence_for(Some(&config)),
            0.8
        );
        // None falls back to defaults
        assert_eq!(
            InstinctCategory::Testing.evolution_min_occurrences_for(None),
            500
        );
        assert_eq!(
            InstinctCategory::Testing.evolution_min_confidence_for(None),
            0.95
        );
    }

    #[test]
    fn test_instinct_category_new_variants_display() {
        assert_eq!(
            InstinctCategory::Architecture.to_string(),
            "architecture"
        );
        assert_eq!(InstinctCategory::Frontend.to_string(), "frontend");
        assert_eq!(InstinctCategory::Api.to_string(), "api");
        assert_eq!(InstinctCategory::Llm.to_string(), "llm");
        assert_eq!(InstinctCategory::Learning.to_string(), "learning");
        assert_eq!(InstinctCategory::FileOrg.to_string(), "file-org");
        assert_eq!(InstinctCategory::Tooling.to_string(), "tooling");
        assert_eq!(InstinctCategory::GidoRules.to_string(), "gido-rules");
        assert_eq!(
            InstinctCategory::Serialization.to_string(),
            "serialization"
        );
        assert_eq!(InstinctCategory::Compliance.to_string(), "compliance");
        assert_eq!(InstinctCategory::DevOps.to_string(), "devops");
        assert_eq!(
            InstinctCategory::TemplateDesign.to_string(),
            "template-design"
        );
        assert_eq!(
            InstinctCategory::AgentDesign.to_string(),
            "agent-design"
        );
        assert_eq!(
            InstinctCategory::StringHandling.to_string(),
            "string-handling"
        );
        assert_eq!(InstinctCategory::Hooks.to_string(), "hooks");
        assert_eq!(InstinctCategory::Refactoring.to_string(), "refactoring");
    }

    #[test]
    fn test_parse_domain_all_jsonl_strings() {
        let clusterer = InstinctClusterer::new();
        let test_cases = vec![
            ("error_handling", "debugging"),
            ("api", "api"),
            ("module_organization", "architecture"),
            ("serialization", "serialization"),
            ("coding_style", "code-style"),
            ("frontend", "frontend"),
            ("llm", "llm"),
            ("compliance", "compliance"),
            ("hooks", "hooks"),
            ("refactoring", "refactoring"),
            ("devops", "devops"),
            ("agent_design", "agent-design"),
            ("string_handling", "string-handling"),
            ("template_design", "template-design"),
            ("template_processing", "template-design"),
            ("muse", "learning"),
            ("learning", "learning"),
            ("architecture", "architecture"),
            ("code_analysis", "tooling"),
        ];
        for (input, expected) in test_cases {
            let result = clusterer.parse_domain(input);
            assert_eq!(
                result.to_string(),
                expected,
                "Input '{}' should map to '{}'",
                input,
                expected
            );
        }
    }
}
