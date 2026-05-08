---
name: gido:sponte:run
description: Sponte 실험 사이클 시작 - Ratio->Corpus->Veritas 루프를 자율 실행
cli_command: gido sponte run --track <spec|code> [--rounds N] [--strategy] [--parallel N]
category: sponte
arguments:
  - name: --track
    description: "트랙 선택: spec 또는 code"
    required: true
    type: string
  - name: --rounds
    description: 실행할 라운드 수 (생략 시 NEVER STOP)
    required: false
    type: number
  - name: --strategy
    description: 실험 + 전략 사이클 자동 전환 활성화
    required: false
    type: boolean
  - name: --parallel
    description: "병렬 워커 수 (2~4). 지정 시 N개 가설을 동시 실행, 최고 KEEP만 cherry-pick"
    required: false
    type: integer
examples:
  - command: gido sponte run --track code
    description: 코드 트랙 실험 사이클 (무한 루프)
  - command: gido sponte run --track spec --rounds 10
    description: 스펙 트랙 10라운드만 실행
  - command: gido sponte run --track code --strategy
    description: 코드 트랙 실험 + 전략 자동 전환
  - command: gido sponte run --track code --parallel 3
    description: 3개 워커 병렬 실험 (git worktree 격리)
related:
  - gido:sponte:setup
  - gido:sponte:strategy
  - gido:sponte:resume
  - gido:sponte:status
---

# Sponte 실험 사이클 시작 - Ratio->Corpus->Veritas 루프를 자율 실행


## Experiment Cycle (단일 워커)

```
0. Safety: pre-experiment commit hash 저장 (롤백 기준점)
1. Ratio: memory.md 읽기 (Strategy Skills 우선 참조) -> Retrieval Reasoning -> 가설 1개
   - [RN] 태그로 기존 사실 인용 필수
   - Diversity 규칙: 다른 파일, 다른 접근법
   - Tool call 예산: 5-15회
1.5. Modus: Ratio 가설을 무작위 적대적 관점에서 도전 (APPROVE/REVISE/REJECT)
   - Perspective Roulette: Security, Performance, Maintainability, UX, Edge Cases, Domain Logic (round % 6)
   - APPROVE → 원본 가설 진행, REVISE → 수정된 가설 사용, REJECT → Crash 기록 후 다음 라운드
   - Fail-open: LLM/파싱 실패 시 APPROVE fallback
2. Corpus: goal.md 지정 파일에서 가설 구현 + auto-commit
   - Tool call 예산: 15-20회, $0.5 USD 상한
   - 미커밋 변경 존재 시 자동 커밋
3. Metric: metric_command 실행 (timeout 적용)
   - crash_pattern 매칭 시 즉시 CRASH
   - Dual-Score: instrument check → 미달 시 주 메트릭 차단
4. Veritas: KEEP/DISCARD/CRASH 판정
   - 첫 라운드: 무조건 KEEP (베이스라인)
   - strict improvement: > (not >=)
   - Post-KEEP 검증: git diff로 실제 변경 확인
   - Guard check: 보조 메트릭 위반 시 KEEP→DISCARD 강등
4b. DISCARD/CRASH: git reset --hard {pre_commit_hash}
5. Belief Update: Ratio가 memory.md 갱신
   - KEEP: confirmed fact 추가 + Strategy Skill 추출
   - DISCARD: rejected hypothesis 이동 + bad pattern 기록
   - CRASH: crash 원인 기록
   - 자동 프루닝: 200줄 경고, 400줄 강제 축소
6. experiments.jsonl에 기록 (metric, verdict, commit, reasoning_quality, wasted_attempts, belief_changes)
7. session.md 라운드 기록 갱신
   → 1로 (NEVER STOP)
```

## Guard System

metric.toml에 `[[guards]]`로 보조 메트릭을 정의:

```toml
[[guards]]
name = "clippy_warnings"
command = "cargo clippy --message-format=short 2>&1 | grep -c 'warning'"
extract_pattern = "(\\d+)"
max_threshold = 0    # 0개 이하여야 통과
```

- 주 메트릭이 KEEP이어도 guard 위반 시 **DISCARD로 강등**
- 코드 트랙 기본 guard: clippy warnings

## NEVER STOP Principle

`--rounds`를 지정하지 않으면 사용자가 Ctrl+C로 중단할 때까지 무한 루프.
중단 후 `gido sponte resume`으로 이어받기 가능.


## Overview

Ratio -> Modus -> Corpus -> metric -> Veritas -> Belief Update 실험 사이클을 시작한다.
Modus는 가설을 무작위 적대적 관점에서 도전하여 품질을 검증한다.
`--strategy` 플래그로 전략 사이클 자동 전환을, `--parallel N`으로 병렬 실행을 활성화할 수 있다.

> 📎 [Reference](references/sponte-run-reference.md)
