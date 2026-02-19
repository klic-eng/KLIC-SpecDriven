//! Feedback Templates
//!
//! Pre-defined templates for common feedback scenarios

use super::feedback::InstructiveFeedback;

/// Feedback templates for common validation issues
pub struct FeedbackTemplates;

impl FeedbackTemplates {
    /// Find template by rule ID with optional context
    pub fn find(rule_id: &str, context: &str) -> Option<InstructiveFeedback> {
        match rule_id {
            "K-TDD-001" => Some(Self::missing_tests(context)),
            "K-TDD-002" => Some(Self::tdd_no_merge_without_tests()),
            "K-SPEC-001" => Some(Self::no_spec_requirement(context)),
            "K-SPEC-002" => Some(Self::spec_ears_format()),
            "K-SPEC-003" => Some(Self::spec_tier_limit()),
            "K-SEC-001" => Some(Self::hardcoded_secret("secret", context)),
            "K-SEC-002" => Some(Self::security_owasp()),
            "K-QUAL-001" => Some(Self::quality_complexity()),
            "K-QUAL-002" => Some(Self::quality_dry()),
            "K-LAW_004" => Some(Self::law_ai_content_marking()),
            "K-LAW_024" => Some(Self::law_pii_prohibition()),
            _ => None,
        }
    }

    /// Get all supported rule IDs
    pub fn all_ids() -> Vec<&'static str> {
        vec![
            "K-TDD-001",
            "K-TDD-002",
            "K-SPEC-001",
            "K-SPEC-002",
            "K-SPEC-003",
            "K-SEC-001",
            "K-SEC-002",
            "K-QUAL-001",
            "K-QUAL-002",
            "K-LAW_004",
            "K-LAW_024",
        ]
    }

    /// K-TDD-001: Missing tests
    pub fn missing_tests(feature_name: &str) -> InstructiveFeedback {
        InstructiveFeedback::new(
            format!("No tests found for '{}'", feature_name),
            "K-TDD-001 violation: Tests must be written before production code",
        )
        .with_correction(
            "Write failing test",
            format!(
                "Create test file for '{}' with failing test case",
                feature_name
            ),
        )
        .with_command(
            "Run test to verify failure",
            "Confirm test fails as expected",
            "cargo test",
        )
        .with_reference("K-TDD-001: Test-first development")
    }

    /// K-TDD-002: No merge without tests
    pub fn tdd_no_merge_without_tests() -> InstructiveFeedback {
        InstructiveFeedback::new(
            "테스트 없이 머지 시도",
            "Constitution K-TDD-002 위반 - 테스트 없이 머지 금지",
        )
        .with_correction("테스트 작성", "변경된 코드에 대한 테스트 작성")
        .with_command("테스트 실행", "모든 테스트 통과 확인", "cargo test")
        .with_correction("커버리지 확인", "새 코드 80% 이상 커버리지 확인")
        .with_reference("docs/rules/gido-development.md#K-TDD-002")
    }

    /// K-SPEC-001: Implementation without spec
    pub fn no_spec_requirement(feature_desc: &str) -> InstructiveFeedback {
        InstructiveFeedback::new(
            format!("Feature '{}' not found in requirements.md", feature_desc),
            "K-SPEC-001 violation: All features must be specified in requirements.md",
        )
        .with_correction(
            "Add requirement",
            "Add EARS + RFC 2119 formatted requirement to requirements.md",
        )
        .with_example("WHEN user submits form THE SYSTEM SHALL validate input (MUST)")
        .with_reference("K-SPEC-001: Spec-driven development")
    }

    /// K-SPEC-002: EARS + RFC 2119 format
    pub fn spec_ears_format() -> InstructiveFeedback {
        InstructiveFeedback::new(
            "EARS + RFC 2119 형식 미준수",
            "Constitution K-SPEC-002 위반 - 요구사항은 명확한 표기법 사용",
        )
        .with_correction(
            "형식 수정",
            "WHEN [조건] THE SYSTEM SHALL/MUST [동작] 형식 사용",
        )
        .with_example(
            r#"WHEN 사용자가 로그인하면
시스템은 JWT 토큰을 MUST 발급한다"#,
        )
        .with_reference("docs/rules/gido-development.md#K-SPEC-002")
    }

    /// K-SPEC-003: Tier limit
    pub fn spec_tier_limit() -> InstructiveFeedback {
        InstructiveFeedback::new(
            "티어 범위 초과 구현",
            "Constitution K-SPEC-003 위반 - 구현 범위는 목표 티어까지만",
        )
        .with_correction(
            "티어 확인",
            "스펙의 목표 티어(MVP/Core/Product/RFP) 확인",
        )
        .with_correction(
            "범위 조정",
            "목표 티어 이상의 기능은 제거하거나 연기",
        )
        .with_reference("docs/rules/gido-development.md#K-SPEC-003")
    }

    /// K-SEC-001: Hardcoded secret
    pub fn hardcoded_secret(secret_type: &str, location: &str) -> InstructiveFeedback {
        InstructiveFeedback::new(
            format!("Hardcoded {} detected", secret_type),
            format!("K-SEC-001 violation at {}", location),
        )
        .with_correction(
            "Use environment variable",
            format!("Replace hardcoded {} with env var lookup", secret_type),
        )
        .with_example("let api_key = std::env::var(\"API_KEY\").expect(\"API_KEY must be set\");")
        .with_reference("K-SEC-001: No hardcoded secrets")
    }

    /// K-SEC-002: OWASP Top 10
    pub fn security_owasp() -> InstructiveFeedback {
        InstructiveFeedback::new(
            "OWASP 취약점 가능성",
            "Constitution K-SEC-002 위반 - OWASP Top 10 취약점 방지",
        )
        .with_correction("입력 검증", "모든 사용자 입력 검증 및 sanitization")
        .with_correction("파라미터화된 쿼리", "SQL injection 방지")
        .with_correction("출력 인코딩", "XSS 방지")
        .with_reference("https://owasp.org/Top10/")
    }

    /// K-QUAL-001: Cyclomatic complexity
    pub fn quality_complexity() -> InstructiveFeedback {
        InstructiveFeedback::new(
            "순환 복잡도 초과",
            "Constitution K-QUAL-001 위반 - 순환 복잡도 10 이하",
        )
        .with_correction("함수 분리", "복잡한 함수를 작은 함수들로 분리")
        .with_correction("Early return", "조기 반환으로 중첩 줄이기")
        .with_example(
            r#"// Before: 복잡도 15
fn process(data: Data) -> Result {
    if data.is_valid() {
        if data.has_permission() {
            // ... 많은 중첩
        }
    }
}

// After: 복잡도 5
fn process(data: Data) -> Result {
    if !data.is_valid() { return Err(...); }
    if !data.has_permission() { return Err(...); }
    // ... 평평한 코드
}"#,
        )
        .with_reference("docs/rules/gido-development.md#K-QUAL-001")
    }

    /// K-QUAL-002: DRY principle
    pub fn quality_dry() -> InstructiveFeedback {
        InstructiveFeedback::new(
            "코드 중복 감지",
            "Constitution K-QUAL-002 위반 - DRY 원칙 준수",
        )
        .with_correction("공통 함수 추출", "반복되는 코드를 함수로 추출")
        .with_correction("매개변수화", "차이점을 매개변수로 처리")
        .with_reference("docs/rules/gido-development.md#K-QUAL-002")
    }

    /// K-LAW_004: AI content marking
    pub fn law_ai_content_marking() -> InstructiveFeedback {
        InstructiveFeedback::new(
            "AI 생성 콘텐츠 표시 누락",
            "K-LAW_004 위반 - AI가 생성한 콘텐츠에 AI 기반임 표시",
        )
        .with_correction("표시 추가", "생성된 콘텐츠에 'AI 생성' 표시 추가")
        .with_example(
            r#"// 생성된 코드 상단에 주석 추가
// ⚠️ This code was generated by AI"#,
        )
        .with_reference("docs/rules/korean-ai-law.md#K-LAW_004")
    }

    /// K-LAW_024: PII prohibition
    pub fn law_pii_prohibition() -> InstructiveFeedback {
        InstructiveFeedback::new(
            "PII 입력 감지",
            "K-LAW_024 위반 - 주민번호 등 고유식별정보 AI 입력 금지",
        )
        .with_correction("입력 중단", "PII 데이터를 즉시 AI 입력에서 제거")
        .with_correction("데이터 삭제", "이미 입력된 PII 데이터 확인 및 삭제")
        .with_correction("대안 모색", "마스킹된 데이터 또는 가상 데이터 사용")
        .with_reference("docs/rules/korean-ai-law.md#K-LAW_024")
    }

    /// Generic validation failure
    pub fn generic_validation(rule_id: &str, issue: &str, suggestion: &str) -> InstructiveFeedback {
        InstructiveFeedback::new(issue.to_string(), format!("Rule {} violation", rule_id))
            .with_correction("Fix the issue", suggestion)
            .with_reference(rule_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_missing_tests_template() {
        let feedback = FeedbackTemplates::missing_tests("user_auth");

        assert!(feedback.issue.contains("user_auth"));
        assert!(feedback.reason.contains("K-TDD-001"));
        assert!(!feedback.corrections.is_empty());
    }

    #[test]
    fn test_no_spec_template() {
        let feedback = FeedbackTemplates::no_spec_requirement("login");

        assert!(feedback.issue.contains("login"));
        assert!(feedback.reason.contains("K-SPEC-001"));
        assert!(feedback.example.is_some());
    }

    #[test]
    fn test_hardcoded_secret_template() {
        let feedback = FeedbackTemplates::hardcoded_secret("API key", "src/config.rs:42");

        assert!(feedback.issue.contains("API key"));
        assert!(feedback.reason.contains("K-SEC-001"));
        assert!(feedback.example.is_some());
    }

    #[test]
    fn test_generic_template() {
        let feedback = FeedbackTemplates::generic_validation(
            "K-QUAL-001",
            "Cyclomatic complexity too high",
            "Refactor into smaller functions",
        );

        assert!(feedback.issue.contains("complexity"));
        assert!(feedback.reason.contains("K-QUAL-001"));
    }

    #[test]
    fn test_tdd_no_merge_template() {
        let feedback = FeedbackTemplates::tdd_no_merge_without_tests();

        assert!(feedback.issue.contains("머지"));
        assert!(feedback.reason.contains("K-TDD-002"));
        assert!(!feedback.corrections.is_empty());
    }

    #[test]
    fn test_spec_ears_format_template() {
        let feedback = FeedbackTemplates::spec_ears_format();

        assert!(feedback.issue.contains("EARS"));
        assert!(feedback.reason.contains("K-SPEC-002"));
        assert!(feedback.example.is_some());
    }

    #[test]
    fn test_spec_tier_limit_template() {
        let feedback = FeedbackTemplates::spec_tier_limit();

        assert!(feedback.issue.contains("티어"));
        assert!(feedback.reason.contains("K-SPEC-003"));
    }

    #[test]
    fn test_security_owasp_template() {
        let feedback = FeedbackTemplates::security_owasp();

        assert!(feedback.issue.contains("OWASP"));
        assert!(feedback.reason.contains("K-SEC-002"));
    }

    #[test]
    fn test_quality_complexity_template() {
        let feedback = FeedbackTemplates::quality_complexity();

        assert!(feedback.issue.contains("복잡도"));
        assert!(feedback.reason.contains("K-QUAL-001"));
        assert!(feedback.example.is_some());
    }

    #[test]
    fn test_quality_dry_template() {
        let feedback = FeedbackTemplates::quality_dry();

        assert!(feedback.issue.contains("중복"));
        assert!(feedback.reason.contains("K-QUAL-002"));
    }

    #[test]
    fn test_law_ai_content_marking_template() {
        let feedback = FeedbackTemplates::law_ai_content_marking();

        assert!(feedback.issue.contains("AI"));
        assert!(feedback.reason.contains("K-LAW_004"));
        assert!(feedback.example.is_some());
    }

    #[test]
    fn test_law_pii_prohibition_template() {
        let feedback = FeedbackTemplates::law_pii_prohibition();

        assert!(feedback.issue.contains("PII"));
        assert!(feedback.reason.contains("K-LAW_024"));
    }

    #[test]
    fn test_find_existing_rule() {
        let feedback = FeedbackTemplates::find("K-TDD-001", "auth");
        assert!(feedback.is_some());
        assert!(feedback.unwrap().issue.contains("auth"));

        let feedback = FeedbackTemplates::find("K-LAW_024", "context");
        assert!(feedback.is_some());
    }

    #[test]
    fn test_find_nonexistent_rule() {
        let feedback = FeedbackTemplates::find("K-UNKNOWN", "context");
        assert!(feedback.is_none());
    }

    #[test]
    fn test_all_ids_count() {
        let ids = FeedbackTemplates::all_ids();
        assert_eq!(ids.len(), 11);
    }

    #[test]
    fn test_all_ids_contains_expected() {
        let ids = FeedbackTemplates::all_ids();
        assert!(ids.contains(&"K-TDD-001"));
        assert!(ids.contains(&"K-TDD-002"));
        assert!(ids.contains(&"K-SPEC-001"));
        assert!(ids.contains(&"K-SPEC-002"));
        assert!(ids.contains(&"K-SPEC-003"));
        assert!(ids.contains(&"K-SEC-001"));
        assert!(ids.contains(&"K-SEC-002"));
        assert!(ids.contains(&"K-QUAL-001"));
        assert!(ids.contains(&"K-QUAL-002"));
        assert!(ids.contains(&"K-LAW_004"));
        assert!(ids.contains(&"K-LAW_024"));
    }
}
