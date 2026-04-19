---
name: gido:harness:assurance
description: GIDO harness 검증 - veritas 패턴으로 quality/security/spec/verify 게이트 수행
cli_command: gido harness assurance [target]
category: harness
arguments:
  - name: target
    description: 검증 대상 (파일 경로 또는 스펙명)
    required: false
    type: string
examples:
  - command: gido harness assurance
    description: 프로젝트 전체 품질 게이트 수행
  - command: gido harness assurance "user-auth"
    description: user-auth 스펙 준수 검증
related:
  - harness:supervisor
  - harness:delivery
---

# /harness:assurance - Harness Assurance

## Overview

veritas 패턴으로 quality/security/spec/verify 게이트를 수행한다.

## 게이트

| 게이트 | 검증 내용 |
|--------|----------|
| quality | 코드 품질, 복잡도, 린트 |
| security | OWASP Top 10, 시크릿 노출 |
| spec | EARS + RFC 2119 준수 |
| verify | 테스트 통과, 빌드 성공 |
