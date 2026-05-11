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

# 스펙 내보내기


## 개요

스펙을 다양한 형식으로 내보냅니다.

## Steps
1. 대상 스펙 로드 (`--all` 시 전체 스펙)
2. 형식 변환:
   - `markdown` (기본): 그대로 출력
   - `json`: 메타데이터 + 요구사항 배열로 변환
   - `html`: 마크다운 → HTML 변환
3. `--output` 지정 시 파일 저장, 없으면 stdout 출력
4. 완료: "N개 스펙 내보내기 완료 → <경로>" 출력

## 인자

| 인자 | 타입 | 필수 | 설명 |
|------|------|------|------|
| `name` | string | No | 스펙명 (없으면 전체) |


> 📎 [Reference](references/spec-export-reference.md)
