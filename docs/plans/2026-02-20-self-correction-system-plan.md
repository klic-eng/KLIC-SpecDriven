# Self-Correction System Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** RESEEK 스타일 Self-Correction 시스템을 GIDO/MUSE에 통합하여 Quality Gate 실패 시 구체적 교정 가이드 제공

**Architecture:** 템플릿 기반 InstructiveFeedback + 하이브리드 LLM 폴백. SelfCorrectionEngine이 검증 규칙을 실행하고 매칭되는 템플릿으로 피드백 생성.

**Tech Stack:** Rust, serde, clap, colored

---

## Phase 1: Core Types & Templates

### Task 1: InstructiveFeedback Types

**Files:**
- Create: `GIDO/src/muse/self_correction/mod.rs`
- Create: `GIDO/src/muse/self_correction/feedback.rs`

**Step 1: Write the failing test**

Create `GIDO/src/muse/self_correction/mod.rs`:
```rust
//! Self-Correction System (RESEEK-inspired)
//!
//! 제안 검증 및 교정 피드백 생성

pub mod feedback;
pub mod templates;
pub mod rules;
pub mod engine;

pub use feedback::{InstructiveFeedback, CorrectionStep};
pub use templates::FeedbackTemplates;
pub use rules::{ValidationRule, ValidationResult, Severity};
pub use engine::SelfCorrectionEngine;
```

Create `GIDO/src/muse/self_correction/feedback.rs`:
```rust
//! Instructive Feedback Types

use serde::{Deserialize, Serialize};

/// 교정 단계
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CorrectionStep {
    /// 단계 번호 + 제목 (예: "1. 테스트 작성")
    pub step: String,
    /// 상세 설명
    pub description: String,
    /// 실행할 명령어 (선택)
    pub command: Option<String>,
}

/// 교정적 피드백 (RESEEK 스타일)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct InstructiveFeedback {
    /// 무엇이 문제인지
    pub issue: String,
    /// 왜 문제인지 (규칙 ID 등)
    pub reason: String,
    /// 어떻게 고쳐야 하는지 (단계별)
    pub corrections: Vec<CorrectionStep>,
    /// 예시 코드 (선택)
    pub example: Option<String>,
    /// 관련 문서/링크 (선택)
    pub references: Vec<String>,
}

impl InstructiveFeedback {
    /// 새 피드백 생성
    pub fn new(issue: impl Into<String>, reason: impl Into<String>) -> Self {
        Self {
            issue: issue.into(),
            reason: reason.into(),
            corrections: Vec::new(),
            example: None,
            references: Vec::new(),
        }
    }

    /// 교정 단계 추가
    pub fn with_correction(mut self, step: impl Into<String>, description: impl Into<String>) -> Self {
        let step_num = self.corrections.len() + 1;
        self.corrections.push(CorrectionStep {
            step: format!("{}. {}", step_num, step.into()),
            description: description.into(),
            command: None,
        });
        self
    }

    /// 교정 단계 + 명령어 추가
    pub fn with_command(mut self, step: impl Into<String>, description: impl Into<String>, command: impl Into<String>) -> Self {
        let step_num = self.corrections.len() + 1;
        self.corrections.push(CorrectionStep {
            step: format!("{}. {}", step_num, step.into()),
            description: description.into(),
            command: Some(command.into()),
        });
        self
    }

    /// 예시 추가
    pub fn with_example(mut self, example: impl Into<String>) -> Self {
        self.example = Some(example.into());
        self
    }

    /// 참조 추가
    pub fn with_reference(mut self, reference: impl Into<String>) -> Self {
        self.references.push(reference.into());
        self
    }

    /// 포맷팅된 출력 생성
    pub fn format(&self) -> String {
        use colored::Colorize;

        let mut output = String::new();

        // 헤더
        output.push_str(&format!("{}\n", format!("⚠️ {}", self.issue).yellow().bold()));
        output.push_str(&format!("{}\n\n", format!("원인: {}", self.reason).dimmed()));

        // 교정 단계
        if !self.corrections.is_empty() {
            output.push_str(&format!("{}\n", "해결 방법:".green().bold()));
            for correction in &self.corrections {
                output.push_str(&format!("{}\n", correction.step));
                output.push_str(&format!("   - {}\n", correction.description));
                if let Some(cmd) = &correction.command {
                    output.push_str(&format!("   $ {}\n", cmd.cyan()));
                }
            }
            output.push('\n');
        }

        // 예시
        if let Some(example) = &self.example {
            output.push_str(&format!("{}\n", "예시:".green()));
            output.push_str(&format!("```\n{}\n```\n", example));
        }

        // 참조
        if !self.references.is_empty() {
            output.push_str(&format!("\n{}\n", "관련 문서:".dimmed()));
            for reference in &self.references {
                output.push_str(&format!("  - {}\n", reference));
            }
        }

        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_feedback_creation() {
        let feedback = InstructiveFeedback::new("테스트 없음", "K-TDD-001 위반")
            .with_correction("테스트 작성", "실패하는 테스트를 먼저 작성")
            .with_command("테스트 실행", "cargo test로 확인", "cargo test")
            .with_example("assert!(result.is_ok());");

        assert_eq!(feedback.issue, "테스트 없음");
        assert_eq!(feedback.corrections.len(), 2);
        assert!(feedback.example.is_some());
    }

    #[test]
    fn test_feedback_format() {
        let feedback = InstructiveFeedback::new("문제", "이유")
            .with_correction("단계1", "설명1");

        let formatted = feedback.format();
        assert!(formatted.contains("문제"));
        assert!(formatted.contains("이유"));
        assert!(formatted.contains("단계1"));
    }
}
```

**Step 2: Run test to verify it compiles**

Run: `cd GIDO && cargo test --lib muse::self_correction::feedback --no-run`
Expected: Compiles successfully

**Step 3: Run the tests**

Run: `cd GIDO && cargo test --lib muse::self_correction::feedback`
Expected: 2 tests pass

**Step 4: Update muse/mod.rs to include new module**

Edit `GIDO/src/muse/mod.rs`, add:
```rust
pub mod self_correction;
```

**Step 5: Commit**

```bash
git add GIDO/src/muse/self_correction/mod.rs GIDO/src/muse/self_correction/feedback.rs GIDO/src/muse/mod.rs
git commit -m "feat(muse): add InstructiveFeedback types for self-correction"
```

---

### Task 2: Feedback Templates

**Files:**
- Create: `GIDO/src/muse/self_correction/templates.rs`

**Step 1: Write the failing test**

Create `GIDO/src/muse/self_correction/templates.rs`:
```rust
//! Feedback Templates
//!
//! Constitution 규칙별 사전 정의된 피드백 템플릿

use super::feedback::{InstructiveFeedback, CorrectionStep};

/// 피드백 템플릿 매처
pub struct FeedbackTemplates;

impl FeedbackTemplates {
    /// 규칙 ID로 템플릿 찾기
    pub fn find(rule_id: &str) -> Option<InstructiveFeedback> {
        match rule_id {
            // TDD Rules
            "K-TDD-001" => Some(Self::tdd_test_first()),
            "K-TDD-002" => Some(Self::tdd_no_merge_without_tests()),

            // Spec Rules
            "K-SPEC-001" => Some(Self::spec_no_implementation_without_spec()),
            "K-SPEC-002" => Some(Self::spec_ears_format()),
            "K-SPEC-003" => Some(Self::spec_tier_limit()),

            // Security Rules
            "K-SEC-001" => Some(Self::security_no_secrets()),
            "K-SEC-002" => Some(Self::security_owasp()),

            // Quality Rules
            "K-QUAL-001" => Some(Self::quality_complexity()),
            "K-QUAL-002" => Some(Self::quality_dry()),

            // Korean AI Law
            "K-LAW_004" => Some(Self::law_ai_content_marking()),
            "K-LAW_024" => Some(Self::law_pii_prohibition()),

            _ => None,
        }
    }

    /// 모든 템플릿 ID 반환
    pub fn all_ids() -> &'static [&'static str] {
        &[
            "K-TDD-001", "K-TDD-002",
            "K-SPEC-001", "K-SPEC-002", "K-SPEC-003",
            "K-SEC-001", "K-SEC-002",
            "K-QUAL-001", "K-QUAL-002",
            "K-LAW_004", "K-LAW_024",
        ]
    }

    // === TDD Templates ===

    fn tdd_test_first() -> InstructiveFeedback {
        InstructiveFeedback::new(
            "테스트가 먼저 작성되지 않음",
            "Constitution K-TDD-001 위반 - 프로덕션 코드 전 테스트 필수"
        )
            .with_correction("실패하는 테스트 작성", "테스트할 기능에 대한 단일 테스트 함수 작성")
            .with_command("테스트 실행 확인", "테스트가 실패하는지 확인 (RED 단계)", "cargo test --lib <test_name>")
            .with_correction("최소 구현", "테스트를 통과하는 최소 코드 작성 (GREEN 단계)")
            .with_example(r#"#[test]
fn test_feature() {
    let result = module::function(input);
    assert!(result.is_ok());
}"#)
            .with_reference("docs/rules/gido-development.md#K-TDD-001")
    }

    fn tdd_no_merge_without_tests() -> InstructiveFeedback {
        InstructiveFeedback::new(
            "테스트 없이 머지 시도",
            "Constitution K-TDD-002 위반 - 테스트 없이 머지 금지"
        )
            .with_correction("테스트 작성", "변경된 코드에 대한 테스트 작성")
            .with_command("테스트 실행", "모든 테스트 통과 확인", "cargo test")
            .with_correction("커버리지 확인", "새 코드 80% 이상 커버리지 확인")
            .with_reference("docs/rules/gido-development.md#K-TDD-002")
    }

    // === Spec Templates ===

    fn spec_no_implementation_without_spec() -> InstructiveFeedback {
        InstructiveFeedback::new(
            "스펙 없이 구현됨",
            "Constitution K-SPEC-001 위반 - requirements.md에 없는 기능 구현 금지"
        )
            .with_correction("스펙 확인", ".gido/specs/에서 관련 스펙 확인")
            .with_command("스펙 검색", "키워드로 스펙 검색", "gido util search <keyword>")
            .with_correction("스펙 작성", "스펙이 없으면 EARS + RFC 2119 형식으로 작성")
            .with_reference("docs/rules/gido-development.md#K-SPEC-001")
    }

    fn spec_ears_format() -> InstructiveFeedback {
        InstructiveFeedback::new(
            "EARS + RFC 2119 형식 미준수",
            "Constitution K-SPEC-002 위반 - 요구사항은 명확한 표기법 사용"
        )
            .with_correction("형식 수정", "WHEN [조건] THE SYSTEM SHALL/MUST [동작] 형식 사용")
            .with_example(r#"WHEN 사용자가 로그인하면
시스템은 JWT 토큰을 MUST 발급한다"#)
            .with_reference("docs/rules/gido-development.md#K-SPEC-002")
    }

    fn spec_tier_limit() -> InstructiveFeedback {
        InstructiveFeedback::new(
            "티어 범위 초과 구현",
            "Constitution K-SPEC-003 위반 - 구현 범위는 목표 티어까지만"
        )
            .with_correction("티어 확인", "스펙의 목표 티어(MVP/Core/Product/RFP) 확인")
            .with_correction("범위 조정", "목표 티어 이상의 기능은 제거하거나 연기")
            .with_reference("docs/rules/gido-development.md#K-SPEC-003")
    }

    // === Security Templates ===

    fn security_no_secrets() -> InstructiveFeedback {
        InstructiveFeedback::new(
            "시크릿 하드코딩 감지",
            "Constitution K-SEC-001 위반 - 시크릿 코드 금지"
        )
            .with_correction("환경 변수로 이동", "시크릿을 .env 파일로 이동")
            .with_command("코드 수정", "환경 변수에서 시크릿 읽기", r#"std::env::var("API_KEY")?"#)
            .with_command("gitignore 추가", ".env 파일 커밋 방지", "echo '.env' >> .gitignore")
            .with_example(r#"// ❌ 잘못됨
let api_key = "sk-proj-xxxxx";

// ✅ 올바름
let api_key = std::env::var("API_KEY")
    .expect("API_KEY not set");"#)
            .with_reference("docs/rules/gido-development.md#K-SEC-001")
    }

    fn security_owasp() -> InstructiveFeedback {
        InstructiveFeedback::new(
            "OWASP 취약점 가능성",
            "Constitution K-SEC-002 위반 - OWASP Top 10 취약점 방지"
        )
            .with_correction("입력 검증", "모든 사용자 입력 검증 및 sanitization")
            .with_correction("파라미터화된 쿼리", "SQL injection 방지")
            .with_correction("출력 인코딩", "XSS 방지")
            .with_reference("https://owasp.org/Top10/")
    }

    // === Quality Templates ===

    fn quality_complexity() -> InstructiveFeedback {
        InstructiveFeedback::new(
            "순환 복잡도 초과",
            "Constitution K-QUAL-001 위반 - 순환 복잡도 10 이하"
        )
            .with_correction("함수 분리", "복잡한 함수를 작은 함수들로 분리")
            .with_correction("Early return", "조기 반환으로 중첩 줄이기")
            .with_example(r#"// Before: 복잡도 15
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
}"#)
            .with_reference("docs/rules/gido-development.md#K-QUAL-001")
    }

    fn quality_dry() -> InstructiveFeedback {
        InstructiveFeedback::new(
            "코드 중복 감지",
            "Constitution K-QUAL-002 위반 - DRY 원칙 준수"
        )
            .with_correction("공통 함수 추출", "반복되는 코드를 함수로 추출")
            .with_correction("매개변수화", "차이점을 매개변수로 처리")
            .with_reference("docs/rules/gido-development.md#K-QUAL-002")
    }

    // === Korean AI Law Templates ===

    fn law_ai_content_marking() -> InstructiveFeedback {
        InstructiveFeedback::new(
            "AI 생성 콘텐츠 표시 누락",
            "K-LAW_004 위반 - AI가 생성한 콘텐츠에 AI 기반임 표시"
        )
            .with_correction("표시 추가", "생성된 콘텐츠에 'AI 생성' 표시 추가")
            .with_example(r#"// 생성된 코드 상단에 주석 추가
// ⚠️ This code was generated by AI"#)
            .with_reference("docs/rules/korean-ai-law.md#K-LAW_004")
    }

    fn law_pii_prohibition() -> InstructiveFeedback {
        InstructiveFeedback::new(
            "PII 입력 감지",
            "K-LAW_024 위반 - 주민번호 등 고유식별정보 AI 입력 금지"
        )
            .with_correction("입력 중단", "PII 데이터를 즉시 AI 입력에서 제거")
            .with_correction("데이터 삭제", "이미 입력된 PII 데이터 확인 및 삭제")
            .with_correction("대안 모색", "마스킹된 데이터 또는 가상 데이터 사용")
            .with_reference("docs/rules/korean-ai-law.md#K-LAW_024")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_template() {
        let feedback = FeedbackTemplates::find("K-TDD-001");
        assert!(feedback.is_some());

        let fb = feedback.unwrap();
        assert!(fb.issue.contains("테스트"));
        assert!(!fb.corrections.is_empty());
    }

    #[test]
    fn test_unknown_rule_returns_none() {
        let feedback = FeedbackTemplates::find("UNKNOWN-RULE");
        assert!(feedback.is_none());
    }

    #[test]
    fn test_all_templates_exist() {
        for rule_id in FeedbackTemplates::all_ids() {
            let feedback = FeedbackTemplates::find(rule_id);
            assert!(feedback.is_some(), "Missing template for {}", rule_id);
        }
    }
}
```

**Step 2: Run the tests**

Run: `cd GIDO && cargo test --lib muse::self_correction::templates`
Expected: 3 tests pass

**Step 3: Commit**

```bash
git add GIDO/src/muse/self_correction/templates.rs
git commit -m "feat(muse): add FeedbackTemplates for constitution rules"
```

---

### Task 3: Validation Rules & Engine

**Files:**
- Create: `GIDO/src/muse/self_correction/rules.rs`
- Create: `GIDO/src/muse/self_correction/engine.rs`

**Step 1: Create rules.rs**

```rust
//! Validation Rules

use serde::{Deserialize, Serialize};
use super::feedback::InstructiveFeedback;

/// 심각도
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Severity {
    /// 절대 금지
    Critical,
    /// 강력 권고
    High,
    /// 권고
    Medium,
    /// 정보
    Low,
}

/// 검증 결과
#[derive(Debug, Clone)]
pub enum ValidationResult {
    /// 통과
    Pass,
    /// 실패 (피드백 포함)
    Fail(InstructiveFeedback),
    /// 교정 필요 (자동 교정 가능)
    NeedsCorrection {
        feedback: InstructiveFeedback,
        auto_fix: bool,
    },
}

impl ValidationResult {
    /// 실패 여부
    pub fn is_fail(&self) -> bool {
        matches!(self, ValidationResult::Fail(_) | ValidationResult::NeedsCorrection { .. })
    }

    /// 피드백 추출
    pub fn feedback(&self) -> Option<&InstructiveFeedback> {
        match self {
            ValidationResult::Fail(fb) => Some(fb),
            ValidationResult::NeedsCorrection { feedback, .. } => Some(feedback),
            ValidationResult::Pass => None,
        }
    }
}

/// 검증 규칙
#[derive(Debug, Clone)]
pub struct ValidationRule {
    /// 규칙 ID
    pub id: String,
    /// 규칙 이름
    pub name: String,
    /// 심각도
    pub severity: Severity,
    /// 설명
    pub description: String,
}

impl ValidationRule {
    /// 새 규칙 생성
    pub fn new(id: impl Into<String>, name: impl Into<String>, severity: Severity) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            severity,
            description: String::new(),
        }
    }

    /// 설명 추가
    pub fn with_description(mut self, desc: impl Into<String>) -> Self {
        self.description = desc.into();
        self
    }
}

/// 기본 규칙들
pub fn default_rules() -> Vec<ValidationRule> {
    vec![
        ValidationRule::new("K-TDD-001", "Test First", Severity::Critical)
            .with_description("프로덕션 코드 전 테스트 먼저 작성"),
        ValidationRule::new("K-TDD-002", "No Merge Without Tests", Severity::Critical)
            .with_description("테스트 없이 머지 금지"),
        ValidationRule::new("K-SPEC-001", "No Spec No Implementation", Severity::Critical)
            .with_description("requirements.md에 없는 기능 구현 금지"),
        ValidationRule::new("K-SEC-001", "No Hardcoded Secrets", Severity::Critical)
            .with_description("시크릿 하드코딩 금지"),
        ValidationRule::new("K-SEC-002", "OWASP Prevention", Severity::Critical)
            .with_description("OWASP Top 10 취약점 방지"),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validation_result_pass() {
        let result = ValidationResult::Pass;
        assert!(!result.is_fail());
        assert!(result.feedback().is_none());
    }

    #[test]
    fn test_default_rules() {
        let rules = default_rules();
        assert!(!rules.is_empty());
        assert!(rules.iter().any(|r| r.id == "K-TDD-001"));
    }
}
```

**Step 2: Create engine.rs**

```rust
//! Self-Correction Engine

use super::feedback::InstructiveFeedback;
use super::rules::{ValidationResult, ValidationRule, Severity, default_rules};
use super::templates::FeedbackTemplates;

/// Self-Correction 엔진
pub struct SelfCorrectionEngine {
    /// 검증 규칙들
    rules: Vec<ValidationRule>,
}

impl SelfCorrectionEngine {
    /// 새 엔진 생성 (기본 규칙)
    pub fn new() -> Self {
        Self {
            rules: default_rules(),
        }
    }

    /// 규칙 추가
    pub fn with_rule(mut self, rule: ValidationRule) -> Self {
        self.rules.push(rule);
        self
    }

    /// 규칙 ID로 검증
    pub fn validate_rule(&self, rule_id: &str) -> ValidationResult {
        // 규칙 존재 확인
        let rule = self.rules.iter().find(|r| r.id == rule_id);

        if rule.is_none() {
            return ValidationResult::Pass;
        }

        // 템플릿으로 피드백 생성
        match FeedbackTemplates::find(rule_id) {
            Some(feedback) => ValidationResult::Fail(feedback),
            None => ValidationResult::Fail(
                InstructiveFeedback::new(
                    format!("규칙 {} 위반", rule_id),
                    "상세 피드백 템플릿이 없습니다"
                )
            ),
        }
    }

    /// 모든 규칙 검증
    pub fn validate_all(&self, rule_ids: &[&str]) -> Vec<(&str, ValidationResult)> {
        rule_ids
            .iter()
            .map(|&id| (id, self.validate_rule(id)))
            .collect()
    }

    /// 실패한 규칙들의 피드백 반환
    pub fn get_failures<'a>(&self, results: &'a [(&str, ValidationResult)]) -> Vec<(&'a str, &'a InstructiveFeedback)> {
        results
            .iter()
            .filter_map(|(id, result)| {
                result.feedback().map(|fb| (*id, fb))
            })
            .collect()
    }

    /// 피드백 포맷팅
    pub fn format_failures(&self, results: &[(&str, ValidationResult)]) -> String {
        let failures = self.get_failures(results);

        if failures.is_empty() {
            return "✓ 모든 검증 통과".to_string();
        }

        let mut output = String::new();
        output.push_str(&format!("❌ {}개 규칙 위반:\n\n", failures.len()));

        for (rule_id, feedback) in failures {
            output.push_str(&format!("{}\n", feedback.format()));
            output.push_str(&format!("규칙: {}\n", rule_id));
            output.push_str(& "---\n\n");
        }

        output
    }
}

impl Default for SelfCorrectionEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_engine_creation() {
        let engine = SelfCorrectionEngine::new();
        assert!(!engine.rules.is_empty());
    }

    #[test]
    fn test_validate_known_rule() {
        let engine = SelfCorrectionEngine::new();
        let result = engine.validate_rule("K-TDD-001");
        assert!(result.is_fail());
    }

    #[test]
    fn test_validate_unknown_rule() {
        let engine = SelfCorrectionEngine::new();
        let result = engine.validate_rule("UNKNOWN");
        assert!(!result.is_fail());
    }

    #[test]
    fn test_format_failures() {
        let engine = SelfCorrectionEngine::new();
        let results = engine.validate_all(&["K-TDD-001", "K-SEC-001"]);
        let formatted = engine.format_failures(&results);
        assert!(formatted.contains("테스트"));
    }
}
```

**Step 3: Run the tests**

Run: `cd GIDO && cargo test --lib muse::self_correction`
Expected: All tests pass

**Step 4: Commit**

```bash
git add GIDO/src/muse/self_correction/rules.rs GIDO/src/muse/self_correction/engine.rs
git commit -m "feat(muse): add SelfCorrectionEngine with validation rules"
```

---

## Phase 2: Quality Gate Integration

### Task 4: Integrate with Quality Gates

**Files:**
- Modify: `GIDO/src/commands/quality_gates.rs`

**Step 1: Add self-correction to quality gate output**

Find the section where quality gate failures are reported and add:

```rust
// In handle_gate() after violations are detected
use gido::muse::self_correction::SelfCorrectionEngine;

// After detecting violations
if !violations.is_empty() {
    let engine = SelfCorrectionEngine::new();

    // Extract rule IDs from violations
    let rule_ids: Vec<&str> = violations.iter()
        .map(|v| v.rule_id.as_str())
        .collect();

    let results = engine.validate_all(&rule_ids);

    println!();
    println!("{}", engine.format_failures(&results));
}
```

**Step 2: Test integration**

Run: `cd GIDO && cargo build`
Expected: Compiles successfully

**Step 3: Commit**

```bash
git add GIDO/src/commands/quality_gates.rs
git commit -m "feat(quality): integrate SelfCorrectionEngine with quality gates"
```

---

### Task 5: Add `--self-correct` to `muse suggest`

**Files:**
- Modify: `GIDO/src/commands/muse.rs`

**Step 1: Add CLI flag**

Find the `Suggest` variant and add:
```rust
Suggest {
    /// 제안 자체 검증 (Self-Correction)
    #[arg(long)]
    self_correct: bool,
},
```

**Step 2: Implement self-correction in run_suggest**

```rust
// In run_suggest, after generating suggestions:
if self_correct {
    let engine = SelfCorrectionEngine::new();

    println!("{} Self-Correction 검증 중...", "🔄".cyan());

    // Validate each suggestion
    let mut validated = Vec::new();
    let mut rejected = Vec::new();

    for suggestion in &suggestions {
        // Check confidence threshold
        if suggestion.confidence < 0.1 {
            rejected.push((suggestion, "신뢰도 너무 낮음"));
            continue;
        }

        validated.push(suggestion.clone());
    }

    // Report results
    if !rejected.is_empty() {
        println!("{} {}개 제안 보류:", "⚠".yellow(), rejected.len());
        for (sug, reason) in &rejected {
            println!("  - {} ({})", sug.title, reason);
        }
    }

    suggestions = validated;
}
```

**Step 3: Test**

Run: `cd GIDO && cargo run -- muse suggest --self-correct`
Expected: Shows validation output

**Step 4: Commit**

```bash
git add GIDO/src/commands/muse.rs
git commit -m "feat(muse): add --self-correct flag to suggest command"
```

---

## Phase 3: Feedback Learning

### Task 6: Corrections Storage

**Files:**
- Modify: `GIDO/src/gido_paths.rs`

**Step 1: Add corrections path**

```rust
/// MUSE corrections.jsonl 경로
pub fn muse_corrections_jsonl() -> PathBuf {
    muse_dir().join("corrections.jsonl")
}
```

**Step 2: Update feedback.rs to save corrections**

Add to `GIDO/src/muse/feedback.rs`:
```rust
/// 교정 기록
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorrectionRecord {
    /// 원본 제안 ID
    pub suggestion_id: String,
    /// 위반 규칙 ID
    pub rule_id: String,
    /// 적용된 피드백
    pub feedback: InstructiveFeedback,
    /// 타임스탬프
    pub timestamp: chrono::DateTime<chrono::Utc>,
    /// 교정 결과 (applied, skipped, pending)
    pub outcome: CorrectionOutcome,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CorrectionOutcome {
    Applied,
    Skipped,
    Pending,
}
```

**Step 3: Test**

Run: `cd GIDO && cargo test --lib muse::feedback`
Expected: Tests pass

**Step 4: Commit**

```bash
git add GIDO/src/gido_paths.rs GIDO/src/muse/feedback.rs
git commit -m "feat(muse): add corrections storage for feedback learning"
```

---

## Verification

### Final Integration Test

```bash
cd GIDO && cargo test --lib muse::self_correction
cd GIDO && cargo run -- muse suggest --self-correct
cd GIDO && cargo run -- gate check
```

All should complete without errors.

---

## Summary

| Phase | Task | Files | Tests |
|-------|------|-------|-------|
| 1 | InstructiveFeedback | feedback.rs | 2 |
| 1 | Templates | templates.rs | 3 |
| 1 | Rules & Engine | rules.rs, engine.rs | 4 |
| 2 | Quality Gate Integration | quality_gates.rs | - |
| 2 | muse suggest --self-correct | muse.rs | - |
| 3 | Corrections Storage | gido_paths.rs, feedback.rs | - |

**Total: 9 tests, 6 tasks, ~500 LOC**
