---
name: gido:sponte:resume
description: Sponte 세션 이어받기 - session.md + mem.md에서 상태를 복원하여 실험 사이클 재개
cli_command: gido sponte resume --track <spec|code>
category: sponte
arguments:
  - name: --track
    description: "트랙 선택: spec 또는 code"
    required: true
    type: string
examples:
  - command: gido sponte resume --track code
    description: 코드 트랙 세션 이어받기
  - command: gido sponte resume --track spec
    description: 스펙 트랙 세션 이어받기
related:
  - gido:sponte:run
  - gido:sponte:status
---

# /gido:sponte:resume - Sponte Session Resume

## Overview

이전 세션을 이어받아 실험 사이클을 재개한다.
session.md와 mem.md만 있으면 **누구든** (다른 Claude 인스턴스도) 이어받기 가능.

## Resume Process

1. session.md 파싱 -> 현재 라운드, 전략 라운드, 최고 점수 복원
2. mem.md 로드 -> 누적 학습(Confirmed/Rejected/Bad Patterns) 복원
3. experiment_results.jsonl 로드 -> 히스토리 복원
4. 실험 사이클 재개 (다음 라운드부터)

## Session Persistence

세션 영속성은 두 파일로 보장:
- **session.md**: 라운드 기록, 전략 상태, 연구 궤적
- **mem.md**: 누적 학습 (Confirmed Facts, Bad Patterns 등)

중단(Ctrl+C) 후에도 이 두 파일이 자동 저장되어 있으므로 안전하게 이어받기 가능.
