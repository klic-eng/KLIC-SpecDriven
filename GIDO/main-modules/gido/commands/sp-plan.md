---
name: gido:sp-plan
description: Superpowers plan 직접 호출
arguments:
  - name: feature
    description: 기능명
    required: false
delegates_to: /sp:plan
---

# /gido:sp-plan - Superpowers 계획 직접 호출

Superpowers 워크플로우의 계획 수립을 직접 호출합니다.

## 위임 대상

```
.gido-dev/sub-modules/workflow/superpowers/
└── skills/
```

## 실행

```bash
/gido:sp-plan feature-name
```

## Superpowers 계획 기능

1. **스킬 분석**: 필요한 스킬 세트 결정
2. **서브에이전트 할당**: 전문 에이전트 배치
3. **TDD 계획**: 테스트 우선 접근법 설계
4. **병렬화**: 독립 태스크 식별
