---
name: gido:harness:ux
description: GIDO harness UX - fde-triage/domain-guide/architect/designer 흐름으로 UI 설계
cli_command: gido harness ux <brief>
category: harness
arguments:
  - name: brief
    description: UX 작업 요청 또는 디자인 브리프
    required: true
    type: string
examples:
  - command: gido harness ux "로그인 화면 리뉴얼"
    description: FDE 파이프라인으로 UI 프로토타입 생성
related:
  - harness:supervisor
  - harness:assurance
  - gido:fde:brainstorm
  - gido:fde:generate
---

# /harness:ux - Harness UX

## Overview

fde-triage → domain-guide → architect → designer 흐름으로 UI 설계와 프로토타입을 수행한다.

## 파이프라인

1. **triage**: 서비스 유형 분류 (3개 실행 트랙)
2. **domain-guide**: 산업/직군별 UX 가이드 적용
3. **architect**: UX 전략, UI 구조, 컴포넌트 체계 설계
4. **designer**: HTML/CSS/JS 프로토타입 생성
