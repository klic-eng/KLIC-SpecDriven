---
name: gido:sponte:setup
description: Sponte 자율 실험 루프 셋업 - 인터뷰 기반으로 .gido/sponte/ 디렉토리 구조를 생성
cli_command: gido sponte setup --track <spec|code>
category: sponte
arguments:
  - name: --track
    description: "트랙 선택: spec (스펙 품질 최적화) 또는 code (코드 메트릭 최적화)"
    required: true
    type: string
examples:
  - command: gido sponte setup --track spec
    description: 스펙 트랙 셋업 (TRUST+ 복합 점수 기반)
  - command: gido sponte setup --track code
    description: 코드 트랙 셋업 (사용자 정의 메트릭 기반)
related:
  - gido:sponte:run
  - gido:sponte:status
---

# /gido:sponte:setup - Sponte Setup

## Overview

인터뷰 형식으로 실험 대상, 메트릭, 제약 조건을 수집하여 `.gido/sponte/<track>/` 디렉토리 구조를 생성한다.
`claude` CLI 바이너리 존재를 검증하고, program.md + metric_definition.toml + mem.md + session.md를 초기화한다.

## Setup Interview

### 파일 탐색 (인터뷰 시작 전 필수)

질문 1번 전에, 현재 프로젝트의 소스 파일 구조를 탐색하여 후보 목록을 제시한다:

```
## 프로젝트 소스 파일 구조

### 디렉토리별 파일 수
src/sponte/     — 18 files (.rs)
src/commands/   — 12 files (.rs)
src/mapping/    — 4 files (.rs)
src/analyzers/  — 4 files (.rs)
...

### 주요 모듈 (수정 가능 후보)
1. src/sponte/     — 자율 실험 루프 (18 .rs)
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
2. 메트릭 실행 커맨드 (필수)
3. 메트릭 추출 패턴 (필수)
4. 메트릭 방향 (필수: lower_is_better / higher_is_better)
5. KEEP 임계값 (기본: 0.0)
6. 실험당 시간 예산 (기본: 60초)
7. 전략 사이클 간격 (기본: 30회)
8. 수정 불가 파일 (선택)
9. 제약 조건 (선택)

## Generated Structure

```
.gido/sponte/<track>/
  eval/metric_definition.toml
  meta_eval/meta_eval.toml
  strategy/program.md
  strategy/metric_weights.toml
  strategy/strategy_log.jsonl
  mem.md
  session.md
  results/
  backups/
```

## Prerequisites

- `claude` CLI가 PATH에 존재해야 합니다 (에이전트 디스패치용)
- `.gido/` 디렉토리가 초기화되어 있어야 합니다
