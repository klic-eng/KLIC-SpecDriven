---
name: gido:auto
description: Use when executing fully automated workflow from spec to implementation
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

**Output:**
```markdown
✅ Starting fully automated workflow: category-tree

## Phase 1: Spec Validation

### Reading spec
  File: .gido/specs/category-tree/requirements.md
  Requirements: 8
  Constraints: 3

### Validating EARS format
  ✅ WHEN patterns detected
  ✅ THE SYSTEM SHALL patterns detected
  ✅ RFC 2119 keywords used correctly

### Validation Result: ✅ PASS
  All requirements follow EARS format
  Ready for implementation

## Phase 2: Implementation Plan

### Generating plan
  Tasks identified: 5
  Estimated complexity: Medium
  Estimated time: 45 minutes

### Plan Summary
  1. Create category model (15min)
  2. Implement CRUD operations (20min)
  3. Add validation layer (10min)

### Plan Generated: ✅

## Phase 3: TDD Implementation

### Task 1: Create category model
  1.1 ✅ RED: Test written (3 assertions)
  1.2 ✅ GREEN: Implementation complete
  1.3 ✅ REFACTOR: Code optimized

### Task 2: Implement CRUD operations
  2.1 ✅ RED: Tests written (8 assertions)
  2.2 ✅ GREEN: Implementation complete
  2.3 ✅ REFACTOR: Code optimized

### Task 3: Add validation layer
  3.1 ✅ RED: Tests written (5 assertions)
  3.2 ✅ GREEN: Implementation complete
  3.3 ✅ REFACTOR: Code optimized

### Implementation Complete: ✅
  Files created: 6
  Tests written: 16 assertions
  Tests passing: 16/16 (100%)

## Phase 4: Verification

### Checking spec compliance
  ✅ All requirements implemented
  ✅ No extra features added
  ✅ Constitution compliant

### Checking test coverage
  Coverage: 87%
  Threshold: 80%
  Result: ✅ PASS

### Verification Result: ✅ PASS

## Phase 5: Code Review

### Reviewing implementation
  Code quality: Good
  Error handling: Comprehensive
  Documentation: Complete

### Checking constitution compliance
  ✅ K-TDD-001: Tests written first
  ✅ K-SPEC-001: Only spec features
  ✅ K-SEC-001: No security issues

### Review Result: ✅ APPROVED

## Phase 6: Complete Report

### Implementation Summary
  Feature: category-tree
  Status: ✅ COMPLETE
  Duration: 42.3s
  Files Created: 6
  Tests: 16 assertions
  Coverage: 87%

### Quality Metrics
  - All requirements implemented: ✅
  - Test coverage (87%): ✅
  - Constitution compliance: ✅
  - Code review: ✅

### Files Changed
  src/models/category.rs (created)
  src/models/category.test.rs (created)
  src/services/category_service.rs (created)
  src/handlers/category_handlers.rs (created)
  src/validators/category_validator.rs (created)
  docs/api/category.md (created)

### Next Steps
  ✅ Ready for PR
  ✅ Ready for integration
  ✅ All tests passing

### 🎉 Fully Automated Execution Complete!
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
