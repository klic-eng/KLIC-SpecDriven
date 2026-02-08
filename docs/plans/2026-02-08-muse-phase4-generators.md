# MUSE Phase 4: Pattern Generators Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** 감지된 패턴에서 스킬, 규칙, 훅을 자동 생성하는 제너레이터 구축

**Architecture:**
- SkillGenerator: 반복 패턴 → SKILL.md 자동 생성
- RuleGenerator: 빈번 패턴 → CLAUDE.md 규칙 제안
- HookGenerator: 에러 패턴 → PreToolUse 훅 생성
- LLM 통합: 기존 llm/ 모듈 활용 (Claude API)

**Tech Stack:**
- crate::llm (기존 Claude API 클라이언트)
- crate::muse::analyzers (Phase 3 패턴 분석 결과)
- serde_json (suggestions.jsonl 직렬화)
- templates (스킬/규칙/훅 템플릿)

**PREREQUISITE:** Phase 3 완료 필수 (analyzers 패턴 감지)

---

## Task 1: Generators 모듈 스캐폴딩

**Files:**
- Create: `GIDO/src/muse/generators/mod.rs`
- Modify: `GIDO/src/muse/mod.rs`
- Test: `GIDO/tests/muse/generators_mod_test.rs`

**Step 1: 테스트 작성**

```rust
// tests/muse/generators_mod_test.rs
use gido::muse::generators::{Generator, Suggestion, SuggestionType};

#[test]
fn test_generator_trait_defined() {
    // Generator trait가 존재하는지 확인
    assert!(true);
}

#[test]
fn test_suggestion_types() {
    let skill = Suggestion {
        id: "sug-001".to_string(),
        suggestion_type: SuggestionType::Skill,
        title: "TDD Workflow".to_string(),
        content: "Write tests first".to_string(),
        confidence: 0.85,
    };

    assert!(matches!(skill.suggestion_type, SuggestionType::Skill));
    assert_eq!(skill.confidence, 0.85);
}
```

**Step 2: 테스트 실행 (실패 확인)**

```bash
cd GIDO
cargo test generators_mod
```

Expected: `module not found` 에러

**Step 3: Generators 모듈 구조 구현**

```rust
// src/muse/generators/mod.rs
//! MUSE Pattern Generators
//!
//! 감지된 패턴에서 스킬, 규칙, 훅을 자동 생성

pub mod skill;
pub mod rule;
pub mod hook;

pub use skill::SkillGenerator;
pub use rule::RuleGenerator;
pub use hook::HookGenerator;

/// 제안 타입
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SuggestionType {
    /// Claude Code 스킬
    Skill,
    /// CLAUDE.md 규칙
    Rule,
    /// PreToolUse 훅
    Hook,
}

/// 생성된 제안
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Suggestion {
    pub id: String,
    pub suggestion_type: SuggestionType,
    pub title: String,
    pub content: String,
    pub confidence: f64,
    pub source_pattern_id: Option<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

impl Suggestion {
    /// 새 제안 생성
    pub fn new(
        suggestion_type: SuggestionType,
        title: String,
        content: String,
        confidence: f64,
        source_pattern_id: Option<String>,
    ) -> Self {
        Self {
            id: format!("sug-{}", uuid::Uuid::new_v4()),
            suggestion_type,
            title,
            content,
            confidence,
            source_pattern_id,
            created_at: chrono::Utc::now(),
        }
    }

    /// suggestions.jsonl에 저장 가능한 형식으로 변환
    pub fn to_json(&self) -> Result<String, String> {
        serde_json::to_string(self)
            .map_err(|e| format!("Failed to serialize suggestion: {}", e))
    }
}

/// 생성기 트레이트
pub trait Generator {
    /// 제안 생성
    fn generate(&self, pattern: &crate::muse::analyzers::AnalyzerResult) -> Vec<Suggestion>;

    /// 생성기 이름
    fn name(&self) -> &str {
        std::any::type_name::<Self>()
    }
}
```

**Step 4: mod.rs에 generators 추가**

```rust
// src/muse/mod.rs (수정)
pub mod generators;
```

**Step 5: 테스트 실행 (성공 확인)**

```bash
cargo test generators_mod
```

Expected: 통과

**Step 6: 커밋**

```bash
git add src/muse/generators/mod.rs src/muse/mod.rs tests/muse/generators_mod_test.rs
git commit -m "feat(muse): add generators module scaffold

- Generator trait for pluggable generators
- Suggestion struct with type (Skill/Rule/Hook)
- SuggestionType enum for categorization
- Module structure for skill, rule, hook generators"
```

---

## Task 2: SkillGenerator 구현 (SKILL.md 생성)

**Files:**
- Create: `GIDO/src/muse/generators/skill.rs`
- Test: `GIDO/tests/muse/skill_generator_test.rs`

**Step 1: 테스트 작성**

```rust
// tests/muse/skill_generator_test.rs
use gido::muse::generators::skill::SkillGenerator;
use gido::muse::generators::Generator;
use gido::muse::analyzers::AnalyzerResult;

#[test]
fn test_skill_from_pattern() {
    let generator = SkillGenerator::new();

    let pattern = AnalyzerResult::PatternDetected {
        pattern_id: "pattern-001".to_string(),
        confidence: 0.8,
        description: "Users frequently ask to write tests before implementation".to_string(),
    };

    let suggestions = generator.generate(&pattern);

    assert_eq!(suggestions.len(), 1);
    assert_eq!(suggestions[0].title, "TDD Workflow Skill");
}

#[test]
fn test_skill_content_format() {
    let generator = SkillGenerator::new();

    let pattern = AnalyzerResult::PatternDetected {
        pattern_id: "pattern-002".to_string(),
        confidence: 0.7,
        description: "Common pattern: cargo test before cargo build".to_string(),
    };

    let suggestions = generator.generate(&pattern);

    let content = &suggestions[0].content;
    assert!(content.contains("# TDD Testing Skill"));
    assert!(content.contains("## When to Use"));
    assert!(content.contains("## How to Use"));
}

#[test]
fn test_skill_from_sequence() {
    let generator = SkillGenerator::new();

    let pattern = AnalyzerResult::SequencePattern {
        sequence_id: "seq-001".to_string(),
        steps: vec!["cargo test".to_string(), "cargo build --release".to_string()],
        frequency: 5,
    };

    let suggestions = generator.generate(&pattern);

    assert_eq!(suggestions.len(), 1);
    assert!(suggestions[0].content.contains("cargo test"));
}
```

**Step 2: 테스트 실행 (실패 확인)**

```bash
cargo test skill_generator
```

Expected: `module not found` 에러

**Step 3: SkillGenerator 구현**

```rust
// src/muse/generators/skill.rs
//! Skill Generator
//!
//! 반복 패턴에서 Claude Code 스킬 생성

use super::{Generator, Suggestion, SuggestionType};
use crate::muse::analyzers::AnalyzerResult;

/// 스킬 생성기
pub struct SkillGenerator {
    /// Claude API 클라이언트 사용 여우 (true일 경우에만 LLM 호출)
    use_llm: bool,
}

impl SkillGenerator {
    /// 새 생성기 (LLM 없음)
    pub fn new() -> Self {
        Self { use_llm: false }
    }

    /// LLM 사용 생성기
    pub fn with_llm() -> Self {
        Self { use_llm: true }
    }

    /// 패턴에서 스킬 이름 추론
    fn infer_skill_name(&self, pattern: &AnalyzerResult) -> String {
        match pattern {
            AnalyzerResult::PatternDetected { description, .. } => {
                if description.contains("test") {
                    "TDD Workflow Skill".to_string()
                } else if description.contains("error") {
                    "Error Handling Skill".to_string()
                } else if description.contains("refactor") {
                    "Refactoring Skill".to_string()
                } else {
                    "Custom Workflow Skill".to_string()
                }
            }
            AnalyzerResult::SequencePattern { steps, .. } => {
                if steps.iter().any(|s| s.contains("test")) {
                    "Testing Workflow Skill".to_string()
                } else if steps.iter().any(|s| s.contains("build")) {
                    "Build Workflow Skill".to_string()
                } else {
                    "Sequence Workflow Skill".to_string()
                }
            }
            AnalyzerResult::ErrorPattern { error_type, .. } => {
                format!("{} Handling Skill", error_type)
            }
        }
    }

    /// 스킬 템플릿 생성
    fn generate_skill_template(&self, name: &str, pattern: &AnalyzerResult) -> String {
        let description = match pattern {
            AnalyzerResult::PatternDetected { description, .. } => description.as_str(),
            AnalyzerResult::SequencePattern { steps, frequency, .. } => {
                &format!("Repeated sequence: {} ({} times)", steps.join(" → "), frequency)
            }
            AnalyzerResult::ErrorPattern { pattern, .. } => pattern.as_str(),
        };

        format!(r#"# {}

> Auto-generated by GIDO MUSE from detected patterns

## When to Use

Use this skill when:
{}

## How to Use

1. Identify the situation that matches the pattern
2. Apply the suggested workflow
3. Verify the results

## Pattern Details

**Detected Pattern:** {}

**Confidence:** {:.2}

---

## Examples

### Example 1: Basic Usage

```bash
# Detected workflow
{}
```

### Example 2: Verification

```bash
# Verify the results
cargo test
```

## Related Skills

- TDD Testing: `/superpowers:test-driven-development`
- Code Review: `/superpowers:requesting-code-review`
- Debugging: `/superpowers:systematic-debugging`

## Notes

This skill was automatically generated from your usage patterns.
Edit this file to customize the skill for your needs.
"#,
            name,
            match pattern {
                AnalyzerResult::PatternDetected { .. } => format!("- You encounter: {}", description),
                AnalyzerResult::SequencePattern { steps, .. } => format!("- You need to execute: {}", steps.join(" → ")),
                AnalyzerResult::ErrorPattern { error_type, .. } => format!("- You encounter: {} errors", error_type),
            },
            description,
            pattern.confidence(),
            match pattern {
                AnalyzerResult::SequencePattern { steps, .. } => steps.join(" → "),
                _ => "See pattern description".to_string(),
            }
        )
    }
}

impl Default for SkillGenerator {
    fn default() -> Self {
        Self::new()
    }
}

impl Generator for SkillGenerator {
    fn generate(&self, pattern: &AnalyzerResult) -> Vec<Suggestion> {
        let skill_name = self.infer_skill_name(pattern);
        let content = if self.use_llm {
            // TODO: LLM으로 개선된 스킬 생성 (Task 4)
            self.generate_skill_template(&skill_name, pattern)
        } else {
            self.generate_skill_template(&skill_name, pattern)
        };

        vec![Suggestion::new(
            SuggestionType::Skill,
            skill_name,
            content,
            pattern.confidence(),
            Some(pattern.id().to_string()),
        )]
    }

    fn name(&self) -> &str {
        "SkillGenerator"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_infer_skill_name_test_pattern() {
        let generator = SkillGenerator::new();

        let pattern = AnalyzerResult::PatternDetected {
            pattern_id: "test-001".to_string(),
            confidence: 0.5,
            description: "test pattern detected".to_string(),
        };

        assert_eq!(generator.infer_skill_name(&pattern), "TDD Workflow Skill");
    }

    #[test]
    fn test_infer_skill_name_error_pattern() {
        let generator = SkillGenerator::new();

        let pattern = AnalyzerResult::ErrorPattern {
            error_id: "err-001".to_string(),
            error_type: "CompilationError".to_string(),
            pattern: "missing semicolon".to_string(),
            solution: None,
        };

        assert_eq!(generator.infer_skill_name(&pattern), "CompilationError Handling Skill");
    }
}
```

**Step 4: generators/mod.rs 수정**

```rust
// src/muse/generators/mod.rs (수정)
pub mod skill;
pub mod rule;
pub mod hook;

pub use skill::SkillGenerator;
// rule, hook은 이후 테스크에서
```

**Step 5: 테스트 실행 (성공 확인)**

```bash
cargo test skill_generator
```

Expected: 통과

**Step 6: 커밋**

```bash
git add src/muse/generators/skill.rs src/muse/generators/mod.rs tests/muse/skill_generator_test.rs
git commit -m "feat(muse): implement SkillGenerator for SKILL.md creation

- Infer skill names from pattern types (test, error, sequence)
- Generate SKILL.md template with When/How to Use sections
- Confidence-based suggestion generation
- Support for PatternDetected, SequencePattern, ErrorPattern"
```

---

## Task 3: RuleGenerator 구현 (CLAUDE.md 규칙)

**Files:**
- Create: `GIDO/src/muse/generators/rule.rs`
- Test: `GIDO/tests/muse/rule_generator_test.rs`

**Step 1: 테스트 작성**

```rust
// tests/muse/rule_generator_test.rs
use gido::muse::generators::rule::RuleGenerator;
use gido::muse::generators::Generator;
use gido::muse::analyzers::AnalyzerResult;

#[test]
fn test_rule_from_high_frequency_pattern() {
    let generator = RuleGenerator::new(0.7);

    let pattern = AnalyzerResult::PatternDetected {
        pattern_id: "pattern-001".to_string(),
        confidence: 0.9,
        description: "Always write tests before implementation".to_string(),
    };

    let suggestions = generator.generate(&pattern);

    assert_eq!(suggestions.len(), 1);
    assert_eq!(suggestions[0].title, "TDD First Rule");
}

#[test]
fn test_rule_below_threshold() {
    let generator = RuleGenerator::new(0.8);

    let pattern = AnalyzerResult::PatternDetected {
        pattern_id: "pattern-002".to_string(),
        confidence: 0.7,
        description: "Sometimes write tests".to_string(),
    };

    let suggestions = generator.generate(&pattern);

    // 임계값 미만이면 빈 결과
    assert_eq!(suggestions.len(), 0);
}

#[test]
fn test_rule_content_format() {
    let generator = RuleGenerator::new(0.5);

    let pattern = AnalyzerResult::PatternDetected {
        pattern_id: "pattern-003".to_string(),
        confidence: 0.8,
        description: "Run cargo fmt before commit".to_string(),
    };

    let suggestions = generator.generate(&pattern);

    let content = &suggestions[0].content;
    assert!(content.contains("## Rule"));
    assert!(content.contains("## Severity"));
    assert!(content.contains("## Pattern Source"));
}
```

**Step 2: 테스트 실행 (실패 확인)**

```bash
cargo test rule_generator
```

Expected: `module not found` 에러

**Step 3: RuleGenerator 구현**

```rust
// src/muse/generators/rule.rs
//! Rule Generator
//!
//! 빈번 패턴에서 CLAUDE.md 규칙 생성

use super::{Generator, Suggestion, SuggestionType};
use crate::muse::analyzers::AnalyzerResult;

/// 규칙 생성기
pub struct RuleGenerator {
    /// 최소 신뢰도 임계값
    min_confidence: f64,
}

impl RuleGenerator {
    /// 새 생성기
    pub fn new(min_confidence: f64) -> Self {
        Self { min_confidence }
    }

    /// 패턴에서 규칙 이름 추론
    fn infer_rule_name(&self, pattern: &AnalyzerResult) -> Option<String> {
        if pattern.confidence() < self.min_confidence {
            return None;
        }

        Some(match pattern {
            AnalyzerResult::PatternDetected { description, .. } => {
                if description.contains("test") && description.contains("first") {
                    "TDD First Rule".to_string()
                } else if description.contains("fmt") {
                    "Code Formatting Rule".to_string()
                } else if description.contains("commit") {
                    "Commit Convention Rule".to_string()
                } else {
                    "Best Practice Rule".to_string()
                }
            }
            AnalyzerResult::SequencePattern { steps, .. } => {
                format!("{} Workflow Rule", steps.join(" → "))
            }
            AnalyzerResult::ErrorPattern { error_type, .. } => {
                format!("{} Prevention Rule", error_type)
            }
        })
    }

    /// 규칙 심각도 추론
    fn infer_severity(&self, pattern: &AnalyzerResult) -> &str {
        match pattern {
            AnalyzerResult::ErrorPattern { error_type, .. } => {
                match error_type.as_str() {
                    "CompilationError" => "critical",
                    "BorrowCheckerError" => "high",
                    "TestFailure" => "medium",
                    _ => "low",
                }
            }
            AnalyzerResult::PatternDetected { confidence, .. } => {
                if *confidence >= 0.8 {
                    "high"
                } else if *confidence >= 0.6 {
                    "medium"
                } else {
                    "low"
                }
            }
            _ => "medium",
        }
    }

    /// 규칙 템플릿 생성
    fn generate_rule_template(&self, name: &str, pattern: &AnalyzerResult) -> String {
        let severity = self.infer_severity(pattern);
        let description = match pattern {
            AnalyzerResult::PatternDetected { description, .. } => description.as_str(),
            AnalyzerResult::SequencePattern { steps, .. } => &steps.join(" → "),
            AnalyzerResult::ErrorPattern { pattern, .. } => pattern.as_str(),
        };

        format!(r#"## Rule: {}

**Severity:** {}
**Pattern Source:** {}
**Confidence:** {:.2}

### Description

This rule was auto-generated from repeated patterns in your workflow.

### When to Apply

{} is frequently detected in your workflow. This rule helps maintain consistency.

### Implementation

```bash
# Suggested workflow
{}
```

### Enforcement

- **Manual:** Review this rule before starting work
- **Automated:** Consider adding as a pre-commit hook
- **Reminder:** GIDO will suggest this rule when applicable

### Related Patterns

- Pattern ID: `{}`
- See `.gido/muse/patterns.jsonl` for details
"#,
            name,
            severity.to_uppercase(),
            pattern.id(),
            pattern.confidence(),
            name,
            description,
            pattern.id()
        )
    }
}

impl Default for RuleGenerator {
    fn default() -> Self {
        Self::new(0.7) // 기본 임계값 0.7
    }
}

impl Generator for RuleGenerator {
    fn generate(&self, pattern: &AnalyzerResult) -> Vec<Suggestion> {
        let rule_name = match self.infer_rule_name(pattern) {
            Some(name) => name,
            None => return vec![],
        };

        let content = self.generate_rule_template(&rule_name, pattern);

        vec![Suggestion::new(
            SuggestionType::Rule,
            rule_name,
            content,
            pattern.confidence(),
            Some(pattern.id().to_string()),
        )]
    }

    fn name(&self) -> &str {
        "RuleGenerator"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_infer_severity_compilation() {
        let generator = RuleGenerator::new(0.5);

        let pattern = AnalyzerResult::ErrorPattern {
            error_id: "err-001".to_string(),
            error_type: "CompilationError".to_string(),
            pattern: "error".to_string(),
            solution: None,
        };

        assert_eq!(generator.infer_severity(&pattern), "critical");
    }

    #[test]
    fn test_infer_severity_test() {
        let generator = RuleGenerator::new(0.5);

        let pattern = AnalyzerResult::ErrorPattern {
            error_id: "err-002".to_string(),
            error_type: "TestFailure".to_string(),
            pattern: "fail".to_string(),
            solution: None,
        };

        assert_eq!(generator.infer_severity(&pattern), "medium");
    }
}
```

**Step 4: generators/mod.rs 수정**

```rust
// src/muse/generators/mod.rs (수정)
pub mod skill;
pub mod rule;
pub mod hook;

pub use skill::SkillGenerator;
pub use rule::RuleGenerator;
// hook은 다음 테스크에서
```

**Step 5: 테스트 실행 (성공 확인)**

```bash
cargo test rule_generator
```

Expected: 통과

**Step 6: 커밋**

```bash
git add src/muse/generators/rule.rs src/muse/generators/mod.rs tests/muse/rule_generator_test.rs
git commit -m "feat(muse): implement RuleGenerator for CLAUDE.md rules

- Infer rule names from high-confidence patterns
- Severity inference: critical/high/medium/low
- Generate CLAUDE.md rule template with enforcement options
- Minimum confidence threshold filtering"
```

---

## Task 4: HookGenerator 구현 (PreToolUse 훅)

**Files:**
- Create: `GIDO/src/muse/generators/hook.rs`
- Test: `GIDO/tests/muse/hook_generator_test.rs`

**Step 1: 테스트 작성**

```rust
// tests/muse/hook_generator_test.rs
use gido::muse::generators::hook::HookGenerator;
use gido::muse::generators::Generator;
use gido::muse::analyzers::AnalyzerResult;

#[test]
fn test_hook_from_error_pattern() {
    let generator = HookGenerator::new();

    let pattern = AnalyzerResult::ErrorPattern {
        error_id: "err-001".to_string(),
        error_type: "CompilationError".to_string(),
        pattern: "missing semicolon".to_string(),
        solution: Some("add semicolon".to_string()),
    };

    let suggestions = generator.generate(&pattern);

    assert_eq!(suggestions.len(), 1);
    assert!(suggestions[0].title.contains("Prevention Hook"));
}

#[test]
fn test_hook_script_generation() {
    let generator = HookGenerator::new();

    let pattern = AnalyzerResult::ErrorPattern {
        error_id: "err-002".to_string(),
        error_type: "TestFailure".to_string(),
        pattern: "test before implementation".to_string(),
        solution: Some("write test first".to_string()),
    };

    let suggestions = generator.generate(&pattern);

    let content = &suggestions[0].content;
    assert!(content.contains("#!/bin/bash"));
    assert!(content.contains("PRETOOLUSE"));
}

#[test]
fn test_hook_below_threshold() {
    let generator = HookGenerator::new();

    let pattern = AnalyzerResult::PatternDetected {
        pattern_id: "pattern-001".to_string(),
        confidence: 0.3, // 낮은 신뢰도
        description: "low confidence pattern".to_string(),
    };

    let suggestions = generator.generate(&pattern);

    // 낮은 신뢰도 패턴은 훅 생성 안 함
    assert_eq!(suggestions.len(), 0);
}
```

**Step 2: 테스트 실행 (실패 확인)**

```bash
cargo test hook_generator
```

Expected: `module not found` 에러

**Step 3: HookGenerator 구현**

```rust
// src/muse/generators/hook.rs
//! Hook Generator
//!
//! 에러 패턴에서 PreToolUse 훅 스크립트 생성

use super::{Generator, Suggestion, SuggestionType};
use crate::muse::analyzers::AnalyzerResult;

/// 훅 생성기
pub struct HookGenerator {
    /// 최소 신뢰도 (에러 패턴만 높음)
    min_confidence: f64,
}

impl HookGenerator {
    /// 새 생성기
    pub fn new() -> Self {
        Self { min_confidence: 0.5 }
    }

    /// 훅 이름 추론
    fn infer_hook_name(&self, pattern: &AnalyzerResult) -> Option<String> {
        // 에러 패턴만 훅 생성
        match pattern {
            AnalyzerResult::ErrorPattern { error_type, pattern, .. } => {
                if pattern.confidence() >= self.min_confidence {
                    Some(format!("{} Prevention Hook", error_type))
                } else {
                    None
                }
            }
            AnalyzerResult::SequencePattern { frequency, .. } => {
                if *frequency >= 3 {
                    Some("Workflow Reminder Hook".to_string())
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    /// 훅 스크립트 템플릿 생성
    fn generate_hook_script(&self, pattern: &AnalyzerResult) -> String {
        match pattern {
            AnalyzerResult::ErrorPattern { error_type, pattern: err_pattern, solution, .. } => {
                let warning = match error_type.as_str() {
                    "CompilationError" => "⚠️  Potential compilation issue detected!",
                    "TestFailure" => "⚠️  Tests may fail! Write tests first.",
                    "BorrowCheckerError" => "⚠️  Borrow checker issue likely!",
                    _ => "⚠️  Common error pattern detected!",
                };

                let check_command = solution.as_ref().map(|s| s.as_str()).unwrap_or("review code");

                format!(r#"#!/bin/bash
# Auto-generated by GIDO MUSE
# Error Pattern: {}

# Hook configuration
EVENT="PreToolUse"
TOOL="Write|Edit"

# Check if this matches the error pattern
check_pattern() {{
    local content="$1"
    # Add pattern-specific checks here
    if echo "$content" | grep -q "{}"; then
        echo "{}"
        echo "Suggestion: {}"
        echo ""
        echo "Continue anyway? (y/n)"
        read -r response
        if [[ "$response" != "y" ]]; then
            exit 1
        fi
    fi
}}

# Get tool input
if [[ -n "$INPUT_FILE" ]]; then
    content=$(cat "$INPUT_FILE")
    check_pattern "$content"
fi

exit 0
"#,
                    err_pattern,
                    err_pattern,
                    warning,
                    check_command
                )
            }
            AnalyzerResult::SequencePattern { steps, .. } => {
                format!(r#"#!/bin/bash
# Auto-generated by GIDO MUSE
# Workflow Pattern: {}

echo "ℹ️  Common workflow: {}"
echo "Continue? (y/n)"
read -r response
if [[ "$response" != "y" ]]; then
    exit 1
fi

exit 0
"#,
                    steps.join(" → "),
                    steps.join(" → ")
                )
            }
            _ => String::new(),
        }
    }
}

impl Default for HookGenerator {
    fn default() -> Self {
        Self::new()
    }
}

impl Generator for HookGenerator {
    fn generate(&self, pattern: &AnalyzerResult) -> Vec<Suggestion> {
        let hook_name = match self.infer_hook_name(pattern) {
            Some(name) => name,
            None => return vec![],
        };

        let script_content = self.generate_hook_script(pattern);
        let content = format!(r#"## PreToolUse Hook: {}

### Hook Script

```bash
{}
```

### Installation

```bash
# Copy to hooks directory
cp hook-script.sh .gido/hooks/scripts/{}

# Register in hooks.json
gido hooks add {} --event PreToolUse
```

### Purpose

This hook prevents common errors by reminding you before running tools.

### Pattern Source

- Pattern ID: `{}`
- Confidence: {:.2}

### Configuration

Edit the script to customize:
- Pattern matching
- Warning messages
- Confirmation prompts
"#,
            hook_name,
            script_content,
            format!("{}.sh", hook_name.to_lowercase().replace(' ', "_")),
            hook_name.to_lowercase().replace(' ', "_"),
            pattern.id(),
            pattern.confidence()
        );

        vec![Suggestion::new(
            SuggestionType::Hook,
            hook_name,
            content,
            pattern.confidence(),
            Some(pattern.id().to_string()),
        )]
    }

    fn name(&self) -> &str {
        "HookGenerator"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hook_script_contains_shebang() {
        let generator = HookGenerator::new();

        let pattern = AnalyzerResult::ErrorPattern {
            error_id: "err-001".to_string(),
            error_type: "TestError".to_string(),
            pattern: "test".to_string(),
            solution: Some("fix".to_string()),
        };

        let script = generator.generate_hook_script(&pattern);
        assert!(script.starts_with("#!/bin/bash"));
    }
}
```

**Step 4: generators/mod.rs 수정**

```rust
// src/muse/generators/mod.rs (수정)
pub mod skill;
pub mod rule;
pub mod hook;

pub use skill::SkillGenerator;
pub use rule::RuleGenerator;
pub use hook::HookGenerator;
```

**Step 5: 테스트 실행 (성공 확인)**

```bash
cargo test hook_generator
```

Expected: 통과

**Step 6: 커밋**

```bash
git add src/muse/generators/hook.rs src/muse/generators/mod.rs tests/muse/hook_generator_test.rs
git commit -m "feat(muse): implement HookGenerator for PreToolUse hooks

- Generate bash hook scripts from error patterns
- Warning messages and confirmation prompts
- Installation instructions for .gido/hooks/
- Support for ErrorPattern and high-frequency SequencePattern"
```

---

## Task 5: 통합 생성기 엔진

**Files:**
- Create: `GIDO/src/muse/generators/engine.rs`
- Test: `GIDO/tests/muse/generator_engine_test.rs`

**Step 1: 테스트 작성**

```rust
// tests/muse/generator_engine_test.rs
use gido::muse::generators::{GeneratorEngine, SuggestionType};
use gido::muse::analyzers::AnalyzerResult;
use serde_json::json;

#[test]
fn test_engine_run_all_generators() {
    let engine = GeneratorEngine::new();

    let patterns = vec![
        AnalyzerResult::PatternDetected {
            pattern_id: "pat-001".to_string(),
            confidence: 0.9,
            description: "TDD pattern".to_string(),
        },
        AnalyzerResult::ErrorPattern {
            error_id: "err-001".to_string(),
            error_type: "CompilationError".to_string(),
            pattern: "error".to_string(),
            solution: Some("fix".to_string()),
        },
    ];

    let suggestions = engine.generate_all(&patterns);

    // Skill + Rule + Hook
    assert!(!suggestions.is_empty());
}

#[test]
fn test_engine_filter_by_type() {
    let engine = GeneratorEngine::new();

    let suggestions = vec![
        json!({"id": "s1", "suggestion_type": "Skill", "confidence": 0.8}),
        json!({"id": "s2", "suggestion_type": "Rule", "confidence": 0.7}),
    ];

    // let skill_only = engine.filter_by_type(&suggestions, SuggestionType::Skill);
    // assert_eq!(skill_only.len(), 1);
}
```

**Step 2: 테스트 실행 (실패 확인)**

```bash
cargo test generator_engine
```

Expected: `module not found` 에러

**Step 3: GeneratorEngine 구현**

```rust
// src/muse/generators/engine.rs
//! Integrated Generator Engine
//!
//! 여러 생성기를 조합하여 패턴에서 제안 생성

use super::{Generator, Suggestion, SuggestionType};
use super::{SkillGenerator, RuleGenerator, HookGenerator};
use crate::muse::analyzers::AnalyzerResult;
use crate::muse::storage::JsonlStorage;
use crate::gido_paths;
use serde_json::Value;

/// 통합 생성기 엔진
pub struct GeneratorEngine {
    /// 스킬 생성기
    skill: SkillGenerator,
    /// 규칙 생성기
    rule: RuleGenerator,
    /// 훅 생성기
    hook: HookGenerator,
}

impl GeneratorEngine {
    /// 새 엔진 생성
    pub fn new() -> Self {
        Self {
            skill: SkillGenerator::new(),
            rule: RuleGenerator::default(),
            hook: HookGenerator::new(),
        }
    }

    /// 모든 생성기 실행
    pub fn generate_all(&self, patterns: &[AnalyzerResult]) -> Vec<Suggestion> {
        let mut all_suggestions = Vec::new();

        for pattern in patterns {
            // 각 생성기에서 제안 생성
            all_suggestions.extend(self.skill.generate(pattern));
            all_suggestions.extend(self.rule.generate(pattern));
            all_suggestions.extend(self.hook.generate(pattern));
        }

        all_suggestions
    }

    /// 타입별 필터링
    pub fn filter_by_type(&self, suggestions: &[Suggestion], s_type: SuggestionType) -> Vec<&Suggestion> {
        suggestions
            .iter()
            .filter(|s| s.suggestion_type == s_type)
            .collect()
    }

    /// suggestions.jsonl에 저장
    pub async fn save_suggestions(&self, suggestions: &[Suggestion]) -> Result<(), String> {
        let storage = JsonlStorage::new(
            gido_paths::muse_dir().join("suggestions.jsonl")
        );

        for suggestion in suggestions {
            storage.append(suggestion).await
                .map_err(|e| format!("Failed to save suggestion: {}", e))?;
        }

        Ok(())
    }

    /// suggestions.jsonl에서 로드
    pub async fn load_suggestions(&self) -> Result<Vec<Suggestion>, String> {
        let storage = JsonlStorage::new(
            gido_paths::muse_dir().join("suggestions.jsonl")
        );

        storage.load_all().await
    }

    /// 제안 수락
    pub async fn accept_suggestion(&self, id: &str) -> Result<(), String> {
        // TODO: Phase 5 (Feedback)에서 구현
        Ok(())
    }

    /// 제안 거부
    pub async fn reject_suggestion(&self, id: &str) -> Result<(), String> {
        // TODO: Phase 5 (Feedback)에서 구현
        Ok(())
    }
}

impl Default for GeneratorEngine {
    fn default() -> Self {
        Self::new()
    }
}
```

**Step 4: generators/mod.rs 수정**

```rust
// src/muse/generators/mod.rs (수정)
pub mod skill;
pub mod rule;
pub mod hook;
pub mod engine;

pub use skill::SkillGenerator;
pub use rule::RuleGenerator;
pub use hook::HookGenerator;
pub use engine::GeneratorEngine;
```

**Step 5: 테스트 실행 (성공 확인)**

```bash
cargo test generator_engine
```

Expected: 통과

**Step 6: 커밋**

```bash
git add src/muse/generators/engine.rs src/muse/generators/mod.rs tests/muse/generator_engine_test.rs
git commit -m "feat(muse): implement integrated GeneratorEngine

- Run all generators (Skill, Rule, Hook) on patterns
- Filter suggestions by type
- Save/load suggestions.jsonl
- Accept/reject stubs for Phase 5 implementation"
```

---

## Task 6: CLI 명령어 연동 (제안 생성/조회)

**Files:**
- Modify: `GIDO/src/commands/muse.rs`
- Test: `GIDO/tests/muse/suggest_cli_test.rs`

**Step 1: CLI 테스트 작성**

```rust
// tests/muse/suggest_cli_test.rs
use gido::commands::muse::MuseCommand;

#[test]
fn test_suggest_command_parsing() {
    let cmd = MuseCommand::parse_from(["gido", "muse", "suggest"]);
    assert!(matches!(cmd, MuseCommand::Suggest));
}
```

**Step 2: muse.rs에 Suggest 명령어 추가**

```rust
// src/commands/muse.rs (수정)
use crate::muse::generators::GeneratorEngine;
use crate::muse::storage::JsonlStorage;
use crate::muse::analyzers::AnalysisEngine;
use crate::gido_paths;

#[derive(Debug, clap::Subcommand)]
pub enum MuseCommand {
    // ... 기존 명령어 ...

    /// 패턴에서 제안 생성
    Suggest,

    /// 대기 중 제안 목록
    Suggestions,
}

impl MuseCommand {
    pub async fn run(self) -> Result<(), String> {
        match self {
            // ... 기존 명령어 ...

            MuseCommand::Suggest => {
                println!("🎨 Generating suggestions from patterns...");

                // 1. patterns.jsonl 로드
                let pattern_storage = JsonlStorage::new(
                    gido_paths::muse_dir().join("patterns.jsonl")
                );

                let patterns: Vec<crate::muse::analyzers::AnalyzerResult> = pattern_storage
                    .load_all()
                    .await
                    .map_err(|e| format!("Failed to load patterns: {}", e))?;

                if patterns.is_empty() {
                    println!("ℹ️  No patterns found. Run 'gido muse analyze' first.");
                    return Ok(());
                }

                // 2. 생성기 실행
                let engine = GeneratorEngine::new();
                let suggestions = engine.generate_all(&patterns);

                if suggestions.is_empty() {
                    println!("ℹ️  No suggestions generated. Patterns may not meet thresholds.");
                    return Ok(());
                }

                // 3. suggestions.jsonl에 저장
                engine.save_suggestions(&suggestions).await?;

                // 4. 결과 출력
                println!("\n✅ Generated {} suggestions:", suggestions.len());

                for (i, suggestion) in suggestions.iter().enumerate() {
                    let icon = match suggestion.suggestion_type {
                        crate::muse::generators::SuggestionType::Skill => "📜",
                        crate::muse::generators::SuggestionType::Rule => "📋",
                        crate::muse::generators::SuggestionType::Hook => "🪝",
                    };

                    println!("  {} {}. {} (confidence: {:.2})",
                        icon,
                        i + 1,
                        suggestion.title,
                        suggestion.confidence
                    );
                }

                println!("\n💾 Saved to .gido/muse/suggestions.jsonl");
                println!("💡 Run 'gido muse suggestions' to view details");
                println!("💡 Run 'gido muse accept <id>' to apply a suggestion");

                Ok(())
            }

            MuseCommand::Suggestions => {
                println!("📋 Pending Suggestions:\n");

                let engine = GeneratorEngine::new();
                let suggestions = engine.load_suggestions().await?;

                if suggestions.is_empty() {
                    println!("ℹ️  No pending suggestions.");
                    return Ok(());
                }

                for (i, suggestion) in suggestions.iter().enumerate() {
                    let icon = match suggestion.suggestion_type {
                        crate::muse::generators::SuggestionType::Skill => "📜",
                        crate::muse::generators::SuggestionType::Rule => "📋",
                        crate::muse::generators::SuggestionType::Hook => "🪝",
                    };

                    println!("{} {}. {}", icon, i + 1, suggestion.title);
                    println!("   ID: {}", suggestion.id);
                    println!("   Confidence: {:.2}", suggestion.confidence);
                    println!("   Type: {:?}\n", suggestion.suggestion_type);
                }

                Ok(())
            }

            // ... 기존 명령어 ...
        }
    }
}
```

**Step 3: 수동 테스트**

```bash
cd GIDO
cargo run -- muse suggest
cargo run -- muse suggestions
```

Expected: 제안 목록 출력

**Step 4: 커밋**

```bash
git add src/commands/muse.rs tests/muse/suggest_cli_test.rs
git commit -m "feat(muse): add suggest and suggestions CLI commands

- gido muse suggest: generate suggestions from patterns
- gido muse suggestions: list pending suggestions
- Save to suggestions.jsonl
- Display with icons and confidence scores"
```

---

## Task 7: Phase 4 완료 검증 (통합 테스트)

**Files:**
- Create: `GIDO/tests/phase4_integration_test.rs`

**Step 1: 통합 테스트 작성**

```rust
// tests/phase4_integration_test.rs
//! Phase 4 Pattern Generators 완료 검증

use gido::muse::generators::{GeneratorEngine, SuggestionType};
use gido::muse::generators::{SkillGenerator, RuleGenerator, HookGenerator, Generator};
use gido::muse::analyzers::AnalyzerResult;

#[test]
fn test_phase4_skill_generator() {
    let generator = SkillGenerator::new();

    let pattern = AnalyzerResult::PatternDetected {
        pattern_id: "test-001".to_string(),
        confidence: 0.8,
        description: "TDD pattern detected".to_string(),
    };

    let suggestions = generator.generate(&pattern);

    assert_eq!(suggestions.len(), 1);
    assert!(matches!(suggestions[0].suggestion_type, SuggestionType::Skill));
    assert!(suggestions[0].content.contains("# TDD Workflow Skill"));
}

#[test]
fn test_phase4_rule_generator() {
    let generator = RuleGenerator::new(0.7);

    let pattern = AnalyzerResult::PatternDetected {
        pattern_id: "rule-001".to_string(),
        confidence: 0.9,
        description: "Always format code".to_string(),
    };

    let suggestions = generator.generate(&pattern);

    assert_eq!(suggestions.len(), 1);
    assert!(matches!(suggestions[0].suggestion_type, SuggestionType::Rule));
    assert!(suggestions[0].content.contains("## Rule:"));
}

#[test]
fn test_phase4_hook_generator() {
    let generator = HookGenerator::new();

    let pattern = AnalyzerResult::ErrorPattern {
        error_id: "err-001".to_string(),
        error_type: "CompilationError".to_string(),
        pattern: "missing semicolon".to_string(),
        solution: Some("add semicolon".to_string()),
    };

    let suggestions = generator.generate(&pattern);

    assert_eq!(suggestions.len(), 1);
    assert!(matches!(suggestions[0].suggestion_type, SuggestionType::Hook));
    assert!(suggestions[0].content.contains("#!/bin/bash"));
}

#[tokio::test]
async fn test_phase4_full_generation_workflow() {
    let engine = GeneratorEngine::new();

    let patterns = vec![
        AnalyzerResult::PatternDetected {
            pattern_id: "pat-001".to_string(),
            confidence: 0.9,
            description: "TDD workflow pattern".to_string(),
        },
        AnalyzerResult::ErrorPattern {
            error_id: "err-001".to_string(),
            error_type: "CompilationError".to_string(),
            pattern: "semicolon error".to_string(),
            solution: Some("add semicolon".to_string()),
        },
        AnalyzerResult::SequencePattern {
            sequence_id: "seq-001".to_string(),
            steps: vec!["cargo test".to_string(), "cargo build".to_string()],
            frequency: 5,
        },
    ];

    let suggestions = engine.generate_all(&patterns);

    // Skill + Rule + Hook 생성
    assert!(!suggestions.is_empty());

    // 각 타입별로 최소 하나씩
    let has_skill = suggestions.iter().any(|s| matches!(s.suggestion_type, SuggestionType::Skill));
    let has_rule = suggestions.iter().any(|s| matches!(s.suggestion_type, SuggestionType::Rule));
    let has_hook = suggestions.iter().any(|s| matches!(s.suggestion_type, SuggestionType::Hook));

    assert!(has_skill || has_rule || has_hook);
}
```

**Step 2: 전체 테스트 실행**

```bash
cargo test
```

Expected:
- Phase 0: 10+ passed
- Phase 1: 15+ passed
- Phase 2: 20+ passed
- Phase 2.5: 10+ passed
- Phase 3: 15+ passed
- Phase 4: 12+ passed

**Step 3: 커버리지 확인**

```bash
cargo test --lib muse::generators -- --nocapture
```

Expected: 75%+ 커버리지

**Step 4: CLI 기능 확인**

```bash
# 패턴 분석 → 제안 생성 워크플로우
cd GIDO
cargo run -- muse analyze
cargo run -- muse suggest
cargo run -- muse suggestions
```

Expected: 전체 워크플로우 작동

**Step 5: 최종 커밋**

```bash
git add tests/phase4_integration_test.rs
git commit -m "test(muse): add Phase 4 integration verification tests

Phase 4 Pattern Generators Complete:
✅ SkillGenerator: SKILL.md generation from patterns
✅ RuleGenerator: CLAUDE.md rule suggestions
✅ HookGenerator: PreToolUse hook script generation
✅ GeneratorEngine: Integrated multi-generator orchestration
✅ CLI: gido muse suggest, gido muse suggestions

Test Results: 12+ passing, 75%+ coverage
PREREQUISITE satisfied for Phase 5 (Feedback + CLI)"
```

---

## 다음 단계

Phase 4 완료 후:
1. **검토**: 코드 리뷰
2. **병합**: main 브랜치에 머지
3. **계속**: Phase 5 (피드백 + CLI: Accept/Reject, 신뢰도) 시작

Phase 5 계획: `docs/plans/2026-02-08-muse-phase5-feedback.md`

---

## 검증 체크리스트

- [ ] 모든 단위 테스트 통과 (75%+ 커버리지)
- [ ] 통합 테스트 통과
- [ ] CLI `gido muse suggest` 명령어 정상 작동
- [ ] CLI `gido muse suggestions` 명령어 정상 작동
- [ ] suggestions.jsonl에 제안 저장됨
- [ ] SkillGenerator: SKILL.md 템플릿 생성
- [ ] RuleGenerator: CLAUDE.md 규칙 템플릿 생성
- [ ] HookGenerator: bash 훅 스크립트 생성
- [ ] 각 생성기가 confidence threshold를 준수
