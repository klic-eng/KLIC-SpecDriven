---
name: verify
description: 구현 검증
cli_command: gido verify [feature]
category: development
arguments:
  - name: feature
    description: Feature name to verify
    required: false
    type: string
  - name: --quick
    description: Quick verification (tests only)
    required: false
    type: boolean
  - name: --all
    description: Verify all features
    required: false
    type: boolean
examples:
  - command: gido verify user-auth
    description: Verify user-auth implementation
  - command: gido verify --quick
    description: Quick test-only verification
related:
  - gido:code:create
  - gido:code:review
  - gido:check:quality
  - gido:analyze:gap
workflows:
  - name: "Verification Workflow"
    steps:
      - gido:code:create
      - gido:code:review
      - gido:verify
---

# /gido:verify - Implementation Verification

## Overview

Verify that implementation is complete, tested, and ready for merge. Comprehensive check of spec compliance, test coverage, and quality standards.

**Core principle**: Don't merge without verification.

## When to Use
- Completing feature implementation
- Before creating pull request
- Final checks before merge

> 📎 [Verify (Reference)](references/verify-reference.md)

## Tips

- **Run Full Verification**: Don't skip checks for speed
- **Fix Issues Immediately**: Don't accumulate technical debt
- **Document Warnings**: Keep record of why warnings were accepted
- **Use in CI/CD**: Add `gido verify` to quality gate
- **Verify Before Commit**: Don't commit unverified code

> 📎 [Troubleshooting](references/troubleshooting.md)


> 📎 [Exit Codes](references/exit-codes.md)
