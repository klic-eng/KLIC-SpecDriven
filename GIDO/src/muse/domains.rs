//! Domain Clustering (Homunculus 영감)
//!
//! 도메인별 본능 클러스터링 및 진화 제안

use crate::muse::instincts::Instinct;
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

/// 도메인
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Domain {
    Testing,
    CodeStyle,
    Debugging,
    Git,
    Build,
    Documentation,
    Security,
    Performance,
    SpecDeficiency,
    Other,
}

impl Domain {
    /// 키워드에서 도메인 추론
    pub fn from_keyword(keyword: &str) -> Self {
        let lower = keyword.to_lowercase();

        if lower.contains("test") || lower.contains("spec") || lower.contains("tdd") {
            Domain::Testing
        } else if lower.contains("style") || lower.contains("format") || lower.contains("lint") {
            Domain::CodeStyle
        } else if lower.contains("debug") || lower.contains("error") || lower.contains("fix") {
            Domain::Debugging
        } else if lower.contains("commit") || lower.contains("push") || lower.contains("branch") {
            Domain::Git
        } else if lower.contains("build") || lower.contains("compile") {
            Domain::Build
        } else if lower.contains("doc") || lower.contains("readme") {
            Domain::Documentation
        } else if lower.contains("security") || lower.contains("auth") {
            Domain::Security
        } else if lower.contains("perf") || lower.contains("optimize") {
            Domain::Performance
        } else if lower.contains("deficiency")
            || lower.contains("gap")
            || lower.contains("missing requirement")
            || lower.contains("diotima")
        {
            Domain::SpecDeficiency
        } else {
            Domain::Other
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
}

impl std::fmt::Display for Domain {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Domain::Testing => write!(f, "testing"),
            Domain::CodeStyle => write!(f, "code-style"),
            Domain::Debugging => write!(f, "debugging"),
            Domain::Git => write!(f, "git"),
            Domain::Build => write!(f, "build"),
            Domain::Documentation => write!(f, "documentation"),
            Domain::Security => write!(f, "security"),
            Domain::Performance => write!(f, "performance"),
            Domain::SpecDeficiency => write!(f, "spec-deficiency"),
            Domain::Other => write!(f, "other"),
        }
    }
}

/// 도메인 클러스터러
pub struct DomainClusterer {
    min_confidence: f64,
}

impl DomainClusterer {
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
    pub fn cluster<'a>(&self, instincts: &'a [Instinct]) -> HashMap<Domain, Vec<&'a Instinct>> {
        let mut clusters: HashMap<Domain, Vec<&'a Instinct>> = HashMap::new();

        for instinct in instincts {
            if instinct.confidence >= self.min_confidence {
                let domain = self.parse_domain(&instinct.domain);
                clusters.entry(domain).or_default().push(instinct);
            }
        }

        clusters
    }

    /// 도메인 문자열 파싱
    fn parse_domain(&self, domain_str: &str) -> Domain {
        match domain_str {
            "testing" => Domain::Testing,
            "code-style" => Domain::CodeStyle,
            "debugging" => Domain::Debugging,
            "git" => Domain::Git,
            "build" => Domain::Build,
            "documentation" => Domain::Documentation,
            "security" => Domain::Security,
            "performance" => Domain::Performance,
            "spec-deficiency" => Domain::SpecDeficiency,
            _ => Domain::Other,
        }
    }

    /// 진화 가능 여부 확인
    ///
    /// 조건 (매우 보수적):
    /// - 패턴 발생 횟수 ≥ 500회
    /// - 신뢰도 ≥ 95%
    pub fn is_evolution_ready(
        &self,
        domain: &Domain,
        clusters: &HashMap<Domain, Vec<&Instinct>>,
    ) -> bool {
        let instincts = match clusters.get(domain) {
            Some(i) => i,
            None => return false,
        };

        // 각 본능이 진화 임계값을 충족하는지 확인
        for instinct in instincts {
            // 최소 발생 횟수 확인 (500회 이상)
            if instinct.occurrences < domain.evolution_min_occurrences() {
                continue;
            }

            // 최소 신뢰도 확인 (95% 이상)
            if instinct.confidence >= domain.evolution_min_confidence() {
                return true;
            }
        }

        false
    }

    /// 진화 가능한 도메인 목록
    pub fn evolution_ready_domains(&self, instincts: &[Instinct]) -> Vec<Domain> {
        let clusters = self.cluster(instincts);

        clusters
            .keys()
            .filter(|domain| self.is_evolution_ready(domain, &clusters))
            .copied()
            .collect()
    }
}

impl Default for DomainClusterer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_domain_display() {
        assert_eq!(Domain::Testing.to_string(), "testing");
        assert_eq!(Domain::CodeStyle.to_string(), "code-style");
    }

    #[test]
    fn test_evolution_thresholds() {
        // 진화 임계값: 500회 이상 발생 + 95% 이상 신뢰도
        assert_eq!(Domain::Testing.evolution_min_occurrences(), 500);
        assert_eq!(Domain::Debugging.evolution_min_occurrences(), 500);
        assert_eq!(Domain::Testing.evolution_min_confidence(), 0.95);
    }

    #[test]
    fn test_evolution_thresholds_constants() {
        assert_eq!(evolution_thresholds::MIN_OCCURRENCES, 500);
        assert_eq!(evolution_thresholds::MIN_CONFIDENCE, 0.95);
    }
}
