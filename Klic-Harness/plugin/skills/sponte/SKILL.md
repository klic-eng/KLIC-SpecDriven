---
name: sponte
description: Sponte 자율 실험 루프 엔진 — spec/code 트랙 최적화

  트리거:
  - "자율 실험 루프", "autoresearch", "sponte"
  - "스펙 품질 개선", "코드 최적화 루프"
  - "밤새 돌려줘", "keep/revert 루프", "자동으로 개선해줘"
  - "Veritas 판정", "실험 루프 설계", "program.md 만들어줘"
  - 반복 실험으로 무언가를 최적화하려는 모든 경우
  - 자동 측정 가능한 메트릭이 존재하는 최적화 문제
context: fork
---

# Sponte — 자율 실험 루프 엔진

> Karpathy autoresearch의 3파일 원칙 + AgentIR의 Retrieval Reasoning을 결합한 **학습하는 실험 루프**.
> "목적 함수가 있는 모든 프로세스"에 가설 기반 자율 개선 루프를 적용한다.
> Sponte = 라틴어 "자발적으로"

## 적합성 판별

이 스킬을 사용하기 전 3가지 조건을 확인한다:

1. **메트릭이 자동 측정 가능한가?** (숫자로 나오는 벤치마크, 점수, 시간 등)
2. **실험이 자동 실행 가능한가?** (사람 개입 없이 코드 수정 → 측정 반복)
3. **keep/revert 판정이 명확한가?** (숫자 비교로 개선 여부 판단)

3가지 모두 충족하면 Sponte 적합. 아니면 사용자에게 설명하고 대안 제안.

## 2트랙 아키텍처

| 트랙 | 수정 대상 | Veritas 판정 기준 | 변경 기록 |
|------|----------|------------------|----------|
| **spec** | `.gido/specs/*.md` (요구사항) | TRUST+ 복합 점수 (TRUST+×0.4 + EARS×0.3 + 완전성×0.2 + 헌법×0.1) | 구조화 diff (req_id, before/after, reason, category) |
| **code** | 프로젝트 소스 코드 | metric_definition.toml의 사용자 메트릭 | git commit + 가설 설명 |

## 실행 모드

### 모드 1: 셋업

```bash
gido sponte setup --track spec   # 스펙 트랙
gido sponte setup --track code   # 코드 트랙
```

인터랙티브 인터뷰로 `.gido/sponte/<track>/` 구조를 생성한다.
7개 도메인 프리셋 지원: frontend, sql, skill, prompt, build, api, test-coverage

### 모드 2: 실험 사이클 (NEVER STOP)

```bash
gido sponte run --track code              # 무한 루프
gido sponte run --track code --rounds 10  # N회만
gido sponte run --track code --strategy   # 실험 + 전략 자동 전환
```

실험 사이클 흐름:
```
1. Ratio: mem.md 읽기 (Confirmed/Rejected/Bad Patterns)
2. Ratio: Retrieval Reasoning 작성 (AgentIR)
   - What we already know / What remains uncertain
   - Goal of this experiment / What would falsify
3. Ratio: 가설 1개 생성 ([RN] 태그로 mem.md 인용)
4. Modus: 무작위 적대적 관점에서 가설 도전 (APPROVE/REVISE/REJECT)
   - Perspective Roulette: Security, Performance, Maintainability, UX, Edge Cases, Domain Logic
   - REVISE → 수정된 가설 사용, REJECT → Crash 기록 후 다음 라운드
5. mem.md: [proposed] → [testing:RN] 상태 전이
6. Corpus: program.md 지정 파일에서 가설 구현 + git commit
7. Rust: metric_command 실행 → run.log
8. Veritas (Rust): KEEP/DISCARD/CRASH 판정
   - DISCARD/CRASH → git reset --hard {saved_hash}
8. Ratio: Belief Update
   - KEEP → mem.md Confirmed Facts
   - DISCARD → mem.md Rejected Hypotheses
   - CRASH → mem.md Bad Patterns
9. Rust: experiment_results.jsonl 기록 + 효율 지표
10. Rust: session.md 라운드 기록 (reasoning trace)
→ 1로 (NEVER STOP)
```

### 모드 3: 전략 사이클

```bash
gido sponte strategy --track code
```

실험 N회 후 전략 자체를 개선:
```
Contra: 실험 결과 + 효율 지표 분석 → Risk Catalogue
  (정체 3회 시 Lateral Thinking: Contrarian/Hacker/Simplifier/Researcher/Architect)
Radix: 택 1 제안 (목표 변경 OR 가중치 조정 OR 범위 변경)
Rust: program.md 갱신 + strategy_log.jsonl 기록
```

### 모드 4: 세션 관리

```bash
gido sponte resume --track code     # 이전 세션 이어받기
gido sponte status                  # 양 트랙 상태 요약
gido sponte report --track code     # 실험 히스토리 보고서
gido sponte query --track code --failures     # Bad Patterns + DISCARD/CRASH
gido sponte query --track code --confirmed    # Confirmed Facts
gido sponte query --track code --hypotheses   # 가설 상태별 (proposed/testing)
```

## 7 에이전트

| Agent | 역할 | 실행 | 핵심 제약 |
|-------|------|------|----------|
| **sponte:ratio** | Retrieval Reasoning + 가설 생성 + Belief Update | LLM | [RN] 태그 필수, Bad Patterns 먼저 참조 |
| **sponte:modus** | 가설 도전 — 무작위 적대적 관점에서 APPROVE/REVISE/REJECT | LLM | 읽기 전용, 한 번에 하나의 판정, Perspective Roulette (round % 6) |
| **sponte:corpus** | 가설 구현 (유일한 파일 수정자) | LLM | program.md 지정 파일만, eval/ 절대 불가 |
| **sponte:veritas** | KEEP/DISCARD/CRASH 판정 | Rust | 숫자 비교, eval/ 참조만 |
| **sponte:contra** | 전략 의심 + lateral thinking (5관점) | LLM | 리스크만 식별, 대안은 Radix |
| **sponte:radix** | 전략 재설계 (Meta Agent) | Rust/LLM | 한 번에 하나만 변경, eval/metric_definition.toml 수정 가능 (Option D), meta_eval/ 절대 금지 |
| **sponte:axis** | 루프 오케스트레이션 | Rust | 직접 파일 수정 안 함 |

## mem.md — 구조화된 Retrieval Memory

```markdown
## Confirmed Facts
- [R3] 인덱스 힌트 추가 시 30% 감소 확인

## Active Hypotheses
- [proposed] 파티션 프루닝이 효과적일 것
- [testing:R8] 쿼리 재작성이 조인 순서보다 나을 것

## Rejected Hypotheses
- [R2] 병렬 실행 효과 없음 (DISCARD, delta=-2%)

## Bad Patterns (반복 방지)
- [R6] 복합 인덱스 반복 시도 → 3회 연속 DISCARD

## Useful Patterns (재활용)
- CTE 변환이 일관되게 +5~8%

## Strategy Skills (검증된 전략 패턴)
- [S1] infrastructure_first: 인프라 복구를 최적화보다 항상 우선 (SAGE)

## Open Questions
- 파티션 프루닝과 인덱스 힌트를 조합하면 상충하는가?
```

### 가설 상태 머신

```
[proposed] → [testing:RN] → Confirmed Facts 또는 Rejected Hypotheses
```

- Ratio는 [testing] 상태인 가설을 중복 제안하지 않는다
- Rejected된 가설은 Active로 되돌아오지 않는다

## Veritas 판정 기준 계층

```
Level 0  meta_eval/    ← 절대 불변 (어떤 에이전트도 수정 불가)
Level 1  strategy/     ← 전략 사이클에서만 수정 (Radix)
Level 1.5 eval/        ← Radix만 수정 가능 (Option D, Meta Agent 권한). Veritas가 참조.
Level 2  프로젝트 파일  ← 실험 사이클에서만 수정 (Corpus)
```

## Retrieval Efficiency 보조 지표

| 지표 | 측정 방법 |
|------|----------|
| **reasoning_quality** | 가설의 [RN] 태그가 mem.md 항목과 매칭되는 비율 |
| **wasted_attempts** | Bad Patterns과 동일한 실험 횟수 |
| **belief_changes** | 이번 라운드에서 mem.md에 추가/이동된 항목 수 |

## Resilience

### Contra 조기 호출 조건
- DISCARD 5회 연속
- CRASH 비율 50% 초과
- belief_changes 3회 연속 0
- 진동 감지: 메트릭 A→B→A→B (±1% 허용 오차)

### Lateral Thinking (전략 3회 연속 정체 시)

| 관점 | 핵심 질문 |
|------|----------|
| Contrarian | "현재 가정의 반대가 맞다면?" |
| Hacker | "어떤 제약이 실은 가짜인가?" |
| Simplifier | "가장 단순한 해법은?" |
| Researcher | "증거가 실제로 있는가?" |
| Architect | "처음부터 다시 설계한다면?" |

### Hard Cap
- 전략 10회 연속 개선 없음 → 일시정지 + 사용자에게 보고

## .gido/sponte/ 파일 구조

```
.gido/sponte/
├── spec/ (또는 code/)
│   ├── meta_eval/meta_eval.toml     # Level 0
│   ├── eval/metric_definition.toml  # Level 1.5
│   ├── strategy/program.md          # Level 1
│   ├── strategy/metric_weights.toml
│   ├── strategy/strategy_log.jsonl
│   ├── mem.md
│   ├── session.md
│   ├── results/experiment_results.jsonl  # .gitignore
│   ├── results/strategy_results.jsonl    # .gitignore
│   └── backups/                          # .gitignore
└── shared/cross_track_insights.jsonl     # spec↔code 학습 전이
```

## 핵심 규칙

1. 3파일 원칙: eval(고정) + 프로젝트 파일(수정) + program.md(디렉티브)
2. Veritas 판정 기준 계층 — 각 계층은 자기 위를 건드리지 않는다
3. 한 번에 하나의 가설만 테스트
4. 모든 실험을 기록한다 (실패 포함, CRASH도)
5. git이 메모리 — commit/reset으로 추적
6. NEVER STOP — 사용자가 중단할 때까지
7. 실험 전 Retrieval Reasoning 필수
8. mem.md Belief Update 필수
9. Bad Patterns 최우선 참조
10. 세션 영속성 — session.md + mem.md만 있으면 이어받기 가능
11. 메트릭 측정 코드 수정 금지 — 단, Radix Option D로 metric_definition.toml의 threshold/pattern 수정은 허용 (Hyperagents Meta Agent)
12. 단순성 우선 — 동일 개선이면 더 단순한 구현
13. results는 JSONL, git 추적하지 않는다
14. 진동 감지 — 메트릭/가설 반복 시 Contra 조기 호출
15. 가설 상태 머신 — [proposed]→[testing:RN]→Confirmed/Rejected, 중복 제안 금지
16. 전략 Hard Cap — 10회 연속 미개선 시 일시정지

## 학술 근거

| 논문 | Sponte 적용 |
|------|-------------|
| **DGM** (arXiv:2505.22954, ICLR 2026 Oral) | KEEP/DISCARD 경험적 검증 루프 |
| **Hyperagents** (arXiv:2603.19461) | Radix Meta Agent — eval/ 수정 권한 (Option D) |
| **GVU Operator** (arXiv:2512.02731) | Frozen Metric 3계층, "정체 시 검증기 강화" |
| **SAGE** (arXiv:2512.17102) | Strategy Skills — 검증된 전략 패턴 축적/재활용 |

## 참고

- Karpathy autoresearch: https://github.com/karpathy/autoresearch
- 설계서: `docs/superpowers/specs/2026-03-16-gido-sponte-design.md`
- 구현 계획: `docs/superpowers/plans/2026-03-16-gido-sponte-phase{1,2,3,4}.md`
- 학술 레퍼런스: `GIDO/src/sponte/README.md`
