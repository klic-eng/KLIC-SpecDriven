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
  - gido:harness:verify
workflows:
  - name: "Compliance Workflow"
    steps:
      - gido:code:create
      - gido:check:compliance
      - gido:check:security
      - gido:harness:verify
---

# AI 기본법(K-LAW) 준수 검사

## Overview

Verify code complies with GIDO Constitution v3.0 (Chapter 9: Development Principles) and Korean AI Basic Law 2026 (Chapter 10: AI Ethics & Safety).

**Core principle**: Compliance before commit. Never merge non-compliant code.

## When to Use
- After implementing feature
- Before creating pull request
- In CI/CD pipeline as quality gate

> 📎 [Check Compliance (Reference)](references/check-compliance-reference.md)

## Steps

1. 대상 코드/스펙에서 K-LAW 규칙 위반 패턴 스캔 (PII, 딥페이크, 투명성)
2. 고영향 AI 여부 판단 (K-LAW_001~003)
3. PII 노출 위험 패턴 탐지 (K-LAW_024~029)
4. AI 생성 콘텐츠 표시 의무 확인 (K-LAW_004)
5. 결과 출력: 위반 항목 + 심각도 + 수정 방향

## Tips

- **Check Early**: Run compliance check during development
- **Use Strict Mode**: For CI/CD quality gates
- **PII Prevention**: Never input personal data to AI
- **Deepfake Care**: Synthetic content requires explicit labeling
- **Document Exceptions**: Why warnings were accepted

> 📎 [Troubleshooting](references/troubleshooting.md)


> 📎 [Exit Codes](references/exit-codes.md)
