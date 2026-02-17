# Spec Template Depth Improvement Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** 스펙 템플릿에 Context 섹션, Implementation Context, 필수 GIVEN-WHEN-THEN 시나리오를 추가하여 LLM이 작성하는 스펙의 내용 깊이를 개선한다.

**Architecture:** 기존 템플릿에 새로운 섹션을 추가하고, 검증 로직에서 해당 섹션의 존재 여부를 확인한다. Context 섹션은 Overview 앞에 배치하고, Implementation Context는 각 요구사항에 선택적으로 추가한다. GIVEN-WHEN-THEN은 경고에서 오류로 승격한다.

**Tech Stack:** Rust (GIDO CLI), Markdown templates, Regex-based validation

---

## Task 1: Update Requirements Template

**Files:**
- Modify: `.gido/templates/gido/requirements.md:1-294`

**Step 1: Add Context section after EARS guide**

Edit `.gido/templates/gido/requirements.md` - Add Context section after line 38 (after EARS guide table):

```markdown
---

## Context

### Current State

[Describe what exists now - existing code, infrastructure, dependencies, pain points being addressed]

### Dependencies

| Dependency | Version | Purpose |
|------------|---------|---------|
| {{dependency}} | {{version}} | {{purpose}} |

### Related Files

| File Path | Relationship | Status |
|-----------|--------------|--------|
| `{{path}}` | {{created/modified/referenced}} | {{notes}} |

---

## Overview
```

**Step 2: Add Implementation Context template to requirement**

Edit `.gido/templates/gido/requirements.md` - Replace the requirement template (lines 94-98) with:

```markdown
✅ **[G-SFR-XXX-001]** MVP
When {{trigger condition}}, 시스템은 **SHALL** {{action}}해야 한다.

**Implementation Context:**
- **Related Code**: `path/to/existing/module.rs`
- **Test File**: `tests/module_test.rs`
- **Error Handling**: Describe error handling approach
- **Edge Cases**: List known edge cases

**Acceptance Criteria:**
- [ ] GIVEN {{precondition}} WHEN {{action}} THEN {{expected result}}
- [ ] GIVEN {{precondition}} WHEN {{action}} THEN {{expected result}}
```

**Step 3: Add mandatory Test Scenarios section**

Edit `.gido/templates/gido/requirements.md` - Replace lines 226-238 (Test Requirements section) with:

```markdown
## 10. Test Requirements (G-TER)

### 10.1 GIVEN-WHEN-THEN Scenarios (MANDATORY)

Each functional requirement MUST have at least one test scenario:

#### Scenario 1: {{Scenario Name}}
- **Requirement**: [G-SFR-XXX-001]
- **GIVEN**: {{initial context/preconditions}}
- **WHEN**: {{action/trigger}}
- **THEN**: {{expected outcome}}

#### Scenario 2: {{Scenario Name}}
- **Requirement**: [G-SFR-XXX-002]
- **GIVEN**: {{initial context/preconditions}}
- **WHEN**: {{action/trigger}}
- **THEN**: {{expected outcome}}

### 10.2 Unit Tests

✅ **[G-TER-UNIT-001]** MVP
When 함수가 구현되면, 시스템은 **SHALL** 해당 함수에 대한 단위 테스트를 포함해야 한다.

### 10.3 Integration Tests

🔵 **[G-TER-INT-001]** Core
When API가 구현되면, 시스템은 **SHALL** 통합 테스트를 포함해야 한다.
```

**Step 4: Commit template changes**

Run:
```bash
git add .gido/templates/gido/requirements.md
git commit -m "feat(template): add Context section, Implementation Context, and mandatory GIVEN-WHEN-THEN"
```

---

## Task 2: Update Spec Validation for Context Section

**Files:**
- Modify: `GIDO/src/commands/spec/validate.rs:112-163`

**Step 1: Add Context section validation**

Edit `GIDO/src/commands/spec/validate.rs` - Add to `validate_spec_content` function after line 115:

```rust
// Context 섹션 검증
let has_context_section = content.contains("## Context")
    || content.contains("## 컨텍스트");

let has_current_state = content.contains("### Current State")
    || content.contains("### 현재 상태");

let has_dependencies = content.contains("### Dependencies")
    || content.contains("### 의존성");

let has_related_files = content.contains("### Related Files")
    || content.contains("### 관련 파일");

if !has_context_section {
    warnings.push("Context 섹션이 없습니다 (Current State, Dependencies, Related Files 포함 권장)".to_string());
    score -= 10;
} else {
    // Context 섹션이 있으면 세부 항목 확인
    if !has_current_state {
        warnings.push("Context 섹션에 Current State가 없습니다".to_string());
        score -= 3;
    }
    if !has_dependencies {
        warnings.push("Context 섹션에 Dependencies가 없습니다".to_string());
        score -= 3;
    }
    if !has_related_files {
        warnings.push("Context 섹션에 Related Files가 없습니다".to_string());
        score -= 3;
    }
}
```

**Step 2: Write test for Context validation**

Edit `GIDO/src/commands/spec/validate.rs` - Add test at end of tests module:

```rust
#[test]
fn test_validate_context_section_present() {
    let content = r#"
## Context

### Current State
Existing code exists

### Dependencies
- lib: 1.0

### Related Files
- src/lib.rs

WHEN user acts, THE SYSTEM MUST respond
"#;
    let result = validate_spec_content(content, false);
    assert!(!result.warnings.iter().any(|w| w.contains("Context 섹션")));
}

#[test]
fn test_validate_context_section_missing() {
    let content = "WHEN user acts, THE SYSTEM MUST respond";
    let result = validate_spec_content(content, false);
    assert!(result.warnings.iter().any(|w| w.contains("Context")));
}
```

**Step 3: Run tests to verify**

Run:
```bash
cd GIDO && cargo test validate_context --no-fail-fast -- --nocapture
```

Expected: Tests pass

**Step 4: Commit validation changes**

Run:
```bash
git add GIDO/src/commands/spec/validate.rs
git commit -m "feat(validate): add Context section validation"
```

---

## Task 3: Update Spec Validation for GIVEN-WHEN-THEN Mandatory

**Files:**
- Modify: `GIDO/src/commands/spec/validate.rs:149-153`

**Step 1: Change GIVEN-WHEN-THEN from warning to error**

Edit `GIDO/src/commands/spec/validate.rs` - Replace lines 149-153:

```rust
// GIVEN-WHEN-THEN 시나리오 (이제 필수)
let has_given = content.contains("GIVEN") || content.contains("Given");
let has_when_scenario = content.contains("WHEN") && content.contains("THEN");
let has_korean_scenario = content.contains("조건") && content.contains("결과");

if !(has_given || (has_when_scenario || has_korean_scenario)) {
    errors.push("GIVEN-WHEN-THEN 시나리오가 없습니다 (이제 필수)".to_string());
    score -= 15;
}
```

**Step 2: Write test for mandatory GIVEN-WHEN-THEN**

Edit `GIDO/src/commands/spec/validate.rs` - Add test:

```rust
#[test]
fn test_validate_given_when_then_missing_is_error() {
    let content = "WHEN user acts, THE SYSTEM MUST respond";
    let result = validate_spec_content(content, false);
    // GIVEN-WHEN-THEN 없으면 오류여야 함
    assert!(result.errors.iter().any(|e| e.contains("GIVEN-WHEN-THEN")));
}

#[test]
fn test_validate_given_when_then_present() {
    let content = r#"
WHEN user acts, THE SYSTEM MUST respond

## Test Scenarios
GIVEN user exists WHEN user logs in THEN dashboard shown
"#;
    let result = validate_spec_content(content, false);
    assert!(!result.errors.iter().any(|e| e.contains("GIVEN-WHEN-THEN")));
}
```

**Step 3: Run tests**

Run:
```bash
cd GIDO && cargo test validate_given_when --no-fail-fast -- --nocapture
```

Expected: Tests pass

**Step 4: Commit**

Run:
```bash
git add GIDO/src/commands/spec/validate.rs
git commit -m "feat(validate): make GIVEN-WHEN-THEN scenarios mandatory"
```

---

## Task 4: Update TRUST+ Analyzer for New Sections

**Files:**
- Modify: `GIDO/src/analyzers/spec_trust5.rs`

**Step 1: Add Context section scoring to Readable**

Edit `GIDO/src/analyzers/spec_trust5.rs` - Add to `SpecTrust5Details` struct after line 75:

```rust
// Context 섹션 (추가)
pub has_context_section: bool,
pub context_items_count: usize,
```

**Step 2: Update analyze_readable function**

Edit `GIDO/src/analyzers/spec_trust5.rs` - Add Context check in `analyze_readable`:

```rust
// Context 섹션 확인
analysis.details.has_context_section = requirements.contains("## Context")
    || requirements.contains("## 컨텍스트");

// Context 항목 카운트
let context_items = [
    "### Current State", "### 현재 상태",
    "### Dependencies", "### 의존성",
    "### Related Files", "### 관련 파일",
];
analysis.details.context_items_count = context_items.iter()
    .filter(|item| requirements.contains(*item))
    .count();

// Context 섹션 점수 추가 (10점)
if analysis.details.has_context_section {
    score += 10.0;
}
if analysis.details.context_items_count >= 3 {
    score += 5.0;
}
```

**Step 3: Run tests**

Run:
```bash
cd GIDO && cargo test spec_trust5 --no-fail-fast -- --nocapture
```

Expected: Tests pass

**Step 4: Commit**

Run:
```bash
git add GIDO/src/analyzers/spec_trust5.rs
git commit -m "feat(analyzer): add Context section scoring to TRUST+"
```

---

## Task 5: Update Marketplace Template

**Files:**
- Modify: `GIDO/marketplace/plugins/gido/templates/gido/requirements.md`

**Step 1: Copy template changes to marketplace**

Run:
```bash
cp .gido/templates/gido/requirements.md GIDO/marketplace/plugins/gido/templates/gido/requirements.md
```

**Step 2: Commit**

Run:
```bash
git add GIDO/marketplace/plugins/gido/templates/gido/requirements.md
git commit -m "feat(marketplace): sync requirements template with Context section"
```

---

## Task 6: Run Full Test Suite

**Files:**
- Test: All modified files

**Step 1: Run all tests**

Run:
```bash
cd GIDO && cargo test --no-fail-fast -- --nocapture
```

Expected: All tests pass (86+)

**Step 2: Verify template with new spec**

Run:
```bash
cd GIDO && cargo run -- spec new test-template-depth --template gido/requirements
```

Expected: New spec created with Context section template

**Step 3: Clean up test spec**

Run:
```bash
rm -rf .gido/specs/test-template-depth
```

**Step 4: Final commit if needed**

Run:
```bash
git status
# If any uncommitted changes:
git add -A && git commit -m "chore: final cleanup for template improvement"
```

---

## Summary

| Task | Description | Files |
|------|-------------|-------|
| 1 | Update requirements template | `.gido/templates/gido/requirements.md` |
| 2 | Add Context section validation | `GIDO/src/commands/spec/validate.rs` |
| 3 | Make GIVEN-WHEN-THEN mandatory | `GIDO/src/commands/spec/validate.rs` |
| 4 | Update TRUST+ analyzer | `GIDO/src/analyzers/spec_trust5.rs` |
| 5 | Sync marketplace template | `GIDO/marketplace/plugins/gido/templates/gido/requirements.md` |
| 6 | Run full test suite | All |
