---
name: gido:spec:new
description: 새 스펙 생성 (EARS + RFC 2119)
cli_command: gido spec new <name>
category: spec
arguments:
  - name: name
    description: 기능명 (예: user-auth, post-editor)
    required: true
    type: string
  - name: --template
    description: 템플릿 사용 (api, ui, batch)
    required: false
    type: string
  - name: --interactive
    description: 단계별 인터랙티브 모드
    required: false
    type: boolean
  - name: --auto-classify
    description: 프로젝트 스캔으로 작업 크기 자동 분류
    required: false
    type: boolean
  - name: --scan-path
    description: 자동 분류 대상 경로 (기본: src/)
    required: false
    type: string
examples:
  - command: gido spec new user-auth
    description: Create new user authentication spec
  - command: gido spec new payment-api --template api
    description: Create spec from API template
  - command: gido spec new dashboard --interactive
    description: Create spec with interactive prompts
related:
  - gido:spec:edit
  - gido:spec:validate
  - gido:check:spec
workflows:
  - name: "Spec Creation Workflow"
    steps:
      - gido:spec:new
      - gido:spec:edit
      - gido:spec:validate
---

# /gido:spec:new - 새 스펙 생성

> 📎 [Reference](references/spec-new-reference.md)
