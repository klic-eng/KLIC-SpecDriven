---
name: gido:check:spec
description: EARS + RFC 2119 스펙 문법 검증
cli_command: gido check spec [name]
category: check
arguments:
  - name: name
    description: Spec name to validate
    required: false
    type: string
  - name: --strict
    description: Treat warnings as errors
    required: false
    type: boolean
  - name: --fix
    description: Auto-fix common issues
    required: false
    type: boolean
examples:
  - command: gido check spec user-auth
    description: Validate user-auth spec format
  - command: gido check spec --strict
    description: Validate all specs with strict mode
related:
  - gido:spec
  - gido:code:create
  - gido:harness:plan
workflows:
  - name: "Spec Validation Workflow"
    steps:
      - gido:spec
      - gido:check:spec
      - gido:harness:plan
      - gido:code:create
---

# EARS + RFC 2119 스펙 문법 검증

## Overview

Validate spec files for EARS + RFC 2119 format compliance, completeness, and clarity. Catches common issues before implementation.

**Core principle**: Fix spec issues before writing code.

## When to Use
- After writing or editing spec requirements
- Before starting implementation
- After modifying existing spec

> 📎 [Reference](references/check-spec-reference.md)

## Steps

1. 대상 스펙 파일 로드 (없으면 에러 출력)
2. EARS 문법 검사 — WHEN/IF/WHERE/WHILE/THE 키워드 구조 확인
3. RFC 2119 키워드 검사 — MUST/SHALL/SHOULD/MAY 표기 확인
4. 메타데이터 검사 — frontmatter (spec_id, version, tier, status) 완전성
5. G-COR-CONST 요구사항 존재 여부 확인 (K-SPEC-004)
6. 결과 출력: 항목별 PASS/FAIL + 수정 위치

## Tips

- **Validate Early**: Catch issues before implementation
- **Use Strict Mode**: In CI/CD for quality gates
- **Auto-Fix First**: Try `--fix` before manual editing
- **Check Tier**: Ensure at least one MVP (✅) requirement
- **Review Warnings**: HIGH issues should be addressed

> 📎 [Troubleshooting](references/troubleshooting.md)

> 📎 [Exit Codes](references/exit-codes.md)
