---
name: gido:spec:status
description: 스펙 상태 확인
cli_command: gido spec status <name>
category: spec
arguments:
  - name: name
    description: 기능명
    required: true
    type: string
examples:
  - command: gido spec status user-auth
    description: Check spec status
related:
  - gido:spec:list
  - gido:project:status
  - gido:analyze:sync
workflows:
  - name: "Spec Status Workflow"
    steps:
      - gido:spec:status
      - gido:analyze:sync
---

# /gido:spec:status - 스펙 상태 확인

## 개요

특정 스펙의 상세 상태를 확인합니다.

## CLI 명령어

```bash
gido spec status <name>
```

## 인자

| 인자 | 타입 | 필수 | 설명 |
|------|------|------|------|
| `name` | string | Yes | 기능명 |

## 사용 예시

```bash
gido spec status user-auth
```

## 출력 예시

```markdown
## user-auth 상태

### 기본 정보
- 티어: MVP
- 상태: approved
- 버전: 1.0.0
- 생성일: 2026-04-01
- 수정일: 2026-04-05

### 요구사항 현황
- 전체: 12개
- MUST: 9개
- SHOULD: 3개
- EARS 패턴 준수: 100%

### 구현 현황
- 구현됨: 8개 (67%)
- 진행 중: 2개 (17%)
- 미시작: 2개 (17%)

### 테스트 커버리지
- 단위 테스트: 85%
- 통합 테스트: 72%
- E2E 테스트: 60%

### 헌법 준수
- K-TDD-001: ✅
- K-SPEC-001: ✅
- K-SEC-001: ✅
```

## 관련 명령어

| 명령어 | 목적 |
|--------|------|
| `/gido:spec:list` | 스펙 목록 |
| `/gido:project:status` | 프로젝트 상태 |
| `/gido:analyze:sync` | 동기화 상태 |
