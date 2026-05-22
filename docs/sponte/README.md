# `/gido:sponte` namespace

**역할**: 가설→실험→판정 자율 루프

**커맨드 수**: 7

> ⚠️ Auto-generated from `GIDO/marketplace/plugins/gido/commands/sponte/*.md`.
> 편집은 소스 파일에서 하고 `python3 GIDO/scripts/gen-namespace-docs.py`를 다시 실행하세요.

## 🗺️ 한눈에 보는 흐름

```mermaid
flowchart LR
    setup([/gido:sponte:setup/]) --> run([/gido:sponte:run/])
    subgraph cycle [실험 사이클]
        direction LR
        ratio[Ratio<br/>가설] --> corpus[Corpus<br/>구현]
        corpus --> veritas[Veritas<br/>판정]
        veritas -->|KEEP / DISCARD / CRASH| ratio
    end
    run --> cycle
    cycle -.->|정체 감지| strategy([/gido:sponte:strategy/])
    strategy --> run
    cycle --> status([/gido:sponte:status/])
    status --> query([/gido:sponte:query/])
    query --> report([/gido:sponte:report/])
    status -.->|중단 후 재개| resume([/gido:sponte:resume/])
```

## 🔎 빠른 인덱스

| 커맨드 | 설명 |
|--------|------|
| [`/gido:sponte:query`](#gido-sponte-query) | memory.md 세분화 쿼리 — failures, confirmed facts, hypotheses 상태별 조회 |
| [`/gido:sponte:report`](#gido-sponte-report) | Sponte 실험 히스토리 보고서 생성 |
| [`/gido:sponte:resume`](#gido-sponte-resume) | Sponte 세션 이어받기 - session.md + memory.md에서 상태를 복원하여 실험 사이클 재개 |
| [`/gido:sponte:run`](#gido-sponte-run) | Sponte 실험 사이클 시작 - Ratio->Corpus->Veritas 루프를 자율 실행 |
| [`/gido:sponte:setup`](#gido-sponte-setup) | Sponte 자율 실험 루프 셋업 - 인터뷰 기반으로 .gido/sponte/ 디렉토리 구조를 생성 |
| [`/gido:sponte:status`](#gido-sponte-status) | Sponte 양 트랙 현재 상태 요약 |
| [`/gido:sponte:strategy`](#gido-sponte-strategy) | Sponte 전략 사이클 수동 실행 - Contra(의심) -> Radix(재설계) 1회 |

---

## `/gido:sponte:query`

> memory.md 세분화 쿼리 — failures, confirmed facts, hypotheses 상태별 조회

**CLI**: `gido sponte query --track <spec|code> <--failures|--confirmed|--hypotheses>`

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `--track` | string | ✅ | 트랙 선택: spec 또는 code |
| `--failures` | boolean | — | Bad Patterns + Rejected Hypotheses + DISCARD/CRASH 실험 |
| `--confirmed` | boolean | — | Confirmed Facts 목록 |
| `--hypotheses` | boolean | — | Active Hypotheses를 상태별 그룹화 |

**예시**:

```bash
# 코드 트랙 실패 패턴 조회
gido sponte query --track code --failures
# 스펙 트랙 확인된 사실 조회
gido sponte query --track spec --confirmed
# 코드 트랙 가설 상태별 조회
gido sponte query --track code --hypotheses
```

**연관 커맨드**: `/gido:sponte:status` · `/gido:sponte:report` · `/gido:sponte:run`

---

## `/gido:sponte:report`

> 실험 히스토리를 요약한 보고서를 생성한다. `SponteReport` 구조체를 기반으로 점수 추이, KEEP/DISCARD/CRASH 분포, 효율 지표, 핵심 학습(memory.md)을 포함.

**CLI**: `gido sponte report [--track <spec|code>]`

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `--track` | string | — | 트랙 선택 (생략 시 양 트랙) |

**예시**:

```bash
# 양 트랙 전체 보고서
gido sponte report
# 스펙 트랙만 보고서
gido sponte report --track spec
# 코드 트랙만 보고서
gido sponte report --track code
```

**연관 커맨드**: `/gido:sponte:status` · `/gido:sponte:run` · `/gido:sponte:strategy`

---

## `/gido:sponte:resume`

> 이전 세션을 이어받아 실험 사이클을 재개한다. session.md와 memory.md만 있으면 **누구든** (다른 Claude 인스턴스도) 이어받기 가능.

**CLI**: `gido sponte resume --track <spec|code>`

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `--track` | string | ✅ | 트랙 선택: spec 또는 code |

**예시**:

```bash
# 코드 트랙 세션 이어받기
gido sponte resume --track code
# 스펙 트랙 세션 이어받기
gido sponte resume --track spec
```

**연관 커맨드**: `/gido:sponte:run` · `/gido:sponte:status` · `/gido:sponte:strategy`

---

## `/gido:sponte:run`

> Ratio -> Modus -> Corpus -> metric -> Veritas -> Belief Update 실험 사이클을 시작한다. Modus는 가설을 무작위 적대적 관점에서 도전하여 품질을 검증한다. `--strategy` 플래그로 전략 사이클 자동 전환을, `--parallel N`으로 병렬 실행을 활성화할 수 있다.

**CLI**: `gido sponte run --track <spec|code> [--rounds N] [--strategy] [--parallel N]`

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `--track` | string | ✅ | 트랙 선택: spec 또는 code |
| `--rounds` | number | — | 실행할 라운드 수 (생략 시 NEVER STOP) |
| `--strategy` | boolean | — | 실험 + 전략 사이클 자동 전환 활성화 |
| `--parallel` | integer | — | 병렬 워커 수 (2~4). 지정 시 N개 가설을 동시 실행, 최고 KEEP만 cherry-pick |

**예시**:

```bash
# 코드 트랙 실험 사이클 (무한 루프)
gido sponte run --track code
# 스펙 트랙 10라운드만 실행
gido sponte run --track spec --rounds 10
# 코드 트랙 실험 + 전략 자동 전환
gido sponte run --track code --strategy
# 3개 워커 병렬 실험 (git worktree 격리)
gido sponte run --track code --parallel 3
```

**연관 커맨드**: `/gido:sponte:setup` · `/gido:sponte:strategy` · `/gido:sponte:resume` · `/gido:sponte:status`

---

## `/gido:sponte:setup`

> 인터뷰 형식으로 실험 대상, 메트릭, 제약 조건을 수집하여 `.gido/sponte/<track>/` 디렉토리 구조를 생성한다. `claude` CLI 바이너리 존재를 검증하고, goal.md + metric.toml + memory.md + session.md를 초기화한다.

**CLI**: `gido sponte setup --track <spec|code> [--preset <name>]`

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `--track` | string | ✅ | 트랙 선택: spec (스펙 품질 최적화) 또는 code (코드 메트릭 최적화) |
| `--preset` | string | — | 프리셋 선택 (code 트랙만): frontend, sql, skill, prompt, build, api, test-coverage, fix |

**예시**:

```bash
# 스펙 트랙 셋업 (TRUST+ 복합 점수 기반)
gido sponte setup --track spec
# 코드 트랙 셋업 (인터뷰 기반 커스텀 메트릭)
gido sponte setup --track code
# 프론트엔드 UI 프리셋으로 빠른 셋업
gido sponte setup --track code --preset frontend
```

**연관 커맨드**: `/gido:sponte:run` · `/gido:sponte:status`

---

## `/gido:sponte:status`

> spec 트랙과 code 트랙의 현재 상태를 요약하여 출력한다. 세션이 없는 트랙은 "미설정"으로 표시.

**CLI**: `gido sponte status`

**예시**:

```bash
# spec + code 양 트랙 현재 상태 출력
gido sponte status
```

**연관 커맨드**: `/gido:sponte:run` · `/gido:sponte:report` · `/gido:sponte:resume`

---

## `/gido:sponte:strategy`

> Contra → Radix 전략 사이클을 수동으로 1회 실행한다. 실험 결과를 분석하여 전략 방향을 의심하고(Contra), 전략을 재설계한다(Radix).

**CLI**: `gido sponte strategy --track <spec|code>`

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `--track` | string | ✅ | 트랙 선택: spec 또는 code |

**예시**:

```bash
# 코드 트랙 전략 사이클 1회 실행
gido sponte strategy --track code
# 스펙 트랙 전략 사이클 1회 실행
gido sponte strategy --track spec
```

**연관 커맨드**: `/gido:sponte:run` · `/gido:sponte:status` · `/gido:sponte:report`

---

**상위 인덱스**: [docs/COMMANDS.md](../COMMANDS.md) · **워크플로우**: [README.md](../../README.md)
