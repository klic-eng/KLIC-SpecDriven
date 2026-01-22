---
name: gido-dispatcher
description: GIDO 통합 명령어 디스패처 - 활성 워크플로우로 위임
---

# GIDO Command Dispatcher

이 문서는 `/gido:*` 명령어가 어떻게 서브모듈로 위임되는지 정의합니다.

## 위임 규칙

### 1. 설정 파일 읽기

```
.gido/plugins.toml 확인:
- workflows.gsd = true/false
- workflows.superpowers = true/false
- workflows.moai = true/false
- meta.primary_workflow = "gsd" | "sp" | "moai" | "gido"
```

### 2. 명령어별 위임 매핑

| 명령어 | GSD 활성 시 | SP 활성 시 | MoAI 활성 시 | 기본 (GIDO) |
|--------|------------|-----------|-------------|-------------|
| `/gido:plan` | `/gsd:plan` | `/sp:plan` | `/moai:plan` | GIDO 내장 |
| `/gido:implement` | `/gsd:do` | `/sp:implement` | `/moai:execute` | GIDO TDD |
| `/gido:review` | `/gsd:review` | `/sp:review` | `/moai:review` | GIDO 내장 |
| `/gido:auto` | - | - | `/moai:auto` | 미지원 |
| `/gido:spec` | - | - | - | GIDO 전용 |
| `/gido:validate` | - | - | - | GIDO 전용 |
| `/gido:amen` | - | - | - | GIDO 전용 |

### 3. 위임 우선순위

다중 워크플로우 활성화 시 `meta.primary_workflow` 값 사용:
1. `primary_workflow` 지정된 경우 → 해당 워크플로우
2. 미지정 시 → gsd > sp > moai > gido 순

### 4. 오버라이드

`[delegation]` 섹션으로 특정 명령어 고정:
```toml
[delegation]
plan = "gsd"      # /gido:plan → 항상 GSD
auto = "moai"     # /gido:auto → 항상 MoAI
```

## 구현 위치

- `.claude/commands/gido/*.md` - 래퍼 명령어
- `.gido-dev/sub-modules/workflow/*/` - 실제 구현
