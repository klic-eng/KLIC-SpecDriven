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

# 스펙 편집 (문서 수정)

## 개요

기존 스펙 문서를 편집한다. 요구사항 추가/수정/삭제 후 자동 검증으로 형식 오류를 방지한다.

## 편집 가능한 문서

| `--file` 값 | 경로 | 설명 |
|------------|------|------|
| `requirements` (기본) | `requirements.md` | EARS + RFC 2119 요구사항 |
| `architecture` | `architecture.md` | 기술 설계 |
| `acceptance` | `acceptance.md` | 인수 기준 |
| `tasks` | `tasks.md` | 구현 태스크 목록 |

## 절차

1. `.gido/specs/<name>/<--file>.md` 열기
2. EARS 표기법 준수 여부 확인 후 편집
3. `--validate` 시: 편집 후 `gido:check:spec` 자동 실행
4. 요구사항 ID가 새로 추가되면 `gido:analyze:gap`으로 갭 재확인 권장

> 📎 [Reference](references/spec-edit-reference.md)
