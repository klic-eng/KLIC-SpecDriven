# GIDO 슬래시 커맨드

Claude Code에서 사용하는 GIDO 슬래시 커맨드 가이드입니다.

## 개요

```
기도(祈禱) = 스펙 작성      →  아멘 = 코드 생성
기도북(Prayer Book) = 스펙 대시보드
```

## 커맨드 목록

### 핵심 워크플로우

| 커맨드 | 설명 |
|--------|------|
| [`/gido:start`](start.md) | 통합 진입점 |
| [`/gido:spec`](spec.md) | EARS + RFC 2119 스펙(기도) 작성 |
| [`/gido:spec-check`](spec-check.md) | 체크리스트 기반 반복 검토 스펙 작성 |
| [`/gido:plan`](plan.md) | 티어 기반 구현 계획 (MVP→Core→Product→RFP) |
| [`/gido:amen`](amen.md) | 스펙을 코드로 변환 (TDD) |
| [`/gido:validate`](validate.md) | 스펙 준수 검증 |
| [`/gido:reverse`](reverse.md) | 레거시 코드 → 스펙 역공학 |

### 초보자용 PDCA (Chobo)

| 커맨드 | 설명 |
|--------|------|
| [`/gido:chobo new`](chobo/new.md) | 새 Chobo 스펙 생성 (5파일 PDCA) |
| [`/gido:chobo guide`](chobo/guide.md) | PDCA 단계별 가이드 |
| [`/gido:chobo next`](chobo/next.md) | 다음 PDCA 단계 안내 |
| [`/gido:chobo status`](chobo/status.md) | Chobo 스펙 상태 확인 |
| [`/gido:chobo list`](chobo/list.md) | Chobo 스펙 목록 |
| [`/gido:chobo validate`](chobo/validate.md) | Chobo 스펙 유효성 검증 |
| [`/gido:chobo convert`](chobo/convert.md) | Chobo → GIDO 스펙 변환 |
| [`/gido:chobo archive`](chobo/archive.md) | 완료된 스펙 아카이브 |

### 개발 도구

| 커맨드 | 설명 |
|--------|------|
| [`/gido:flow`](flow.md) | 병렬 에이전트 오케스트레이션 |
| [`/gido:tdd`](tdd.md) | TDD 사이클 (RED→GREEN→REFACTOR) |
| [`/gido:implement`](implement.md) | 태스크별 순차 구현 |
| [`/gido:review`](review.md) | 코드 리뷰 |
| [`/gido:verify`](verify.md) | 최종 검증 및 테스트 |

### 문제 해결

| 커맨드 | 설명 |
|--------|------|
| [`/gido:fix`](fix.md) | 빌드/타입/런타임 오류 수정 |
| [`/gido:debug`](debug.md) | 체계적 디버깅 |
| [`/gido:brainstorm`](brainstorm.md) | 아이디어 탐색 및 설계 |

### 유틸리티

| 커맨드 | 설명 |
|--------|------|
| [`/gido:progress`](progress.md) | 기도북 - 진행 상황 대시보드 |
| [`/gido:auto`](auto.md) | 자동화 워크플로우 |
| [`/gido:help`](help.md) | 도움말 및 가이드 |

## 표준 워크플로우

### 신규 기능 개발

```mermaid
graph LR
    A["/gido:start"] --> B["/gido:spec"]
    B --> C["/gido:plan"]
    C --> D["/gido:amen"]
    D --> E["/gido:review"]
    E --> F["/gido:verify"]
```

### 병렬 에이전트 워크플로우

```bash
# 기능 개발 (병렬 에이전트)
/gido:flow feature "결제 시스템 추가"

# 버그 수정 (병렬 에이전트)
/gido:flow bugfix "로그인 실패"

# 보안 검토 (병렬 에이전트)
/gido:flow security "인증 모듈"
```

```
planner → [tdd ║ security] → review
              ↑ 병렬 실행
```

### 버그 수정

```bash
/gido:debug    # 문제 분석
/gido:fix      # 수정
/gido:verify   # 검증
```

### 레거시 역공학

```bash
/gido:reverse scan src/      # 코드 → 스펙 생성
/gido:reverse review         # 생성된 스펙 리뷰
/gido:reverse approve        # 승인
/gido:reverse finalize       # 최종 확정
```

### 초보자용 PDCA (비개발자/PM/기획자)

```bash
/gido:chobo new 프로젝트명     # Plan: 기획서 생성
/gido:chobo next 프로젝트명    # 다음 단계로 진행
```

```
Plan (기획) → Design (설계) → Check (검증) → Act (완료)
     ↓            ↓             ↓            ↓
requirements.md  design.md  acceptance.md  report.md
                    └── tasks.md ──┘
```

## EARS + RFC 2119 표기법

```markdown
WHEN [조건/이벤트] THE SYSTEM SHALL/MUST/SHOULD/MAY [동작]
```

| 키워드 | 의미 | 예외 허용 |
|--------|------|----------|
| MUST/SHALL | 절대 필수 | 불가 |
| SHOULD | 강력 권장 | 사유 필요 |
| MAY | 선택 사항 | 가능 |

## 티어 시스템

| 아이콘 | 티어 | 의미 |
|--------|------|------|
| 🟢 | MVP | 최소 기능, 필수 구현 |
| 🔵 | Core | 핵심 기능, 1차 출시 |
| 🟡 | Product | 제품 기능, 차후 추가 |
| 🔴 | RFP | 제안서 수준, 미래 계획 |

## Constitution 규칙

| 규칙 | 설명 |
|------|------|
| **K-TDD-001** | 프로덕션 코드 전에 실패하는 테스트 작성 |
| **K-TDD-002** | 테스트 없이 머지 금지 |
| **K-SPEC-001** | 스펙에 없는 기능 구현 금지 |
| **K-SEC-001** | 하드코딩된 시크릿 금지 |
