---
name: gido:spec:export
description: 스펙 내보내기
cli_command: gido spec export [name]
category: spec
arguments:
  - name: name
    description: 내보낼 스펙 (없으면 전체)
    required: false
    type: string
  - name: --format
    description: 출력 형식 (json, markdown, html, csv)
    required: false
    type: string
  - name: --output
    description: 출력 파일
    required: false
    type: string
examples:
  - command: gido spec export user-auth
    description: Export spec as markdown
  - command: gido spec export user-auth --format json
    description: Export as JSON
  - command: gido spec export --format html --output specs.html
    description: Export all specs to HTML
related:
  - gido:spec:list
  - gido:util:export
workflows:
  - name: "Spec Export Workflow"
    steps:
      - gido:spec:export
---

# /gido:spec:export - 스펙 내보내기


## 개요

스펙을 다양한 형식으로 내보냅니다.

## 인자

| 인자 | 타입 | 필수 | 설명 |
|------|------|------|------|
| `name` | string | No | 스펙명 (없으면 전체) |


> 📎 [Reference](references/spec-export-reference.md)
