//! Domain Clustering (Homunculus 영감)
//!
//! 도메인별 본능 클러스터링 및 진화 제안

use crate::muse::instincts::Instinct;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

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
        } else {
            Domain::Other
        }
    }

    /// 진화 임계값 (최소 본능 수)
    pub fn evolution_min_instincts(&self) -> usize {
        match self {
            Domain::Testing => 5,
            Domain::CodeStyle => 5,
            Domain::Debugging => 3,
            _ => 3,
        }
    }

    /// 진화 최소 신뢰도
    pub fn evolution_min_confidence(&self) -> f64 {
        0.6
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
        Self { min_confidence: 0.5 }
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
                clusters.entry(domain).or_insert_with(Vec::new).push(instinct);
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
            _ => Domain::Other,
        }
    }

    /// 진화 가능 여부 확인
    ///
    /// 조건:
    /// - 도메인 내 본능 ≥ 5개
    /// - 평균 confidence ≥ 0.6
    pub fn is_evolution_ready(&self, domain: &Domain, clusters: &HashMap<Domain, Vec<&Instinct>>) -> bool {
        let instincts = match clusters.get(domain) {
            Some(i) => i,
            None => return false,
        };

        // 최소 본능 수 확인
        if instincts.len() < domain.evolution_min_instincts() {
            return false;
        }

        // 평균 신뢰도 확인
        let avg_confidence: f64 = instincts.iter()
            .map(|i| i.confidence)
            .sum::<f64>() / instincts.len() as f64;

        avg_confidence >= domain.evolution_min_confidence()
    }

    /// 진화 가능한 도메인 목록
    pub fn evolution_ready_domains(&self, instincts: &[Instinct]) -> Vec<Domain> {
        let clusters = self.cluster(instincts);

        clusters.keys()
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
        assert_eq!(Domain::Testing.evolution_min_instincts(), 5);
        assert_eq!(Domain::Debugging.evolution_min_instincts(), 3);
        assert_eq!(Domain::Testing.evolution_min_confidence(), 0.6);
    }
}
