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

## 개요

EARS (Easy Approach to Requirements Syntax) + RFC 2119 형식의 새 스펙을 생성합니다.

## 사용 시점

**사용:**
- 새 기능 요구사항 작성 시작
- 프로젝트 초기 스펙 구조 생성
- 템플릿 기반 스펙 작성

**사용하지 않음:**
- 기존 스펙 수정 (use `/gido:spec:edit`)
- 스펙 검증 (use `/gido:spec:validate`)

## CLI 명령어

```bash
gido spec new <name> [options]
```

## 인자

| 인자 | 타입 | 필수 | 설명 |
|------|------|------|------|
| `name` | string | Yes | 기능명 (kebab-case 권장) |

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|------|------|------|--------|
| `--template` | string | 템플릿 (api, ui, batch) | none |
| `--interactive` | flag | 인터랙티브 모드 | false |
| `--auto-classify` | flag | 작업 크기 자동 분류 | false |
| `--scan-path` | string | 스캔 경로 | src/ |

## 생성 파일 구조

```
.gido/specs/{name}/
├── requirements.md    # 요구사항 (EARS + RFC 2119)
├── architecture.md    # 아키텍처 설계
├── api.md            # API 명세 (선택)
├── tasks.md          # 작업 분해
└── progress.md       # 진행 상황
```

## 사용 예시

### 기본 스펙 생성

```bash
gido spec new user-auth
```

### 템플릿 사용

```bash
gido spec new payment-api --template api
gido spec new dashboard-ui --template ui
gido spec new data-sync --template batch
```

### 인터랙티브 모드

```bash
gido spec new complex-feature --interactive
```

단계별 질문:
1. 기능 개요
2. 비즈니스 목표
3. 사용자 스토리
4. 기능 요구사항
5. 비기능 요구사항
6. 제약사항

### 자동 분류

```bash
gido spec new refactor-module --auto-classify --scan-path src/module/
```

## 헌법 준수

| 규칙 | 심각도 | 설명 |
|------|--------|------|
| **K-SPEC-002** | HIGH | EARS + RFC 2119 표기법 사용 |
| **K-SPEC-004** | CRITICAL | G-COR-CONST 카테고리 포함 |

## 관련 명령어

| 명령어 | 목적 |
|--------|------|
| `/gido:spec:edit` | 스펙 편집 |
| `/gido:spec:validate` | 스펙 검증 |
| `/gido:check:spec` | 스펙 품질 검사 |
| `/gido:code:create` | 코드 생성 |
