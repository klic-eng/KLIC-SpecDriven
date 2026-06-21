---
name: gido:project:plan
description: 티어별 구현 계획 (스펙 → 단계별 tasks.md)
cli_command: /gido:project:plan [feature]
category: project
arguments:
  - name: feature
    description: Feature or spec name to plan
    required: false
    type: string
options:
  - name: --tier
    description: Target tier only (mvp, core, product, rfp)
    required: false
    type: string
  - name: --output
    description: Output format (tasks, markdown, json)
    required: false
    type: string
examples:
  - command: /gido:project:plan user-auth
    description: Create full implementation plan for user-auth
  - command: /gido:project:plan payment --tier mvp
    description: Plan MVP tier only
related:
  - gido:project:init
  - gido:spec
  - gido:check:spec
  - gido:project:implement
  - gido:code:tdd
workflows:
  - name: "Planning Workflow"
    steps:
      - gido:spec
      - gido:check:spec
      - gido:project:plan
      - gido:project:implement
---

# 티어별 구현 계획 (Tier-Based Implementation Planning)

> 검증된 스펙을 단계별(MVP → Core → Product → RFP) 구현 계획으로 변환한다.
> **핵심 원칙**: 계획 먼저, 코드는 그다음. 계획 없이 구현을 시작하지 않는다 (K-INV-007, K-DESIGN-001).

> ⚠️ `/gido:project:plan`은 CLI 서브커맨드가 아니라 **이 커맨드 문서가 구동하는 워크플로우**다. 아래 단계를 직접 수행한다.

## When to Use
- 스펙 검증 통과 후, 구현 착수 전
- 기능 작업 범위를 산정할 때

## Steps

**1. 스펙 로드 및 검증 확인**
```bash
cat .gido/specs/{feature}/requirements.md
gido check spec {feature}
```
검증 실패(점수 미달/오류)면 **즉시 STOP** — 사용자에게 스펙 보완을 먼저 요청한다. (K-EVID-004 보류 우선)

**2. 요구사항 → 티어별 분류**
- requirements.md의 모든 요구사항 ID를 티어 아이콘으로 분류: 🟢 MVP / 🔵 Core / 🟡 Product / 🔴 RFP
- `--tier` 지정 시 해당 티어까지만 범위에 포함 (K-SPEC-003 범위 제한)

**3. 의존성 정렬**
- 요구사항 간 선행/후행 관계를 파악해 구현 순서를 Phase로 묶는다
- 각 Phase는 독립 검증 가능한 단위여야 한다 (K-KAR-004)

**4. 태스크 분해 (TDD 단위)**
- 각 요구사항을 RED→GREEN→REFACTOR 가능한 태스크로 분해
- 태스크마다 대상 요구사항 ID, 구현 파일(예정), 테스트 파일(예정)을 명시 (추적성)

**5. tasks.md 작성**
- `.gido/specs/{feature}/tasks.md`에 Phase별 체크리스트로 기록
- 형식:
```markdown
## Phase 1 — MVP
- [ ] 1.1 [G-SFR-XXX-001] <태스크명> — 구현: <파일> / 테스트: <파일>
- [ ] 1.2 [G-SFR-XXX-002] ...

## Phase 2 — Core
- [ ] 2.1 ...
```

**6. 계획 요약 출력**
```
## Plan 완료: {feature}
- 대상 티어: MVP (+ Core)
- Phase 수: N
- 태스크 수: M
- 리스크/차단: <있으면>
- 다음 권장: /gido:project:implement {feature}
```

## Tips
- **Validate First**: 항상 `/gido:check:spec`를 먼저 통과시킨다
- **Start Small**: MVP부터, 반복적으로 확장 (K-SIMPLE-002 YAGNI)
- **Order by Dependency**: 의존성 그래프 순으로 태스크 정렬
- **Every Task = TDD**: 모든 태스크는 테스트 우선 사이클을 포함 (K-TDD-001)
- **Document Decisions**: 아키텍처 선택은 design.md/ADR에 기록

> 📎 [Project Plan (Reference)](../../skills/project/plan/references/project-plan-reference.md)
