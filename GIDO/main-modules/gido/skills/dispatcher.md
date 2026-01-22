---
name: gido-dispatcher
description: 활성 워크플로우로 명령어 자동 위임
autoContext:
  - .gido/plugins.toml
---

# GIDO Dispatcher Skill

## 역할

`/gido:*` 명령어를 활성 워크플로우의 해당 명령어로 위임합니다.

## 위임 매핑 테이블

```yaml
commands:
  plan:
    gsd: "/gsd:plan"
    sp: "/sp:plan"
    moai: "/moai:plan"
    gido: "GIDO 내장 TDD 계획"

  implement:
    gsd: "/gsd:do"
    sp: "/sp:implement"
    moai: "/moai:execute"
    gido: "GIDO 내장 TDD 구현"

  review:
    gsd: "/gsd:review"
    sp: "/sp:review"
    moai: "/moai:review"
    gido: "GIDO 내장 리뷰"

  auto:
    moai: "/moai:auto"
    gido: "미지원 - MoAI 필요"

  # GIDO 전용 (위임 없음)
  spec: "GIDO 전용"
  validate: "GIDO 전용"
  amen: "GIDO 전용"
  brainstorm: "GIDO 전용"
```

## 위임 결정 로직

```python
def dispatch(command, args):
    config = read_plugins_toml()

    # 1. 오버라이드 확인
    if command in config.delegation:
        return config.delegation[command]

    # 2. GIDO 전용 명령어 확인
    if command in ['spec', 'validate', 'amen', 'brainstorm']:
        return 'gido'

    # 3. 활성 워크플로우 확인
    if config.workflows.gsd:
        return 'gsd'
    if config.workflows.superpowers:
        return 'sp'
    if config.workflows.moai:
        return 'moai'

    # 4. 기본: GIDO
    return 'gido'
```

## 사용 예시

### Case 1: GSD 활성화

```toml
# .gido/plugins.toml
[workflows]
gsd = true
superpowers = false
moai = false
```

```
/gido:plan feature → /gsd:plan feature
/gido:implement → /gsd:do
/gido:spec feature → GIDO 내장 (위임 안 함)
```

### Case 2: MoAI 활성화

```toml
[workflows]
gsd = false
superpowers = false
moai = true
```

```
/gido:plan feature → /moai:plan feature
/gido:auto → /moai:auto
```

### Case 3: 다중 활성화 + primary 지정

```toml
[meta]
primary_workflow = "sp"

[workflows]
gsd = true
superpowers = true
moai = false
```

```
/gido:plan → /sp:plan (primary 우선)
```

### Case 4: 모두 비활성화

```toml
[workflows]
gsd = false
superpowers = false
moai = false
```

```
/gido:plan → GIDO 내장 TDD 계획 사용
```

## 서브모듈 위치

| 워크플로우 | 경로 | 명령어 접두사 |
|-----------|------|--------------|
| GSD | `.gido-dev/sub-modules/workflow/get-shit-done/` | `/gsd:*` |
| SP | `.gido-dev/sub-modules/workflow/superpowers/` | `/sp:*` |
| MoAI | `.gido-dev/sub-modules/workflow/moai-adk/` | `/moai:*` |
| ECC | `.gido-dev/sub-modules/workflow/everything-claude-code/` | 기반 레이어 |

## 에러 처리

- 서브모듈 미설치 시: `gido update {workflow}` 안내
- 명령어 미존재 시: GIDO 기본으로 폴백
