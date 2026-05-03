---
name: gido:spec:list
description: 스펙 목록 조회
cli_command: gido spec list
category: spec
arguments:
  - name: --verbose
    description: 상세 정보 표시
    required: false
    type: boolean
  - name: --filter
    description: 필터 키워드 (스펙명 검색)
    required: false
    type: string
examples:
  - command: gido spec list
    description: List all specs
  - command: gido spec list --verbose
    description: List with detailed info
  - command: gido spec list --filter auth
    description: Filter specs containing 'auth'
related:
  - gido:spec:new
  - gido:spec:status
  - gido:project:status
workflows:
  - name: "Spec Overview Workflow"
    steps:
      - gido:spec:list
      - gido:spec:status
---

# /gido:spec:list - 스펙 목록 조회


## 개요

`.gido/specs/` 디렉토리의 모든 스펙 목록을 조회합니다.


> 📎 [Reference](references/spec-list-reference.md)
