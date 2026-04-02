---
name: check:quality
description: 코드 품질 분석 — 복잡도, 중복, 린트
cli_command: gido check quality [path]
category: check
arguments:
  - name: path
    description: File or directory to check (default: .)
    required: false
    type: string
  - name: --max-complexity
    description: Maximum cyclomatic complexity threshold
    required: false
    type: number
  - name: --max-nesting
    description: Maximum nesting depth threshold
    required: false
    type: number
  - name: --max-function-size
    description: Maximum function size in lines
    required: false
    type: number
  - name: --severity
    description: Minimum severity to report (low, medium, high, critical)
    required: false
    type: string
  - name: --verbose
    description: Detailed output with line numbers
    required: false
    type: boolean
examples:
  - command: gido check quality
    description: Check entire project quality
  - command: gido check quality src/ --max-complexity 8
    description: Check src with stricter complexity limit
  - command: gido check quality . --severity high
    description: Report only high and critical issues
related:
  - gido:check:compliance
  - gido:check:security
  - gido:code:review
  - gido:code:fix
workflows:
  - name: "Quality Check Workflow"
    steps:
      - gido:code:create
      - gido:check:quality
      - gido:code:fix
      - gido:code:review
---

# /gido:check:quality - Code Quality Analysis

## Overview

Analyze code quality against 10 rules covering complexity, security, maintainability, and best practices. Provides actionable improvement suggestions.

**Core principle**: Quality matters. Technical debt kills productivity.

## Fact-First Rule

해석이나 리팩터링 제안보다 먼저 관측 사실을 제시한다.
코드 품질 평가는 감상이 아니라, 확인 가능한 징후와 규칙 위반을 기반으로 내려야 한다.

## When to Use

**Use when:**
- After implementing feature
- Before code review
- When complexity increases
- In CI/CD pipeline
- Refactoring legacy code

**Don't use when:**
- Just running tests (use test runner directly)
- Compliance focused only (use `/gido:check:compliance` instead)
- Security focused only (use `/gido:check:security` instead)

## Output Format

품질 검사 결과는 다음 순서를 따른다:

1. **Evidence** — 어떤 파일, 패턴, 규칙 위반, 또는 결과가 관측되었는지
2. **Rebuttal / Limits** — 이 판단이 과도할 수 있는 조건, 예외 가능성, 추가 확인 필요 사항
3. **Conclusion** — 최종 품질 판단과 권장 조치

## CLI Command

```bash
gido check quality [path] [options]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `path` | string | No | File or directory to check (default: current directory) |

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--max-complexity` | number | Maximum cyclomatic complexity | 10 |
| `--max-nesting` | number | Maximum nesting depth | 4 |
| `--max-function-size` | number | Maximum function size (lines) | 50 |
| `--severity` | string | Minimum severity (low, medium, high, critical) | low |
| `--verbose` | flag | Detailed output with line numbers | false |

## Quality Rules (10 Total)

### CRITICAL (Immediate Fix Required)

| Rule | Pattern | Fix |
|------|---------|-----|
| **Hardcoded Secrets** | `password = "xxx"`, `API_KEY = "sk-..."` | Use environment variables |
| **SQL Injection** | `format!("SELECT ... {}", input)` | Parameterized queries |
| **Command Injection** | `Command::new("sh").arg(format!(...))` | Input validation |
| **XSS Vulnerability** | `.innerHTML = userInput` | DOMPurify or escaping |

### HIGH (Quick Fix Recommended)

| Rule | Threshold | Fix |
|------|-----------|-----|
| **Deep Nesting** | > 4 levels | Early return, Guard clause |
| **Long Functions** | > 50 lines | Extract Method |
| **No Error Handling** | `unwrap()`, `expect()` | Proper error propagation |

### MEDIUM (Improvement Recommended)

| Rule | Threshold | Fix |
|------|-----------|-----|
| **High Complexity** | Cyclomatic > 10 | Split conditions, Strategy pattern |
| **Too Many Parameters** | > 5 parameters | Parameter Object |
| **Code Duplication** | DRY violations | Extract to function/module |

### LOW (Cleanup Recommended)

| Rule | Pattern | Fix |
|------|---------|-----|
| **TODO/FIXME** | `// TODO:`, `// FIXME:` | Create issue, remove comment |
| **console.log** | `console.log()`, `println!` | `/gido:code:fix` auto-removal |

## Usage Examples

### Full Project Check

```bash
gido check quality
```

**출력:**
```markdown
## 코드 품질 분석

### 요약
- 스캔된 파일: 42개
- 발견된 위반: 7건
  - 치명적: 1건
  - 높음: 2건
  - 중간: 1건
  - 낮음: 3건

### 위반 상세
| 파일 | 줄 | 규칙 | 심각도 | 메시지 |
|------|------|------|----------|---------|
| src/auth.rs | 15 | no-hardcoded-secrets | 치명적 | 하드코딩된 시크릿 감지됨 |
| src/db.rs | 42 | max-nesting-depth | 높음 | 중첩 깊이 6이 최대값 4 초과 |
| src/api.rs | 88 | long-function | 높음 | 함수 67줄이 50 초과 |
| src/utils.rs | 12 | high-complexity | 중간 | 복잡도 12이 10 초과 |
| src/main.rs | 5 | console-log | 낮음 | console.log 발견 |
| src/lib.rs | 23 | todo-comment | 낮음 | TODO 주석 발견 |

### 권장사항
1. src/auth.rs:15 - 환경변수로 변경: `std::env::var("AUTH_SECRET")`
2. src/db.rs:42 - Early Return 패턴 적용
3. src/api.rs:88 - Extract Method: 더 작은 함수로 분할
4. src/utils.rs:12 - 가드 절로 복잡도 감소
5. 낮은 심각도 자동 수정을 위해 `/gido:code:fix` 실행
```

### Specific Directory

```bash
gido check quality src/commands/
```

### Custom Thresholds

```bash
# Stricter complexity limit
gido check quality src/ --max-complexity 8

# Stricter nesting limit
gido check quality src/ --max-nesting 3

# Stricter function size
gido check quality src/ --max-function-size 40
```

### Filter by Severity

```bash
# Only high and critical issues
gido check quality . --severity high

# Only critical issues
gido check quality . --severity critical
```

### Verbose Output

```bash
gido check quality . --verbose
```

Shows detailed context with line numbers and code snippets.

## Cyclomatic Complexity

**Definition**: Number of linearly independent paths through source code.

| Complexity | Rating | Action |
|------------|--------|--------|
| 1-10 | Good | None |
| 11-20 | Moderate | Consider refactoring |
| 21-50 | High | Refactor recommended |
| 50+ | Very High | Refactor required |

**Calculation:**
```
Complexity = Number of decisions + 1

Each decision point adds 1:
- if/else
- case/switch/match
- for/while/loop
- catch
- &&, || (boolean operators)
- ?: (ternary)
```

**Example:**
```rust
// Complexity = 4 (3 decisions + 1)
fn calculate_discount(user: &User, amount: f64) -> f64 {
    if user.is_vip {                      // +1
        if amount > 100 {                 // +1
            return amount * 0.8;
        }
    } else if user.is_new {               // +1
        return amount * 0.9;
    }
    amount                                // +1 base
}
```

## Nesting Depth

**Definition**: Maximum level of nested blocks.

| Depth | Rating | Action |
|-------|--------|--------|
| 1-2 | Good | None |
| 3-4 | Acceptable | Monitor |
| 5+ | High | Refactor needed |

**Refactoring Pattern - Early Return:**

```rust
// BAD: Nesting depth 4
fn process(user: Option<User>) {
    if let Some(u) = user {
        if u.is_active {
            if u.has_permission {
                do_action();
            }
        }
    }
}

// GOOD: Nesting depth 1
fn process(user: Option<User>) {
    let user = match user {
        Some(u) if u.is_active => u,
        _ => return,
    };

    if !user.has_permission {
        return;
    }

    do_action();
}
```

## Function Size

| Lines | Rating | Action |
|-------|--------|--------|
| 1-25 | Good | None |
| 26-50 | Acceptable | Monitor |
| 51-100 | Large | Consider splitting |
| 100+ | Very Large | Refactor required |

**Refactoring Pattern - Extract Method:**

```rust
// BAD: 87 lines
fn process_order(order: Order) -> Result<Response> {
    // ... 87 lines of code
}

// GOOD: Split into smaller functions
fn process_order(order: Order) -> Result<Response> {
    validate_order(&order)?;
    let items = fetch_items(&order)?;
    let total = calculate_total(&items)?;
    create_payment(total)?;

    Ok(Response::success())
}

fn validate_order(order: &Order) -> Result<()> {
    // 12 lines
}

fn fetch_items(order: &Order) -> Result<Vec<Item>> {
    // 18 lines
}

fn calculate_total(items: &[Item]) -> Result<f64> {
    // 15 lines
}

fn create_payment(amount: f64) -> Result<()> {
    // 10 lines
}
```

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:check:compliance` | Constitution compliance |
| `/gido:check:security` | Security-focused check |
| `/gido:code:review` | Review code after quality check |
| `/gido:code:fix` | Auto-fix quality issues |

## Workflow Context

```mermaid
graph LR
    A["/gido:code:create"] --> B["/gido:check:quality"]
    B -->|PASS| C["/gido:code:review"]
    B -->|FAIL| D["/gido:code:fix"]
    D --> B
    C --> E["/gido:verify"]
```

## Tips

- **Check Early**: Run during development, not just before PR
- **Fix Critical First**: Prioritize CRITICAL and HIGH issues
- **Use Auto-Fix**: Run `/gido:code:fix` for LOW severity issues
- **Monitor Complexity**: High complexity = bug breeding ground
- **Refactor Incrementally**: Don't let technical debt accumulate

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Too many violations" | Start with CRITICAL only, work progressively |
| "Complexity always high" | Consider strategy pattern, state machine |
| "Can't reduce nesting" | Use early return, extract methods |
| "Function too long" | Split by responsibility |
| "False positive" | Adjust thresholds with --max-* options |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | No violations | All good |
| 1 | CRITICAL violations | Must fix |
| 2 | HIGH violations | Should fix |
| 3 | Path not found | Check path |
| 4 | Invalid threshold | Use valid numbers |

## Quality Metrics

### Before Fix

```markdown
## Quality Metrics
- Average complexity: 14.2 (Target: < 10)
- Max nesting depth: 6 (Target: < 4)
- Average function size: 67 (Target: < 50)
- Code duplication: 8%
```

### After Fix

```markdown
## Quality Metrics
- Average complexity: 7.8 ✅
- Max nesting depth: 3 ✅
- Average function size: 38 ✅
- Code duplication: 2%
```

## CI/CD Integration

```yaml
# .github/workflows/quality.yml
name: Code Quality Check
on: [pull_request]
jobs:
  quality:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - name: GIDO Quality Check
        run: |
          cargo install gido
          gido check quality . --severity high --strict
```

## Anti-Patterns to Avoid

| Anti-Pattern | Why Bad | Better Approach |
|--------------|---------|-----------------|
| God Function | 200+ lines, impossible to test | Extract smaller functions |
| Arrow Code | Deep nesting, hard to read | Early return, guard clauses |
| Magic Numbers | `if x > 42` | Named constants |
| Copy-Paste | Duplication = bugs | Extract to function |
| Premature Optimization | Complex for no benefit | Keep it simple |
