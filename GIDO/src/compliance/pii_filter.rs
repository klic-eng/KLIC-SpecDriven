//! 개인정보(PII) 필터링 모듈
//!
//! 한국 AI 기본법 KLAW_024~030 준수
//! AI에 절대로 입력해서는 안 되는 정보를 감지하고 경고
//!
//! ## 초보자 가이드
//! 이 모듈은 다음 정보가 포함되어 있는지 자동으로 검사합니다:
//! - 주민등록번호, 여권번호, 운전면허번호
//! - 계좌번호, 카드번호, 비밀번호
//! - 의료정보, 건강검진 결과
//! - 회사 기밀 (재무제표, 계약서 등)

use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// PII 검사 결과
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PiiCheckResult {
    /// 위험한 PII 감지 여부
    pub has_pii: bool,
    /// AI 입력 허용 여부
    pub allow_ai_input: bool,
    /// 감지된 PII 목록
    pub detected_items: Vec<DetectedPii>,
    /// 초보자용 경고 메시지
    pub beginner_warning: Option<String>,
    /// 권장 조치
    pub recommendations: Vec<String>,
}

/// 감지된 PII 항목
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectedPii {
    /// PII 유형
    pub pii_type: PiiType,
    /// 감지된 위치 (대략적인 문자 위치)
    pub position: usize,
    /// 마스킹된 미리보기
    pub masked_preview: String,
    /// 심각도
    pub severity: PiiSeverity,
    /// 관련 법규
    pub legal_basis: String,
}

/// PII 유형
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PiiType {
    // 절대 금지 (ABSOLUTE)
    /// 주민등록번호
    ResidentId,
    /// 여권번호
    PassportNumber,
    /// 운전면허번호
    DriverLicense,
    /// 외국인등록번호
    ForeignerId,

    // 금융정보 (ABSOLUTE)
    /// 계좌번호
    BankAccount,
    /// 카드번호
    CreditCard,
    /// CVV/CVC
    CardCvv,
    /// 비밀번호/PIN
    Password,
    /// OTP/인증번호
    Otp,

    // 민감정보 (ABSOLUTE)
    /// 의료정보
    MedicalInfo,
    /// 건강검진
    HealthCheckup,

    // 회사기밀 (CRITICAL)
    /// 재무정보
    FinancialData,
    /// 급여정보
    SalaryInfo,
    /// 인사정보
    HrInfo,
    /// 계약정보
    ContractInfo,
    /// 소스코드/영업비밀
    TradeSecret,

    // 개인정보 (HIGH)
    /// 전화번호
    PhoneNumber,
    /// 이메일
    Email,
    /// 주소
    Address,
}

impl PiiType {
    pub fn as_str(&self) -> &'static str {
        match self {
            PiiType::ResidentId => "주민등록번호",
            PiiType::PassportNumber => "여권번호",
            PiiType::DriverLicense => "운전면허번호",
            PiiType::ForeignerId => "외국인등록번호",
            PiiType::BankAccount => "계좌번호",
            PiiType::CreditCard => "카드번호",
            PiiType::CardCvv => "CVV/CVC",
            PiiType::Password => "비밀번호/PIN",
            PiiType::Otp => "OTP/인증번호",
            PiiType::MedicalInfo => "의료정보",
            PiiType::HealthCheckup => "건강검진",
            PiiType::FinancialData => "재무정보",
            PiiType::SalaryInfo => "급여정보",
            PiiType::HrInfo => "인사정보",
            PiiType::ContractInfo => "계약정보",
            PiiType::TradeSecret => "소스코드/영업비밀",
            PiiType::PhoneNumber => "전화번호",
            PiiType::Email => "이메일",
            PiiType::Address => "주소",
        }
    }

    pub fn beginner_explanation(&self) -> &'static str {
        match self {
            PiiType::ResidentId => "주민등록번호는 절대 AI에 입력하면 안 됩니다. 법적 문제가 될 수 있어요!",
            PiiType::PassportNumber => "여권번호도 개인을 특정할 수 있는 중요한 정보입니다.",
            PiiType::DriverLicense => "운전면허번호는 신분증명에 사용되므로 위험합니다.",
            PiiType::BankAccount => "계좌번호가 유출되면 금융 사기에 악용될 수 있습니다.",
            PiiType::CreditCard => "카드번호는 절대 입력하지 마세요. 결제 사기 위험!",
            PiiType::Password => "비밀번호를 AI에 알려주면 보안이 무너집니다.",
            PiiType::MedicalInfo => "의료정보는 가장 민감한 개인정보입니다.",
            PiiType::FinancialData => "회사 재무정보는 영업비밀입니다.",
            PiiType::SalaryInfo => "급여정보는 타인에게 알려지면 안 되는 정보입니다.",
            PiiType::TradeSecret => "회사 소스코드나 영업비밀을 외부 AI에 입력하면 안 됩니다.",
            _ => "이 정보는 개인정보보호법에 따라 보호됩니다.",
        }
    }

    pub fn severity(&self) -> PiiSeverity {
        match self {
            PiiType::ResidentId
            | PiiType::PassportNumber
            | PiiType::DriverLicense
            | PiiType::ForeignerId
            | PiiType::BankAccount
            | PiiType::CreditCard
            | PiiType::CardCvv
            | PiiType::Password
            | PiiType::Otp
            | PiiType::MedicalInfo
            | PiiType::HealthCheckup => PiiSeverity::Absolute,

            PiiType::FinancialData
            | PiiType::SalaryInfo
            | PiiType::HrInfo
            | PiiType::ContractInfo
            | PiiType::TradeSecret => PiiSeverity::Critical,

            PiiType::PhoneNumber
            | PiiType::Email
            | PiiType::Address => PiiSeverity::High,
        }
    }

    pub fn legal_basis(&self) -> &'static str {
        match self {
            PiiType::ResidentId
            | PiiType::PassportNumber
            | PiiType::DriverLicense
            | PiiType::ForeignerId => "개인정보보호법 제24조 (고유식별정보)",

            PiiType::BankAccount
            | PiiType::CreditCard
            | PiiType::CardCvv => "전자금융거래법, 신용정보법",

            PiiType::MedicalInfo
            | PiiType::HealthCheckup => "개인정보보호법 제23조 (민감정보)",

            _ => "개인정보보호법",
        }
    }
}

/// PII 심각도
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PiiSeverity {
    /// 절대 금지 - AI 입력 불가
    Absolute,
    /// 매우 위험 - 회사 기밀
    Critical,
    /// 위험 - 개인정보
    High,
    /// 주의 - 일반 정보
    Medium,
}

impl PiiSeverity {
    pub fn as_str(&self) -> &'static str {
        match self {
            PiiSeverity::Absolute => "절대금지",
            PiiSeverity::Critical => "매우위험",
            PiiSeverity::High => "위험",
            PiiSeverity::Medium => "주의",
        }
    }
}

/// PII 패턴 정의
struct PiiPattern {
    pii_type: PiiType,
    patterns: Vec<&'static str>,
    regex_pattern: Option<&'static str>,
}

/// 주민등록번호 패턴 (YYMMDD-NNNNNNN)
fn is_resident_id(text: &str) -> Vec<usize> {
    let mut positions = Vec::new();

    // 패턴: 6자리-7자리 또는 6자리 7자리
    let chars: Vec<char> = text.chars().collect();
    for i in 0..chars.len().saturating_sub(13) {
        let slice: String = chars[i..i + 14].iter().collect();

        // YYMMDD-NNNNNNN 형식
        if slice.len() >= 14 {
            let first_six: String = slice.chars().take(6).collect();
            let sep = slice.chars().nth(6);
            let last_seven: String = slice.chars().skip(7).take(7).collect();

            if first_six.chars().all(|c| c.is_ascii_digit())
                && (sep == Some('-') || sep == Some(' '))
                && last_seven.chars().all(|c| c.is_ascii_digit())
            {
                positions.push(i);
            }
        }
    }

    positions
}

/// 카드번호 패턴 (4자리-4자리-4자리-4자리)
fn is_credit_card(text: &str) -> Vec<usize> {
    let mut positions = Vec::new();
    let text_lower = text.to_lowercase();

    // 간단한 16자리 숫자 패턴 검색
    let mut digit_count = 0;
    let mut start_pos = 0;

    for (i, ch) in text.chars().enumerate() {
        if ch.is_ascii_digit() {
            if digit_count == 0 {
                start_pos = i;
            }
            digit_count += 1;

            if digit_count == 16 {
                positions.push(start_pos);
                digit_count = 0;
            }
        } else if ch == '-' || ch == ' ' {
            // 구분자는 무시
        } else {
            digit_count = 0;
        }
    }

    // 키워드 기반 검색
    let keywords = ["카드번호", "card number", "cardnumber", "creditcard"];
    for keyword in keywords {
        if let Some(pos) = text_lower.find(keyword) {
            if !positions.contains(&pos) {
                positions.push(pos);
            }
        }
    }

    positions
}

/// 계좌번호 패턴
fn is_bank_account(text: &str) -> Vec<usize> {
    let mut positions = Vec::new();
    let text_lower = text.to_lowercase();

    let keywords = ["계좌번호", "계좌", "account", "bankaccount", "예금주"];
    for keyword in keywords {
        if let Some(pos) = text_lower.find(keyword) {
            positions.push(pos);
        }
    }

    positions
}

/// 비밀번호 패턴
fn is_password(text: &str) -> Vec<usize> {
    let mut positions = Vec::new();
    let text_lower = text.to_lowercase();

    let keywords = [
        "password", "비밀번호", "패스워드", "pwd", "passwd",
        "pin", "secret", "credential", "비번",
        "password =", "password:", "pwd =", "pwd:",
    ];

    for keyword in keywords {
        if let Some(pos) = text_lower.find(keyword) {
            positions.push(pos);
        }
    }

    positions
}

/// 의료정보 패턴
fn is_medical_info(text: &str) -> Vec<usize> {
    let mut positions = Vec::new();
    let text_lower = text.to_lowercase();

    let keywords = [
        "의료기록", "진단서", "처방전", "의료정보", "병명",
        "건강검진", "검진결과", "혈액검사", "엑스레이", "ct",
        "diagnosis", "medical", "prescription", "health record",
    ];

    for keyword in keywords {
        if let Some(pos) = text_lower.find(keyword) {
            positions.push(pos);
        }
    }

    positions
}

/// 급여/인사정보 패턴
fn is_hr_info(text: &str) -> Vec<usize> {
    let mut positions = Vec::new();
    let text_lower = text.to_lowercase();

    let keywords = [
        "급여", "연봉", "월급", "인사평가", "징계", "호봉",
        "salary", "wage", "payroll", "hr record", "performance review",
    ];

    for keyword in keywords {
        if let Some(pos) = text_lower.find(keyword) {
            positions.push(pos);
        }
    }

    positions
}

/// 재무정보 패턴
fn is_financial_data(text: &str) -> Vec<usize> {
    let mut positions = Vec::new();
    let text_lower = text.to_lowercase();

    let keywords = [
        "재무제표", "손익계산서", "대차대조표", "매출액", "영업이익",
        "financial statement", "income statement", "balance sheet",
        "revenue", "operating income", "net profit",
    ];

    for keyword in keywords {
        if let Some(pos) = text_lower.find(keyword) {
            positions.push(pos);
        }
    }

    positions
}

/// 전화번호 패턴
fn is_phone_number(text: &str) -> Vec<usize> {
    let mut positions = Vec::new();

    // 한국 전화번호 패턴: 010-XXXX-XXXX, 02-XXX-XXXX 등
    let chars: Vec<char> = text.chars().collect();

    for i in 0..chars.len().saturating_sub(10) {
        let slice: String = chars[i..].iter().take(13).collect();

        // 010-XXXX-XXXX 패턴
        if slice.starts_with("010") || slice.starts_with("011")
            || slice.starts_with("02") || slice.starts_with("031")
        {
            let digits: String = slice.chars().filter(|c| c.is_ascii_digit()).collect();
            if digits.len() >= 10 && digits.len() <= 11 {
                positions.push(i);
            }
        }
    }

    positions
}

/// 이메일 패턴
fn is_email(text: &str) -> Vec<usize> {
    let mut positions = Vec::new();

    // 간단한 이메일 패턴 검색
    for (i, _) in text.match_indices('@') {
        if i > 0 {
            positions.push(i.saturating_sub(10));
        }
    }

    positions
}

/// 콘텐츠에서 PII 검사
pub fn check_pii(content: &str) -> PiiCheckResult {
    let mut detected_items = Vec::new();
    let mut pii_types_found: HashSet<PiiType> = HashSet::new();

    // 주민등록번호 검사
    for pos in is_resident_id(content) {
        detected_items.push(DetectedPii {
            pii_type: PiiType::ResidentId,
            position: pos,
            masked_preview: "XXXXXX-XXXXXXX".to_string(),
            severity: PiiSeverity::Absolute,
            legal_basis: PiiType::ResidentId.legal_basis().to_string(),
        });
        pii_types_found.insert(PiiType::ResidentId);
    }

    // 카드번호 검사
    for pos in is_credit_card(content) {
        detected_items.push(DetectedPii {
            pii_type: PiiType::CreditCard,
            position: pos,
            masked_preview: "XXXX-XXXX-XXXX-XXXX".to_string(),
            severity: PiiSeverity::Absolute,
            legal_basis: PiiType::CreditCard.legal_basis().to_string(),
        });
        pii_types_found.insert(PiiType::CreditCard);
    }

    // 계좌번호 검사
    for pos in is_bank_account(content) {
        detected_items.push(DetectedPii {
            pii_type: PiiType::BankAccount,
            position: pos,
            masked_preview: "[계좌번호]".to_string(),
            severity: PiiSeverity::Absolute,
            legal_basis: PiiType::BankAccount.legal_basis().to_string(),
        });
        pii_types_found.insert(PiiType::BankAccount);
    }

    // 비밀번호 검사
    for pos in is_password(content) {
        detected_items.push(DetectedPii {
            pii_type: PiiType::Password,
            position: pos,
            masked_preview: "[비밀번호]".to_string(),
            severity: PiiSeverity::Absolute,
            legal_basis: PiiType::Password.legal_basis().to_string(),
        });
        pii_types_found.insert(PiiType::Password);
    }

    // 의료정보 검사
    for pos in is_medical_info(content) {
        detected_items.push(DetectedPii {
            pii_type: PiiType::MedicalInfo,
            position: pos,
            masked_preview: "[의료정보]".to_string(),
            severity: PiiSeverity::Absolute,
            legal_basis: PiiType::MedicalInfo.legal_basis().to_string(),
        });
        pii_types_found.insert(PiiType::MedicalInfo);
    }

    // 급여/인사정보 검사
    for pos in is_hr_info(content) {
        detected_items.push(DetectedPii {
            pii_type: PiiType::SalaryInfo,
            position: pos,
            masked_preview: "[급여정보]".to_string(),
            severity: PiiSeverity::Critical,
            legal_basis: PiiType::SalaryInfo.legal_basis().to_string(),
        });
        pii_types_found.insert(PiiType::SalaryInfo);
    }

    // 재무정보 검사
    for pos in is_financial_data(content) {
        detected_items.push(DetectedPii {
            pii_type: PiiType::FinancialData,
            position: pos,
            masked_preview: "[재무정보]".to_string(),
            severity: PiiSeverity::Critical,
            legal_basis: PiiType::FinancialData.legal_basis().to_string(),
        });
        pii_types_found.insert(PiiType::FinancialData);
    }

    // 전화번호 검사
    for pos in is_phone_number(content) {
        detected_items.push(DetectedPii {
            pii_type: PiiType::PhoneNumber,
            position: pos,
            masked_preview: "010-****-****".to_string(),
            severity: PiiSeverity::High,
            legal_basis: PiiType::PhoneNumber.legal_basis().to_string(),
        });
        pii_types_found.insert(PiiType::PhoneNumber);
    }

    // 이메일 검사
    for pos in is_email(content) {
        detected_items.push(DetectedPii {
            pii_type: PiiType::Email,
            position: pos,
            masked_preview: "***@***.***".to_string(),
            severity: PiiSeverity::High,
            legal_basis: PiiType::Email.legal_basis().to_string(),
        });
        pii_types_found.insert(PiiType::Email);
    }

    // 중복 제거
    detected_items.sort_by_key(|d| d.position);
    detected_items.dedup_by_key(|d| d.position);

    // 결과 생성
    let has_pii = !detected_items.is_empty();
    let has_absolute = detected_items.iter().any(|d| d.severity == PiiSeverity::Absolute);
    let has_critical = detected_items.iter().any(|d| d.severity == PiiSeverity::Critical);

    let allow_ai_input = !has_absolute && !has_critical;

    let beginner_warning = if has_absolute {
        Some("🚨 절대 AI에 입력하면 안 되는 정보가 감지되었습니다! 주민번호, 카드번호, 비밀번호 등은 절대 입력하지 마세요.".to_string())
    } else if has_critical {
        Some("⚠️ 회사 기밀 정보가 감지되었습니다. 외부 AI 서비스에 입력하면 안 됩니다.".to_string())
    } else if has_pii {
        Some("ℹ️ 개인정보가 감지되었습니다. 가능하면 익명화 후 사용하세요.".to_string())
    } else {
        None
    };

    let mut recommendations = Vec::new();
    for pii_type in &pii_types_found {
        recommendations.push(pii_type.beginner_explanation().to_string());
    }

    if has_absolute {
        recommendations.push("이 정보를 제거하거나 마스킹(예: ***) 처리 후 다시 시도하세요.".to_string());
    }

    PiiCheckResult {
        has_pii,
        allow_ai_input,
        detected_items,
        beginner_warning,
        recommendations,
    }
}

/// PII 마스킹 처리
pub fn mask_pii(content: &str) -> String {
    let mut result = content.to_string();

    // 주민등록번호 마스킹
    // (실제 구현에서는 정규식 사용 권장)

    // 간단한 키워드 기반 마스킹
    let masks = [
        ("주민등록번호", "[주민번호-마스킹]"),
        ("계좌번호", "[계좌번호-마스킹]"),
        ("카드번호", "[카드번호-마스킹]"),
        ("비밀번호", "[비밀번호-마스킹]"),
        ("password", "[PASSWORD-MASKED]"),
    ];

    for (pattern, mask) in masks {
        result = result.replace(pattern, mask);
    }

    result
}

/// 초보자용 간단 체크
pub fn quick_check_for_beginners(content: &str) -> (bool, String) {
    let result = check_pii(content);

    if let Some(warning) = result.beginner_warning {
        (false, warning)
    } else {
        (true, "✅ 확인된 위험 정보가 없습니다. AI에 입력해도 됩니다.".to_string())
    }
}

/// 콘솔에 결과 출력
pub fn print_pii_check_result(result: &PiiCheckResult) {
    println!("\n┌─────────────────────────────────────────────┐");
    println!("│         개인정보(PII) 검사 결과             │");
    println!("├─────────────────────────────────────────────┤");

    if result.has_pii {
        println!("│  ⚠️  위험 정보 감지됨                       │");
        println!("│  AI 입력 허용: {}                          │",
            if result.allow_ai_input { "가능 (주의)" } else { "불가" });
    } else {
        println!("│  ✅ 위험 정보 없음                          │");
    }

    if !result.detected_items.is_empty() {
        println!("├─────────────────────────────────────────────┤");
        println!("│  감지된 항목:                               │");
        for item in &result.detected_items {
            println!("│  • {} [{}]",
                item.pii_type.as_str(),
                item.severity.as_str());
        }
    }

    if let Some(ref warning) = result.beginner_warning {
        println!("├─────────────────────────────────────────────┤");
        println!("│  {}", warning);
    }

    println!("└─────────────────────────────────────────────┘");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_no_pii() {
        let content = "안녕하세요. 오늘 날씨가 좋네요.";
        let result = check_pii(content);
        assert!(!result.has_pii);
        assert!(result.allow_ai_input);
    }

    #[test]
    fn test_resident_id_detection() {
        let content = "주민번호: 900101-1234567";
        let result = check_pii(content);
        assert!(result.has_pii);
        assert!(!result.allow_ai_input);
        assert!(result.detected_items.iter().any(|d| matches!(d.pii_type, PiiType::ResidentId)));
    }

    #[test]
    fn test_password_detection() {
        let content = "password = 'mysecret123'";
        let result = check_pii(content);
        assert!(result.has_pii);
        assert!(result.detected_items.iter().any(|d| matches!(d.pii_type, PiiType::Password)));
    }

    #[test]
    fn test_credit_card_detection() {
        let content = "카드번호: 1234-5678-9012-3456";
        let result = check_pii(content);
        assert!(result.has_pii);
        assert!(!result.allow_ai_input);
    }

    #[test]
    fn test_medical_info_detection() {
        let content = "건강검진 결과 정상입니다.";
        let result = check_pii(content);
        assert!(result.has_pii);
        assert!(!result.allow_ai_input);
    }

    #[test]
    fn test_quick_check_safe() {
        let (safe, _) = quick_check_for_beginners("안녕하세요");
        assert!(safe);
    }

    #[test]
    fn test_quick_check_dangerous() {
        let (safe, warning) = quick_check_for_beginners("password = 'test'");
        assert!(!safe);
        assert!(warning.contains("절대") || warning.contains("AI"));
    }
}
