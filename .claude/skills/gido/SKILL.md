---
name: gido
description: GIDO Spec-Driven Development - Unified Namespace Router
version: 1.0.0
triggers:
  - /gido
  - /gido:*
---

# GIDO Router

통합 네임스페이스 라우터. `/gido:*` 명령을 적절한 서브모듈로 라우팅합니다.

## Namespace Structure

```
/gido:core:*   → GIDO 코어 (spec, plan, amen, gap, reverse)
/gido:gsd:*    → Get-Shit-Done 워크플로우
/gido:moai:*   → MoAI 멀티에이전트
/gido:sp:*     → Superpowers 스킬
/gido:ecc:*    → Everything Claude Code
```

## Routing Logic

사용자 명령을 파싱하여 해당 서브모듈로 위임합니다:

1. **Namespace 추출**: `/gido:gsd:progress` → namespace=`gsd`, command=`progress`
2. **위임 확인**: `preferences.toml`의 delegation 설정 확인
3. **라우팅**: 활성화된 서브모듈로 명령 전달

## Available Modules

### core (GIDO 코어)
| Command | Description |
|---------|-------------|
| `/gido:core:spec` | EARS+RFC2119 스펙 생성/검증 |
| `/gido:core:plan` | 21-Question 플래닝 |
| `/gido:core:amen` | 스펙 기반 코드 생성 |
| `/gido:core:gap` | 설계-구현 갭 분석 |
| `/gido:core:reverse` | 레거시 코드 역공학 |

### gsd (Get-Shit-Done)
| Command | Description |
|---------|-------------|
| `/gido:gsd:progress` | 프로젝트 진행 상황 |
| `/gido:gsd:execute-plan` | 계획 실행 |
| `/gido:gsd:new-project` | 새 프로젝트 |
| `/gido:gsd:pause-work` | 작업 일시정지 |
| `/gido:gsd:resume-work` | 작업 재개 |

### moai (MoAI Multi-Agent)
| Command | Description |
|---------|-------------|
| `/gido:moai:init` | MoAI 프로젝트 초기화 |
| `/gido:moai:status` | 프로젝트 상태 |
| `/gido:moai:spec` | SPEC 매니저 |
| `/gido:moai:ddd` | DDD 매니저 |
| `/gido:moai:builder` | Builder 에이전트 |

### sp (Superpowers)
| Command | Description |
|---------|-------------|
| `/gido:sp:*` | Superpowers 스킬 |

### ecc (Everything Claude Code)
| Command | Description |
|---------|-------------|
| `/gido:ecc:*` | ECC 에이전트/스킬 |

## Delegation Settings

`preferences.toml`에서 서브모듈 위임을 제어합니다:

```toml
[workflow]
delegation = true  # false면 모든 위임 비활성화
gsd = true         # Get-Shit-Done
moai = true        # MoAI
superpowers = true # Superpowers
ecc = true         # Everything Claude Code
```

위임이 비활성화된 모듈의 명령은 GIDO 기본 TDD 워크플로우로 처리됩니다.

## Quick Start

```bash
# 스펙 생성
/gido:core:spec new auth-feature

# GSD 프로젝트 진행
/gido:gsd:progress

# MoAI 상태 확인
/gido:moai:status
```

## Implementation

라우터는 다음 파일들로 구현됩니다:
- `.claude/skills/gido/SKILL.md` (이 파일)
- `.gido/preferences.toml` (위임 설정)
- `gido init` CLI 명령 (심볼릭 링크 생성)
