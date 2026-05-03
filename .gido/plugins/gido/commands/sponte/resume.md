---
name: gido:sponte:resume
description: Sponte 세션 이어받기 - session.md + memory.md에서 상태를 복원하여 실험 사이클 재개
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
  - gido:sponte:strategy
---

# /gido:sponte:resume - Sponte Session Resume

## Overview

이전 세션을 이어받아 실험 사이클을 재개한다.
session.md와 memory.md만 있으면 **누구든** (다른 Claude 인스턴스도) 이어받기 가능.

> 📎 [Reference](references/sponte-resume-reference.md)
