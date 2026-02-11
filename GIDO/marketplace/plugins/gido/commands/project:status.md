---
name: gido:project:status
description: 프로젝트 상태, 스펙, 구현 지표를 확인할 때 사용
cli_command: gido project status [options]
category: project
arguments:
  - name: --verbose
    description: 상세한 상태 정보
    required: false
    type: boolean
  - name: --format
    description: 출력 형식 (text, json, markdown)
    required: false
    type: string
examples:
  - command: gido project status
    description: 프로젝트 상태 표시
  - command: gido project status --verbose
    description: 상세한 상태 표시
related:
  - gido:progress
  - gido:util:list
workflows:
  - name: "상태 확인 워크플로우"
    steps:
      - gido:project:status
      - 지표 검토
      - 다음 단계 계획
---

# /gido:project:status - 프로젝트 상태

## 개요

스펙, 구현 진행률, 품질 지표, 최근 활동을 포함한 포괄적인 프로젝트 상태를 표시합니다.

**핵심 원칙**: 한 명령어 프로젝트 상태. 현재 위치를 파악하세요.

## 사용 시기

**다음 경우에 사용:**
- 작업 세션 시작
- 커밋 전 검토
- 상태 미팅
- 프로젝트 건강 상태 점검
- 스프린트 계획

**다음 경우에 사용하지 않음:**
- 상세 진행률 추적 (대신 `gido progress` 사용)
- 품질 평가 (대신 `gido quality` 사용)

## CLI 명령어

```bash
gido project status [options]
```

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|--------|------|-------------|---------|
| `--verbose` | flag | 상세한 상태 정보 | false |
| `--format` | string | 출력: text, json, markdown | text |
| `--tier` | string | 티어로 필터링 | 전체 |

## 상태 표시

### 기본 상태

```bash
gido project status
```

**출력:**
```markdown
## GIDO 프로젝트 상태

### 프로젝트: my-project
버전: 0.1.0
마지막 업데이트: 2026-02-09 14:30:00

### 스펙 개요
| 티어 | 스펙 | 요구사항 | 구현됨 | 진행률 |
|------|-------|--------------|-------------|----------|
| MVP | 3 | 28 | 28 | 100% ✅ |
| Core | 2 | 45 | 12 | 27% 🔄 |
| Product | 2 | 22 | 0 | 0% ⏳ |
| **전체** | **7** | **95** | **40** | **42%** |

### 구현 상태
- **완료**: 2 스펙 (user-auth, database)
- **진행 중**: 1 스펙 (api-core)
- **대기 중**: 4 스펙 (payment, admin-panel, notifications, analytics)

### 품질 지표
- **테스트 커버리지**: 79%
- **스펙 준수**: 100%
- **TRUST+ 5 점수**: 82/100
- **헌법 위반**: 0

### 최근 활동
- ✅ user-auth: 완료됨 (2026-02-08)
- 🔄 api-core: 작업 3.2 진행 중 (2026-02-09)
- 📝 payment: 스펙 생성됨 (2026-02-07)

### 건강 상태: 🟢 양호
```

### 상세 상태

```bash
gido project status --verbose
```

다음의 상세 분해 포함:
- 상태별 모든 스펙
- 카테고리별 요구사항
- 스펙별 테스트 커버리지
- 최근 커밋
- 차단 요소 및 문제

## 상태 카테고리

### 스펙 상태

| 상태 | 아이콘 | 설명 |
|--------|------|-------------|
| 초안 | 📝 | 스펙 작성됨, 승인되지 않음 |
| 검토 | 👀 | 검토 중 |
| 승인됨 | ✅ | 구현 승인됨 |
| 구현됨 | ✅ | 완전히 구현되고 테스트됨 |

### 티어 상태

| 티어 | 아이콘 | 상태 | 동작 |
|------|------|--------|--------|
| MVP | ✅ | 100% 완료 | Core 시작 |
| Core | 🔵 | 27% 완료 | Core 계속 |
| Product | 🟡 | 0% 완료 | 먼저 Core 완료 |
| RFP | 🔴 | 시작되지 않음 | 나중에 |

## 건강 지표

| 건강 | 기준 |
|--------|----------|
| 🟢 양호 | MVP 완료, 품질 > 70, 차단 요소 없음 |
| 🟡 보통 | MVP 진행 중, 품질 > 50, 사소한 차단 요소 |
| 🔴 나쁨 | MVP 미완료, 품질 < 50, 치명적 차단 요소 |

## 사용 예시

### 빠른 상태 확인

```bash
gido project status
```

빠른 건강 상태 점검.

### MVP 상태

```bash
gido project status --tier mvp
```

MVP 티어만 표시.

### JSON 내보내기

```bash
gido project status --format json
```

다른 도구와 통합용.

### 마크다운 보고서

```bash
gido project status --format markdown --output STATUS.md
```

상태 문서 생성.

## 관련 명령어

| 명령어 | 목적 |
|---------|---------|
| `/gido:progress` | 상세 진행률 추적 |
| `/gido:util:list` | 스펙 및 리소스 나열 |
| `/gido:quality` | 품질 평가 |

## 팁

- **매일 실행**: 작업 시작 전 빠른 확인
- **트렌드 검토**: 시간 경과에 따른 진행률 추적
- **건강 확인**: 🔴 상태를 즉시 처리
- **보고서 내보내기**: 문서화용 사용
- **상세용 자세히**: 필요시 전체 분해 확인

## 문제 해결

| 문제 | 해결책 |
|-------|----------|
| "프로젝트를 찾을 수 없음" | 먼저 `gido init` 실행 |
| "상태 오래됨" | `gido analyze sync` 실행 |
| "지표 누락" | 테스트 및 품질 검사 실행 |

## 종료 코드

| 코드 | 의미 |
|------|---------|
| 0 | 상태 표시됨 |
| 1 | 프로젝트 초기화되지 않음 |
| 2 | 데이터 읽기 오류 |
