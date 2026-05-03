---
name: gido:check:compliance
description: AI 기본법(K-LAW) 준수 검사
cli_command: gido check compliance <action> [path]
category: check
arguments:
  - name: action
    description: Action to perform (check, pii, deepfake, scan, project, report, constitution)
    required: false
    type: string
  - name: path
    description: File or directory to check
    required: false
    type: string
  - name: --chapter9
    description: Check Chapter 9 GIDO development principles only
    required: false
    type: boolean
  - name: --chapter10
    description: Check Chapter 10 Korean AI Basic Law only
    required: false
    type: boolean
  - name: --strict
    description: Strict mode (warnings as errors)
    required: false
    type: boolean
  - name: --verbose
    description: Detailed output
    required: false
    type: boolean
examples:
  - command: gido check compliance project
    description: Check entire project compliance
  - command: gido check compliance pii src/user/
    description: PII scan on user directory
  - command: gido check compliance constitution . --strict
    description: Full constitution check in strict mode
related:
  - gido:check:quality
  - gido:check:security
  - gido:verify
workflows:
  - name: "Compliance Workflow"
    steps:
      - gido:code:create
      - gido:check:compliance
      - gido:check:security
      - gido:verify
---

# /gido:check:compliance - Constitution Compliance Verification

## Overview

Verify code complies with GIDO Constitution v3.0 (Chapter 9: Development Principles) and Korean AI Basic Law 2026 (Chapter 10: AI Ethics & Safety).

**Core principle**: Compliance before commit. Never merge non-compliant code.

## When to Use
- After implementing feature
- Before creating pull request
- In CI/CD pipeline as quality gate

> 📎 [Check Compliance (Reference)](references/check-compliance-reference.md)

## Tips

- **Check Early**: Run compliance check during development
- **Use Strict Mode**: For CI/CD quality gates
- **PII Prevention**: Never input personal data to AI
- **Deepfake Care**: Synthetic content requires explicit labeling
- **Document Exceptions**: Why warnings were accepted

> 📎 [Troubleshooting](references/troubleshooting.md)


> 📎 [Exit Codes](references/exit-codes.md)
