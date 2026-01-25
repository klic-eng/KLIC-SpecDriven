---
description: "EARS + RFC 2119 형식으로 스펙(기도) 작성. [feature] [--tier TYPE]"
argument-hint: "<feature> [--tier mvp|core|product|rfp]"
disable-model-invocation: true
---

# /gido:spec - 스펙(기도) 작성

EARS + RFC 2119 형식으로 스펙(요구사항)을 작성합니다.

> **기도(祈禱)** = 스펙/요구사항 문서

## 개요

GIDO의 핵심 명령어입니다. 모든 구현은 스펙(기도)에서 시작합니다.

---

## 4단계 티어 시스템

```
🟢 MVP (4) ⊂ 🔵 Core (7) ⊂ 🟣 Product (9) ⊂ 🔴 RFP (12)
```

### 🟢 MVP (4개) - 최소 기능 검증

> 빠른 가설 검증, 해커톤, 프로토타입

| 코드 | 카테고리 | 핵심 질문 |
|------|----------|-----------|
| **G-SFR** | 기능 | 무엇을 하는가? |
| **G-DAR** | 데이터 | 무엇을 저장하는가? |
| **G-INR** | 인터페이스 | 어떻게 보이는가? |
| **G-COR** | 제약 | 제약조건은? |

```bash
/gido:spec login --tier mvp
```

### 🔵 Core (7개) - 핵심 제품 개발

> 스타트업 초기, 사이드프로젝트, PoC

| 코드 | 카테고리 | 핵심 질문 |
|------|----------|-----------|
| G-SFR | 기능 | 무엇을 하는가? |
| G-DAR | 데이터 | 무엇을 저장하는가? |
| G-INR | 인터페이스 | 어떻게 보이는가? |
| G-COR | 제약 | 제약조건은? |
| **G-PER** | 성능 | 얼마나 빠른가? |
| **G-SER** | 보안 | 어떻게 보호하는가? |
| **G-TER** | 테스트 | 어떻게 검증하는가? |

```bash
/gido:spec payment --tier core
```

### 🟣 Product (9개) - 상용 제품 출시

> B2B SaaS, 엔터프라이즈, 정식 런칭

| 코드 | 카테고리 | 핵심 질문 |
|------|----------|-----------|
| G-SFR | 기능 | 무엇을 하는가? |
| G-DAR | 데이터 | 무엇을 저장하는가? |
| G-INR | 인터페이스 | 어떻게 보이는가? |
| G-COR | 제약 | 제약조건은? |
| G-PER | 성능 | 얼마나 빠른가? |
| G-SER | 보안 | 어떻게 보호하는가? |
| G-TER | 테스트 | 어떻게 검증하는가? |
| **G-QUR** | 품질 | SLA/가용성은? |
| **G-STR** | 표준 | 어떤 표준 준수? |

```bash
/gido:spec analytics --tier product
```

### 🔴 RFP (12개) - 정부/공공기관

> 제안서, SI, 공공사업

| 코드 | 카테고리 | 핵심 질문 |
|------|----------|-----------|
| G-SFR | 기능 | 무엇을 하는가? |
| G-DAR | 데이터 | 무엇을 저장하는가? |
| G-INR | 인터페이스 | 어떻게 보이는가? |
| G-COR | 제약 | 제약조건은? |
| G-PER | 성능 | 얼마나 빠른가? |
| G-SER | 보안 | 어떻게 보호하는가? |
| G-TER | 테스트 | 어떻게 검증하는가? |
| G-QUR | 품질 | SLA/가용성은? |
| G-STR | 표준 | 어떤 표준 준수? |
| **G-ECR** | 시스템구성 | 인프라 요건은? |
| **G-PMR** | 프로젝트관리 | 일정/산출물은? |
| **G-PSR** | 프로젝트지원 | 교육/유지보수는? |

```bash
/gido:spec portal --tier rfp
```

---

## 요약 매트릭스

| 카테고리 | MVP | Core | Product | RFP |
|----------|:---:|:----:|:-------:|:---:|
| G-SFR 기능 | ✅ | ✅ | ✅ | ✅ |
| G-DAR 데이터 | ✅ | ✅ | ✅ | ✅ |
| G-INR 인터페이스 | ✅ | ✅ | ✅ | ✅ |
| G-COR 제약 | ✅ | ✅ | ✅ | ✅ |
| G-PER 성능 | | ✅ | ✅ | ✅ |
| G-SER 보안 | | ✅ | ✅ | ✅ |
| G-TER 테스트 | | ✅ | ✅ | ✅ |
| G-QUR 품질 | | | ✅ | ✅ |
| G-STR 표준 | | | ✅ | ✅ |
| G-ECR 시스템구성 | | | | ✅ |
| G-PMR 프로젝트관리 | | | | ✅ |
| G-PSR 프로젝트지원 | | | | ✅ |
| **총 카테고리** | **4** | **7** | **9** | **12** |

---

## EARS 형식 (Easy Approach to Requirements Syntax)

| 패턴 | 구문 | 용도 |
|------|------|------|
| **Ubiquitous** | `시스템은 {action}해야 한다.` | 보편적 요건 |
| **Event-driven** | `{trigger}할 때, 시스템은 {action}해야 한다.` | 이벤트 반응 |
| **State-driven** | `{state}인 동안, 시스템은 {action}해야 한다.` | 상태 기반 |
| **Optional** | `{feature}이 포함되는 경우, 시스템은 {action}해야 한다.` | 선택적 기능 |
| **Unwanted** | `{condition}이면, 시스템은 {action}해야 한다.` | 예외 처리 |

### RFC 2119 키워드

| 키워드 | 의미 | 예외 허용 | 가중치 |
|--------|------|----------|--------|
| **MUST / SHALL** | 필수 | 불가 | 100 |
| **MUST NOT** | 금지 | 불가 | 100 |
| **SHOULD** | 권장 | 사유 필요 | 75 |
| **MAY** | 선택 | 가능 | 50 |

### 요구사항 ID 형식

```
G-{CATEGORY}-{DOMAIN}-{SEQ}

예시:
- G-SFR-AUTH-001  (인증 기능)
- G-SER-AUTH-002  (인증 보안)
- G-PER-API-001   (API 성능)
```

---

## 실행 단계

### 1. 스펙 디렉토리 생성

```
.specs/{feature}/
├── requirements.md   # YAML 메타데이터 + EARS + RFC 2119
├── design.md         # 설계 문서 (선택)
└── tasks.md          # 구현 태스크 (자동 생성)
```

### 2. 요구사항 작성

1. 사용자에게 기능 목적/범위 질문
2. 티어에 맞는 카테고리로 요구사항 분류
3. EARS 형식으로 각 요구사항 정의
4. RFC 2119 키워드로 중요도 명시

### 3. 검증 가능성 확인

- 각 요구사항이 테스트 가능한지 확인
- 모호한 표현 제거 ("빠르게" → "100ms 이내")

---

## 스펙 템플릿 (requirements.md)

```markdown
---
spec_id: "{feature-name}"
version: "1.0.0"
title: "{기능명}"
tier: "core"  # mvp | core | product | rfp
status: draft
priority: high
created_at: "{DATE}"
owner: "{담당자}"
---

# {기능명} - 요구사항 명세서

## 1. 개요

### 1.1 배경
{기능이 필요한 이유}

### 1.2 목표
- {목표 1}
- {목표 2}

---

## 2. 요구사항 상세

### 2.1. 기능 (G-SFR) ✅ MVP

**[G-SFR-{FEATURE}-001] {제목}**
- **WHEN** {조건},
- 시스템은 **MUST** {동작}해야 한다.

### 2.2. 데이터 (G-DAR) ✅ MVP

**[G-DAR-{FEATURE}-001] {제목}**
- 시스템은 **MUST** {데이터 저장/처리 요구사항}

### 2.3. 인터페이스 (G-INR) ✅ MVP

**[G-INR-{FEATURE}-001] {제목}**
- **WHILE** {상태},
- 시스템은 **MUST** {UI/UX 요구사항}을 제공해야 한다.

### 2.4. 제약 (G-COR) ✅ MVP

**[G-COR-{FEATURE}-001] {제목}**
- 시스템은 **MUST** {제약조건}을 준수해야 한다.
- 예: 기술적 제약, 일정 제약, 예산 제약, 법적 제약

### 2.5. 성능 (G-PER) 🔵 Core+

**[G-PER-{FEATURE}-001] {제목}**
- 시스템은 **MUST** {성능 기준}을 충족해야 한다.
- 조건: {부하 조건}

### 2.6. 보안 (G-SER) 🔵 Core+

**[G-SER-{FEATURE}-001] {제목}**
- **WHEN** {보안 관련 이벤트},
- 시스템은 **MUST** {보안 조치}를 수행해야 한다.

### 2.7. 테스트 (G-TER) 🔵 Core+

**[G-TER-{FEATURE}-001] {제목}**
- {테스트 대상}은 **MUST** {테스트 기준}을 충족해야 한다.

### 2.8. 품질 (G-QUR) 🟣 Product+

**[G-QUR-{FEATURE}-001] {제목}**
- 시스템은 **MUST** {품질 기준}을 보장해야 한다.

### 2.9. 표준 (G-STR) 🟣 Product+

**[G-STR-{FEATURE}-001] {제목}**
- 시스템은 **MUST** {표준 준수 요구사항}

### 2.10. 시스템구성 (G-ECR) 🔴 RFP

**[G-ECR-{FEATURE}-001] {제목}**
- 시스템은 **MUST** {인프라 요구사항}

### 2.11. 프로젝트관리 (G-PMR) 🔴 RFP

**[G-PMR-{FEATURE}-001] {제목}**
- {산출물/일정 요구사항}

### 2.12. 프로젝트지원 (G-PSR) 🔴 RFP

**[G-PSR-{FEATURE}-001] {제목}**
- 시스템은 **SHOULD** {지원 요구사항}

---

## 3. 수락 기준 (Acceptance Criteria)

- [ ] [G-SFR-{FEATURE}-001] {수락 조건}
- [ ] [G-SER-{FEATURE}-001] {수락 조건}

---

## 변경 이력

| 버전 | 날짜 | 변경 내용 | 작성자 |
|------|------|----------|--------|
| 1.0.0 | {DATE} | 초안 작성 | GIDO |
```

---

## 사용 예시

```bash
# MVP 스펙 (3개 카테고리)
/gido:spec login --tier mvp

# Core 스펙 (6개 카테고리) - 기본값
/gido:spec payment --tier core

# Product 스펙 (9개 카테고리)
/gido:spec analytics --tier product

# RFP 스펙 (12개 카테고리)
/gido:spec portal --tier rfp

# 21개 질문으로 상세 요구사항 도출
/gido:spec --21questions

# 기존 스펙 수정
/gido:spec media-gallery --edit
```

---

## 스키마 참조

- `schemas/requirement-categories.json` - 12-카테고리 + 티어 정의
- `schemas/spec-frontmatter.json` - YAML 프론트매터 검증
- `templates/spec-unified.md` - 상세 템플릿 가이드

## 다음 단계

스펙 작성 후:
1. `/gido:validate` - 스펙 검증
2. `/gido:plan` - 구현 계획 수립
3. `/gido:amen` - TDD 구현 시작
