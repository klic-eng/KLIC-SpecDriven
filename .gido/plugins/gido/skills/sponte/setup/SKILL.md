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

# Sponte 자율 실험 루프 셋업 - 인터뷰 기반으로 .gido/sponte/ 디렉토리 구조를 생성


## Setup Interview

### 파일 탐색 (인터뷰 시작 전 필수)

질문 1번 전에, 현재 프로젝트의 소스 파일 구조를 탐색하여 후보 목록을 제시한다:

```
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


## Overview

인터뷰 형식으로 실험 대상, 메트릭, 제약 조건을 수집하여 `.gido/sponte/<track>/` 디렉토리 구조를 생성한다.
`claude` CLI 바이너리 존재를 검증하고, goal.md + metric.toml + memory.md + session.md를 초기화한다.

> 📎 [Reference](references/sponte-setup-reference.md)
