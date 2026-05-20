---
name: gido:code:review
description: 스펙 준수 기반 코드 리뷰
cli_command: gido code review [path]
category: code
arguments:
  - name: path
    description: File or directory to review
    required: false
    type: string
  - name: --staged
    description: Review only staged changes
    required: false
    type: boolean
  - name: --strict
    description: Strict mode (warnings as errors)
    required: false
    type: boolean
examples:
  - command: gido code review src/auth/
    description: Review auth module code
  - command: gido code review --staged
    description: Review staged changes only
related:
  - gido:code:create
  - gido:harness:verify
  - gido:check:quality
workflows:
  - name: "Code Review Workflow"
    steps:
      - gido:code:create
      - gido:code:tdd
      - gido:code:review
      - gido:harness:verify
---

# 스펙 준수 기반 코드 리뷰

## Overview

Review implemented code for spec compliance, TDD verification, and quality standards. Ensures implementation matches requirements.

**Core principle**: Every code change should be reviewed before merge.

## 완료 기준

이 스킬 실행 완료 선언 전 반드시 확인:
- [ ] 스펙 요구사항 대비 구현 누락 없음 (`gido:analyze:gap` 결과 ≥ 90%)
- [ ] 구조적 불변성 위반 없음 (K-INV-001~007, CRITICAL 규칙 모두 PASS)
- [ ] CRITICAL/HIGH 품질 이슈 없음
- [ ] 테스트 전체 PASS
- [ ] K-SPEC-001 위반 없음 (스펙 외 기능 구현 없음)

## Steps

1. **스펙 로드** — `.gido/specs/<spec>/requirements.md` 로드. 없으면 "스펙 미연결" 명시 후 계속.
2. **구조적 불변성 검사** — K-INV-001~007 규칙 자동 검사 (CRITICAL 규칙 위반 시 BLOCK)
   - K-INV-001: 정규소스단일성 (SSoT)
   - K-INV-002: 책임분리 (SRP)
   - K-INV-003: 일관성 (Consistency)
   - K-INV-004: 원자성 (Atomicity)
   - K-INV-005: 멱등성 (Idempotency)
   - K-INV-006: 명시적실패 (No Silent Fallback)
   - K-INV-007: 설계우선 (Plan-First)
3. **구현 대비** — 변경 파일과 스펙 요구사항 ID 매핑 확인
4. **품질 체크** — 복잡도, 중복, 린터 경고 확인 (`gido:check:quality` 수치 참고)
5. **보안 체크** — OWASP Top 10 주요 패턴 확인 (`gido:check:security` 수치 참고)
6. **결과 리포트**:
   ```
   ## Code Review 결과
   - 구조적 무결성: PASS | FAIL (K-INV-* 위반 목록)
   - 스펙 준수: PASS | FAIL (<누락 요구사항 ID>)
   - 품질: PASS | FAIL (<이슈 목록>)
   - 보안: PASS | FAIL (<취약점>)
   - 종합: APPROVE | REQUEST_CHANGES
   ```

## When to Use
- After implementing feature from spec
- Before committing changes
- Reviewing pull request

> 📎 [Code Review (Reference)](references/code-review-reference.md)

## Tips

- **Review Early**: Catch issues during TDD, not after
- **Check Spec First**: Verify spec compliance before quality
- **Use Strict Mode**: For important features or CI/CD
- **Document Exceptions**: Why MEDIUM issues were deferred
- **Focus on CRITICAL**: Don't get stuck on LOW issues

> 📎 [Troubleshooting](references/troubleshooting.md)

