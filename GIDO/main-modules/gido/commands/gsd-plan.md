---
name: gido:gsd-plan
description: GSD plan-phase 직접 호출
arguments:
  - name: feature
    description: 기능명 또는 페이즈명
    required: false
delegates_to: /gsd:plan-phase
---

# /gido:gsd-plan - GSD 계획 직접 호출

Get Shit Done 워크플로우의 `plan-phase`를 직접 호출합니다.

## 위임 대상

```
.gido-dev/sub-modules/workflow/get-shit-done/
└── commands/
    └── plan-phase.md
```

## 실행

이 명령어는 GSD의 `/gsd:plan-phase`로 직접 위임됩니다.

```bash
# 동일한 효과
/gido:gsd-plan feature-name
/gsd:plan-phase feature-name
```

## GSD plan-phase 기능

1. **페이즈 분석**: 현재 작업 페이즈 파악
2. **컨텍스트 수집**: 코드베이스 탐색
3. **계획 생성**: PLAN.md 작성
4. **태스크 분해**: 실행 가능한 단위로 분할

## 언제 사용?

- plugins.toml 설정과 무관하게 GSD 방식으로 계획하고 싶을 때
- 빠른 반복 개발 스타일 선호 시
- Solo 개발자 워크플로우

## 관련 명령어

| 명령어 | 설명 |
|--------|------|
| `/gido:plan` | 자동 위임 (설정 기반) |
| `/gido:sp-plan` | Superpowers 직접 |
| `/gido:moai-plan` | MoAI 직접 |
