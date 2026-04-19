---
name: gido:harness:supervisor
description: GIDO harness 관제 - 요청을 intake/decision/delivery/ux/assurance/review로 라우팅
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
  - harness:intake
  - harness:decision
  - harness:delivery
  - harness:ux
  - harness:assurance
  - harness:review
---

# /harness:supervisor - Harness Supervisor

## Overview

사용자 요청을 분석하여 적절한 harness 트랙으로 라우팅하고 결과를 수렴하는 관제 에이전트.

## 라우팅 규칙

| 요청 유형 | 라우팅 대상 | 예시 |
|-----------|------------|------|
| 새 기능/작업 요청 | intake → decision → delivery | "인증 추가" |
| UI/UX 관련 | intake → ux → assurance | "로그인 화면 개선" |
| 품질/보안 검증 | assurance | "보안 점검" |
| 리뷰/회고 | review | "이번 스프린트 리뷰" |
| 모호한 요청 | intake (정규화 후 재라우팅) | "이거 고쳐" |

## 워크플로우

```
요청 → intake(정규화) → 라우팅
  ├─ 기능 구현: decision → delivery → assurance
  ├─ UX 작업: ux → assurance
  ├─ 검증만: assurance
  └─ 리뷰: review
```
