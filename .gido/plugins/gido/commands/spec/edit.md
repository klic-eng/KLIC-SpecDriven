---
name: gido:spec:edit
description: 스펙 편집 (문서 수정)
cli_command: gido spec edit <name>
category: spec
arguments:
  - name: name
    description: 기능명
    required: true
    type: string
  - name: --file
    description: 편집할 문서 (기본: requirements)
    required: false
    type: string
  - name: --editor
    description: 사용할 에디터 (vi, nano, code, auto)
    required: false
    type: string
  - name: --validate
    description: 편집 후 자동 검증
    required: false
    type: boolean
examples:
  - command: gido spec edit user-auth
    description: Edit requirements.md
  - command: gido spec edit user-auth --file architecture
    description: Edit architecture.md
  - command: gido spec edit user-auth --editor code --validate
    description: Edit in VS Code and validate
related:
  - gido:spec:new
  - gido:spec:validate
workflows:
  - name: "Spec Edit Workflow"
    steps:
      - gido:spec:edit
      - gido:spec:validate
---

# /gido:spec:edit - 스펙 편집


## 개요

기존 스펙 문서를 편집합니다.

## 인자

| 인자 | 타입 | 필수 | 설명 |
|------|------|------|------|
| `name` | string | Yes | 기능명 |


> 📎 [Reference](references/spec-edit-reference.md)
