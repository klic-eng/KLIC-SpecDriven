---
name: gido:moai-auto
description: MoAI 완전 자동화 모드
arguments:
  - name: feature
    description: 기능명
    required: true
delegates_to: /moai:auto
---

# /gido:moai-auto - MoAI 완전 자동화

MoAI 멀티 에이전트의 완전 자동화 모드를 실행합니다.

## 위임 대상

```
.gido-dev/sub-modules/workflow/moai-adk/
```

## 실행

```bash
/gido:moai-auto feature-name
```

## 자동화 파이프라인

```
┌─────────┐    ┌─────────┐    ┌─────────┐    ┌─────────┐
│  Plan   │ →  │  Code   │ →  │  Test   │ →  │ Review  │
│ Agent   │    │ Agent   │    │ Agent   │    │ Agent   │
└─────────┘    └─────────┘    └─────────┘    └─────────┘
```

1. **Plan Agent**: 요구사항 분석, 태스크 생성
2. **Code Agent**: TDD 기반 구현
3. **Test Agent**: 테스트 실행, 커버리지 확인
4. **Review Agent**: 코드 리뷰, 품질 검증

## 주의사항

- 완전 자동화는 MoAI 전용 기능입니다
- 다른 워크플로우(GSD, SP)는 `/gido:auto` 미지원
- 실행 전 스펙 검증 필수: `/gido:validate`
