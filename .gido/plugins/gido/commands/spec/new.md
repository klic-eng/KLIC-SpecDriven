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

## 인터랙티브 모드 질문 항목

`--interactive` 또는 AI 대화 모드에서 **반드시** 다음 항목을 순차 질문한다:

### Phase 1: 도메인 & 스코프

| # | 질문 | 옵션 | 필수 |
|---|------|------|------|
| Q1 | 스펙 이름 (kebab-case) | 자유 입력 | Yes |
| Q2 | 도메인 영역 | IT/Software, 건설/인프라, 공공/행정, 금융, 제조, 의료 | Yes |
| Q3 | 대상 규모 | Small (<10인), Medium (10-100인), Enterprise (100인+) | Yes |
| Q4 | 스펙 개요 (한 줄) | 자유 입력 | Yes |
| Q5 | 핵심 기능 (복수 선택) | 도메인별 제공 | Yes |

### Phase 2: 아키텍처 결정

| # | 질문 | 옵션 | 필수 |
|---|------|------|------|
| Q6 | **아키텍처 스타일** | 모놀리식, MSA (마이크로서비스), 모듈러 모놀리식 | Yes |
| Q7 | **설계 방법론** | DDD (도메인 주도 설계), Clean Architecture, Layered, 기타 | Yes |
| Q8 | 백엔드 기술스택 | 아래 기술스택 참조 | Yes |
| Q9 | 프론트엔드 기술스택 | React, Vue, Svelte, SSR(Next/Nuxt), Native, 없음 | No |
| Q10 | 데이터베이스 | PostgreSQL, MySQL, Oracle, MongoDB, Redis, 다중 | Yes |

### Phase 3: 공공/규제 (조건부)

| # | 질문 | 조건 | 필수 |
|---|------|------|------|
| Q11 | **전자정부 프레임워크 v5 적용 여부** | Q2=공공/행정 또는 Q3=Enterprise | **반드시 질문** |
| Q12 | 관련 법규/규제 | 한국 AI 기본법, 개인정보보호법, 의료법 등 | 조건부 |
| Q13 | 내부망/외부망 분리 필요 | Q2=공공/행정 또는 Q3=Enterprise | 조건부 |

### Phase 4: 비기능 요구사항

| # | 질문 | 옵션 | 필수 |
|---|------|------|------|
| Q14 | 동시 사용자 예상 | <100, 100-1000, 1000+ | Yes |
| Q15 | 응답 시간 목표 | <500ms, <2s, <5s | No |
| Q16 | 가용성 목표 | 99%, 99.9%, 99.99% | No |

### 기술스택 옵션 (Q8)

| 카테고리 | 옵션 |
|----------|------|
| **공공 표준** | **전자정부 프레임워크 v5** (Spring Boot 3 + JDK 17) ⭐ 공공사업 필수 |
| Rust | Axum, Actix-web |
| Java | Spring Boot, Quarkus |
| Node.js | Express, NestJS, Fastify |
| Python | FastAPI, Django |
| Go | Gin, Echo |

> **중요**: 공공기관(공단, 국책기관, 지자체) 대상 프로젝트인 경우
> **전자정부 프레임워크 v5** 를 기본 기술스택으로 제안해야 한다.
> 단, 비공공 프로젝트는 제한 없음.

### 기본값 규칙

| 조건 | 기본 아키텍처 | 기본 기술스택 | 기본 DB |
|------|-------------|-------------|---------|
| 공공/Enterprise | MSA | 전자정부 프레임워크 v5 | PostgreSQL |
| IT/소규모 | 모놀리식 | Rust + Axum | PostgreSQL |
| 기타 | 모듈러 모놀리식 | 프로젝트 기존 스택 | PostgreSQL |

## 생성 파일 구조

```
.gido/specs/{name}/
├── requirements.md    # 요구사항 (EARS + RFC 2119 + TRUST+5 최적화)
├── design.md         # 아키텍처 설계 (TRUST+5 Unified 체크 대상)
├── tasks.md          # 작업 분해 (티어별 분류)
├── acceptance.md     # 인수 조건 (Gherkin + TDD) ← TRUST+5 Tested 체크 대상
├── progress.md       # 진행 상황
└── api.md            # API 명세 (선택)
```

> **TRUST+5 품질 점수 최적화**: `design.md`와 `acceptance.md`는
> TRUST+5 분석기의 Unified, Tested, Test-driven 차원에서 필수 파일입니다.
> 누락 시 품질 점수가 크게 하락하므로 반드시 생성합니다.

## 필수 파일 생성 검증 (CRITICAL)

**스펙 생성 완료 전 반드시 아래 체크리스트를 확인한다:**

```bash
# requirements.md 작성 후, 다음 4개 파일이 존재하는지 반드시 확인
ls .gido/specs/{name}/requirements.md
ls .gido/specs/{name}/design.md
ls .gido/specs/{name}/tasks.md
ls .gido/specs/{name}/acceptance.md
```

| 파일 | TRUST+5 영향 | 누락 시 점수 손실 |
|------|-------------|-----------------|
| `requirements.md` | 모든 차원 | -100 (전체) |
| `design.md` | Unified (-20), Traceability | -40~50 |
| `acceptance.md` | Tested (-70), Unified (-30) | -70~100 |
| `tasks.md` | Tested, Rapid | -30~50 |

**누락된 파일이 있으면 즉시 생성한다.** CLI로 먼저 생성 후 내용을 편집하는 방식 권장:

```bash
# 1. CLI로 기본 파일 생성 (design.md + acceptance.md + tasks.md 자동 생성)
gido spec new {name}

# 2. 생성된 파일을 도메인에 맞게 편집
# 3. 편집 완료 후 검증
gido check spec {name}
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

## Generated Insights 규칙 (privacy/terms 계열 필수)

스펙이 privacy/terms/consent/cookie/policy 생성과 관련되면 `requirements.md`에 반드시 아래 섹션을 포함한다:

```md
## Generated Insights
- Source Taxonomy: https://github.com/kimlawtech/korean-privacy-terms
- Jurisdiction: Korea | EU | Global
- Service Type: SaaS | E-commerce | Community | Blog | Fintech | AI Service
- Consent Categories: Required | Functional | Analytics | Advertising
- Conditional Sections: Children Under 14 | Automated Decision-Making | Sensitive Data | Cross-Border Processing | Personalized Advertising
- Derived Insights:
  - GI-001 ...
  - GI-002 ...
```

추가 규칙:
- 공개 taxonomy만 사용한다.
- private legal text, 내부 계약서, 고객 데이터, 비공개 약관 초안은 입력 소스로 사용하지 않는다.
- `Generated Insights`가 없으면 `gido spec validate`와 `gido check spec --strict`에서 실패할 수 있다.

## 헌법 준수

| 규칙 | 심각도 | 설명 |
|------|--------|------|
| **K-SPEC-002** | HIGH | EARS + RFC 2119 표기법 사용 |
| **K-SPEC-004** | CRITICAL | G-COR-CONST 카테고리 포함 |
| **K-SPEC-005** | CRITICAL | privacy/terms 생성 스펙은 Generated Insights 포함 |

## 관련 명령어

| 명령어 | 목적 |
|--------|------|
| `/gido:spec:edit` | 스펙 편집 |
| `/gido:spec:validate` | 스펙 검증 |
| `/gido:check:spec` | 스펙 품질 검사 |
| `/gido:code:create` | 코드 생성 |
