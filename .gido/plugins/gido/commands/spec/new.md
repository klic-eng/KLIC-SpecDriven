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
  - name: --tier
    description: 목표 티어 (mvp, core, product, rfp)
    required: false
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

# 새 스펙 생성 (EARS + RFC 2119)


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

## 인자

| 인자 | 타입 | 필수 | 설명 |
|------|------|------|------|
| `name` | string | Yes | 기능명 (kebab-case 권장) |

## 인터랙티브 모드 질문 항목

`--interactive` 또는 AI 대화 모드에서 **반드시** 다음 항목을 순차 질문한다:

### Phase 1: 도메인 & 스코프

| # | 질문 | 옵션 | 필수 |
|---|------|------|------|
| Q1 | 스펙 이름 (kebab-case) | 자유 입력 | Yes |
| Q2 | 도메인 영역 | IT/Software, 건설/인프라, 공공/행정, 금융, 제조, 의료 | Yes |
| Q3 | 대상 규모 | Small (<10인), Medium (10-100인), Enterprise (100인+) | Yes |
| Q4 | **목표 티어** | MVP, Core, Product, RFP | Yes (`--tier` 미지정 시) |
| Q5 | 스펙 개요 (한 줄) | 자유 입력 | Yes |
| Q6 | 핵심 기능 (복수 선택) | 도메인별 제공 | Yes |

> `--tier`가 지정되면 Q4는 확인 질문으로 대체할 수 있다.
> 이 단계에서 선택한 티어는 이후 요구사항 생성의 상한선으로 사용한다.

### Phase 2: 아키텍처 결정

| # | 질문 | 옵션 | 필수 |
|---|------|------|------|
| Q7 | **아키텍처 스타일** | 모놀리식, MSA (마이크로서비스), 모듈러 모놀리식 | Yes |
| Q8 | **설계 방법론** | DDD (도메인 주도 설계), Clean Architecture, Layered, 기타 | Yes |
| Q9 | 백엔드 기술스택 | 아래 기술스택 참조 | Yes |
| Q10 | 프론트엔드 기술스택 | React, Vue, Svelte, SSR(Next/Nuxt), Native, 없음 | No |
| Q10-CSS | **CSS 프레임워크** | 아래 CSS 프레임워크 참조 | **Q10≠없음이면 Yes** |
| Q10-TOKEN | **디자인 토큰 전략** | 아래 토큰 전략 참조 | **Q10≠없음이면 Yes** |
| Q10-DARK | **다크모드 지원** | 예, 아니오 | Q10≠없음이면 Yes |
| Q10-BRAND | **멀티브랜드(White-label)** | 예, 아니오 | Q10≠없음이면 Yes |
| Q11 | 데이터베이스 | PostgreSQL, MySQL, Oracle, MongoDB, Redis, 다중 | Yes |

### Phase 3: 공공/규제 (조건부)

| # | 질문 | 조건 | 필수 |
|---|------|------|------|
| Q12 | **전자정부 프레임워크 v5 적용 여부** | Q2=공공/행정 또는 Q3=Enterprise | **반드시 질문** |
| Q13 | 관련 법규/규제 | 한국 AI 기본법, 개인정보보호법, 의료법 등 | 조건부 |
| Q14 | 내부망/외부망 분리 필요 | Q2=공공/행정 또는 Q3=Enterprise | 조건부 |

### Phase 4: 비기능 요구사항

| # | 질문 | 옵션 | 필수 |
|---|------|------|------|
| Q15 | 동시 사용자 예상 | <100, 100-1000, 1000+ | Yes |
| Q16 | 응답 시간 목표 | <500ms, <2s, <5s | No |
| Q17 | 가용성 목표 | 99%, 99.9%, 99.99% | No |

### Phase 5: 완료 기준 (Definition of Done)

| # | 질문 | 설명 | 필수 |
|---|------|------|------|
| Q18 | **어느 기능까지 동작하면 완료인가?** | 최소 동작 범위 — "로그인 후 목록 조회까지" 같은 시나리오 | Yes |
| Q19 | **어느 수준이면 QA 통과인가?** | 품질 기준 — "에러 없이 핵심 플로우 동작", "성능 목표 달성" 등 | Yes |

> Q18·Q19 답변은 `acceptance.md`의 첫 번째 수용 기준으로 직접 변환된다.
> 모호한 표현("잘 동작하면")은 검증 가능한 시나리오로 바꿔서 기록한다.
> 예: "잘 동작하면" → "사용자가 로그인 후 3초 이내에 대시보드를 볼 수 있다"

### 기술스택 옵션 (Q9 — 백엔드)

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

### CSS 프레임워크 옵션 (Q10-CSS)

| 카테고리 | 옵션 | 추천 조합 |
|----------|------|---------|
| **Utility-first** | **Tailwind CSS v4** | React/Vue 신규 프로젝트 기본 추천 |
| **컴포넌트 라이브러리 (React)** | shadcn/ui + Tailwind | React + 커스텀 디자인 |
| **컴포넌트 라이브러리 (React)** | Ant Design, MUI (Material UI) | 어드민/대시보드 |
| **컴포넌트 라이브러리 (Vue)** | Vuetify, Quasar | Vue 프로젝트 |
| **전통적 CSS** | Bootstrap 5 | 레거시 호환, 공공기관 |
| **공공 표준** | **전자정부 공통 CSS / KRDS** | 공공/행정 프로젝트 필수 고려 |
| **범위 한정 CSS** | CSS Modules, CSS-in-JS (styled-components/Emotion) | 컴포넌트 단위 격리 |
| **없음** | Vanilla CSS / SCSS | 프레임워크 없음 |

> **공공/행정 프로젝트** → 전자정부 공통 CSS 또는 KRDS 기본 제안
> **React 신규** → Tailwind CSS v4 기본, 컴포넌트 라이브러리 필요시 shadcn/ui 추가
> **어드민/대시보드** → Ant Design 또는 MUI 추천
>
> Q10-CSS 선택 결과는 스펙 `design.md`의 기술스택 섹션에 반드시 기록한다.
> `harness:ux`가 이 값을 읽어 CSS 프레임워크를 결정한다.

### 디자인 토큰 전략 옵션 (Q10-TOKEN)

| 전략 | 적합한 경우 | 구조 |
|------|-----------|------|
| **none** | MVP/소규모, 빠른 프로토타이핑 | 없음, 인라인 또는 단순 클래스 |
| **basic** | 단일 브랜드, 다크모드 없음 | CSS custom properties 단순 정의 |
| **3-tier** | 단일 브랜드, 다크모드 지원 | Primitive → Semantic → Component |
| **5-tier** | 멀티브랜드/White-label, 다크모드, 크로스플랫폼 | Primitive → Theme/Brand → Semantic → Component → State |

> Q10-TOKEN/DARK/BRAND 결과는 `design.md` Tech Stack 섹션에 반드시 기록한다:
> ```
> - Design Token Strategy: none | basic | 3-tier | 5-tier
> - Dark Mode: yes | no
> - Multi-brand: yes | no
> ```
> `harness:ux`와 `harness:build`가 이 값을 읽어 토큰 구현 방식을 결정한다.

### 기본값 규칙

| 조건 | 기본 아키텍처 | 기본 기술스택 | 기본 CSS | 기본 Design Token |
|------|-------------|-------------|---------|-----------------|
| 공공/Enterprise + 멀티브랜드 | MSA | 전자정부 프레임워크 v5 | 전자정부 공통 CSS | 5-tier |
| 공공/Enterprise | MSA | 전자정부 프레임워크 v5 | 전자정부 공통 CSS | 3-tier |
| IT/소규모 (React) | 모놀리식 | Rust + Axum + React | Tailwind CSS v4 | basic |
| IT/소규모 (Vue) | 모놀리식 | Rust + Axum + Vue | Tailwind + Vuetify | basic |
| MVP | 모놀리식 | 프로젝트 기존 스택 | 기존 스택 따름 | none |
| 기타 | 모듈러 모놀리식 | 프로젝트 기존 스택 | 기존 스택 따름 | basic |

## Tier / MVP 적용 규칙

- 선택한 티어는 요구사항 생성 범위의 상한선이다.
- `MVP`를 선택하면 첫 출하에 반드시 필요한 기능만 `requirements.md`와 `acceptance.md`에 포함한다.
- `Core`, `Product`, `RFP` 항목은 필요하면 기록하되, 선택 티어를 넘는 요구사항을 MVP 완료 조건처럼 섞어 쓰지 않는다.
- 완료 기준(Q18·Q19)은 반드시 선택 티어 기준으로 해석한다. 예를 들어 MVP라면 "최초 검증에 필요한 최소 동작 범위"만 Done으로 잡는다.
- 생성된 `design.md`, `tasks.md`, `acceptance.md`에는 선택 티어와 그 범위 제한이 드러나야 한다.

## 도출 추적 계약

스펙 생성 산출물은 다음 체인을 끊지 않는다:

```
Decision → Requirement → Acceptance → Task → Evidence → Learning
```

스펙 생성 단계는 `Task`까지 만들고, `Evidence`와 `Learning`은 harness build/verify/review 단계에서 닫는다.

- `requirements.md`에는 주요 결정과 요구사항의 연결이 드러나야 한다.
- `acceptance.md`의 각 기준은 검증할 requirement ID를 참조해야 한다.
- `tasks.md`의 각 태스크는 `fulfills:`로 requirement/acceptance를 참조해야 한다.
- 결정 근거 없이 MVP 제외/이월을 기록하지 않는다.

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


