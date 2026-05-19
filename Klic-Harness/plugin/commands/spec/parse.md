---
name: gido:spec:parse
description: 스펙 파싱 (마크다운 → JSON)
cli_command: gido spec parse [name]
category: spec
arguments:
  - name: name
    description: 특정 스펙만 파싱 (없으면 전체)
    required: false
    type: string
  - name: --output
    description: 출력 디렉토리 (기본: .gido/data)
    required: false
    type: string
examples:
  - command: gido spec parse
    description: Parse all specs
  - command: gido spec parse user-auth
    description: Parse specific spec
  - command: gido spec parse --output ./parsed
    description: Parse to custom directory
related:
  - gido:spec:validate
  - gido:analyze:mapping
workflows:
  - name: "Spec Parse Workflow"
    steps:
      - gido:spec:parse
      - gido:analyze:mapping
---

# /gido:spec:parse - 스펙 파싱


## 개요

마크다운 스펙을 JSON으로 파싱합니다.

## 인자

| 인자 | 타입 | 필수 | 설명 |
|------|------|------|------|
| `name` | string | No | 스펙명 (없으면 전체) |


> 📎 [Reference](references/spec-parse-reference.md)
