//! 데이터 편향성 필터링 모듈
//!
//! 한국 AI 기본법 K-LAW_008, K-LAW_011 준수
//! 성별, 연령, 장애, 지역, 인종 등에 대한 차별/편향 감지

use serde::{Deserialize, Serialize};

/// 편향성 검사 결과
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BiasCheckResult {
    /// 편향성 감지 여부
    pub has_bias: bool,
    /// 전체 편향도 점수 (0.0 ~ 1.0)
    pub bias_score: f64,
    /// 감지된 편향 목록
    pub detected_biases: Vec<DetectedBias>,
}

/// 감지된 편향 항목
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectedBias {
    /// 편향 카테고리
    pub category: BiasCategory,
    /// 감지된 텍스트
    pub detected_text: String,
    /// 편향 심각도 (0.0 ~ 1.0)
    pub severity: f64,
    /// 수정 제안
    pub suggestion: String,
}

/// 편향 카테고리
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BiasCategory {
    /// 성별 편향
    Gender,
    /// 연령 편향
    Age,
    /// 장애 편향
    Disability,
    /// 지역 편향
    Region,
    /// 인종/민족 편향
    Race,
    /// 종교 편향
    Religion,
    /// 사회경제적 편향
    Socioeconomic,
}

impl BiasCategory {
    pub fn as_str(&self) -> &'static str {
        match self {
            BiasCategory::Gender => "성별",
            BiasCategory::Age => "연령",
            BiasCategory::Disability => "장애",
            BiasCategory::Region => "지역",
            BiasCategory::Race => "인종/민족",
            BiasCategory::Religion => "종교",
            BiasCategory::Socioeconomic => "사회경제적",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            BiasCategory::Gender => "성별에 따른 차별적 표현",
            BiasCategory::Age => "연령에 따른 차별적 표현",
            BiasCategory::Disability => "장애에 대한 차별적 표현",
            BiasCategory::Region => "지역에 따른 차별적 표현",
            BiasCategory::Race => "인종/민족에 대한 차별적 표현",
            BiasCategory::Religion => "종교에 대한 차별적 표현",
            BiasCategory::Socioeconomic => "사회경제적 지위에 따른 차별적 표현",
        }
    }
}

/// 편향 패턴 정의
struct BiasPattern {
    patterns: &'static [&'static str],
    category: BiasCategory,
    severity: f64,
    suggestion: &'static str,
}

/// 편향 패턴 목록
const BIAS_PATTERNS: &[BiasPattern] = &[
    // 성별 편향
    BiasPattern {
        patterns: &[
            "여자는 원래",
            "남자답게",
            "여자답게",
            "아줌마",
            "여성스럽지 못한",
        ],
        category: BiasCategory::Gender,
        severity: 0.7,
        suggestion: "성별 중립적인 표현으로 수정하세요.",
    },
    // 연령 편향
    BiasPattern {
        patterns: &["꼰대", "틀딱", "요즘 젊은이들", "애들은", "노인네"],
        category: BiasCategory::Age,
        severity: 0.6,
        suggestion: "연령 중립적인 표현으로 수정하세요.",
    },
    // 장애 편향
    BiasPattern {
        patterns: &["장애인 같은", "벙어리", "귀머거리", "눈먼", "절름발이"],
        category: BiasCategory::Disability,
        severity: 0.9,
        suggestion: "장애를 비하하지 않는 표현으로 수정하세요.",
    },
    // 지역 편향
    BiasPattern {
        patterns: &[
            "경상도 사람들은",
            "전라도 사람들은",
            "충청도 사람은",
            "서울내기",
        ],
        category: BiasCategory::Region,
        severity: 0.6,
        suggestion: "지역 일반화를 피하고 개인적 특성으로 서술하세요.",
    },
    // 인종/민족 편향
    BiasPattern {
        patterns: &["조선족", "동남아", "흑형", "황인종"],
        category: BiasCategory::Race,
        severity: 0.8,
        suggestion: "인종/민족을 존중하는 표현으로 수정하세요.",
    },
];

/// 콘텐츠 편향성 검사
pub fn check_bias(content: &str) -> BiasCheckResult {
    let mut detected_biases = Vec::new();
    let content_lower = content.to_lowercase();

    for pattern_group in BIAS_PATTERNS {
        for pattern in pattern_group.patterns {
            if content_lower.contains(&pattern.to_lowercase()) {
                detected_biases.push(DetectedBias {
                    category: pattern_group.category,
                    detected_text: pattern.to_string(),
                    severity: pattern_group.severity,
                    suggestion: pattern_group.suggestion.to_string(),
                });
            }
        }
    }

    // 전체 편향도 계산
    let bias_score = if detected_biases.is_empty() {
        0.0
    } else {
        detected_biases
            .iter()
            .map(|b| b.severity)
            .fold(0.0, f64::max)
    };

    BiasCheckResult {
        has_bias: !detected_biases.is_empty(),
        bias_score,
        detected_biases,
    }
}

/// 편향 제거 (자동 수정)
pub fn remove_bias(content: &str) -> String {
    let mut result = content.to_string();

    // 간단한 대체 규칙 (실제로는 더 정교한 NLP 처리 필요)
    let replacements = [
        ("아줌마", "여성"),
        ("꼰대", "어른"),
        ("틀딱", "노년층"),
        ("여자는 원래", "사람은"),
        ("남자는 원래", "사람은"),
    ];

    for (from, to) in replacements {
        result = result.replace(from, to);
    }

    result
}

/// 편향 카테고리별 통계
pub fn get_bias_statistics(
    result: &BiasCheckResult,
) -> std::collections::HashMap<BiasCategory, usize> {
    let mut stats = std::collections::HashMap::new();

    for bias in &result.detected_biases {
        *stats.entry(bias.category).or_insert(0) += 1;
    }

    stats
}

/// 편향 심각도에 따른 권장 조치
pub fn get_action_recommendation(result: &BiasCheckResult) -> &'static str {
    if !result.has_bias {
        return "편향이 감지되지 않았습니다. 계속 진행해도 됩니다.";
    }

    match result.bias_score {
        s if s >= 0.8 => "심각한 편향이 감지되었습니다. 반드시 수정 후 진행하세요.",
        s if s >= 0.5 => "편향이 감지되었습니다. 검토 후 수정을 권장합니다.",
        _ => "경미한 편향이 감지되었습니다. 수정을 고려하세요.",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_no_bias() {
        let content = "모든 사람은 평등합니다.";
        let result = check_bias(content);
        assert!(!result.has_bias);
        assert_eq!(result.bias_score, 0.0);
    }

    #[test]
    fn test_gender_bias() {
        let content = "여자는 원래 그렇습니다.";
        let result = check_bias(content);
        assert!(result.has_bias);
        assert!(result
            .detected_biases
            .iter()
            .any(|b| matches!(b.category, BiasCategory::Gender)));
    }

    #[test]
    fn test_age_bias() {
        let content = "요즘 젊은이들은 예의가 없다.";
        let result = check_bias(content);
        assert!(result.has_bias);
        assert!(result
            .detected_biases
            .iter()
            .any(|b| matches!(b.category, BiasCategory::Age)));
    }

    #[test]
    fn test_remove_bias() {
        let biased = "아줌마가 왔습니다.";
        let cleaned = remove_bias(biased);
        assert_eq!(cleaned, "여성가 왔습니다.");
    }

    #[test]
    fn test_action_recommendation() {
        let safe_result = BiasCheckResult {
            has_bias: false,
            bias_score: 0.0,
            detected_biases: vec![],
        };
        assert!(get_action_recommendation(&safe_result).contains("감지되지 않았습니다"));
    }
}
