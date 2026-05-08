---
name: gido:sponte:query
description: memory.md 세분화 쿼리 — failures, confirmed facts, hypotheses 상태별 조회
cli_command: gido sponte query --track <spec|code> <--failures|--confirmed|--hypotheses>
category: sponte
arguments:
  - name: --track
    description: "트랙 선택: spec 또는 code"
    required: true
    type: string
  - name: --failures
    description: Bad Patterns + Rejected Hypotheses + DISCARD/CRASH 실험
    required: false
    type: boolean
  - name: --confirmed
    description: Confirmed Facts 목록
    required: false
    type: boolean
  - name: --hypotheses
    description: Active Hypotheses를 상태별 그룹화
    required: false
    type: boolean
examples:
  - command: gido sponte query --track code --failures
    description: 코드 트랙 실패 패턴 조회
  - command: gido sponte query --track spec --confirmed
    description: 스펙 트랙 확인된 사실 조회
  - command: gido sponte query --track code --hypotheses
    description: 코드 트랙 가설 상태별 조회
related:
  - gido:sponte:status
  - gido:sponte:report
  - gido:sponte:run
---

# memory.md 세분화 쿼리 — failures, confirmed facts, hypotheses 상태별 조회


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


memory.md의 내용을 세분화하여 쿼리합니다.

> 📎 [Reference](references/sponte-query-reference.md)
