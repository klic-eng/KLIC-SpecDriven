---
name: gido:check:gate
description: CI/CD 품질 게이트 통과 여부 검사
cli_command: gido check gate [options]
category: check
arguments:
  - name: --tier
    description: Target tier (mvp, core, product, all)
    required: false
    type: string
  - name: --block
    description: Fail-fast mode (block on any failure)
    required: false
    type: boolean
  - name: --coverage
    description: Minimum coverage threshold (default: 80)
    required: false
    type: number
  - name: --skip-tests
    description: Skip test execution (check coverage only)
    required: false
    type: boolean
examples:
  - command: gido check gate
    description: Run all quality gates
  - command: gido check gate --tier mvp --block
    description: MVP gate with fail-fast
  - command: gido check gate --coverage 90
    description: Require 90% coverage
related:
  - gido:check:quality
  - gido:check:compliance
  - gido:check:security
  - gido:verify
workflows:
  - name: "CI/CD Quality Gate"
    steps:
      - gido:check:gate
      - (pass) → Build & Deploy
      - (fail) → Block merge
---

# /gido:check:gate - CI/CD Quality Gate

## Overview

Execute CI/CD quality gates to ensure code meets all standards before merge. Provides pass/fail results for automated pipelines.

**Core principle**: No merge without passing all gates. Quality gates protect production.

## When to Use
- In CI/CD pipeline (pre-merge)
- Before creating pull request
- Automated quality enforcement

> 📎 [Check Gate (Reference)](references/check-gate-reference.md)

## Tips

- **Use --block**: For CI/CD, always use fail-fast mode
- **Start with MVP**: MVP tier is fastest, catches critical issues
- **Monitor Coverage**: Keep coverage above threshold
- **Fix Failures Fast**: Gate failures block progress
- **Custom Thresholds**: Adjust `--coverage` for project needs

> 📎 [Troubleshooting](references/troubleshooting.md)


> 📎 [Exit Codes](references/exit-codes.md)
