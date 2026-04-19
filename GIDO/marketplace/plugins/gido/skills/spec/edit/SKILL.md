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

## CLI 명령어

```bash
gido spec edit <name> [options]
```

## 인자

| 인자 | 타입 | 필수 | 설명 |
|------|------|------|------|
| `name` | string | Yes | 기능명 |

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|------|------|------|--------|
| `--file` | string | 편집할 문서 | requirements |
| `--editor` | string | 에디터 (vi, nano, code, auto) | auto |
| `--validate` | flag | 편집 후 검증 | false |

## 편집 가능한 문서

| 문서 | 설명 |
|------|------|
| `requirements` | 요구사항 (기본) |
| `architecture` | 아키텍처 설계 |
| `api` | API 명세 |
| `tasks` | 작업 분해 |
| `progress` | 진행 상황 |

## 사용 예시

### 기본 편집

```bash
gido spec edit user-auth
```

`requirements.md`를 기본 에디터로 엽니다.

### 특정 문서 편집

```bash
gido spec edit user-auth --file architecture
gido spec edit payment-api --file api
gido spec edit data-sync --file tasks
```

### 에디터 지정

```bash
gido spec edit user-auth --editor code  # VS Code
gido spec edit user-auth --editor vi    # Vim
gido spec edit user-auth --editor nano  # Nano
```

### 편집 후 검증

```bash
gido spec edit user-auth --validate
```

편집 완료 후 자동으로 `gido spec validate` 실행.

## 관련 명령어

| 명령어 | 목적 |
|--------|------|
| `/gido:spec:new` | 스펙 생성 |
| `/gido:spec:validate` | 스펙 검증 |
