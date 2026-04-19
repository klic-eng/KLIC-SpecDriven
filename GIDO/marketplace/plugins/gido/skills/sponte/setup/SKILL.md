---
name: gido:sponte:setup
description: Sponte 자율 실험 루프 셋업 - 인터뷰 기반으로 .gido/sponte/ 디렉토리 구조를 생성
cli_command: gido sponte setup --track <spec|code> [--preset <name>]
category: sponte
arguments:
  - name: --track
    description: "트랙 선택: spec (스펙 품질 최적화) 또는 code (코드 메트릭 최적화)"
    required: true
    type: string
  - name: --preset
    description: "프리셋 선택 (code 트랙만): frontend, sql, skill, prompt, build, api, test-coverage, fix"
    required: false
    type: string
examples:
  - command: gido sponte setup --track spec
    description: 스펙 트랙 셋업 (TRUST+ 복합 점수 기반)
  - command: gido sponte setup --track code
    description: 코드 트랙 셋업 (인터뷰 기반 커스텀 메트릭)
  - command: gido sponte setup --track code --preset frontend
    description: 프론트엔드 UI 프리셋으로 빠른 셋업
related:
  - gido:sponte:run
  - gido:sponte:status
---

# /gido:sponte:setup - Sponte Setup

## Overview

인터뷰 형식으로 실험 대상, 메트릭, 제약 조건을 수집하여 `.gido/sponte/<track>/` 디렉토리 구조를 생성한다.
`claude` CLI 바이너리 존재를 검증하고, goal.md + metric.toml + memory.md + session.md를 초기화한다.

## 요구사항 (EARS + RFC 2119)

🟢 **[G-SFR-SETUP-001]** MVP
WHEN 사용자가 `gido sponte setup --track <track>` 커맨드를 실행하면,
시스템은 인터뷰를 통해 설정을 수집하고 `.gido/sponte/<track>/` 디렉토리를 **MUST** 생성한다.

🟢 **[G-SFR-SETUP-002]** MVP
WHEN 셋업이 완료되면,
시스템은 goal.md, metric.toml, memory.md, session.md, experiments.jsonl을 **MUST** 생성한다.

🔵 **[G-SFR-SETUP-003]** Core
WHEN `--preset` 플래그가 지정된 경우,
시스템은 프리셋의 기본값(metric_command, extract_pattern, direction, guards)을 **MUST** 적용하고 인터뷰를 축소한다.

🔵 **[G-SFR-SETUP-004]** Core
WHEN code 트랙에서 guard 메트릭이 필요한 경우,
시스템은 metric.toml의 `[[guards]]` 섹션을 **SHOULD** 자동 추가한다 (코드 트랙 기본: clippy warnings).

## Setup Interview

### 파일 탐색 (인터뷰 시작 전 필수)

질문 1번 전에, 현재 프로젝트의 소스 파일 구조를 탐색하여 후보 목록을 제시한다:

```
## 프로젝트 소스 파일 구조

### 디렉토리별 파일 수
src/sponte/     — 23 files (.rs)
src/commands/   — 12 files (.rs)
src/mapping/    — 4 files (.rs)
src/analyzers/  — 4 files (.rs)
...

### 주요 모듈 (수정 가능 후보)
1. src/sponte/     — 자율 실험 루프 (23 .rs)
2. src/mapping/    — 스펙↔코드 매핑 (4 .rs)
3. src/commands/   — CLI 핸들러 (12 .rs)
4. web/src/        — React 프론트엔드
...
```

- spec 트랙: `.gido/specs/` 하위 스펙 파일 목록을 탐색
- code 트랙: 프로젝트 `src/` 하위 디렉토리별 파일 수와 주요 모듈 목록을 탐색
- 사용자가 번호 또는 경로로 선택할 수 있도록 출력

### spec 트랙

1. 대상 스펙 파일 경로 (필수) — 위 목록에서 선택 또는 직접 입력
2. 메트릭 가중치 (기본: TRUST+ 0.4, EARS 0.3, 완전성 0.2, 헌법 0.1)
3. KEEP 임계값 (기본: 0.0)
4. 전략 사이클 간격 (기본: 30회)
5. 수정 불가 영역 (선택)
6. 제약 조건 (선택)

### code 트랙

1. 수정 대상 파일 경로 (필수) — 위 목록에서 선택 또는 직접 입력
2. 메트릭 실행 커맨드 (필수, 프리셋 시 자동)
3. 메트릭 추출 패턴 (필수, 프리셋 시 자동)
4. 메트릭 방향 (필수: lower_is_better / higher_is_better, 프리셋 시 자동)
5. KEEP 임계값 (기본: 0.0)
6. 실험당 시간 예산 (기본: 60초)
7. 전략 사이클 간격 (기본: 30회)
8. Guard 메트릭 (선택, 프리셋에 따라 자동 포함)
9. Instrument (Dual-Score) 설정 (선택)
10. 수정 불가 파일 (선택)
11. 제약 조건 (선택)

## Presets (code 트랙 전용)

`--preset` 지정 시 메트릭 설정을 자동 적용:

| Preset | 설명 | Metric Command | Direction | Guard |
|--------|------|---------------|-----------|-------|
| `frontend` | 프론트엔드 UI 자율 개선 | `node eval/collect_metrics.js` | higher_is_better | — |
| `sql` | SQL 쿼리 최적화 | `python eval/run_benchmark.py` | lower_is_better | — |
| `skill` | SKILL.md 자율 개선 | `python eval/skill_eval_runner.py` | higher_is_better | — |
| `prompt` | 프롬프트 튜닝 | `python eval/prompt_eval.py` | higher_is_better | — |
| `build` | 빌드 최적화 | `bash eval/build_benchmark.sh` | lower_is_better | test_pass |
| `api` | API 성능 최적화 | `python eval/api_benchmark.py` | lower_is_better | — |
| `test-coverage` | 테스트 커버리지 | `cargo llvm-cov --json` | higher_is_better | — |
| `fix` | 빌드 에러 반복 수정 | `cargo build 2>&1 \| grep -c error` | lower_is_better | — |

프리셋 사용 시에도 수정 대상 파일, 수정 불가 파일, 제약 조건은 인터뷰로 수집한다.

## Generated Structure (Rust 엔진 호환)

```
.gido/sponte/<track>/
  goal.md              # 연구 디렉티브 (목표, 수정 가능/불가 파일, 제약)
  metric.toml          # 메트릭 정의 (command, pattern, direction, guards, instrument)
  memory.md            # 실험 메모리 (confirmed, hypotheses, bad/useful patterns)
  session.md           # 세션 상태 (round, best score, history)
  experiments.jsonl    # 실험 결과 로그
```

**주의**: 이전 버전의 서브디렉토리 구조(`eval/`, `meta_eval/`, `strategy/`, `results/`, `backups/`)는 더 이상 사용하지 않는다. Rust 엔진(`track.rs`)은 트랙 루트의 flat 파일만 읽는다.

## Prerequisites

- `claude` CLI가 PATH에 존재해야 합니다 (에이전트 디스패치용)
- `.gido/` 디렉토리가 초기화되어 있어야 합니다
