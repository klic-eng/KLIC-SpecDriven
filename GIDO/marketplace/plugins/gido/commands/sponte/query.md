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

# /gido:sponte:query

memory.md의 내용을 세분화하여 쿼리합니다.

## 요구사항 (EARS + RFC 2119)

### Confirmed Facts 쿼리

🟢 **[G-SFR-QUERY-001]** MVP
WHEN 사용자가 `--confirmed` 플래그를 지정하면,
시스템은 memory.md의 `confirmed_facts` 섹션 전체를 **MUST** 출력한다.
각 항목은 `[RN]` 태그와 함께 표시한다.

### Failures 쿼리

🟢 **[G-SFR-QUERY-002]** MVP
WHEN 사용자가 `--failures` 플래그를 지정하면,
시스템은 다음을 **MUST** 통합 출력한다:
- memory.md의 `bad_patterns` 섹션
- memory.md의 `rejected_hypotheses` 섹션
- experiments.jsonl에서 DISCARD/CRASH 판정인 실험 목록

### Hypotheses 쿼리

🟢 **[G-SFR-QUERY-003]** MVP
WHEN 사용자가 `--hypotheses` 플래그를 지정하면,
시스템은 memory.md의 `active_hypotheses`를 상태별로 그룹화하여 **MUST** 출력한다:
- `[proposed]` 그룹: 아직 테스트되지 않은 가설
- `[testing:RN]` 그룹: 라운드 N에서 테스트 중인 가설

### 가설 상태 전이

🔵 **[G-SFR-QUERY-004]** Core
시스템은 가설의 생명주기를 다음 상태 전이로 **SHOULD** 추적한다:

```
[proposed] → [testing:RN] → confirmed (→ confirmed_facts로 이동)
                          → rejected (→ rejected_hypotheses로 이동)
```

`HypothesisState` enum:
- `Proposed` — 제안됨, 미테스트
- `Testing(u32)` — 라운드 번호와 함께 테스트 중

파싱 정규식: `^\[(proposed|testing:R(\d+))\]\s*(.+)$`

### 추가 memory.md 섹션

🔵 **[G-SFR-QUERY-005]** Core
시스템은 다음 memory.md 섹션도 쿼리 가능하도록 **SHOULD** 지원한다:
- `useful_patterns` — 유효한 실험 패턴
- `strategy_skills` — 전략 사이클에서 학습된 스킬
- `open_questions` — 미해결 질문

## memory.md 섹션 참조

`Memory` 구조체 필드와 memory.md 섹션의 매핑:

| Memory 필드 | memory.md 섹션 | 설명 |
|-------------|----------------|------|
| `confirmed_facts` | ## Confirmed Facts | KEEP 판정으로 확인된 사실 |
| `active_hypotheses` | ## Active Hypotheses | 현재 활성 가설 ([proposed]/[testing:RN]) |
| `rejected_hypotheses` | ## Rejected Hypotheses | DISCARD/CRASH로 기각된 가설 |
| `bad_patterns` | ## Bad Patterns | 반복 실패 패턴 (wasted_attempts 계산에 사용) |
| `useful_patterns` | ## Useful Patterns | 성공적 실험 패턴 |
| `open_questions` | ## Open Questions | 미해결 질문 |
| `strategy_skills` | ## Strategy Skills | 전략 사이클에서 학습된 스킬 |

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

## 참조 파일

| 파일 | 경로 | 설명 |
|------|------|------|
| memory.md | `.gido/sponte/{track}/memory.md` | 학습된 지식 (쿼리 대상) |
| experiments.jsonl | `.gido/sponte/{track}/experiments.jsonl` | 실험 결과 (--failures에서 사용) |
