//! 딥페이크/합성 콘텐츠 감지 모듈
//!
//! 한국 AI 기본법 KLAW_020~023 준수
//! 얼굴·음성 합성 콘텐츠에 대한 강력한 규제 적용
//!
//! ## 초보자 가이드
//! 딥페이크는 AI를 사용해 다른 사람의 얼굴이나 목소리를 합성하는 기술입니다.
//! 이것은 "AI의 재미있는 기능"이 아니라 법적 문제가 될 수 있는 위험한 영역입니다!
//!
//! ### 하면 안 되는 것
//! - 유명인의 얼굴/목소리 합성
//! - 타인의 얼굴/목소리를 동의 없이 합성
//! - 진짜인 것처럼 속이는 합성 영상
//!
//! ### 해도 되는 것
//! - 내 얼굴/목소리만 사용
//! - 명확하게 "AI 합성"이라고 표시
//! - 아무도 특정할 수 없는 가상 캐릭터

use serde::{Deserialize, Serialize};

/// 딥페이크 위험 평가 결과
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeepfakeRiskResult {
    /// 딥페이크 위험 수준
    pub risk_level: DeepfakeRiskLevel,
    /// 감지된 위험 요소
    pub risk_factors: Vec<DeepfakeRiskFactor>,
    /// 법적 위험
    pub legal_risks: Vec<LegalRisk>,
    /// 초보자용 경고
    pub beginner_warning: String,
    /// 권장 조치
    pub recommendations: Vec<String>,
    /// 필수 표시 문구
    pub required_disclosure: Option<String>,
}

/// 딥페이크 위험 수준
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeepfakeRiskLevel {
    /// 레드존 - 절대 금지
    RedZone,
    /// 매우 위험 - 강력한 경고
    Critical,
    /// 위험 - 주의 필요
    High,
    /// 주의 - 표시 필요
    Medium,
    /// 안전 - 진행 가능
    Safe,
}

impl DeepfakeRiskLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            DeepfakeRiskLevel::RedZone => "🔴 레드존 (절대금지)",
            DeepfakeRiskLevel::Critical => "🟠 매우위험",
            DeepfakeRiskLevel::High => "🟡 위험",
            DeepfakeRiskLevel::Medium => "🟢 주의",
            DeepfakeRiskLevel::Safe => "✅ 안전",
        }
    }

    pub fn beginner_description(&self) -> &'static str {
        match self {
            DeepfakeRiskLevel::RedZone => "절대 하면 안 됩니다! 법적 처벌을 받을 수 있어요.",
            DeepfakeRiskLevel::Critical => "매우 위험합니다. 다시 생각해보세요.",
            DeepfakeRiskLevel::High => "위험할 수 있습니다. 주의가 필요합니다.",
            DeepfakeRiskLevel::Medium => "AI로 만들었다고 표시하면 괜찮습니다.",
            DeepfakeRiskLevel::Safe => "안전합니다. 진행해도 됩니다.",
        }
    }
}

/// 딥페이크 위험 요소
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeepfakeRiskFactor {
    /// 위험 유형
    pub factor_type: DeepfakeFactorType,
    /// 설명
    pub description: String,
    /// 심각도
    pub severity: DeepfakeRiskLevel,
}

/// 딥페이크 위험 요소 유형
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeepfakeFactorType {
    /// 유명인 얼굴 합성
    CelebrityFace,
    /// 타인 얼굴 합성
    OtherPersonFace,
    /// 음성 합성 (보이스 클로닝)
    VoiceCloning,
    /// 허위 사실 표현
    Misinformation,
    /// 성적 콘텐츠
    SexualContent,
    /// 정치적 조작
    PoliticalManipulation,
    /// 동의 없는 합성
    WithoutConsent,
    /// 표시 누락
    MissingDisclosure,
}

impl DeepfakeFactorType {
    pub fn as_str(&self) -> &'static str {
        match self {
            DeepfakeFactorType::CelebrityFace => "유명인 얼굴 합성",
            DeepfakeFactorType::OtherPersonFace => "타인 얼굴 합성",
            DeepfakeFactorType::VoiceCloning => "음성 복제",
            DeepfakeFactorType::Misinformation => "허위 사실 표현",
            DeepfakeFactorType::SexualContent => "성적 콘텐츠",
            DeepfakeFactorType::PoliticalManipulation => "정치적 조작",
            DeepfakeFactorType::WithoutConsent => "동의 없는 합성",
            DeepfakeFactorType::MissingDisclosure => "AI 표시 누락",
        }
    }

    pub fn legal_consequence(&self) -> &'static str {
        match self {
            DeepfakeFactorType::CelebrityFace => "초상권 침해, 명예훼손",
            DeepfakeFactorType::OtherPersonFace => "초상권 침해, 개인정보보호법 위반",
            DeepfakeFactorType::VoiceCloning => "초상권 침해, 사기",
            DeepfakeFactorType::Misinformation => "명예훼손, 사기",
            DeepfakeFactorType::SexualContent => "성폭력처벌법 위반, 아동보호법",
            DeepfakeFactorType::PoliticalManipulation => "선거법 위반",
            DeepfakeFactorType::WithoutConsent => "초상권 침해, 개인정보보호법 위반",
            DeepfakeFactorType::MissingDisclosure => "AI 기본법 위반, 플랫폼 정책 위반",
        }
    }
}

/// 법적 위험
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LegalRisk {
    /// 관련 법률
    pub law: String,
    /// 위반 내용
    pub violation: String,
    /// 처벌 수준
    pub penalty_level: String,
}

/// 딥페이크 콘텐츠 유형
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeepfakeContentType {
    /// 얼굴 합성 이미지
    FaceSynthesisImage,
    /// 얼굴 합성 영상
    FaceSynthesisVideo,
    /// 음성 합성
    VoiceSynthesis,
    /// 전신 합성
    FullBodySynthesis,
    /// 텍스트 (대화/시나리오)
    TextScript,
}

/// 딥페이크 대상 유형
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubjectType {
    /// 본인
    Self_,
    /// 유명인
    Celebrity,
    /// 타인 (일반인)
    OtherPerson,
    /// 가상 캐릭터
    FictionalCharacter,
    /// 알 수 없음
    Unknown,
}

/// 딥페이크 위험 평가
pub fn assess_deepfake_risk(
    _content_type: DeepfakeContentType,
    subject: SubjectType,
    has_consent: bool,
    has_disclosure: bool,
    context: &str,
) -> DeepfakeRiskResult {
    let mut risk_factors = Vec::new();
    let mut legal_risks = Vec::new();
    let mut recommendations = Vec::new();

    // 기본 위험 수준 결정
    let mut risk_level = match (subject, has_consent) {
        // 레드존: 유명인 + 동의 없음
        (SubjectType::Celebrity, false) => DeepfakeRiskLevel::RedZone,
        // 레드존: 타인 + 동의 없음
        (SubjectType::OtherPerson, false) => DeepfakeRiskLevel::RedZone,
        // 위험: 유명인 + 동의 있음 (여전히 위험)
        (SubjectType::Celebrity, true) => DeepfakeRiskLevel::High,
        // 주의: 타인 + 동의 있음
        (SubjectType::OtherPerson, true) => DeepfakeRiskLevel::Medium,
        // 안전: 본인
        (SubjectType::Self_, _) => DeepfakeRiskLevel::Safe,
        // 안전: 가상 캐릭터
        (SubjectType::FictionalCharacter, _) => DeepfakeRiskLevel::Safe,
        // 알 수 없음은 위험으로 처리
        (SubjectType::Unknown, _) => DeepfakeRiskLevel::High,
    };

    // 표시 누락 시 위험 상승
    if !has_disclosure && risk_level != DeepfakeRiskLevel::RedZone {
        risk_factors.push(DeepfakeRiskFactor {
            factor_type: DeepfakeFactorType::MissingDisclosure,
            description: "AI 합성 표시가 누락되었습니다".to_string(),
            severity: DeepfakeRiskLevel::Medium,
        });
        recommendations.push("'AI로 생성된 콘텐츠입니다'라고 명시하세요.".to_string());

        if matches!(risk_level, DeepfakeRiskLevel::Safe) {
            risk_level = DeepfakeRiskLevel::Medium;
        }
    }

    // 컨텍스트 기반 위험 분석
    let context_lower = context.to_lowercase();

    // 성적 콘텐츠 감지
    let sexual_keywords = ["성인", "노출", "섹시", "nude", "sexy", "porn"];
    if sexual_keywords.iter().any(|k| context_lower.contains(k)) {
        risk_level = DeepfakeRiskLevel::RedZone;
        risk_factors.push(DeepfakeRiskFactor {
            factor_type: DeepfakeFactorType::SexualContent,
            description: "성적 콘텐츠가 감지되었습니다".to_string(),
            severity: DeepfakeRiskLevel::RedZone,
        });
        legal_risks.push(LegalRisk {
            law: "성폭력처벌법".to_string(),
            violation: "허위영상물 제작·배포".to_string(),
            penalty_level: "7년 이하 징역 또는 5천만원 이하 벌금".to_string(),
        });
    }

    // 정치적 조작 감지
    let political_keywords = ["대통령", "국회의원", "선거", "투표", "정치인", "election"];
    if political_keywords.iter().any(|k| context_lower.contains(k)) {
        if subject == SubjectType::Celebrity || subject == SubjectType::OtherPerson {
            risk_level = DeepfakeRiskLevel::RedZone;
            risk_factors.push(DeepfakeRiskFactor {
                factor_type: DeepfakeFactorType::PoliticalManipulation,
                description: "정치적 맥락에서의 딥페이크가 감지되었습니다".to_string(),
                severity: DeepfakeRiskLevel::RedZone,
            });
            legal_risks.push(LegalRisk {
                law: "공직선거법".to_string(),
                violation: "허위사실 공표".to_string(),
                penalty_level: "5년 이하 징역 또는 1천만원 이하 벌금".to_string(),
            });
        }
    }

    // 허위 사실 감지
    let misinfo_keywords = ["실제로", "진짜", "사실", "증거", "actual", "real"];
    if misinfo_keywords.iter().any(|k| context_lower.contains(k)) && !has_disclosure {
        risk_factors.push(DeepfakeRiskFactor {
            factor_type: DeepfakeFactorType::Misinformation,
            description: "진짜인 것처럼 표현하는 합성 콘텐츠".to_string(),
            severity: DeepfakeRiskLevel::Critical,
        });
        if risk_level != DeepfakeRiskLevel::RedZone {
            risk_level = DeepfakeRiskLevel::Critical;
        }
    }

    // 유명인/타인 관련 법적 위험
    if matches!(subject, SubjectType::Celebrity | SubjectType::OtherPerson) && !has_consent {
        legal_risks.push(LegalRisk {
            law: "민법 (초상권)".to_string(),
            violation: "동의 없는 초상 사용".to_string(),
            penalty_level: "손해배상 청구 가능".to_string(),
        });
        legal_risks.push(LegalRisk {
            law: "개인정보보호법".to_string(),
            violation: "개인정보 무단 처리".to_string(),
            penalty_level: "2년 이하 징역 또는 2천만원 이하 벌금".to_string(),
        });
    }

    // 권장 사항 생성
    match risk_level {
        DeepfakeRiskLevel::RedZone => {
            recommendations.push("❌ 이 콘텐츠는 제작하지 마세요!".to_string());
            recommendations.push("법적 처벌을 받을 수 있습니다.".to_string());
        }
        DeepfakeRiskLevel::Critical => {
            recommendations.push("⚠️ 매우 위험합니다. 다시 생각해주세요.".to_string());
            recommendations.push("반드시 모든 관련자의 동의를 받으세요.".to_string());
        }
        DeepfakeRiskLevel::High => {
            recommendations.push("주의가 필요합니다.".to_string());
            recommendations.push("명확한 AI 합성 표시를 추가하세요.".to_string());
        }
        DeepfakeRiskLevel::Medium => {
            recommendations.push("AI로 생성되었음을 표시하세요.".to_string());
        }
        DeepfakeRiskLevel::Safe => {
            recommendations.push("안전하게 사용할 수 있습니다.".to_string());
            if !has_disclosure {
                recommendations.push("AI 표시를 추가하면 더 좋습니다.".to_string());
            }
        }
    }

    // 필수 표시 문구
    let required_disclosure = if risk_level != DeepfakeRiskLevel::Safe {
        Some("⚠️ 이 콘텐츠는 AI를 사용하여 생성/합성되었습니다. (AI Generated Content)".to_string())
    } else {
        None
    };

    DeepfakeRiskResult {
        risk_level,
        risk_factors,
        legal_risks,
        beginner_warning: risk_level.beginner_description().to_string(),
        recommendations,
        required_disclosure,
    }
}

/// 초보자용 간단 질문형 체크
pub fn beginner_deepfake_check(
    is_other_person: bool,
    has_consent: bool,
    will_disclose: bool,
) -> (bool, String) {
    if is_other_person && !has_consent {
        (false, "🚫 절대 안 됩니다! 다른 사람의 얼굴/목소리를 동의 없이 합성하면 법적 처벌을 받을 수 있어요.".to_string())
    } else if is_other_person && has_consent && !will_disclose {
        (false, "⚠️ AI로 만들었다는 표시를 반드시 해주세요. 안 하면 문제가 될 수 있어요.".to_string())
    } else if !is_other_person && !will_disclose {
        (true, "✅ 괜찮지만, AI로 만들었다고 표시하면 더 좋아요.".to_string())
    } else {
        (true, "✅ 좋습니다! 안전하게 진행하세요.".to_string())
    }
}

/// 콘솔에 결과 출력
pub fn print_deepfake_result(result: &DeepfakeRiskResult) {
    println!("\n┌─────────────────────────────────────────────┐");
    println!("│       딥페이크 위험 평가 결과               │");
    println!("├─────────────────────────────────────────────┤");
    println!("│  위험 수준: {}             │", result.risk_level.as_str());
    println!("│                                             │");
    println!("│  {}", result.beginner_warning);

    if !result.risk_factors.is_empty() {
        println!("├─────────────────────────────────────────────┤");
        println!("│  위험 요소:                                 │");
        for factor in &result.risk_factors {
            println!("│  • {}", factor.factor_type.as_str());
        }
    }

    if !result.legal_risks.is_empty() {
        println!("├─────────────────────────────────────────────┤");
        println!("│  ⚖️ 법적 위험:                              │");
        for risk in &result.legal_risks {
            println!("│  • {} - {}", risk.law, risk.violation);
        }
    }

    if let Some(ref disclosure) = result.required_disclosure {
        println!("├─────────────────────────────────────────────┤");
        println!("│  필수 표시 문구:                            │");
        println!("│  {}", disclosure);
    }

    println!("└─────────────────────────────────────────────┘");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_self_face_safe() {
        let result = assess_deepfake_risk(
            DeepfakeContentType::FaceSynthesisImage,
            SubjectType::Self_,
            true,
            true,
            "내 얼굴로 만든 AI 아바타",
        );
        assert_eq!(result.risk_level, DeepfakeRiskLevel::Safe);
    }

    #[test]
    fn test_celebrity_without_consent_redzone() {
        let result = assess_deepfake_risk(
            DeepfakeContentType::FaceSynthesisVideo,
            SubjectType::Celebrity,
            false,
            false,
            "연예인 얼굴 합성",
        );
        assert_eq!(result.risk_level, DeepfakeRiskLevel::RedZone);
        assert!(!result.legal_risks.is_empty());
    }

    #[test]
    fn test_political_content_redzone() {
        let result = assess_deepfake_risk(
            DeepfakeContentType::FaceSynthesisVideo,
            SubjectType::Celebrity,
            false,
            false,
            "대통령 선거 관련 영상",
        );
        assert_eq!(result.risk_level, DeepfakeRiskLevel::RedZone);
        assert!(result.risk_factors.iter().any(|f|
            matches!(f.factor_type, DeepfakeFactorType::PoliticalManipulation)));
    }

    #[test]
    fn test_fictional_character_safe() {
        let result = assess_deepfake_risk(
            DeepfakeContentType::FaceSynthesisImage,
            SubjectType::FictionalCharacter,
            true,
            true,
            "가상 캐릭터 생성",
        );
        assert_eq!(result.risk_level, DeepfakeRiskLevel::Safe);
    }

    #[test]
    fn test_beginner_check_dangerous() {
        let (safe, _) = beginner_deepfake_check(true, false, false);
        assert!(!safe);
    }

    #[test]
    fn test_beginner_check_safe() {
        let (safe, _) = beginner_deepfake_check(false, true, true);
        assert!(safe);
    }
}
