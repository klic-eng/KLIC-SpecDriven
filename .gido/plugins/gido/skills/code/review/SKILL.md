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
  - command: gido check invariants src/ --verbose
    description: K-INV 불변성 상세 검사
related:
  - gido:code:create
  - gido:harness:verify
  - gido:check:quality
  - gido:check:invariants
workflows:
  - name: "Code Review Workflow"
    steps:
      - gido:code:create
      - gido:code:tdd
      - gido:code:review
      - gido:check:invariants
      - gido:harness:verify
---

# 스펙 준수 기반 코드 리뷰

## Overview

Review implemented code for spec compliance, structural invariants, TDD verification, and quality standards. Ensures implementation matches requirements.

**Core principle**: Every code change should be reviewed before merge.

## 완료 기준

이 스킬 실행 완료 선언 전 반드시 확인:
- [ ] 스펙 요구사항 대비 구현 누락 없음 (`gido:analyze:gap` 결과 ≥ 90%)
- [ ] 구조적 불변성 위반 없음 (`gido check invariants <path>` 실행, CRITICAL 0건)
- [ ] CRITICAL/HIGH 품질 이슈 없음
- [ ] 테스트 전체 PASS
- [ ] K-SPEC-001 위반 없음 (스펙 외 기능 구현 없음)

## Steps

1. **스펙 로드** — `.gido/specs/<spec>/requirements.md` 로드. 없으면 "스펙 미연결" 명시 후 계속.
2. **구조적 불변성 검사 (자동)** — 반드시 `gido check invariants <path>` 실행:
   ```
   gido check invariants <path> --verbose
   ```
   - CRITICAL 위반 시 즉시 BLOCK — 수정 후 재검사 필수
   - HIGH 위반 시 REQUEST_CHANGES — 사유 기록 필수
   - 예외 필요시: 코드에 `gido-allow-k-inv-NNN` 주석 추가 (사유 명시)
3. **구현 대비** — 변경 파일과 스펙 요구사항 ID 매핑 확인
4. **품질 체크** — 복잡도, 중복, 린터 경고 확인 (`gido:check:quality` 수치 참고)
5. **보안 체크** — OWASP Top 10 주요 패턴 확인 (`gido:check:security` 수치 참고)
6. **결과 리포트**:
   ```
   ## Code Review 결과
   - 구조적 무결성: PASS | FAIL (K-INV 점수: NN%, 위반 N건)
   - 스펙 준수: PASS | FAIL (<누락 요구사항 ID>)
   - 품질: PASS | FAIL (<이슈 목록>)
   - 보안: PASS | FAIL (<취약점>)
   - 종합: APPROVE | REQUEST_CHANGES | BLOCK
   ```

## K-INV 불변성 규칙 (헌법 제13장)

| 규칙 | 이름 | 심각도 | 검사 내용 |
|------|------|--------|----------|
| K-INV-001 | 정규소스단일성 | CRITICAL | 같은 설정 항목 중복 정의 |
| K-INV-002 | 책임분리 (SRP) | CRITICAL | 클래스 메서드 수 > 15개 |
| K-INV-003 | 일관성 | HIGH | 메서드명 프리픽스 혼용 |
| K-INV-004 | 원자성 | CRITICAL | 트랜잭션 관리 없음 |
| K-INV-005 | 멱등성 | HIGH | 중복 요청 시 새 ID 생성 |
| K-INV-006 | 명시적실패 | CRITICAL | 빈 catch 블록, 조용한 반환 |
| K-INV-007 | 설계우선 | HIGH | git commit 메시지 부족 |

## Enforcement

| 심각도 | 액션 | 설명 |
|--------|------|------|
| CRITICAL | BLOCK | 즉시 수정 필수 |
| HIGH | REQUEST_CHANGES | 사유 기록 후 수정 |
| MEDIUM | WARN | 권고 사항 |

## When to Use
- After implementing feature from spec
- Before committing changes
- Reviewing pull request
- CI/CD 파이프라인 (`gido check invariants --ci`)

> 📎 [Code Review (Reference)](references/code-review-reference.md)

## Tips

- **Invariants First**: K-INV 검사를 먼저 실행 — CRITICAL 위반은 다른 검사 전 수정
- **Review Early**: Catch issues during TDD, not after
- **Check Spec First**: Verify spec compliance before quality
- **Use Strict Mode**: For important features or CI/CD
- **Document Exceptions**: `gido-allow-k-inv-NNN` 주석으로 예외 명시
- **Focus on CRITICAL**: Don't get stuck on LOW issues

> 📎 [Troubleshooting](references/troubleshooting.md)

