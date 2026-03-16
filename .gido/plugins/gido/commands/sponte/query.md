---
name: gido:sponte:query
description: mem.md 세분화 쿼리 — failures, confirmed facts, hypotheses 상태별 조회
---

# gido:sponte:query

mem.md의 내용을 세분화하여 쿼리합니다.

## 사용법

```bash
gido sponte query --track code --failures      # Bad Patterns + DISCARD/CRASH
gido sponte query --track code --confirmed     # Confirmed Facts
gido sponte query --track code --hypotheses    # Active Hypotheses (proposed/testing)
gido sponte query --track spec --confirmed     # spec 트랙 Confirmed Facts
```

## 플래그

- `--track <spec|code>` — 대상 트랙 (필수)
- `--failures` — Bad Patterns + Rejected Hypotheses + DISCARD/CRASH 실험
- `--confirmed` — Confirmed Facts 목록
- `--hypotheses` — Active Hypotheses를 상태별([proposed]/[testing]) 그룹화
