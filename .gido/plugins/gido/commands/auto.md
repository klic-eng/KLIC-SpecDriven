---
name: gido:auto
description: 자동화 워크플로우
cli_command: gido auto <feature> [options]
category: automation
arguments:
  - name: feature
    description: Feature name (e.g., category-tree)
    required: true
    type: string
  - name: --dry-run
    description: Preview plan without executing
    required: false
    type: boolean
  - name: --confirm-each
    description: Confirm at each step
    required: false
    type: boolean
  - name: --continue
    description: Continue from where it left off
    required: false
    type: boolean
examples:
  - command: gido auto category-tree
    description: Fully automated implementation
  - command: gido auto category-tree --dry-run
    description: Preview without execution
related:
  - gido:plan
  - gido:amen
  - gido:verify
  - gido:review
workflows:
  - name: "Full Automation Workflow"
    steps:
      - gido auto <feature> --dry-run
      - Review and approve plan
      - gido auto <feature>
      - Review implementation and test results
---

# /gido:auto - Fully Automated Execution

## Overview

Execute the complete workflow from spec validation through implementation, testing, and code review. Fully automated TDD-driven development.

**Core principle**: Automate the entire development lifecycle. From validated specs to tested, reviewed code.

## When to Use

**Use when:**
- Implementing well-defined features
- Running complete TDD workflow
- Validated specs are ready
- Automated testing and review desired

**Don't use when:**
- Planning implementation (use `/gido:plan` instead)
- Manual control needed (use `/gido:amen` instead)
- Spec not validated (use `/gido:validate` first)
- Exploratory development (use `/gido:implement` instead)

## CLI Command

```bash
gido auto <feature> [options]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `feature` | string | Yes | Feature name from specs directory |

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--dry-run` | flag | Preview plan without executing | false |
| `--confirm-each` | flag | Confirm at each step | false |
| `--continue` | flag | Resume from last checkpoint | false |
| `--skip-review` | flag | Skip code review step | false |
| `--stop-on-error` | flag | Stop on first error | true |

## Execution Flow

```
1. Validate Spec
   ↓ (if valid)
2. Generate Implementation Plan
   ↓ (if plan ready)
3. TDD Implementation (RED-GREEN-REFACTOR)
   ↓ (if tests pass)
4. Verify Implementation
   ↓ (if verified)
5. Code Review
   ↓ (if approved)
6. Complete Report
```

## Usage Examples

### Full Automation

```bash
gido auto category-tree
```

**출력:**
```markdown
✅ 완전 자동화 워크플로우 시작: category-tree

## Phase 1: 스펙 검증

### 스펙 읽기
  파일: .gido/specs/category-tree/requirements.md
  요구사항: 8개
  제약사항: 3개

### EARS 형식 검증
  ✅ WHEN 패턴 감지됨
  ✅ THE SYSTEM SHALL 패턴 감지됨
  ✅ RFC 2119 키워드 올바르게 사용됨

### 검증 결과: ✅ 통과
  모든 요구사항이 EARS 형식을 따름
  구현 준비 완료

## Phase 2: 구현 계획

### 계획 생성
  식별된 작업: 5개
  예상 복잡도: 중간
  예상 시간: 45분

### 계획 요약
  1. 카테고리 모델 생성 (15분)
  2. CRUD 작업 구현 (20분)
  3. 검증 계층 추가 (10분)

### 계획 생성 완료: ✅

## Phase 3: TDD 구현

### 작업 1: 카테고리 모델 생성
  1.1 ✅ RED: 테스트 작성 완료 (3개 assertion)
  1.2 ✅ GREEN: 구현 완료
  1.3 ✅ REFACTOR: 코드 최적화

### 작업 2: CRUD 작업 구현
  2.1 ✅ RED: 테스트 작성 완료 (8개 assertion)
  2.2 ✅ GREEN: 구현 완료
  2.3 ✅ REFACTOR: 코드 최적화

### 작업 3: 검증 계층 추가
  3.1 ✅ RED: 테스트 작성 완료 (5개 assertion)
  3.2 ✅ GREEN: 구현 완료
  3.3 ✅ REFACTOR: 코드 최적화

### 구현 완료: ✅
  생성된 파일: 6개
  작성된 테스트: 16개 assertion
  통과한 테스트: 16/16 (100%)

## Phase 4: 검증

### 스펙 준수 확인
  ✅ 모든 요구사항 구현됨
  ✅ 추가 기능 없음
  ✅ 헌법 준수

### 테스트 커버리지 확인
  커버리지: 87%
  기준: 80%
  결과: ✅ 통과

### 검증 결과: ✅ 통과

## Phase 5: 코드 리뷰

### 구현 리뷰
  코드 품질: 양호
  오류 처리: 포괄적
  문서화: 완료

### 헌법 준수 확인
  ✅ K-TDD-001: 테스트 먼저 작성
  ✅ K-SPEC-001: 스펙 기능만 구현
  ✅ K-SEC-001: 보안 이슈 없음

### 리뷰 결과: ✅ 승인됨

## Phase 6: 완료 보고서

### 구현 요약
  기능: category-tree
  상태: ✅ 완료
  소요 시간: 42.3초
  생성된 파일: 6개
  테스트: 16개 assertion
  커버리지: 87%

### 품질 메트릭
  - 모든 요구사항 구현: ✅
  - 테스트 커버리지 (87%): ✅
  - 헌법 준수: ✅
  - 코드 리뷰: ✅

### 변경된 파일
  src/models/category.rs (생성됨)
  src/models/category.test.rs (생성됨)
  src/services/category_service.rs (생성됨)
  src/handlers/category_handlers.rs (생성됨)
  src/validators/category_validator.rs (생성됨)
  docs/api/category.md (생성됨)

### 다음 단계
  ✅ PR 준비 완료
  ✅ 통합 준비 완료
  ✅ 모든 테스트 통과

### 🎉 완전 자동화 실행 완료!
```

### Dry Run (Preview)

```bash
gido auto category-tree --dry-run
```

**Output:**
```markdown
⚠️  Dry run mode - no changes will be made

## Execution Plan: category-tree

### Phase 1: Spec Validation
  File: .gido/specs/category-tree/requirements.md
  Estimated time: 2s

### Phase 2: Implementation Plan
  Tasks: 5
  Estimated time: 5s

### Phase 3: TDD Implementation
  Estimated time: 35s
  Files to create: 6
  Tests to write: 16 assertions

### Phase 4: Verification
  Estimated time: 8s

### Phase 5: Code Review
  Estimated time: 12s

### Total Estimated Time: 62s

### Checkpoints
  1. After spec validation
  2. After implementation plan
  3. After each task
  4. After verification
  5. After code review

### Use without --dry-run to execute
```

### Confirm Each Step

```bash
gido auto category-tree --confirm-each
```

**Output:**
```markdown
✅ Starting automated workflow with confirmation

## Checkpoint 1: Spec Validation

### Validating spec: .gido/specs/category-tree/requirements.md
  Requirements: 8
  EARS format: Valid
  RFC 2119: Compliant

### Result: ✅ Spec is valid

### Proceed to implementation planning? [Y/n/q]
> Y

## Checkpoint 2: Implementation Plan

### Generated Plan
  Tasks: 5
  Estimated time: 45min

### Plan Details:
  1. Create category model (15min)
  2. Implement CRUD operations (20min)
  3. Add validation layer (10min)

### Proceed to TDD implementation? [Y/n/q]
> Y

## Checkpoint 3: Task 1 Complete

### Category model created
  Files: 2
  Tests: 3 assertions
  Coverage: 92%

### Continue to next task? [Y/n/q]
> Y

... (continues through all steps)
```

### Continue from Checkpoint

```bash
gido auto category-tree --continue
```

**Output:**
```markdown
✅ Resuming automated workflow: category-tree

### Checkpoint State
  Last checkpoint: Phase 3, Task 2
  Progress: 40% complete
  Time elapsed: 18.5s

### Completed Steps:
  ✅ Spec validation
  ✅ Implementation plan
  ✅ Task 1: Category model
  ✅ Task 2.1: Tests written
  ⏳ Task 2.2: Implementation (resuming)

### Resuming from Task 2.2...
  [continues implementation]
```

## Prerequisites

Before running `gido auto`:

1. **Valid Spec Required**
   ```bash
   .gido/specs/{feature}/requirements.md must exist
   Must follow EARS + RFC 2119 format
   ```

2. **Test Environment**
   ```bash
   Test framework configured
   Coverage tools available
   ```

3. **Git State**
   ```bash
   No uncommitted changes (recommended)
   Clean working tree
   ```

## Stopping Conditions

The workflow stops automatically if:

| Condition | Description | Action |
|-----------|-------------|--------|
| **Spec Validation Fails** | EARS format not followed | Fix spec |
| **Tests Fail** | Coverage < 80% or failing tests | Fix implementation |
| **Build Fails** | Compilation or type errors | Fix code |
| **Constitution Violation** | Features outside spec | Remove extra code |
| **Review Fails** | Critical issues found | Fix and resubmit |

## Quality Gates

Each phase must pass before proceeding:

### Phase 1: Spec Validation
- EARS format compliance
- RFC 2119 keyword usage
- No ambiguous requirements

### Phase 3: TDD Implementation
- All tests passing (100%)
- Code coverage ≥ 80%
- No compilation errors

### Phase 4: Verification
- All requirements implemented
- No extra features
- Constitution compliant

### Phase 5: Code Review
- No critical issues
- No security vulnerabilities
- Code quality acceptable

## Output Formats

### Success Output

```markdown
## 🎉 Automated Execution Complete

Feature: {feature}
Duration: {time}
Files: {count}
Tests: {assertions}
Coverage: {percentage}

Quality: ✅ All checks passed
Status: READY FOR PR
```

### Failure Output

```markdown
## ❌ Automated Execution Failed

Phase: {phase}
Reason: {reason}

Error Details:
{error_details}

Fix Required:
{fix_suggestions}

Resume with: gido auto {feature} --continue
```

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:validate` | Validate spec first |
| `/gido:plan` | Generate implementation plan |
| `/gido:amen` | Manual TDD implementation |
| `/gido:verify` | Verify implementation |
| `/gido:review` | Code review |

## Tips

- **Dry Run First**: Always use `--dry-run` to preview
- **Confirm Each Step**: Use `--confirm-each` for oversight
- **Check Git State**: Clean working tree recommended
- **Resume Capability**: Use `--continue` if interrupted
- **Review Output**: Check complete report for issues

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Spec not found" | Check `.gido/specs/{feature}/` exists |
| "Spec validation failed" | Fix EARS/RFC 2119 format |
| "Tests failing" | Check test environment, fix implementation |
| "Build failed" | Fix compilation errors |
| "Constitution violation" | Remove features outside spec |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Execution complete | Review output |
| 1 | Spec not found | Check feature name |
| 2 | Validation failed | Fix spec format |
| 3 | Implementation failed | Fix code |
| 4 | Verification failed | Check requirements |
| 5 | Review failed | Fix issues |
| 130 | User cancelled | None |

## Advanced Options

### Skip Code Review

```bash
gido auto feature --skip-review
```

Useful for quick iteration, but always review before committing.

### Continue on Error

```bash
gido auto feature --no-stop-on-error
```

Continues past non-critical errors (not recommended).

### Custom Test Threshold

```bash
gido auto feature --coverage-threshold 90
```

Require 90% coverage instead of default 80%.

## Integration Workflow

```bash
# 1. Create spec
/gido:spec category-tree

# 2. Validate spec
/gido:validate category-tree

# 3. Preview automation
gido auto category-tree --dry-run

# 4. Execute automation
gido auto category-tree

# 5. Review results
cat .gido/specs/category-tree/auto-report.md

# 6. Create PR
git checkout -b feature/category-tree
git add .
git commit -m "feat: category tree (gido auto)"
git push origin feature/category-tree
gh pr create --title "feat: Category Tree"
```

## Checkpoint Recovery

If execution is interrupted:

```bash
# View checkpoint state
gido auto category-tree --status

# Resume from checkpoint
gido auto category-tree --continue

# Reset and start over
gido auto category-tree --reset
```
