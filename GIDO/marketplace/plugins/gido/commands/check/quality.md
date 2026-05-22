---
name: gido:check:quality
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

# 코드 품질 분석 — 복잡도, 중복, 린트

## Overview

Analyze code quality against 10 rules covering complexity, security, maintainability, and best practices. Provides actionable improvement suggestions.

**Core principle**: Quality matters. Technical debt kills productivity.

## When to Use
- After implementing feature
- Before code review
- When complexity increases

> **check:quality vs check:gate 구분**: `gido:check:quality`는 개발 중 수동 실행용 (상세 출력, 인터랙티브). CI/CD 파이프라인 자동화에는 `gido:check:gate`를 사용한다.

> 📎 [Check Quality (Reference)](references/check-quality-reference.md)

## Steps

1. Scan target path against 10 rules at 4 severity levels (CRITICAL/HIGH/MEDIUM/LOW)
2. CRITICAL: hardcoded secrets, SQL injection | HIGH: nesting >4, functions >50 lines | MEDIUM: complexity >10, >5 params | LOW: TODO/FIXME, console.log
3. Report each violation: file, line, rule, severity, fix suggestion
4. CRITICAL/HIGH must be fixed before proceeding; use `/gido:code:fix` for LOW/MEDIUM
5. Track before/after metrics: complexity, nesting depth, function size, duplication %

## Tips

- **Check Early**: Run during development, not just before PR
- **Fix Critical First**: Prioritize CRITICAL and HIGH issues
- **Use Auto-Fix**: Run `/gido:code:fix` for LOW severity issues
- **Monitor Complexity**: High complexity = bug breeding ground
- **Refactor Incrementally**: Don't let technical debt accumulate

> 📎 [Troubleshooting](references/troubleshooting.md)


> 📎 [Exit Codes](references/exit-codes.md)
