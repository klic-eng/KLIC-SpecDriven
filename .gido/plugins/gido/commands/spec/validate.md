---
name: gido:spec:validate
description: 스펙 검증 (EARS + RFC 2119)
cli_command: gido spec validate [name]
category: spec
arguments:
  - name: name
    description: 기능명 (없으면 전체 검증)
    required: false
    type: string
  - name: --strict
    description: 엄격 모드 (경고도 오류 처리)
    required: false
    type: boolean
examples:
  - command: gido spec validate
    description: Validate all specs
  - command: gido spec validate user-auth
    description: Validate specific spec
  - command: gido spec validate --strict
    description: Strict validation (warnings as errors)
related:
  - gido:spec:new
  - gido:check:spec
  - gido:check:compliance
workflows:
  - name: "Spec Validation Workflow"
    steps:
      - gido:spec:validate
      - gido:check:spec
      - gido:check:compliance
---

# /gido:spec:validate - 스펙 검증


## 개요

EARS + RFC 2119 형식 준수 여부를 검증합니다.

## 사용 시점

**사용:**
- 스펙 작성 후 품질 확인
- 코드 생성 전 스펙 검증
- CI/CD 파이프라인 통합

**사용하지 않음:**
- 스펙 생성 (use `/gido:spec:new`)
- 코드 품질 검사 (use `/gido:check:quality`)

## 인자

| 인자 | 타입 | 필수 | 설명 |
|------|------|------|------|
| `name` | string | No | 기능명 (없으면 전체) |


> 📎 [Reference](references/spec-validate-reference.md)
