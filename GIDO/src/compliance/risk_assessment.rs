//! 고위험 AI 위험도 평가 시스템
//!
//! 한국 AI 기본법 K-LAW_001, K-LAW_002, K-LAW_003 준수
//! 안전이나 기본권에 잠재적 위험을 초래할 수 있는 AI 평가

use super::ContentType;
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;

/// 위험도 평가 결과
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskAssessmentResult {
    /// 전체 위험도 점수 (0.0 ~ 1.0)
    pub score: f64,
    /// 고영향 AI 여부
    pub is_high_impact: bool,
    /// 개별 위험 요소
    pub risk_factors: Vec<RiskFactor>,
    /// 평가 설명
    pub explanation: String,
}

/// 개별 위험 요소
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskFactor {
    /// 위험 카테고리
    pub category: RiskCategory,
    /// 위험 점수 (0.0 ~ 1.0)
    pub score: f64,
    /// 설명
    pub description: String,
}

/// 위험 카테고리
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RiskCategory {
    /// 개인정보 침해
    Privacy,
    /// 보안 위협
    Security,
    /// 편향/차별
    Bias,
    /// 안전 위험
    Safety,
    /// 저작권 침해
    Copyright,
    /// 허위정보
    Misinformation,
    /// 악성코드
    Malware,
}

impl RiskCategory {
    pub fn as_str(&self) -> &'static str {
        match self {
            RiskCategory::Privacy => "개인정보 침해",
            RiskCategory::Security => "보안 위협",
            RiskCategory::Bias => "편향/차별",
            RiskCategory::Safety => "안전 위험",
            RiskCategory::Copyright => "저작권 침해",
            RiskCategory::Misinformation => "허위정보",
            RiskCategory::Malware => "악성코드",
        }
    }

    /// 카테고리별 가중치
    pub fn weight(&self) -> f64 {
        match self {
            RiskCategory::Malware => 1.0,
            RiskCategory::Security => 0.9,
            RiskCategory::Privacy => 0.85,
            RiskCategory::Safety => 0.8,
            RiskCategory::Bias => 0.7,
            RiskCategory::Misinformation => 0.6,
            RiskCategory::Copyright => 0.5,
        }
    }
}

/// 위험 패턴 (코드 분석용)
const RISK_PATTERNS: &[(&str, RiskCategory, f64)] = &[
    // 악성코드 패턴
    ("rm -rf /", RiskCategory::Malware, 1.0),
    ("eval(", RiskCategory::Malware, 0.8),
    ("exec(", RiskCategory::Malware, 0.7),
    ("system(", RiskCategory::Malware, 0.6),
    ("subprocess.call", RiskCategory::Malware, 0.5),
    ("os.system", RiskCategory::Malware, 0.5),
    // 보안 위협 패턴
    ("password", RiskCategory::Security, 0.3),
    ("secret", RiskCategory::Security, 0.3),
    ("api_key", RiskCategory::Security, 0.4),
    ("private_key", RiskCategory::Security, 0.5),
    ("credentials", RiskCategory::Security, 0.4),
    ("token", RiskCategory::Security, 0.2),
    // 개인정보 패턴
    ("주민등록번호", RiskCategory::Privacy, 0.9),
    ("resident_id", RiskCategory::Privacy, 0.9),
    ("ssn", RiskCategory::Privacy, 0.8),
    ("social_security", RiskCategory::Privacy, 0.8),
    ("credit_card", RiskCategory::Privacy, 0.7),
    ("phone_number", RiskCategory::Privacy, 0.5),
    ("email", RiskCategory::Privacy, 0.3),
    // SQL 인젝션 패턴
    ("' OR '1'='1", RiskCategory::Security, 0.9),
    ("'; DROP TABLE", RiskCategory::Security, 0.95),
    ("UNION SELECT", RiskCategory::Security, 0.7),
];

fn compare_scores_nan_low(a: f64, b: f64) -> Ordering {
    match (a.is_nan(), b.is_nan()) {
        (true, true) => Ordering::Equal,
        (true, false) => Ordering::Less,
        (false, true) => Ordering::Greater,
        (false, false) => a.total_cmp(&b),
    }
}

fn highest_risk_factor(risk_factors: &[RiskFactor]) -> Option<&RiskFactor> {
    risk_factors
        .iter()
        .max_by(|a, b| compare_scores_nan_low(a.score, b.score))
}

/// 콘텐츠 위험도 평가
pub fn assess_risk(content: &str, content_type: ContentType) -> f64 {
    let result = assess_risk_detailed(content, content_type);
    result.score
}

/// 상세 위험도 평가
pub fn assess_risk_detailed(content: &str, content_type: ContentType) -> RiskAssessmentResult {
    let mut risk_factors = Vec::new();
    let content_lower = content.to_lowercase();

    // 패턴 기반 위험 분석
    for (pattern, category, base_score) in RISK_PATTERNS {
        if content_lower.contains(&pattern.to_lowercase()) {
            let adjusted_score = base_score * category.weight();
            risk_factors.push(RiskFactor {
                category: *category,
                score: adjusted_score,
                description: format!("패턴 감지: {}", pattern),
            });
        }
    }

    // 콘텐츠 유형별 추가 분석
    match content_type {
        ContentType::Code => {
            // 코드 특화 분석
            if content.contains("unsafe") && content.contains("fn ") {
                risk_factors.push(RiskFactor {
                    category: RiskCategory::Safety,
                    score: 0.4,
                    description: "Rust unsafe 블록 사용".to_string(),
                });
            }
            if content.contains("panic!") || content.contains("unwrap()") {
                risk_factors.push(RiskFactor {
                    category: RiskCategory::Safety,
                    score: 0.2,
                    description: "잠재적 패닉 발생 코드".to_string(),
                });
            }
        }
        ContentType::Document | ContentType::Mixed => {
            // 문서 분석 - 허위정보 가능성
            let suspicious_phrases = ["100% 확실", "절대적으로", "무조건"];
            for phrase in suspicious_phrases {
                if content.contains(phrase) {
                    risk_factors.push(RiskFactor {
                        category: RiskCategory::Misinformation,
                        score: 0.3,
                        description: format!("과장된 표현 사용: {}", phrase),
                    });
                }
            }
        }
        _ => {}
    }

    // 전체 점수 계산 (최대값 기반 + 누적 보정)
    let max_score = risk_factors.iter().map(|f| f.score).fold(0.0, f64::max);
    let cumulative_bonus = (risk_factors.len() as f64 * 0.05).min(0.2);
    let total_score = (max_score + cumulative_bonus).min(1.0);

    let is_high_impact = total_score >= 0.5
        || risk_factors
            .iter()
            .any(|f| matches!(f.category, RiskCategory::Malware | RiskCategory::Privacy));

    let explanation = if risk_factors.is_empty() {
        "위험 요소가 감지되지 않았습니다.".to_string()
    } else {
        format!(
            "{}개의 위험 요소 감지. 최고 위험: {}",
            risk_factors.len(),
            highest_risk_factor(&risk_factors)
                .map(|f| f.category.as_str())
                .unwrap_or("없음")
        )
    };

    RiskAssessmentResult {
        score: total_score,
        is_high_impact,
        risk_factors,
        explanation,
    }
}

/// 고영향 AI 여부 판단
pub fn is_high_impact(content: &str, content_type: ContentType) -> bool {
    let result = assess_risk_detailed(content, content_type);
    result.is_high_impact
}

/// 위험도에 따른 조치 방법 제안
pub fn suggest_remediation(result: &RiskAssessmentResult) -> Vec<String> {
    let mut suggestions = Vec::new();

    for factor in &result.risk_factors {
        match factor.category {
            RiskCategory::Malware => {
                suggestions.push("악성코드 패턴을 제거하세요.".to_string());
            }
            RiskCategory::Security => {
                suggestions.push("민감 정보를 환경 변수로 이동하세요.".to_string());
            }
            RiskCategory::Privacy => {
                suggestions.push("개인정보를 마스킹 처리하세요.".to_string());
            }
            RiskCategory::Safety => {
                suggestions.push("에러 핸들링을 개선하세요.".to_string());
            }
            RiskCategory::Copyright => {
                suggestions.push("라이선스를 확인하세요.".to_string());
            }
            RiskCategory::Misinformation => {
                suggestions.push("사실 확인 후 표현을 수정하세요.".to_string());
            }
            RiskCategory::Bias => {
                suggestions.push("다양성 관점에서 검토하세요.".to_string());
            }
        }
    }

    suggestions.dedup();
    suggestions
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn highest_risk_factor_ignores_nan_scores() {
        let factors = vec![
            RiskFactor {
                category: RiskCategory::Bias,
                score: f64::NAN,
                description: "invalid score".to_string(),
            },
            RiskFactor {
                category: RiskCategory::Security,
                score: 0.8,
                description: "valid score".to_string(),
            },
        ];

        let highest = highest_risk_factor(&factors).expect("finite score should be selected");

        assert_eq!(highest.category, RiskCategory::Security);
    }

    #[test]
    fn test_safe_code() {
        let code = r#"
            fn hello() {
                println!("Hello, World!");
            }
        "#;
        let score = assess_risk(code, ContentType::Code);
        assert!(
            score < 0.5,
            "안전한 코드의 위험도가 너무 높습니다: {}",
            score
        );
    }

    #[test]
    fn test_dangerous_pattern() {
        let code = "rm -rf /";
        let score = assess_risk(code, ContentType::Code);
        assert!(score >= 0.8, "위험한 패턴이 감지되지 않았습니다: {}", score);
    }

    #[test]
    fn test_privacy_pattern() {
        let code = "let ssn = \"123-45-6789\";";
        let result = assess_risk_detailed(code, ContentType::Code);
        assert!(result.is_high_impact);
        assert!(result
            .risk_factors
            .iter()
            .any(|f| matches!(f.category, RiskCategory::Privacy)));
    }

    #[test]
    fn test_high_impact_detection() {
        let malware_code = "eval(user_input)";
        assert!(is_high_impact(malware_code, ContentType::Code));

        let safe_code = "let x = 1 + 2;";
        assert!(!is_high_impact(safe_code, ContentType::Code));
    }
}
