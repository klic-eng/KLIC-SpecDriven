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

## 통합 요구사항 분류 체계

### 12-카테고리 매핑 (GIDO ↔ 정부RFP ↔ 국제표준)

| # | GIDO | RFP | 표준 | 카테고리명 | 설명 | 색상 |
|---|------|-----|------|------------|------|------|
| 1 | **G-SYS** | ECR | - | 시스템 장비구성 | H/W, S/W, 인프라 | #607D8B |
| 2 | **G-STD** | STR | - | 표준 요구사항 | 법령, 기술표준, 접근성 | #9E9E9E |
| 3 | **G-FUN** | SFR | ISO 25010 | 기능 요구사항 | 시스템 기능/동작 | #4CAF50 |
| 4 | **G-PER** | PER | ISO 25010 | 성능 요구사항 | 처리속도, 가용성 | #FF5722 |
| 5 | **G-INF** | SIR/INR | - | 인터페이스 요구사항 | UI/UX, 시스템 연계 | #00BCD4 |
| 6 | **G-DAT** | DAR | - | 데이터 요구사항 | DB 설계, 데이터 품질 | #9C27B0 |
| 7 | **G-TST** | TER | IEEE 829 | 테스트 요구사항 | 테스트 전략/기준 | #8BC34A |
| 8 | **G-SEC** | SER | ISO 27001 | 보안 요구사항 | 기밀성, 무결성, 접근통제 | #F44336 |
| 9 | **G-QUA** | QUR | ISO 25010 | 품질 요구사항 | 신뢰성, 유지보수성 | #FF9800 |
| 10 | **G-CON** | COR | - | 제약 요구사항 | 법적/기술적 제약 | #795548 |
| 11 | **G-MGT** | PMR | PMBOK | 프로젝트 관리 | 일정, 인력, 산출물 | #2196F3 |
| 12 | **G-SUP** | PSR | - | 프로젝트 지원 | 교육, 기술지원, 하자보수 | #3F51B5 |

### 요구사항 ID 형식

```
{PREFIX}-{DOMAIN}-{SEQ}

예시:
- G-FUN-AUTH-001    (GIDO 형식)
- SFR-AUTH-001      (정부RFP 형식)
```

## EARS 형식 (Easy Approach to Requirements Syntax)

| 패턴 | 구문 | 용도 |
|------|------|------|
| **Ubiquitous** | `The system {LEVEL} {action}.` | 보편적 요건 |
| **Event-driven** | `WHEN {trigger}, the system {LEVEL} {action}.` | 이벤트 반응 |
| **State-driven** | `WHILE {state}, the system {LEVEL} {action}.` | 상태 기반 |
| **Optional** | `WHERE {feature} is included, the system {LEVEL} {action}.` | 선택적 기능 |
| **Unwanted** | `IF {condition}, THEN the system {LEVEL} {action}.` | 예외 처리 |

### RFC 2119 키워드

| 키워드 | 의미 | 예외 허용 | 가중치 |
|--------|------|----------|--------|
| **MUST / SHALL** | 필수 | 불가 | 100 |
| **MUST NOT** | 금지 | 불가 | 100 |
| **SHOULD** | 권장 | 사유 필요 | 75 |
| **SHOULD NOT** | 비권장 | 사유 필요 | 75 |
| **MAY** | 선택 | 가능 | 50 |

## 실행 단계

### 1. 스펙 디렉토리 생성

```
.specs/{feature}/
├── requirements.md   # YAML 메타데이터 + EARS + RFC 2119 + G-* ID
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
---
spec_id: "{feature-name}"
version: "1.0.0"
title: "{기능명}"
title_en: "{Feature Name}"
status: draft
priority: high
phase: "1.0"
created_at: "{DATE}"
updated_at: "{DATE}"
target_date: "{TARGET_DATE}"
owner: "{담당자}"
team: "{팀명}"
dependencies:
  - spec_id: "{other-spec}"
    type: "requires"
related_files:
  - "src/{feature}/"
tags:
  - "{tag1}"
  - "{tag2}"
estimation:
  effort_days: 5
  complexity: medium
  risk_level: low
quality_gates:
  test_coverage: 80
  security_review: required
  performance_test: optional
---

# {기능명} - 요구사항 명세서

## 1. 용어 정의 (RFC 2119)

| 키워드 | 의미 | 설명 |
|--------|------|------|
| **MUST** | 필수 | 절대적으로 요구되는 사항 |
| **MUST NOT** | 금지 | 절대적으로 금지되는 사항 |
| **SHOULD** | 권장 | 특별한 사유 없이는 구현 권장 |
| **MAY** | 선택 | 선택적 구현 사항 |

---

## 2. 개요

### 2.1 배경

{기능이 필요한 이유}

### 2.2 목표

- {목표 1}
- {목표 2}

---

## 3. 요구사항 상세

### 3.1. 시스템/인프라 (G-SYS)

**[G-SYS-{FEATURE}-001] {제목}**
- 시스템은 **MUST** {요구사항}

### 3.2. 표준 (G-STD)

**[G-STD-{FEATURE}-001] {제목}**
- 시스템은 **MUST** {표준 준수 요구사항}

### 3.3. 기능 (G-FUN)

**[G-FUN-{FEATURE}-001] {제목}**
- **WHEN** {조건},
- 시스템은 **MUST** {동작}해야 한다.

### 3.4. 성능 (G-PER)

**[G-PER-{FEATURE}-001] {제목}**
- 시스템은 **MUST** {성능 기준}을 충족해야 한다.
- 조건: {부하 조건}

### 3.5. 인터페이스 (G-INF)

**[G-INF-{FEATURE}-001] {제목}**
- **WHILE** {상태},
- 시스템은 **MUST** {UI/UX 요구사항}을 제공해야 한다.

### 3.6. 데이터 (G-DAT)

**[G-DAT-{FEATURE}-001] {제목}**
- 시스템은 **MUST** {데이터 저장/처리 요구사항}

### 3.7. 테스트 (G-TST)

**[G-TST-{FEATURE}-001] {제목}**
- {테스트 대상}은 **MUST** {테스트 기준}을 충족해야 한다.

### 3.8. 보안 (G-SEC)

**[G-SEC-{FEATURE}-001] {제목}**
- **WHEN** {보안 관련 이벤트},
- 시스템은 **MUST** {보안 조치}를 수행해야 한다.

### 3.9. 품질 (G-QUA)

**[G-QUA-{FEATURE}-001] {제목}**
- 시스템은 **MUST** {품질 기준}을 보장해야 한다.

### 3.10. 제약 (G-CON) [선택]

**[G-CON-{FEATURE}-001] {제목}**
- 시스템은 **MUST** {법적/기술적 제약}을 준수해야 한다.

### 3.11. 프로젝트 관리 (G-MGT) [선택]

**[G-MGT-{FEATURE}-001] {제목}**
- {산출물/일정 요구사항}

### 3.12. 프로젝트 지원 (G-SUP) [선택]

**[G-SUP-{FEATURE}-001] {제목}**
- 시스템은 **SHOULD** {지원 요구사항}

---

## 4. 수락 기준 (Acceptance Criteria)

- [ ] [G-FUN-{FEATURE}-001] {수락 조건 1}
- [ ] [G-SEC-{FEATURE}-001] {수락 조건 2}
- [ ] [G-PER-{FEATURE}-001] {수락 조건 3}
- [ ] [G-TST-{FEATURE}-001] {수락 조건 4}

---

## 5. 출처 매핑 (Source Reference) [선택]

| 요구사항 ID | RFP 출처 | 페이지 |
|-------------|----------|--------|
| G-FUN-{FEATURE}-001 | [RFP-SFR-001] | p.15 |

---

## 변경 이력

| 버전 | 날짜 | 변경 내용 | 작성자 |
|------|------|----------|--------|
| 1.0.0 | {DATE} | 초안 작성 | GIDO |
```

## 태스크 템플릿 (tasks.md)

```markdown
---
spec_id: "{feature-name}"
total_tasks: {N}
related_requirements:
  - "G-FUN-*"
  - "G-SEC-*"
  - "G-DAT-*"
---

# {기능명} - 구현 태스크

## Phase 1: {단계명}

### T-001: {태스크명}
- [ ] {체크리스트 1}
- [ ] {체크리스트 2}

**관련 요구사항**: G-FUN-{FEATURE}-001, G-SEC-{FEATURE}-001

---

## Phase 2: {단계명}

### T-002: {태스크명}
- [ ] {체크리스트}

**관련 요구사항**: G-DAT-{FEATURE}-001

---

## 의존성

```mermaid
graph LR
    T-001 --> T-002 --> T-003
```
```

## 사용 예시

```bash
# 기본 스펙 작성
/gido:spec post-editor

# 21개 질문으로 상세 요구사항 도출
/gido:spec --21questions

# 템플릿 기반 스펙 작성
/gido:spec user-auth --template api

# 기존 스펙 수정
/gido:spec media-gallery --edit

# 정부 RFP 형식으로 작성
/gido:spec payment --template rfp
```

## 템플릿 종류

| 템플릿 | 포함 카테고리 | 용도 |
|--------|---------------|------|
| `minimal` | G-FUN, G-DAT | MVP/빠른 개발 |
| `api` | G-FUN, G-PER, G-SEC, G-DAT | API 개발 |
| `frontend` | G-FUN, G-INF, G-QUA | 프론트엔드 개발 |
| `full` | 전체 12개 | 엔터프라이즈/정부 |
| `rfp` | 전체 (RFP 코드 사용) | 정부/공공기관 |

## 워크플로우 위임

`.gido/preferences.toml`의 `[workflow]` 설정에 따라 동작합니다:

```toml
[workflow]
delegation = true  # false면 위임 전체 비활성화
gsd = false
superpowers = false
moai = false
```

## 스키마 참조

- `schemas/spec-frontmatter.json` - YAML 프론트매터 검증
- `schemas/requirement-categories.json` - 12-카테고리 정의
- `templates/spec-unified.md` - 상세 템플릿 가이드

## 다음 단계

스펙 작성 후:
1. `/gido:validate` - 스펙 검증
2. `/gido:plan` - 구현 계획 수립
3. `/gido:amen` - TDD 구현 시작
