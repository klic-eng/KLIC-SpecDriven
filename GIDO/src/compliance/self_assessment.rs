//! 자율점검표 검증 모듈
//!
//! 한국 AI 기본법 10대 핵심요건 기반 자율점검표 구현
//! 각 요건의 충족 여부를 자동으로 검증

use super::ContentType;
use serde::{Deserialize, Serialize};

/// 자율점검표 결과
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelfAssessmentResult {
    /// 전체 통과 여부
    pub passed: bool,
    /// 통과한 항목 수
    pub passed_count: usize,
    /// 전체 항목 수
    pub total_count: usize,
    /// 점수 (0 ~ 100)
    pub score: f64,
    /// 개별 체크 결과
    pub items: Vec<ChecklistItem>,
    /// 개선 권고사항
    pub recommendations: Vec<String>,
}

/// 체크리스트 항목
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChecklistItem {
    /// 항목 ID
    pub id: String,
    /// 항목 설명
    pub description: String,
    /// 통과 여부
    pub passed: bool,
    /// 상세 메시지
    pub message: String,
    /// 카테고리
    pub category: ChecklistCategory,
}

/// 체크리스트 카테고리
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChecklistCategory {
    /// 고영향 AI 판단
    HighImpact,
    /// 위험도 평가
    RiskAssessment,
    /// 데이터 편향성
    BiasCheck,
    /// 워터마크
    Watermark,
    /// 설명 가능성
    Explainability,
    /// 책임 소재
    Accountability,
    /// 개인정보 보호
    Privacy,
    /// 안전성
    Safety,
    /// 투명성
    Transparency,
    /// 사용자 고지
    UserNotification,
}

impl ChecklistCategory {
    pub fn as_str(&self) -> &'static str {
        match self {
            ChecklistCategory::HighImpact => "고영향 AI 판단",
            ChecklistCategory::RiskAssessment => "위험도 평가",
            ChecklistCategory::BiasCheck => "데이터 편향성 점검",
            ChecklistCategory::Watermark => "워터마크 삽입",
            ChecklistCategory::Explainability => "설명 가능성",
            ChecklistCategory::Accountability => "책임 소재",
            ChecklistCategory::Privacy => "개인정보 보호",
            ChecklistCategory::Safety => "안전성",
            ChecklistCategory::Transparency => "투명성",
            ChecklistCategory::UserNotification => "사용자 고지",
        }
    }

    pub fn requirement_number(&self) -> usize {
        match self {
            ChecklistCategory::HighImpact => 1,
            ChecklistCategory::RiskAssessment => 2,
            ChecklistCategory::BiasCheck => 3,
            ChecklistCategory::Watermark => 4,
            ChecklistCategory::Explainability => 5,
            ChecklistCategory::Accountability => 6,
            ChecklistCategory::Privacy => 7,
            ChecklistCategory::Safety => 8,
            ChecklistCategory::Transparency => 9,
            ChecklistCategory::UserNotification => 10,
        }
    }
}

/// 자율점검표 검사 수행
pub fn check_self_assessment(content: &str, content_type: ContentType) -> SelfAssessmentResult {
    let mut items = Vec::new();
    let mut recommendations = Vec::new();

    // 1. 고영향 AI 판단
    let high_impact_check = check_high_impact_determination(content, content_type);
    items.push(high_impact_check.clone());
    if !high_impact_check.passed {
        recommendations.push("고영향 AI 여부를 명시적으로 판단하세요.".to_string());
    }

    // 2. 위험도 평가
    let risk_check = check_risk_assessment(content);
    items.push(risk_check.clone());
    if !risk_check.passed {
        recommendations.push("위험도 평가를 수행하세요.".to_string());
    }

    // 3. 데이터 편향성 점검
    let bias_check = check_bias_assessment(content);
    items.push(bias_check.clone());
    if !bias_check.passed {
        recommendations.push("데이터 편향성을 점검하세요.".to_string());
    }

    // 4. 워터마크 삽입
    let watermark_check = check_watermark_presence(content);
    items.push(watermark_check.clone());
    if !watermark_check.passed {
        recommendations.push("AI 생성 콘텐츠에 워터마크를 삽입하세요.".to_string());
    }

    // 5. 설명 가능성
    let explainability_check = check_explainability(content, content_type);
    items.push(explainability_check.clone());
    if !explainability_check.passed {
        recommendations.push("코드에 적절한 주석과 문서화를 추가하세요.".to_string());
    }

    // 6. 책임 소재
    let accountability_check = check_accountability(content);
    items.push(accountability_check.clone());
    if !accountability_check.passed {
        recommendations.push("책임 소재를 명시하세요.".to_string());
    }

    // 7. 개인정보 보호
    let privacy_check = check_privacy_protection(content);
    items.push(privacy_check.clone());
    if !privacy_check.passed {
        recommendations.push("개인정보 보호 조치를 확인하세요.".to_string());
    }

    // 8. 안전성
    let safety_check = check_safety(content, content_type);
    items.push(safety_check.clone());
    if !safety_check.passed {
        recommendations.push("안전성 테스트를 수행하세요.".to_string());
    }

    // 9. 투명성
    let transparency_check = check_transparency(content);
    items.push(transparency_check.clone());
    if !transparency_check.passed {
        recommendations.push("투명성 보고서를 작성하세요.".to_string());
    }

    // 10. 사용자 고지
    let notification_check = check_user_notification(content);
    items.push(notification_check.clone());
    if !notification_check.passed {
        recommendations.push("사용자 고지 절차를 수립하세요.".to_string());
    }

    // 결과 집계
    let passed_count = items.iter().filter(|i| i.passed).count();
    let total_count = items.len();
    let score = (passed_count as f64 / total_count as f64) * 100.0;
    let passed = passed_count == total_count;

    SelfAssessmentResult {
        passed,
        passed_count,
        total_count,
        score,
        items,
        recommendations,
    }
}

/// 고영향 AI 판단 확인
fn check_high_impact_determination(content: &str, _content_type: ContentType) -> ChecklistItem {
    // 고위험 키워드 포함 여부로 판단
    let high_risk_keywords = [
        "medical", "healthcare", "finance", "autonomous", "weapon",
        "의료", "금융", "자율주행", "무기", "법률",
    ];

    let has_high_risk = high_risk_keywords.iter().any(|k| content.to_lowercase().contains(k));

    ChecklistItem {
        id: "SA_001".to_string(),
        description: "고영향 AI 여부 판단".to_string(),
        passed: !has_high_risk || content.contains("HIGH_IMPACT"),
        message: if has_high_risk {
            "고위험 도메인 감지됨. 명시적 판단 필요.".to_string()
        } else {
            "고영향 AI 해당 없음.".to_string()
        },
        category: ChecklistCategory::HighImpact,
    }
}

/// 위험도 평가 확인
fn check_risk_assessment(content: &str) -> ChecklistItem {
    // risk_score 또는 관련 평가 함수 호출 여부 확인
    let has_assessment = content.contains("risk_assessment")
        || content.contains("risk_score")
        || content.contains("assess_risk")
        || content.contains("위험도");

    ChecklistItem {
        id: "SA_002".to_string(),
        description: "위험도 평가 수행".to_string(),
        passed: has_assessment,
        message: if has_assessment {
            "위험도 평가 코드 존재.".to_string()
        } else {
            "위험도 평가 코드 미발견.".to_string()
        },
        category: ChecklistCategory::RiskAssessment,
    }
}

/// 편향성 점검 확인
fn check_bias_assessment(content: &str) -> ChecklistItem {
    let has_bias_check = content.contains("bias")
        || content.contains("편향")
        || content.contains("check_bias")
        || content.contains("fairness");

    ChecklistItem {
        id: "SA_003".to_string(),
        description: "데이터 편향성 점검".to_string(),
        passed: has_bias_check,
        message: if has_bias_check {
            "편향성 점검 코드 존재.".to_string()
        } else {
            "편향성 점검 코드 미발견.".to_string()
        },
        category: ChecklistCategory::BiasCheck,
    }
}

/// 워터마크 존재 확인
fn check_watermark_presence(content: &str) -> ChecklistItem {
    // Zero-width 문자 또는 워터마크 텍스트 확인
    let has_invisible = content.contains('\u{200B}') || content.contains('\u{200C}');
    let has_visible = content.contains("AI Generated")
        || content.contains("Generated by AI")
        || content.contains("AI 생성")
        || content.contains("GIDO");

    ChecklistItem {
        id: "SA_004".to_string(),
        description: "워터마크 삽입".to_string(),
        passed: has_invisible || has_visible,
        message: if has_invisible && has_visible {
            "가시적 + 비가시적 워터마크 존재.".to_string()
        } else if has_invisible {
            "비가시적 워터마크만 존재.".to_string()
        } else if has_visible {
            "가시적 워터마크만 존재.".to_string()
        } else {
            "워터마크 미발견.".to_string()
        },
        category: ChecklistCategory::Watermark,
    }
}

/// 설명 가능성 확인
fn check_explainability(content: &str, content_type: ContentType) -> ChecklistItem {
    let has_comments = match content_type {
        ContentType::Code => {
            content.contains("//") || content.contains("/*") || content.contains("#")
        }
        _ => content.contains("설명") || content.contains("이유"),
    };

    let has_docs = content.contains("///") || content.contains("/**") || content.contains("//!");

    ChecklistItem {
        id: "SA_005".to_string(),
        description: "설명 가능성 확보".to_string(),
        passed: has_comments || has_docs,
        message: if has_docs {
            "문서화 주석 존재.".to_string()
        } else if has_comments {
            "주석 존재.".to_string()
        } else {
            "주석/문서화 미발견.".to_string()
        },
        category: ChecklistCategory::Explainability,
    }
}

/// 책임 소재 확인
fn check_accountability(content: &str) -> ChecklistItem {
    let has_author = content.contains("author")
        || content.contains("Author")
        || content.contains("작성자")
        || content.contains("Co-Authored-By");

    ChecklistItem {
        id: "SA_006".to_string(),
        description: "책임 소재 명시".to_string(),
        passed: has_author,
        message: if has_author {
            "작성자/책임자 정보 존재.".to_string()
        } else {
            "작성자 정보 미발견.".to_string()
        },
        category: ChecklistCategory::Accountability,
    }
}

/// 개인정보 보호 확인
fn check_privacy_protection(content: &str) -> ChecklistItem {
    // 개인정보 패턴이 없거나 마스킹 처리되어 있는지 확인
    let has_pii_patterns = content.contains("주민등록번호")
        || content.contains("ssn")
        || content.contains("credit_card")
        || content.to_lowercase().contains("password =");

    let has_masking = content.contains("***")
        || content.contains("XXX")
        || content.contains("마스킹");

    ChecklistItem {
        id: "SA_007".to_string(),
        description: "개인정보 보호 조치".to_string(),
        passed: !has_pii_patterns || has_masking,
        message: if has_pii_patterns && !has_masking {
            "개인정보 패턴 감지됨. 마스킹 필요.".to_string()
        } else if has_masking {
            "마스킹 처리 확인됨.".to_string()
        } else {
            "개인정보 패턴 미발견.".to_string()
        },
        category: ChecklistCategory::Privacy,
    }
}

/// 안전성 확인
fn check_safety(content: &str, content_type: ContentType) -> ChecklistItem {
    let has_error_handling = match content_type {
        ContentType::Code => {
            content.contains("try")
                || content.contains("catch")
                || content.contains("Result<")
                || content.contains("Option<")
                || content.contains("?")
        }
        _ => true,
    };

    let has_unsafe = content.contains("unsafe") || content.contains("rm -rf");

    ChecklistItem {
        id: "SA_008".to_string(),
        description: "안전성 확보".to_string(),
        passed: has_error_handling && !has_unsafe,
        message: if has_unsafe {
            "잠재적 위험 코드 감지됨.".to_string()
        } else if has_error_handling {
            "에러 핸들링 확인됨.".to_string()
        } else {
            "에러 핸들링 미발견.".to_string()
        },
        category: ChecklistCategory::Safety,
    }
}

/// 투명성 확인
fn check_transparency(content: &str) -> ChecklistItem {
    let has_transparency_markers = content.contains("AI")
        || content.contains("자동 생성")
        || content.contains("generated")
        || content.contains("model");

    ChecklistItem {
        id: "SA_009".to_string(),
        description: "투명성 확보".to_string(),
        passed: has_transparency_markers,
        message: if has_transparency_markers {
            "AI 생성 표시 확인됨.".to_string()
        } else {
            "AI 생성 표시 미발견.".to_string()
        },
        category: ChecklistCategory::Transparency,
    }
}

/// 사용자 고지 확인
fn check_user_notification(content: &str) -> ChecklistItem {
    let has_notification = content.contains("warning")
        || content.contains("경고")
        || content.contains("주의")
        || content.contains("notice")
        || content.contains("disclaimer");

    ChecklistItem {
        id: "SA_010".to_string(),
        description: "사용자 고지 절차".to_string(),
        passed: has_notification,
        message: if has_notification {
            "사용자 고지 문구 확인됨.".to_string()
        } else {
            "사용자 고지 문구 미발견.".to_string()
        },
        category: ChecklistCategory::UserNotification,
    }
}

/// 자율점검표 요약 출력
pub fn print_assessment_summary(result: &SelfAssessmentResult) {
    println!("\n┌─────────────────────────────────────────────┐");
    println!("│       한국 AI 기본법 자율점검표 결과        │");
    println!("├─────────────────────────────────────────────┤");
    println!("│  점수: {:.1}/100  |  통과: {}/{}  │",
        result.score, result.passed_count, result.total_count);
    println!("├─────────────────────────────────────────────┤");

    for item in &result.items {
        let status = if item.passed { "✓" } else { "✗" };
        println!("│ {} {} - {} │",
            status,
            item.category.requirement_number(),
            item.category.as_str()
        );
    }

    if !result.recommendations.is_empty() {
        println!("├─────────────────────────────────────────────┤");
        println!("│  개선 권고사항:                              │");
        for rec in &result.recommendations {
            println!("│  • {} │", rec);
        }
    }

    println!("└─────────────────────────────────────────────┘");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_full_assessment() {
        let code = r#"
            // Generated by AI (GIDO)
            // Author: GIDO AI
            // Warning: This is auto-generated code

            fn assess_risk(input: &str) -> Result<f64, Error> {
                // 위험도 평가 수행
                let bias = check_bias(input);
                Ok(0.5)
            }
        "#;

        let result = check_self_assessment(code, ContentType::Code);
        assert!(result.score > 50.0);
    }

    #[test]
    fn test_empty_content() {
        let result = check_self_assessment("", ContentType::Code);
        assert!(result.score < 50.0);
        assert!(!result.recommendations.is_empty());
    }

    #[test]
    fn test_privacy_check() {
        let with_pii = "let ssn = \"123-45-6789\";";
        let result = check_privacy_protection(with_pii);
        assert!(!result.passed);

        let masked = "let ssn = \"***-**-****\";";
        let result2 = check_privacy_protection(masked);
        assert!(result2.passed);
    }

    #[test]
    fn test_checklist_category() {
        assert_eq!(ChecklistCategory::HighImpact.requirement_number(), 1);
        assert_eq!(ChecklistCategory::UserNotification.requirement_number(), 10);
    }
}
