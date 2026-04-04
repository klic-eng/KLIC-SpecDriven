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

# /gido:sponte:run - Sponte Experiment Cycle

## Overview

Ratio -> Modus -> Corpus -> metric -> Veritas -> Belief Update 실험 사이클을 시작한다.
Modus는 가설을 무작위 적대적 관점에서 도전하여 품질을 검증한다.
`--strategy` 플래그로 전략 사이클 자동 전환을, `--parallel N`으로 병렬 실행을 활성화할 수 있다.

## 요구사항 (EARS + RFC 2119)

🟢 **[G-SFR-SPONTE-001]** MVP
WHEN 사용자가 `gido sponte run --track <track>` 커맨드를 실행하면,
시스템은 Ratio→Modus→Corpus→Metric→Veritas→Belief Update 사이클을 **MUST** 시작한다.

🟢 **[G-SFR-SPONTE-002]** MVP
WHEN `--rounds`가 생략된 경우,
시스템은 사용자가 Ctrl+C로 중단할 때까지 무한 루프를 **MUST** 유지한다 (NEVER STOP).

🟢 **[G-SFR-SPONTE-003]** MVP
WHEN Veritas가 DISCARD 또는 CRASH를 판정하면,
시스템은 `git reset --hard`로 실험 전 커밋으로 **MUST** 롤백한다.

🔵 **[G-SFR-SPONTE-004]** Core
WHEN `--parallel N` 플래그가 지정된 경우,
시스템은 N개 git worktree를 생성하고 가설을 병렬 실행 후 최고 KEEP을 cherry-pick **MUST** 한다.

🔵 **[G-SFR-SPONTE-005]** Core
WHEN metric.toml에 `[[guards]]` 섹션이 정의된 경우,
시스템은 주 메트릭 KEEP 후에도 guard 조건 위반 시 DISCARD로 **MUST** 강등한다.

🔵 **[G-SFR-SPONTE-006]** Core
WHEN metric.toml에 `[instrument]` 섹션이 정의된 경우,
시스템은 instrument_score가 threshold 미만이면 주 메트릭 개선을 **MUST** 차단한다 (Dual-Score).

🟢 **[G-SFR-SPONTE-007]** MVP
WHEN Veritas가 KEEP을 판정하면,
시스템은 git diff로 실제 변경이 존재하는지 **MUST** 검증한다 (Post-KEEP 검증).

🔵 **[G-SFR-SPONTE-008]** Core
WHEN memory.md가 200줄을 초과하면 경고를, 400줄을 초과하면 자동 프루닝을 **MUST** 수행한다.

🔵 **[G-SFR-SPONTE-009]** Core
WHEN `--strategy` 플래그가 지정된 경우,
시스템은 설정된 간격(기본 30회)마다 Contra→Radix 전략 사이클을 **MUST** 실행한다.

🟡 **[G-SFR-SPONTE-010]** Product
WHEN 실험이 완료되면,
시스템은 크로스 트랙 인사이트를 추출하여 다른 트랙에 **SHOULD** 공유한다.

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

## Parallel Mode (--parallel N)

`--parallel N` 지정 시 N개 워커가 격리된 환경에서 동시 실행:

```
1. ProcessLock 획득 (PID-file 기반, WSL 9P 호환)
2. Ratio: N개 가설 일괄 생성 (## Hypothesis 1..N 형식)
   - 부족 시 패딩, 초과 시 트렁케이트
3. N개 git worktree 생성 (worktrees/w{id}, --lock 플래그)
4. 각 워커에 task.json 배포 (file-based queue, atomic write)
5. 병렬 실행: Corpus → Metric → Veritas (각 worktree에서 독립)
6. 결과 수집 (timeout 적용, 부분 결과 허용)
7. 최고 KEEP 선택 (direction 기준) → cherry-pick to main
8. Worktree 리셋 → 다음 라운드
```

**안전장치:**
- PID-file 기반 ProcessLock — 동시 실행 방지 (stale 프로세스 감지)
- WorkerGuard (RAII) — panic 시에도 워커 프로세스 kill 보장
- File-based queue — WSL 9P 파일시스템 호환 (소켓 대신 파일)
- 터미널 스폰: Ghostty → Restty → tmux → cmux → Zellij → subprocess(폴백)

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

## Dual-Score (Instrument Readiness)

metric.toml에 `[instrument]`로 측정 도구 자체의 품질을 정의:

```toml
[instrument]
name = "test_reliability"
command = "python eval/check_eval_health.py"
extract_pattern = "(\\d+\\.?\\d*)"
threshold = 0.8
```

- instrument_score < threshold → 도구를 먼저 개선 (주 메트릭 개선 차단)
- instrument_score ≥ threshold → 주 메트릭 개선 모드로 전환
- 메트릭 게이밍 방지 (에이전트가 측정 도구를 조작하는 것 차단)

## Memory Auto-Pruning

| 줄 수 | 동작 |
|-------|------|
| < 200 | 정상 |
| 200~400 | 경고 로그 출력 |
| > 400 | 자동 프루닝 (오래된 rejected hypothesis, 중복 bad pattern 제거) |

## NEVER STOP Principle

`--rounds`를 지정하지 않으면 사용자가 Ctrl+C로 중단할 때까지 무한 루프.
중단 후 `gido sponte resume`으로 이어받기 가능.

## Strategy Auto-Switch

`--strategy` 플래그 사용 시:
- 기본 30회마다 자동으로 전략 사이클 실행
- Contra 조기 호출 조건 충족 시에도 자동 전환
- 3회 연속 미개선 시 Lateral Thinking 모드 자동 트리거
- 전략 Hard Cap (10회 연속 미개선) 도달 시 일시정지 + 보고

## Cross-Track Insight Sharing

실험 완료 시 아키텍처 관련 인사이트(module, structure, pattern, architecture 키워드)를 자동 추출하여 다른 트랙의 memory.md에 공유한다.
