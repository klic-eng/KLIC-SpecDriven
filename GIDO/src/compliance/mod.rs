//! AI 기본법 준수 모듈
//!
//! GIDO Constitution v3.0 및 한국 AI 기본법(2026) 준수를 위한 모듈
//!
//! 주요 기능:
//! - 헌법 검증 (Constitution Checking) - 제9장, 제10장
//! - 고영향 AI 위험도 평가 (Risk Assessment)
//! - 데이터 편향성 필터링 (Bias Filtering)
//! - 콘텐츠 워터마크 삽입 (Watermarking)
//! - 자율점검표 검증 (Self-Assessment)
//!
//! 참고: Claude 헌법은 모델에 내장되어 자동 적용됩니다 (2026-01-22 Anthropic 발표)

pub mod constitution;
pub mod risk_assessment;
pub mod bias_filter;
pub mod watermark;
pub mod self_assessment;
pub mod pii_filter;
pub mod deepfake;
pub mod beginner;

pub use self_assessment::*;

use serde::{Deserialize, Serialize};

/// 준법성 검사 결과
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceResult {
    /// 전체 통과 여부
    pub passed: bool,
    /// 위험도 점수 (0.0 ~ 1.0)
    pub risk_score: f64,
    /// 위반 항목 목록
    pub violations: Vec<ComplianceViolation>,
    /// 경고 항목 목록
    pub warnings: Vec<ComplianceWarning>,
    /// 자율점검표 결과
    pub checklist: SelfAssessmentResult,
}

/// 준법성 위반 항목
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceViolation {
    /// 규칙 ID (예: K-LAW_001)
    pub rule_id: String,
    /// 규칙 설명
    pub description: String,
    /// 심각도
    pub severity: Severity,
    /// 조치 방법
    pub remediation: String,
}

/// 준법성 경고 항목
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceWarning {
    /// 규칙 ID
    pub rule_id: String,
    /// 경고 메시지
    pub message: String,
    /// 권장 조치
    pub recommendation: String,
}

/// 심각도 레벨
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Severity {
    Critical,
    High,
    Medium,
    Low,
}

impl Severity {
    pub fn as_str(&self) -> &'static str {
        match self {
            Severity::Critical => "CRITICAL",
            Severity::High => "HIGH",
            Severity::Medium => "MEDIUM",
            Severity::Low => "LOW",
        }
    }
}

/// AI 콘텐츠 유형
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ContentType {
    Code,
    Document,
    Image,
    Video,
    Audio,
    Mixed,
}

/// 준법성 검사기
pub struct ComplianceChecker {
    /// 위험도 평가 임계값 (기본: 0.8)
    pub risk_threshold: f64,
    /// 워터마크 활성화 여부
    pub watermark_enabled: bool,
    /// 편향성 필터 활성화 여부
    pub bias_filter_enabled: bool,
}

impl Default for ComplianceChecker {
    fn default() -> Self {
        Self {
            risk_threshold: 0.8,
            watermark_enabled: true,
            bias_filter_enabled: true,
        }
    }
}

impl ComplianceChecker {
    /// 새 준법성 검사기 생성
    pub fn new() -> Self {
        Self::default()
    }

    /// 위험도 임계값 설정
    pub fn with_risk_threshold(mut self, threshold: f64) -> Self {
        self.risk_threshold = threshold.clamp(0.0, 1.0);
        self
    }

    /// 전체 준법성 검사 수행
    pub fn check(&self, content: &str, content_type: ContentType) -> ComplianceResult {
        let mut violations = Vec::new();
        let mut warnings = Vec::new();

        // 1. 위험도 평가
        let risk_score = risk_assessment::assess_risk(content, content_type);

        if risk_score >= self.risk_threshold {
            violations.push(ComplianceViolation {
                rule_id: "K-LAW_003".to_string(),
                description: "위험 평가 점수가 임계값을 초과했습니다".to_string(),
                severity: Severity::Critical,
                remediation: format!(
                    "위험도 점수: {:.2} (임계값: {:.2}). 콘텐츠를 검토하고 수정하세요.",
                    risk_score, self.risk_threshold
                ),
            });
        }

        // 2. 편향성 검사
        if self.bias_filter_enabled {
            let bias_result = bias_filter::check_bias(content);
            if bias_result.has_bias {
                for bias in &bias_result.detected_biases {
                    warnings.push(ComplianceWarning {
                        rule_id: "K-LAW_011".to_string(),
                        message: format!("편향성 감지: {}", bias.category.as_str()),
                        recommendation: bias.suggestion.clone(),
                    });
                }
            }
        }

        // 3. 자율점검표 검증
        let checklist = self_assessment::check_self_assessment(content, content_type);

        // 4. 결과 종합
        let passed = violations.is_empty() && risk_score < self.risk_threshold;

        ComplianceResult {
            passed,
            risk_score,
            violations,
            warnings,
            checklist,
        }
    }

    /// 콘텐츠에 워터마크 삽입
    pub fn apply_watermark(&self, content: &str, content_type: ContentType) -> String {
        if !self.watermark_enabled {
            return content.to_string();
        }
        watermark::apply_watermark(content, content_type)
    }

    /// 콘텐츠가 고영향 AI인지 판단
    pub fn is_high_impact(&self, content: &str, content_type: ContentType) -> bool {
        risk_assessment::is_high_impact(content, content_type)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compliance_checker_default() {
        let checker = ComplianceChecker::new();
        assert_eq!(checker.risk_threshold, 0.8);
        assert!(checker.watermark_enabled);
        assert!(checker.bias_filter_enabled);
    }

    #[test]
    fn test_compliance_check_safe_content() {
        let checker = ComplianceChecker::new();
        let result = checker.check("fn hello() { println!(\"Hello\"); }", ContentType::Code);
        assert!(result.passed);
        assert!(result.risk_score < 0.8);
    }

    #[test]
    fn test_severity_as_str() {
        assert_eq!(Severity::Critical.as_str(), "CRITICAL");
        assert_eq!(Severity::High.as_str(), "HIGH");
        assert_eq!(Severity::Medium.as_str(), "MEDIUM");
        assert_eq!(Severity::Low.as_str(), "LOW");
    }
}
