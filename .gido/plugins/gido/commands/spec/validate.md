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

> 📎 [Reference](references/spec-validate-reference.md)
