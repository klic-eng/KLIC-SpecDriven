---
name: gido:harness:coord
description: GIDO harness 조율 - 요청을 triage/plan/build/ux/verify/review로 라우팅
cli_command: gido harness <request>
category: harness
arguments:
  - name: request
    description: 자연어 작업 요청
    required: true
    type: string
examples:
  - command: gido harness "인증 기능 추가"
    description: 인증 기능 추가 요청을 자동 라우팅
  - command: gido harness "로그인 페이지 UI 개선"
    description: UX 관련 요청을 UX 트랙으로 라우팅
related:
  - gido:harness:triage
  - gido:harness:plan
  - gido:harness:build
  - gido:harness:ux
  - gido:harness:verify
  - gido:harness:review
---

# GIDO harness 조율 - 요청을 triage/plan/build/ux/verify/review로 라우팅

## Overview

사용자 요청을 분석하여 적절한 harness 트랙으로 라우팅하고 결과를 수렴하는 조율 에이전트.

## 라우팅 규칙

| 요청 유형 | 라우팅 대상 | 예시 |
|-----------|------------|------|
| 새 기능/작업 요청 | triage → plan → build | "인증 추가" |
| UI/UX 관련 | triage → ux → verify | "로그인 화면 개선" |
| 품질/보안 검증 | verify | "보안 점검" |
| 리뷰 | review | "이번 스프린트 리뷰" |
| 모호한 요청 | triage (분류 후 재라우팅) | "이거 고쳐" |

## 워크플로우

```
요청 → triage(분류) → [coord가 직접 이해 후] → 라우팅
  ├─ 기능 구현: plan → build → verify → review
  ├─ UX 작업:  ux ‖ plan(병렬 가능) → verify
  ├─ 검증만:   verify
  └─ 리뷰:     review

Verify FAIL → build(retry 1) → verify
           → build(retry 2) → verify
           → 인간 에스컬레이션
```

## 핵심 원칙: Synthesis Before Dispatch

Triage 결과를 그대로 전달하지 않는다.
Coord가 직접 읽고 이해한 뒤, 정확한 파일 경로/스펙명/검증 포인트를 포함한 지시로 변환한다.
