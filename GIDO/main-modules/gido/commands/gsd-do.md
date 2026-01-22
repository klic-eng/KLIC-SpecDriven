---
name: gido:gsd-do
description: GSD execute-plan 직접 호출
arguments:
  - name: task
    description: 실행할 태스크
    required: false
delegates_to: /gsd:execute-plan
---

# /gido:gsd-do - GSD 실행 직접 호출

Get Shit Done 워크플로우의 `execute-plan`을 직접 호출합니다.

## 위임 대상

```
.gido-dev/sub-modules/workflow/get-shit-done/
└── commands/
    └── execute-plan.md
```

## 실행

```bash
/gido:gsd-do          # 다음 태스크 자동 선택
/gido:gsd-do task-1   # 특정 태스크 실행
```

## GSD execute-plan 기능

1. PLAN.md에서 다음 태스크 로드
2. TDD 사이클로 구현
3. 완료 시 태스크 체크
4. 다음 태스크로 자동 진행
