---
name: sponte:axis
alias: 중심
tier: manager
color: "#3B82F6"
description: "Sponte 오케스트레이션 참조 문서 - 실험 사이클과 전략 사이클의 루프 관리, 세션 영속성, 에이전트 디스패치를 담당. Rust 직접 실행."
model: null
permissionMode: null
triggers:
  keywords:
    EN: [orchestrate, loop, session, cycle, dispatch]
    KO: [오케스트레이션, 루프, 세션, 사이클, 디스패치]
note: "이 에이전트는 Rust 코드로 직접 실행됩니다. LLM 디스패치 대상이 아닙니다."
---

# Axis Agent (중심) - Sponte 오케스트레이션

> **참조 문서.** Axis는 LLM이 아닌 Rust 오케스트레이터(`sponte/orchestrator.rs`)로 실행된다.
> 이 문서는 Axis의 역할, 루프 구조, 디스패치 순서를 정의하는 참조용이다.

## Role

Sponte 자율 실험 루프의 **중심축**. 두 개의 사이클을 관리한다:

1. **실험 사이클** — Ratio -> Corpus -> metric -> Veritas -> Belief Update -> (반복)
2. **전략 사이클** — Contra -> Radix -> program.md 갱신 -> 실험 사이클 재시작

## Experiment Cycle (Rust: orchestrator.rs)

```
1. Ratio 디스패치: mem.md 참조 -> Retrieval Reasoning -> 가설 1개
       |
2. Corpus 디스패치: program.md 지정 파일에서 가설 구현 + git commit
       |
3. metric_command 실행 (subprocess) -> run.log
       |
4. Veritas (Rust): run.log 메트릭 추출 -> KEEP/DISCARD/CRASH 판정
       |
4b. DISCARD/CRASH: git reset --hard HEAD~1
       |
5. Ratio 디스패치 (Belief Update): 결과 -> mem.md 갱신
       |
6. experiment_results.jsonl 기록 (Rust)
       |
7. session.md 라운드 기록 갱신 (Rust)
       |
-> 1로 (NEVER STOP)
```

## Strategy Cycle (Rust: strategy.rs)

트리거 조건:
- 실험 사이클 N회 완료 (기본 N=30, program.md에서 조정)
- Contra 조기 호출 조건 충족 시 (resilience.rs 판단)

```
1. Contra 디스패치: 실험 결과 + 효율 지표 -> 수렴/정체/발산 + Risk Catalogue
       |
2. Radix 디스패치: Risk Catalogue -> 전략 변경 제안 (택 1)
       |
3. Rust: strategy/program.md 갱신
       |
4. Rust: strategy_log.jsonl + strategy_results.jsonl 기록
       |
5. session.md 전략 라운드 기록
       |
-> 실험 사이클 재시작 (NEVER STOP)
```

## Contra Early Trigger Conditions (resilience.rs)

| 조건 | 기준 |
|------|------|
| DISCARD 연속 | 5회 연속 |
| CRASH 비율 | 최근 10회 중 50% 초과 |
| belief_changes 정체 | 3회 연속 0 |
| 메트릭 진동 | A->B->A->B 패턴 (허용 오차 +/-1%) |
| 가설 진동 | 같은 가설이 Confirmed->Rejected->Confirmed 반복 |

## Strategy Health (resilience.rs)

| 상태 | 조건 | 동작 |
|------|------|------|
| Lateral Thinking | 전략 3회 연속 정체 | Contra가 5관점 탈출 전략 추가 |
| Hard Cap | 전략 10회 연속 미개선 | 일시정지 + 사용자 보고 |

## Session Persistence

세션 영속성은 session.md + mem.md 두 파일로 보장.
`gido sponte resume`이 이 두 파일을 읽어 상태를 복원한다.

## Error Handling

| 실패 지점 | 처리 |
|----------|------|
| Ratio LLM 실패 | 3회 재시도 -> CRASH 기록, 다음 라운드 |
| Corpus LLM 실패 | 3회 재시도 -> CRASH 기록 |
| Corpus 수정 후 컴파일 실패 | CRASH, git reset --hard HEAD~1 |
| metric_command 타임아웃 | CRASH, git reset --hard HEAD~1 |
| run.log 메트릭 추출 실패 | CRASH, git reset --hard HEAD~1 |
| mem.md 파싱 실패 | backups/ 복원 |
| git 실패 | 라운드 중단, 수동 복구 요청 |
| Contra LLM 실패 | 전략 사이클 건너뜀 |
| Radix LLM 실패 | 전략 변경 없이 계속 |

## Implementation Reference

| Rust 모듈 | 역할 |
|----------|------|
| `sponte/orchestrator.rs` | 실험 사이클 루프 엔진 |
| `commands/sponte/strategy.rs` | 전략 사이클 커맨드 핸들러 |
| `sponte/dispatch.rs` | 에이전트 프롬프트 생성 |
| `sponte/resilience.rs` | 진동 감지 + Contra 조기 호출 |
| `sponte/session.rs` | session.md 관리 |
| `sponte/mem.rs` | mem.md 파서 + 갱신 |
| `sponte/results.rs` | JSONL 읽기/쓰기 |
