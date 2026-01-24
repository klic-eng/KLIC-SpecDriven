---
name: update
description: Git 서브모듈 업데이트. 워크플로우 최신 버전 동기화.
disable-model-invocation: true
argument-hint: "<all|gsd|moai|superpowers>"
---

# GIDO Update - 서브모듈 업데이트

GIDO 워크플로우 서브모듈을 최신 버전으로 업데이트합니다.

## 사용법

```bash
/gido:update <target>

# 대상
all               모든 서브모듈 업데이트
gsd               Get-Shit-Done 워크플로우만
moai              MoAI 멀티 에이전트만
superpowers       Superpowers 스킬만
```

## 예시

```bash
# 모든 서브모듈 업데이트
/gido:update all

# 특정 워크플로우만
/gido:update gsd
/gido:update moai
```

## 출력 예시

```
🔄 GIDO Update
═══════════════════════════════════════════════

  업데이트 중...
  ─────────────────────────────────────────────
  get-shit-done    v1.9.3 → v1.9.4    ✅
  moai-adk         v2.1.0 → v2.1.0    (최신)
  superpowers      v1.0.2 → v1.0.3    ✅

  ✅ 2개 서브모듈 업데이트 완료
```

## CLI 동일 명령어

```bash
gido update all
gido update gsd
gido update moai
```
