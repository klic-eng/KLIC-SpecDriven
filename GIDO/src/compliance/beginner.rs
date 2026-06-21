//! 초보자용 AI 사용 가이드 모듈
//!
//! 한국 AI 기본법 10대 핵심요건을 쉽게 이해할 수 있도록
//! 초보자를 위한 간단한 체크리스트와 가이드를 제공합니다.
//!
//! ## 이 모듈의 목적
//! AI를 처음 사용하는 분들이 "이거 해도 되나?"라고 고민될 때
//! 간단한 질문으로 답을 얻을 수 있도록 도와드립니다.

use super::pii_filter;
use serde::{Deserialize, Serialize};

/// 초보자용 통합 체크 결과
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BeginnerCheckResult {
    /// 전체 안전 여부
    pub is_safe: bool,
    /// 각 카테고리별 결과
    pub categories: Vec<CategoryResult>,
    /// 최종 조언
    pub advice: String,
    /// 해도 되는 것 목록
    pub can_do: Vec<String>,
    /// 하면 안 되는 것 목록
    pub cannot_do: Vec<String>,
}

/// 카테고리별 결과
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CategoryResult {
    /// 카테고리 이름
    pub category: String,
    /// 통과 여부
    pub passed: bool,
    /// 설명
    pub explanation: String,
    /// 이모지
    pub emoji: String,
}

/// 초보자용 5가지 핵심 질문
#[derive(Debug, Clone)]
pub struct BeginnerQuestions {
    /// Q1: 개인정보가 포함되어 있나요?
    pub has_personal_info: bool,
    /// Q2: 다른 사람의 얼굴/목소리를 사용하나요?
    pub uses_others_face_voice: bool,
    /// Q3: 그 사람의 동의를 받았나요?
    pub has_consent: bool,
    /// Q4: AI로 만들었다고 표시할 건가요?
    pub will_disclose: bool,
    /// Q5: 회사 업무용인가요?
    pub is_for_work: bool,
}

impl Default for BeginnerQuestions {
    fn default() -> Self {
        Self {
            has_personal_info: false,
            uses_others_face_voice: false,
            has_consent: false,
            will_disclose: true,
            is_for_work: false,
        }
    }
}

/// 초보자용 빠른 체크
pub fn quick_beginner_check(questions: &BeginnerQuestions) -> BeginnerCheckResult {
    let mut categories = Vec::new();
    let mut can_do = Vec::new();
    let mut cannot_do = Vec::new();
    let mut is_safe = true;

    // 1. 개인정보 체크
    if questions.has_personal_info {
        is_safe = false;
        categories.push(CategoryResult {
            category: "개인정보".to_string(),
            passed: false,
            explanation: "주민번호, 계좌번호, 비밀번호 등은 AI에 절대 입력하면 안 됩니다."
                .to_string(),
            emoji: "🚫".to_string(),
        });
        cannot_do.push("주민번호, 계좌번호, 비밀번호를 AI에 입력하기".to_string());
    } else {
        categories.push(CategoryResult {
            category: "개인정보".to_string(),
            passed: true,
            explanation: "개인정보가 없습니다. 좋아요!".to_string(),
            emoji: "✅".to_string(),
        });
        can_do.push("일반적인 질문이나 텍스트 생성".to_string());
    }

    // 2. 딥페이크 체크
    if questions.uses_others_face_voice {
        if !questions.has_consent {
            is_safe = false;
            categories.push(CategoryResult {
                category: "얼굴/음성 합성".to_string(),
                passed: false,
                explanation:
                    "다른 사람의 동의 없이 얼굴/목소리를 합성하면 법적 처벌을 받을 수 있습니다!"
                        .to_string(),
                emoji: "🚫".to_string(),
            });
            cannot_do.push("동의 없이 타인의 얼굴/목소리 합성".to_string());
            cannot_do.push("유명인의 딥페이크 제작".to_string());
        } else if !questions.will_disclose {
            categories.push(CategoryResult {
                category: "얼굴/음성 합성".to_string(),
                passed: false,
                explanation: "동의는 받았지만 AI 표시가 필요합니다.".to_string(),
                emoji: "⚠️".to_string(),
            });
        } else {
            categories.push(CategoryResult {
                category: "얼굴/음성 합성".to_string(),
                passed: true,
                explanation: "동의도 있고 표시도 할 예정입니다. 좋아요!".to_string(),
                emoji: "✅".to_string(),
            });
        }
    } else {
        categories.push(CategoryResult {
            category: "얼굴/음성 합성".to_string(),
            passed: true,
            explanation: "타인의 얼굴/목소리를 사용하지 않습니다.".to_string(),
            emoji: "✅".to_string(),
        });
        can_do.push("내 얼굴/목소리로 AI 아바타 만들기".to_string());
        can_do.push("가상 캐릭터 생성".to_string());
    }

    // 3. AI 표시 체크
    if questions.will_disclose {
        categories.push(CategoryResult {
            category: "AI 표시".to_string(),
            passed: true,
            explanation: "AI로 만들었다고 표시할 예정입니다. 좋습니다!".to_string(),
            emoji: "✅".to_string(),
        });
        can_do.push("AI 생성 콘텐츠를 블로그/유튜브에 올리기 (표시 후)".to_string());
    } else {
        categories.push(CategoryResult {
            category: "AI 표시".to_string(),
            passed: false,
            explanation: "AI로 만들었다는 표시를 하는 것이 좋습니다.".to_string(),
            emoji: "⚠️".to_string(),
        });
    }

    // 4. 회사 업무용 체크
    if questions.is_for_work {
        categories.push(CategoryResult {
            category: "회사 업무용".to_string(),
            passed: true,
            explanation: "회사가 허용한 AI 도구만 사용하고, 기밀 정보는 입력하지 마세요."
                .to_string(),
            emoji: "ℹ️".to_string(),
        });
        cannot_do.push("회사 기밀을 외부 AI에 입력".to_string());
        cannot_do.push("회사가 허용하지 않은 AI 도구 사용".to_string());
        can_do.push("회사가 허용한 도구로 문서 초안 작성".to_string());
    }

    // 최종 조언 생성
    let advice = if is_safe && categories.iter().all(|c| c.passed) {
        "✅ 안전합니다! AI를 사용해도 됩니다.".to_string()
    } else if !is_safe {
        "🚫 위험합니다! 위의 주의사항을 꼭 확인하세요.".to_string()
    } else {
        "⚠️ 주의가 필요합니다. 권장사항을 따라주세요.".to_string()
    };

    BeginnerCheckResult {
        is_safe,
        categories,
        advice,
        can_do,
        cannot_do,
    }
}

/// 텍스트 내용 기반 자동 체크
pub fn auto_check_content(content: &str) -> BeginnerCheckResult {
    // PII 체크
    let pii_result = pii_filter::check_pii(content);

    let mut questions = BeginnerQuestions {
        has_personal_info: pii_result.has_pii,
        uses_others_face_voice: false, // 텍스트에서는 판단 불가
        has_consent: true,
        will_disclose: true,
        is_for_work: false,
    };

    // 컨텍스트 분석으로 추가 판단
    let content_lower = content.to_lowercase();

    if content_lower.contains("회사")
        || content_lower.contains("업무")
        || content_lower.contains("직장")
    {
        questions.is_for_work = true;
    }

    quick_beginner_check(&questions)
}

/// 직장인용 체크리스트
pub fn office_worker_checklist() -> Vec<(&'static str, &'static str)> {
    vec![
        (
            "회사가 허용한 AI 도구만 사용하고 있나요?",
            "회사 정책을 먼저 확인하세요",
        ),
        (
            "주민번호, 계좌번호가 포함된 내용인가요?",
            "절대 AI에 입력하면 안 됩니다",
        ),
        (
            "고객 정보가 포함되어 있나요?",
            "고객 정보는 AI에 입력하지 마세요",
        ),
        (
            "회사 재무정보나 계약서 내용인가요?",
            "영업비밀은 입력하지 마세요",
        ),
        (
            "AI가 만든 결과를 검토했나요?",
            "반드시 사람이 최종 확인해야 합니다",
        ),
    ]
}

/// 크리에이터용 체크리스트
pub fn creator_checklist() -> Vec<(&'static str, &'static str)> {
    vec![
        (
            "AI 이미지/영상의 라이선스를 확인했나요?",
            "상업용은 라이선스 꼭 확인",
        ),
        (
            "AI로 만들었다고 표시할 건가요?",
            "'AI로 생성' 문구 추가 권장",
        ),
        (
            "다른 사람 얼굴/목소리를 합성했나요?",
            "본인 동의 없으면 절대 안 됨",
        ),
        (
            "특정 작가/브랜드 스타일을 따라했나요?",
            "상업 콘텐츠에서는 주의",
        ),
        (
            "유명인을 대상으로 한 콘텐츠인가요?",
            "유명인 합성은 법적 위험 높음",
        ),
    ]
}

/// 콘솔에 결과 출력
pub fn print_beginner_result(result: &BeginnerCheckResult) {
    println!("\n╔═══════════════════════════════════════════════╗");
    println!("║       🔰 AI 사용 안전 체크 결과               ║");
    println!("╠═══════════════════════════════════════════════╣");

    for cat in &result.categories {
        println!(
            "║  {} {} - {}",
            cat.emoji,
            cat.category,
            if cat.passed { "✓" } else { "✗" }
        );
        println!("║    └ {}", cat.explanation);
    }

    println!("╠═══════════════════════════════════════════════╣");
    println!("║  📋 최종 결과: {}", result.advice);

    if !result.can_do.is_empty() {
        println!("╠═══════════════════════════════════════════════╣");
        println!("║  ✅ 해도 되는 것:");
        for item in &result.can_do {
            println!("║    • {}", item);
        }
    }

    if !result.cannot_do.is_empty() {
        println!("╠═══════════════════════════════════════════════╣");
        println!("║  🚫 하면 안 되는 것:");
        for item in &result.cannot_do {
            println!("║    • {}", item);
        }
    }

    println!("╚═══════════════════════════════════════════════╝");
}

/// 직장인용 체크리스트 출력
pub fn print_office_checklist() {
    println!("\n╔═══════════════════════════════════════════════╗");
    println!("║       👔 직장인 AI 사용 체크리스트            ║");
    println!("╠═══════════════════════════════════════════════╣");
    for (question, hint) in office_worker_checklist() {
        println!("║  ☐ {}", question);
        println!("║    💡 {}", hint);
    }
    println!("╚═══════════════════════════════════════════════╝");
}

/// 크리에이터용 체크리스트 출력
pub fn print_creator_checklist() {
    println!("\n╔═══════════════════════════════════════════════╗");
    println!("║       🎨 크리에이터 AI 사용 체크리스트        ║");
    println!("╠═══════════════════════════════════════════════╣");
    for (question, hint) in creator_checklist() {
        println!("║  ☐ {}", question);
        println!("║    💡 {}", hint);
    }
    println!("╚═══════════════════════════════════════════════╝");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_safe_questions() {
        let questions = BeginnerQuestions {
            has_personal_info: false,
            uses_others_face_voice: false,
            has_consent: true,
            will_disclose: true,
            is_for_work: false,
        };
        let result = quick_beginner_check(&questions);
        assert!(result.is_safe);
    }

    #[test]
    fn test_dangerous_personal_info() {
        let questions = BeginnerQuestions {
            has_personal_info: true,
            uses_others_face_voice: false,
            has_consent: true,
            will_disclose: true,
            is_for_work: false,
        };
        let result = quick_beginner_check(&questions);
        assert!(!result.is_safe);
    }

    #[test]
    fn test_dangerous_deepfake() {
        let questions = BeginnerQuestions {
            has_personal_info: false,
            uses_others_face_voice: true,
            has_consent: false,
            will_disclose: false,
            is_for_work: false,
        };
        let result = quick_beginner_check(&questions);
        assert!(!result.is_safe);
    }

    #[test]
    fn test_auto_check_safe() {
        let result = auto_check_content("안녕하세요. 오늘 날씨가 좋네요.");
        assert!(result.is_safe);
    }

    #[test]
    fn test_auto_check_pii() {
        let content = format!("비밀번호는 {} = '{}' 입니다.", "password", "test123");
        let result = auto_check_content(&content);
        assert!(!result.is_safe);
    }

    #[test]
    fn test_checklists_not_empty() {
        assert!(!office_worker_checklist().is_empty());
        assert!(!creator_checklist().is_empty());
    }
}
