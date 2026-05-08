---
name: gido:harness
description: GIDO harness 오케스트레이터 - 요청 분석부터 구현·검증까지 자동 라우팅
cli_command: gido harness <request>
category: harness
arguments:
  - name: request
    description: 자연어 작업 요청
    required: true
    type: string
examples:
  - command: gido harness "인증 기능 추가"
    description: 요청을 자동 분석하여 적절한 트랙으로 라우팅
  - command: gido harness "로그인 페이지 UI 개선"
    description: UX 트랙으로 자동 라우팅
  - command: gido harness review
    description: 최근 작업 리뷰
related:
  - gido:harness:coord
  - gido:harness:triage
  - gido:harness:plan
  - gido:harness:build
  - gido:harness:ux
  - gido:harness:verify
  - gido:harness:review
---

# GIDO harness 오케스트레이터 - 요청 분석부터 구현·검증까지 자동 라우팅

## Overview

사용자 요청을 자동 분석하여 harness 파이프라인으로 라우팅하는 통합 엔트리포인트.

## 하위 스킬

| 스킬 | 역할 |
|------|------|
| /gido:harness:coord | 요청 라우팅 조율 |
| /gido:harness:triage | 요청 분류 |
| /gido:harness:plan | 설계 |
| /gido:harness:build | 구현 |
| /gido:harness:ux | UI/UX 설계 |
| /gido:harness:verify | 검증 |
| /gido:harness:review | 작업 리뷰 |
