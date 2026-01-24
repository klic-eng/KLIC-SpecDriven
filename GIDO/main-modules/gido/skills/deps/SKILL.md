---
name: deps
description: 서브모듈 의존성 관리. npm, pip 등 패키지 설치.
disable-model-invocation: true
argument-hint: "<status|check|install> [-m module]"
---

# GIDO Deps - 의존성 관리

서브모듈의 의존성(npm, pip 등)을 관리합니다.

## 사용법

```bash
/gido:deps <subcommand> [options]

# 서브커맨드
status            의존성 상태 확인
check             패키지 매니저 확인
install           모든 의존성 설치

# 옵션
-m, --module      특정 모듈만 대상
```

## 서브모듈별 의존성

| 서브모듈 | 패키지 매니저 | 설명 |
|----------|--------------|------|
| `get-shit-done` | npm (Node.js) | GSD 워크플로우 |
| `moai-adk` | pip (Python) | MoAI 멀티 에이전트 |
| `agent-browser` | npm + Playwright | AI 브라우저 자동화 |

## 예시

```bash
# 의존성 상태 확인
/gido:deps status

# 패키지 매니저 확인
/gido:deps check

# 모든 의존성 설치
/gido:deps install

# 특정 모듈만 설치
/gido:deps install -m moai-adk
```

## 출력 예시

```
📦 GIDO Dependency Manager
═══════════════════════════════════════════════

  모듈별 상태:
  ─────────────────────────────────────────────
  get-shit-done    ✅ npm installed
  moai-adk         ❌ pip missing
  agent-browser    ⚠️  playwright needs setup

  패키지 매니저:
  ─────────────────────────────────────────────
  npm              v20.10.0    ✅
  pip              v23.3.1     ✅
  pnpm             not found   ❌
```

## CLI 동일 명령어

```bash
gido deps status
gido deps check
gido deps install
gido deps install -m moai-adk
```
