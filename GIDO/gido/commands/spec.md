---
description: "EARS + RFC 2119 형식으로 스펙(기도) 작성. [feature] [--21questions] [--template TYPE]"
argument-hint: "<feature> [--21questions] [--template TYPE]"
disable-model-invocation: true
---

# /gido:spec - 스펙(기도) 작성

EARS + RFC 2119 형식으로 스펙(요구사항)을 작성합니다.

> **기도(祈禱)** = 스펙/요구사항 문서

## 개요

GIDO의 핵심 명령어입니다. 모든 구현은 스펙(기도)에서 시작합니다.

## EARS 형식 (Easy Approach to Requirements Syntax)

```
WHEN [조건/이벤트] THE SYSTEM SHALL/MUST/SHOULD/MAY [동작]
```

### RFC 2119 키워드

| 키워드 | 의미 | 예외 허용 | 테스트 우선순위 |
|--------|------|----------|----------------|
| **MUST / SHALL** | 절대 필수 | 불가 | 최우선 |
| **SHOULD** | 강력 권장 | 사유 필요 | 높음 |
| **MAY** | 선택적 | 가능 | 낮음 |

## GIDO 요구사항 ID 체계 (G-*)

| 접두사 | 카테고리 | 색상 | 예시 |
|--------|----------|------|------|
| **G-FUN-** | 기능 요구사항 | 녹색 (#4CAF50) | G-FUN-AUTH-001 |
| **G-OPS-** | 운영/품질 요구사항 | 주황색 (#FF9800) | G-OPS-PERF-001 |
| **G-BIZ-** | 비즈니스 요구사항 | 파랑색 (#2196F3) | G-BIZ-BRAND-001 |
| **G-DAT-** | 데이터 요구사항 | 보라색 (#9C27B0) | G-DAT-STORE-001 |

## 실행 단계

### 1. 스펙 디렉토리 생성

```
.specs/{feature}/
├── requirements.md   # EARS + RFC 2119 + G-* ID
├── design.md         # 설계 문서 (선택)
└── tasks.md          # 구현 태스크 (자동 생성)
```

### 2. 요구사항 작성

1. 사용자에게 기능 목적/범위 질문
2. G-* ID 체계로 요구사항 분류
3. EARS 형식으로 각 요구사항 정의
4. RFC 2119 키워드로 중요도 명시

### 3. 검증 가능성 확인

- 각 요구사항이 테스트 가능한지 확인
- 모호한 표현 제거 ("빠르게" → "100ms 이내")

## 스펙 템플릿 (requirements.md)

```markdown
# {기능명} - 요구사항 명세서

## 메타데이터

| 항목 | 값 |
|------|-----|
| SPEC ID | {feature-id} |
| 버전 | 1.0.0 |
| 상태 | Planned |
| 우선순위 | High/Medium/Low |
| 생성일 | {DATE} |
| 관련 파일 | `src/...` |

---

## 1. 개요

### 1.1 배경

{기능이 필요한 이유}

### 1.2 목표

- {목표 1}
- {목표 2}

---

## 2. 기능 요구사항 (G-FUN-*)

### 2.1 {기능 그룹}

**G-FUN-{FEATURE}-001**: WHEN {조건}
THE SYSTEM SHALL {동작}해야 한다 (MUST)

**G-FUN-{FEATURE}-002**: WHEN {조건}
THE SYSTEM SHALL {동작}해야 한다 (MUST)

---

## 3. 운영/품질 요구사항 (G-OPS-*)

### 3.1 성능

**G-OPS-PERF-001**: THE SYSTEM SHALL {성능 기준}을 충족해야 한다 (SHOULD)

### 3.2 안정성

**G-OPS-STABLE-001**: THE SYSTEM SHALL {안정성 기준}을 충족해야 한다 (SHOULD)

---

## 4. 비즈니스 요구사항 (G-BIZ-*) [선택]

### 4.1 브랜딩

**G-BIZ-BRAND-001**: THE SYSTEM SHALL {브랜딩 요구사항} (MAY)

---

## 5. 데이터 요구사항 (G-DAT-*)

### 5.1 저장

**G-DAT-STORE-001**: THE SYSTEM SHALL {데이터 저장 요구사항}해야 한다 (MUST)

### 5.2 제약

**G-DAT-CONST-001**: {데이터 제약 조건} (MUST)

---

## 6. 수락 기준

- [ ] {인수 조건 1}
- [ ] {인수 조건 2}

---

## 변경 이력

| 버전 | 날짜 | 변경 내용 | 작성자 |
|------|------|----------|--------|
| 1.0.0 | {DATE} | 초안 작성 | GIDO |
```

## 태스크 템플릿 (tasks.md)

```markdown
# {기능명} - 구현 태스크

## 메타데이터

| 항목 | 값 |
|------|-----|
| SPEC ID | {feature-id} |
| 총 태스크 | {N}개 |
| 관련 요구사항 | G-FUN-*, G-OPS-*, G-DAT-* |

---

## Phase 1: {단계명}

### T-001: {태스크명}
- [ ] {체크리스트 1}
- [ ] {체크리스트 2}

**관련 요구사항**: G-FUN-{FEATURE}-001

---

## Phase 2: {단계명}

### T-002: {태스크명}
- [ ] {체크리스트}

**관련 요구사항**: G-DAT-STORE-001

---

## 의존성

```
T-001 ──▶ T-002 ──▶ T-003
```
```

## 사용 예시

```bash
# 기본 스펙 작성
/gido:spec post-editor

# 21개 질문으로 상세 요구사항 도출
/gido:spec --21questions

# 템플릿 기반 스펙 작성
/gido:spec category-tree --template api

# 기존 스펙 수정
/gido:spec media-gallery --edit
```

## 워크플로우 위임

`.gido/preferences.toml`의 `[workflow]` 설정에 따라 동작합니다:

```toml
[workflow]
delegation = true  # false면 위임 전체 비활성화
gsd = false
superpowers = false
moai = false
```

| 설정 | 동작 | 비활성화 시 |
|------|------|------------|
| `delegation = false` | 모든 위임 OFF | GIDO 기본 스펙 작성 |
| `gsd = true` | GSD discuss-phase 연계 | GIDO 기본 스펙 작성 |
| `superpowers = true` | SP write-plan 연계 | GIDO 기본 스펙 작성 |
| `moai = true` | MoAI SPEC 생성 연계 | GIDO 기본 스펙 작성 |

## 다음 단계

스펙 작성 후:
1. `/gido:validate` - 스펙 검증
2. `/gido:plan` - 구현 계획 수립
3. `/gido:amen` - TDD 구현 시작
