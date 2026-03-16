---
name: index
description: >
  GIDO 슬래시 커맨드 전체 인덱스. CLI ↔ 스킬 매핑, 워크플로우, EARS/RFC 2119 표기법 참조.

  트리거:
  - "커맨드 목록", "스킬 목록", "뭐가 있어", "도움말"
  - "CLI 매핑", "슬래시 커맨드", "인덱스"
---

# GIDO 슬래시 커맨드 인덱스

Claude Code에서 사용하는 GIDO 슬래시 커맨드 전체 가이드.

## CLI ↔ 스킬 매핑

### 스펙 관리

| 스킬 | CLI 명령어 | 설명 |
|-----|----------|------|
| `/gido:spec` | `gido spec new` | EARS + RFC 2119 스펙 작성 |
| `/gido:check:spec` | `gido check spec` | 스펙 검증 |
| `/gido:validate` | `gido spec validate` | EARS 검증 |

### 코드 관리

| 스킬 | CLI 명령어 | 설명 |
|-----|----------|------|
| `/gido:code:create` | `gido code create` | 스펙 → 코드 TDD 생성 |
| `/gido:code:analyze` | `gido code analyze` | 코드 분석 |
| `/gido:code:review` | `gido code review` | 코드 리뷰 |
| `/gido:code:fix` | `gido code fix` | 코드 수정 |
| `/gido:tdd` | `gido tdd` | TDD 사이클 |

### 검사/검증

| 스킬 | CLI 명령어 | 설명 |
|-----|----------|------|
| `/gido:check:compliance` | `gido check compliance` | AI 기본법 준수 |
| `/gido:check:quality` | `gido check quality` | 코드 품질 검사 |
| `/gido:check:security` | `gido check security` | 보안 취약점 검사 |
| `/gido:check:gate` | `gido check gate` | CI/CD 품질 게이트 |
| `/gido:verify` | `gido verify` | 최종 검증 |

### 분석

| 스킬 | CLI 명령어 | 설명 |
|-----|----------|------|
| `/gido:analyze:gap` | `gido analyze gap` | 갭 분석 |
| `/gido:analyze:impact` | `gido analyze impact` | 영향 분석 |
| `/gido:analyze:sync` | `gido analyze sync` | 동기화 상태 |
| `/gido:analyze:diff` | `gido analyze diff` | 변경 비교 |
| `/gido:analyze:mapping` | `gido analyze mapping` | 매핑 조회 |
| `/gido:analyze:reverse` | `gido analyze reverse` | 코드 → 스펙 역공학 |

### 프로젝트 관리

| 스킬 | CLI 명령어 | 설명 |
|-----|----------|------|
| `/gido:project:init` | `gido project init` | 프로젝트 초기화 |
| `/gido:project:plan` | `gido project plan` | 티어별 구현 계획 |
| `/gido:project:implement` | `gido project implement` | 순차 구현 |
| `/gido:project:status` | `gido project status` | 상태 확인 |
| `/gido:project:workflow` | `gido project workflow` | 워크플로우 관리 |

### Sponte (자율 실험 루프)

| 스킬 | CLI 명령어 | 설명 |
|-----|----------|------|
| `/gido:sponte:setup` | `gido sponte setup --track <spec\|code>` | 셋업 |
| `/gido:sponte:run` | `gido sponte run --track <spec\|code>` | 실험 시작 |
| `/gido:sponte:strategy` | `gido sponte strategy --track <spec\|code>` | 전략 사이클 |
| `/gido:sponte:resume` | `gido sponte resume --track <spec\|code>` | 세션 이어받기 |
| `/gido:sponte:status` | `gido sponte status` | 양 트랙 요약 |
| `/gido:sponte:report` | `gido sponte report` | 보고서 |
| `/gido:sponte:query` | `gido sponte query --track <spec\|code>` | mem.md 쿼리 |

### MUSE (자기 개선 엔진)

| 스킬 | CLI 명령어 | 설명 |
|-----|----------|------|
| `/gido:muse:init` | `gido muse init` | 초기화 |
| `/gido:muse:analyze` | `gido muse analyze` | 패턴 분석 |
| `/gido:muse:suggest` | `gido muse suggest` | 제안 생성 |
| `/gido:muse:collect` | `gido muse collect` | 컨텍스트 수집 |
| `/gido:muse:evolve` | `gido muse evolve` | 진화 제안 |
| `/gido:muse:query` | `gido muse query` | 하이브리드 검색 |
| `/gido:muse:search` | `gido muse search` | BM25 키워드 검색 |
| `/gido:muse:vsearch` | `gido muse vsearch` | 벡터 검색 |
| `/gido:muse:stats` | `gido muse stats` | 통계 |
| `/gido:muse:status` | `gido muse status` | 상태 |
| `/gido:muse:error-db` | `gido muse error-db` | 에러 지식 베이스 |

### Hooks (이벤트 자동화)

| 스킬 | CLI 명령어 | 설명 |
|-----|----------|------|
| `/gido:hooks:list` | `gido hooks list` | 훅 목록 |
| `/gido:hooks:register` | `gido hooks register` | 훅 등록 |
| `/gido:hooks:run` | `gido hooks run` | 훅 실행 |
| `/gido:hooks:remove` | `gido hooks remove` | 훅 삭제 |

### 유틸리티

| 스킬 | CLI 명령어 | 설명 |
|-----|----------|------|
| `/gido:util:search` | `gido util search` | 스펙 검색 |
| `/gido:util:list` | `gido util list` | 목록 조회 |
| `/gido:util:export` | `gido util export` | 내보내기 |
| `/gido:tools:list` | `gido tools list` | 도구 목록 |

### 워크플로우 보조

| 스킬 | CLI 명령어 | 설명 |
|-----|----------|------|
| `/gido:auto` | - | 자동화 워크플로우 |
| `/gido:brainstorm` | - | 브레인스토밍 |
| `/gido:flow` | - | 에이전트 워크플로우 |
| `/gido:progress` | - | 기도북 대시보드 |
| `/gido:red-flags` | - | 합리화 감지 |
| `/gido:help` | - | 도움말 |
| `/gido:init` | - | 프로젝트 셋업 |
| `/gido:fix` | - | 디버깅/수정 |

## 표준 워크플로우

### 신규 기능 개발

```
/gido:project:init → /gido:spec → /gido:project:plan → /gido:code:create → /gido:code:review → /gido:verify
```

### 자율 실험 루프

```
/gido:sponte:setup → /gido:sponte:run → /gido:sponte:strategy → /gido:sponte:report
```

### 버그 수정

```
/gido:fix → /gido:code:fix → /gido:verify
```

## EARS + RFC 2119 표기법

```
WHEN [조건/이벤트] THE SYSTEM SHALL/MUST/SHOULD/MAY [동작]
```

| 키워드 | 의미 | 예외 허용 |
|--------|------|----------|
| MUST/SHALL | 절대 필수 | 불가 |
| SHOULD | 강력 권장 | 사유 필요 |
| MAY | 선택 사항 | 가능 |

## 티어 시스템

| 아이콘 | 티어 | 우선순위 |
|--------|------|----------|
| 🟢 | MVP | 1순위 (필수 구현) |
| 🔵 | Core | 2순위 (첫 릴리스) |
| 🟡 | Product | 3순위 (향후 릴리스) |
| 🔴 | RFP | 4순위 (향후 고려) |
