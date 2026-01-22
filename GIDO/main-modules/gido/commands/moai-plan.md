---
name: gido:moai-plan
description: MoAI plan 직접 호출
arguments:
  - name: feature
    description: 기능명
    required: false
delegates_to: /moai:plan
---

# /gido:moai-plan - MoAI 계획 직접 호출

MoAI 멀티 에이전트 워크플로우의 계획 수립을 직접 호출합니다.

## 위임 대상

```
.gido-dev/sub-modules/workflow/moai-adk/
└── .claude/skills/moai-workflow-project/
```

## 실행

```bash
/gido:moai-plan feature-name
```

## MoAI 계획 기능

1. **컨텍스트 수집**: Explore 에이전트로 코드베이스 분석
2. **요구사항 분석**: 스펙 문서 해석
3. **아키텍처 설계**: 구조 제안
4. **태스크 생성**: 병렬 실행 가능한 태스크로 분할
