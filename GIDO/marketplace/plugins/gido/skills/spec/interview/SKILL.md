---
name: gido:spec:interview
description: YC 스타일 제품 질문 → EARS 요구사항 스펙 생성 인터뷰
cli_command: gido spec interview [options]
category: spec
arguments:
  - name: --mode
    description: Interview mode (startup|builder|internal)
    required: false
    type: string
  - name: --target
    description: Target spec name to create after interview
    required: false
    type: string
  - name: --tier
    description: Target tier (mvp|core|product|rfp)
    required: false
    type: string
  - name: --skip-questions
    description: Skip interrogation, go directly to spec generation
    required: false
    type: boolean
examples:
  - command: gido spec interview
    description: Start interactive product interrogation
  - command: gido spec interview --mode startup
    description: YC-style startup diagnostic mode
  - command: gido spec interview --target user-auth --tier mvp
    description: Interview targeting specific spec creation
related:
  - gido:spec
  - gido:code:create
  - gido:project:plan
workflows:
  - name: "Spec Creation via Interview"
    steps:
      - gido:spec:interview
      - Review generated spec
      - gido:check:spec
      - gido:code:create
---

# /gido:spec:interview - Product Interrogation → Spec Generation

## Overview

YC Office Hours에서 영감받은 **제품 질문 인터뷰** → EARS + RFC 2119 스펙 자동 생성.
코드 작성 전에 **제품의 본질**을 먼저 파악한다.

> **Core Principle**: "Specificity is the only currency. Interest is not demand."
> 모호한 아이디어를 측정 가능한 요구사항으로 변환한다.

## When to Use

- **Use when:**
  - 새 기능/제품 아이디어가 있을 때
  - "이거 만들고 싶은데"라고 말할 때
  - 스펙 작성 전 제품 검증이 필요할 때
  - `gido spec new` 전 사전 검증으로
- **Don't use when:**
  - 이미 명확한 스펙이 있을 때 → `gido spec new` 사용
  - 코드 리뷰가 필요할 때 → `gido:code:review` 사용

## Interview Modes

### Mode 1: Startup (기본)

6개 핵심 질문으로 **수요 현실**을 검증한다. 한 번에 하나씩만 질문.

| # | 질문 | 목적 | 위험 신호 |
|---|------|------|-----------|
| Q1 | "이것을 실제로 원하는 사람의 **가장 강력한 증거**는?" | 수요 검증 | "사람들이 관심있다고 함", "대기자 500명" |
| Q2 | "지금 사용자들은 이 문제를 **어떻게 해결하고 있나**?" | 현황 파악 | "해결책이 아예 없음" |
| Q3 | "이것이 **가장 필요한 실제 사용자**의 이름은?" | 구체성 | 카테고리 수준의 답변 |
| Q4 | "이번 주에 **돈을 낼 최소 버전**은?" | 최소 범위 | "전체 플랫폼이 필요함" |
| Q5 | "도움 없이 사용하는 것을 **직접 관찰한 적**이?" | 사용자 검증 | "설문을 보냄" |
| Q6 | "3년 뒤 세상이 변하면 이 제품이 **더 필수**가 되나?" | 미래 적합성 | "시장이 20% 성장중" |

**스마트 라우팅** (단계별 필수 질문):
- 제품 이전: Q1, Q2, Q3
- 사용자 있음: Q2, Q4, Q5
- 유료 고객 있음: Q4, Q5, Q6
- 내부 인프라: Q2, Q4

### Mode 2: Builder (사이드프로젝트/해커톤)

제 generative 질문으로 **즐거움과 실용성**을 탐색.

- "이것의 **가장 멋진 버전**은?"
- "누구에게 **보여주고 싶은**가?"
- "사용하거나 공유할 수 있는 **가장 빠른 경로**는?"
- "가장 가까운 기존 것은? 그것과 **어떻게 다른**가?"
- "무제한 시간이면 **무엇을 추가**할까?"

### Mode 3: Internal (사내 프로젝트)

사내 이해관계자 관점에서 **비즈니스 가치**를 검증.

- "이 기능이 해결하는 **비즈니스 문제**는?"
- "성공을 어떻게 **측정**할 것인가?"
- "**이해관계자** 중 가장 중요한 사람은?"
- "구현하지 않으면 **어떤 일**이 발생하는가?"
- "**기존 시스템**과 어떻게 연동되는가?"

## Execution Flow

```
Phase 1: 컨텍스트 수집
    ├── CLAUDE.md, TODOS.md, git log 읽기
    ├── 기존 스펙/설계 문서 검색
    └── 사용자 목표 파악 (모드 선택)
    ↓
Phase 2: 인터뷰 (모드별 질문)
    ├── 한 번에 하나씩만 질문
    ├── 모호한 답변 → 재구성(Reframe)
    ├── "그냥 해" → "핵심 질문 2개만 더" → 존중
    └── 각 질문 답변을 기록
    ↓
Phase 3: 전제 도전 (Premise Challenge)
    ├── "이것이 올바른 문제인가?"
    ├── "아무것도 하지 않으면 어떻게 되는가?"
    ├── "기존 코드에서 이미 해결된 부분은?"
    └── "사용자가 결과물을 어떻게 받는가?"
    ↓
Phase 4: 대안 생성 (MANDATORY)
    ├── 최소 2-3개의 접근법:
    │   A) Minimal Viable (최소 기능)
    │   B) Ideal Architecture (이상적 구조)
    │   C) Creative/Lateral (창의적 대안)
    └── 각각: 요약, 노력, 위험, 장단점
    ↓
Phase 5: 스펙 자동 생성 ← GIDO UNIQUE
    ├── 인터뷰 결과를 EARS + RFC 2119로 변환
    ├── 티어 분류 (MVP/Core/Product/RFP)
    ├── 스펙 ID 자동 할당 (G-SFR-XXX-NNN)
    ├── constitution.md 준수 항목 자동 삽입
    └── .gido/specs/{name}/requirements.md 생성
```

## Anti-Sycophancy Rules

면접관은 **솔직하고 직접적**이어야 한다:

| 금지 표현 | 대체 표현 |
|-----------|-----------|
| "흥미로운 접근이네요" | 구체적인 입장 표명 |
| "여러 가지로 생각할 수 있겠네요" | 하나를 선택하고 이유 설명 |
| "고려해볼 만합니다" | "이것은 틀렸다. 왜냐하면..." |
| "될 수도 있겠네요" | 될 것인가 아닌가 + 근거 |

## Spec Generation Rules

인터뷰 결과에서 EARS 요구사항을 자동 추출:

### 추출 패턴

| 인터뷰 답변 패턴 | EARS 패턴 | 예시 |
|-----------------|----------|------|
| "~해야 한다" | Ubiquitous + MUST | "시스템은 MUST 인증한다" |
| "~할 때" | Event-Driven + WHEN/SHALL | "WHEN 로그인하면, SHALL 토큰 발급" |
| "~아닌 경우" | Unwanted + MUST NOT | "MUST NOT 민감정보 노출" |
| "옵션" | Optional + MAY | "MAY 2FA 활성화" |
| "상태에 따라" | State-Based + IF/THEN | "IF 만료 THEN 재발급" |

### 자동 삽입 항목

모든 스펙에 자동 포함:

```markdown
🔴 **[G-COR-CONST-001]** MVP
WHEN 스펙이 생성되면,
시스템은 **MUST** K-SPEC-001 (스펙 준수)을 준수한다

🔴 **[G-SER-AI-001]** MVP
WHEN AI가 콘텐츠를 생성하면,
시스템은 **MUST** AI 생성 표시를 포함한다 (K-LAW_004)
```

## Output Example

```
📋 Spec Interview: user-auth (Startup Mode)

## Q1: Demand Reality
사용자 답변: "기존 사용자들이 로그인 불편 호환 30건/월"
→ 증거 수준: ✅ 구체적 행동 관측

## Q2: Status Quo
사용자 답변: "현재 이메일/비번 수동 관리"
→ 경쟁자: 수동 프로세스

## Q3: Target User
사용자 답변: "B2B 고객사 관리자 김과장"
→ 페르소나: ✅ 구체적

## Generated Spec Preview
🟢 **[G-SFR-AUTH-001]** MVP
WHEN 사용자가 유효한 자격증명을 제출하면,
시스템은 JWT 토큰을 **MUST** 발급한다

🟢 **[G-SFR-AUTH-002]** MVP
WHEN 토큰이 만료되면,
시스템은 **SHALL** 리프레시 토큰으로 재발급을 시도한다

📁 Spec created: .gido/specs/user-auth/requirements.md
```

## Design Doc Output

인터뷰 종료 후 `docs/plans/`에 설계 문서 저장:

```markdown
# {기능명} Design Doc
## Problem Statement
## Demand Evidence (Startup mode)
## Status Quo
## Target User & Narrowest Wedge
## Constraints
## Premises (도전 완료)
## Approaches
### A) Minimal Viable
### B) Ideal Architecture
## Recommended
## Open Questions
## Success Criteria
## Spec IDs Generated
```

## Important Rules

- **절대 구현을 시작하지 않는다** (HARD GATE)
- 질문은 **한 번에 하나씩**
- 모호한 답변은 그대로 받지 않고 **재구성**
- "그냥 해"라고 하면 "핵심 2개만 더" → 그래도 거부하면 존중
- 완전한 계획이 있으면 Phase 2 건너뛰고 Phase 3, 4만 실행
- 인터뷰 종료 후 반드시 스펙 생성 또는 설계 문서 저장
- **Anti-sycophancy**: 칭찬하지 말고 구체적인 입장을 취한다

## Related Commands

| Command | Purpose |
|---------|---------|
| `gido spec new` | 직접 스펙 생성 (인터뷰 없이) |
| `gido spec validate` | 스펙 검증 |
| `gido project plan` | 프로젝트 계획 |
| `gido code create` | 스펙 기반 코드 생성 |

## Workflow Context

```mermaid
graph LR
    A[Idea] --> B[gido:spec:interview]
    B --> C{인터뷰 통과?}
    C -->|Yes| D[gido spec new]
    C -->|No| E[Pivot / Refine]
    E --> B
    D --> F[gido:check:spec]
    F --> G[gido:code:create]
```

## Tips

- **Startup 모드**로 먼저 수요를 검증하고, 통과하면 스펙 생성
- **Builder 모드**는 해커톤/사이드프로젝트에 적합
- **Internal 모드**는 사내 기획 → 개발 핸드오프에 적합
- `--skip-questions`로 인터뷰 건너뛰고 바로 스펙 생성도 가능
- 인터뷰 결과는 `docs/plans/`에 자동 저장
