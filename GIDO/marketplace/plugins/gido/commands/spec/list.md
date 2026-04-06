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

## CLI 명령어

```bash
gido spec list [options]
```

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|------|------|------|--------|
| `--verbose` | flag | 상세 정보 표시 | false |
| `--filter` | string | 키워드 필터 | none |

## 사용 예시

### 기본 목록

```bash
gido spec list
```

```markdown
## 스펙 목록 (5개)

| 스펙명 | 티어 | 상태 | 요구사항 |
|--------|------|------|----------|
| user-auth | MVP | approved | 12 |
| payment-api | Core | review | 18 |
| data-sync | Product | draft | 8 |
| notification | MVP | implemented | 6 |
| dashboard | Core | approved | 15 |
```

### 상세 정보

```bash
gido spec list --verbose
```

```markdown
## 스펙 상세 목록

### user-auth (MVP) ✅
- 상태: approved
- 요구사항: 12개 (MUST 9, SHOULD 3)
- 작업: 8개 (완료 5, 진행 2, 대기 1)
- 마지막 수정: 2026-04-05

### payment-api (Core) 🔄
- 상태: review
- 요구사항: 18개 (MUST 14, SHOULD 4)
- 작업: 12개 (완료 0, 진행 0, 대기 12)
- 마지막 수정: 2026-04-04
```

### 필터링

```bash
gido spec list --filter auth
```

```markdown
## 'auth' 검색 결과 (2개)

| 스펙명 | 티어 | 상태 |
|--------|------|------|
| user-auth | MVP | approved |
| auth-middleware | Core | draft |
```

## 관련 명령어

| 명령어 | 목적 |
|--------|------|
| `/gido:spec:status` | 특정 스펙 상태 |
| `/gido:project:status` | 프로젝트 전체 상태 |
