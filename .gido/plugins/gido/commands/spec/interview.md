---
name: gido:spec:interview
description: YC 스타일 제품 질문 → EARS 요구사항 스펙 생성 인터뷰
cli_command: gido spec interview [options]
claude_only: true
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
examples:
  - command: gido spec interview
    description: Start interactive product interrogation
  - command: gido spec interview --mode startup
    description: YC-style startup diagnostic
related:
  - gido:spec
  - gido:spec:new
---

# YC 스타일 제품 질문 → EARS 요구사항 스펙 생성 인터뷰

YC 스타일 제품 질문 인터뷰 → EARS 스펙 자동 생성.

**MANUAL TRIGGER ONLY**: `/gido:spec:interview` 직접 입력 시만 실행.

## Quick Start

```bash
gido spec interview                    # 대화형 인터뷰
gido spec interview --mode startup     # YC 진단 모드
gido spec interview --mode builder     # 해커톤 모드
gido spec interview --target user-auth --tier mvp  # 특정 스펙 타겟
```

## Interview Modes

| Mode | 대상 | 질문 수 | 목적 |
|------|------|---------|------|
| startup | 제품 검증 | 6개 | 수요 현실 검증 |
| builder | 사이드프로젝트 | 5개 | 즐거움/실용성 탐색 |
| internal | 사내 프로젝트 | 5개 | 비즈니스 가치 검증 |

## Pipeline

```
Phase 1: 컨텍스트 수집 + 목표 티어 확정
Phase 2: 인터뷰 (한 번에 하나씩)
Phase 3: 전제 도전
Phase 4: 대안 생성 (2-3개)
Phase 5: 선택 티어 상한선으로 EARS 스펙 자동 생성
```

- `--tier`가 있으면 Phase 1에서 확인만 한다.
- `--tier`가 없으면 `mvp | core | product | rfp` 중 하나를 반드시 확정한다.
- 이후 질문과 추천 답변은 항상 "이 티어에서 무엇을 포함/제외할지"를 기준으로 좁힌다.

## 인터뷰 규칙 (grill-me 원칙)

**한 번에 하나의 질문만** 던진다. 그리고 **각 질문마다 추천 답변을 함께 제시**한다.

질문만 던지지 않는다. 형식:
> "**[질문]** 어떻게 생각하시나요? — 추천: <근거 포함 추천 답변>"

예시:
> "인증 방식으로 JWT vs 세션 중 어떤 것을 선호하시나요? — 추천: **JWT** (무상태 스케일링, 모바일/API 클라이언트 지원 필요 시 유리)"
> "MVP 범위에 소셜 로그인(OAuth)을 포함할까요? — 추천: **제외** (복잡도 증가, email/password로 먼저 검증 후 확장)"

앞 질문의 답변이 뒤 질문의 선택지를 좁힌다 — 결정 의존성을 추적한다.

## MVP / 변경 축 원칙

- MVP 범위를 정할 때는 "처음부터 전체를 추상화할지"를 묻지 않는다.
- 대신 나중에 바뀔 확률이 높은 축(provider, theme, layout mode, policy/rule set, prompt template, data source)만 초기에 분리할지 확인한다.
- 변경 근거가 약한 부분까지 인터페이스/팩토리/전략 패턴으로 감싸는 선택은 기본 추천에서 제외한다.
- 인터뷰 질문과 추천 답변은 기능 포함/제외뿐 아니라 "무엇을 단순하게 두고 무엇만 분리할지"까지 드러내야 한다.
- 특히 MVP에서는 "무엇을 이번 티어에서 제외할지"와 "무엇이 다음 티어(Core/Product)로 넘어가는지"를 분명히 남겨야 한다.

## 인터뷰 도출 추적 계약

인터뷰 결과는 다음 체인으로 변환 가능해야 한다:

```
Decision → Requirement → Acceptance → Task → Evidence → Learning
```

인터뷰 단계는 `Task`까지 도출하고, `Evidence`와 `Learning`은 harness build/verify/review 단계에서 닫는다.

- 각 핵심 답변은 `Decision`으로 남기고, 이유와 티어 영향을 함께 기록한다.
- 생성되는 요구사항은 어떤 Decision에서 도출됐는지 추적 가능해야 한다.
- 수용 기준은 검증할 requirement ID를 참조해야 한다.
- 태스크는 acceptance를 만족시키는 최소 실행 단위로만 도출한다.

## Generated Insights 규칙 (privacy/terms 계열 필수)

인터뷰 결과가 privacy/terms/consent/cookie/policy 생성 스펙으로 이어지면, 최종 스펙 초안에 반드시 `## Generated Insights` 섹션을 포함한다.

최소 포함 항목:
- Source Taxonomy: `https://github.com/kimlawtech/korean-privacy-terms`
- Jurisdiction
- Service Type
- Consent Categories
- Conditional Sections
- Derived Insights (`GI-001` 형식 권장)

제약:
- 공개 taxonomy만 인용한다.
- private legal text, 내부 약관 초안, 고객 데이터는 source로 사용하지 않는다.
- 이 섹션이 없으면 후속 `gido spec validate` / `gido check spec --strict`에서 실패할 수 있다.

## Key Rule

**절대 구현을 시작하지 않는다** — 인터뷰는 스펙 생성까지만.
