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
  - gido:code:create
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
Phase 1: 컨텍스트 수집
Phase 2: 인터뷰 (한 번에 하나씩)
Phase 3: 전제 도전
Phase 4: 대안 생성 (2-3개)
Phase 5: EARS 스펙 자동 생성
```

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
