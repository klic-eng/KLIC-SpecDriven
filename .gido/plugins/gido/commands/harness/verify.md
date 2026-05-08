---
name: gido:harness:verify
description: GIDO harness 검증 - veritas 패턴으로 quality/security/spec/verify 게이트 수행
cli_command: gido harness verify [target]
category: harness
arguments:
  - name: target
    description: 검증 대상 (파일 경로 또는 스펙명)
    required: false
    type: string
examples:
  - command: gido harness verify
    description: 프로젝트 전체 품질 게이트 수행
  - command: gido harness verify "user-auth"
    description: user-auth 스펙 준수 검증
related:
  - gido:harness:coord
  - gido:harness:build
---

# GIDO harness 검증 - veritas 패턴으로 quality/security/spec/verify 게이트 수행

## Overview

veritas 패턴으로 quality/security/spec/verify 게이트를 수행한다.

## 판정

| 판정 | 조건 | 다음 액션 |
|------|------|-----------|
| **PASS** | Must Fix 없음, Should Fix 3개 이하 | coord → Phase Complete Gate → tasks.md ✅ 마킹 → review |
| **PARTIAL** | Must Fix 없음, Should Fix 4개 이상 | coord → build에 Should Fix 전달 → 재실행 → 재검증 → PASS 후 ✅ 마킹 |
| **FAIL** | Must Fix 1개 이상 | coord → build에 Must Fix 전달 → retry (최대 3회) → 3회 FAIL시 에스컬레이션 |

> **PASS 없이는 tasks.md ✅ 마킹 없다. ✅ 마킹 없이는 다음 Phase 없다.**

## 게이트 (적대적 프로브 포함)

| 게이트 | 검증 내용 | 프로브 |
|--------|----------|--------|
| quality | 코드 품질, 복잡도, 린트 | `cargo clippy -- -D warnings` |
| security | OWASP Top 10, 시크릿 노출 | `grep -rn "unwrap()"` + 하드코딩 검색 |
| spec | EARS + RFC 2119 준수 | 구현 vs spec 1:1 대조 |
| verify | 테스트 통과, 빌드 성공 | `cargo test -- --nocapture 2>&1` |

모든 지적에는 `file:line` 또는 터미널 출력을 첨부한다.
