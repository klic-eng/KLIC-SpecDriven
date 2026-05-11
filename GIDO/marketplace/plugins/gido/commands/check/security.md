---
name: gido:check:security
description: OWASP Top 10 기반 보안 취약점 검사
cli_command: gido check security <path>
category: check
arguments:
  - name: path
    description: File or directory to scan
    required: true
    type: string
  - name: --severity
    description: Minimum severity to report (low, medium, high, critical)
    required: false
    type: string
  - name: --owasp
    description: Check OWASP Top 10 only
    required: false
    type: boolean
  - name: --secrets
    description: Check hardcoded secrets only
    required: false
    type: boolean
  - name: --fix
    description: Auto-fix safe issues only
    required: false
    type: boolean
  - name: --verbose
    description: Detailed output with line numbers
    required: false
    type: boolean
examples:
  - command: gido check security src/
    description: Security scan on src directory
  - command: gido check security src/ --severity high
    description: Report only high and critical issues
  - command: gido check security . --secrets
    description: Scan for hardcoded secrets only
related:
  - gido:check:compliance
  - gido:check:quality
  - gido:code:review
workflows:
  - name: "Security Check Workflow"
    steps:
      - gido:code:create
      - gido:check:security
      - gido:code:fix
      - gido:check:compliance
---

# OWASP Top 10 기반 보안 취약점 검사

## Overview

Scan code for security vulnerabilities including OWASP Top 10, injection attacks, hardcoded secrets, and common security anti-patterns.

**Core principle**: Security is not optional. Vulnerabilities are liabilities.

## When to Use
- After implementing authentication/authorization
- Handling user input
- Working with secrets/API keys

> 📎 [Check Security (Reference)](references/check-security-reference.md)

## Steps

1. **OWASP Top 10 스캔** — SQL Injection, XSS, 인증 취약점, 민감 데이터 노출, SSRF 등 확인
2. **시크릿 하드코딩 탐지** — API 키, 비밀번호, 토큰 패턴 검색 (K-SEC-001)
3. **의존성 CVE 확인** — 알려진 취약점이 있는 패키지 버전 탐지 (K-SEC-003)
4. **결과 리포트** — 파일, 라인, 취약점 유형, 심각도, 수정 방법 명시
5. CRITICAL 취약점은 즉시 수정 필요; HIGH는 PR 전 수정; MEDIUM/LOW는 `/gido:code:fix` 사용

## Tips

- **Scan Early**: Security checks during development
- **Fix CRITICAL First**: Prioritize by severity
- **Use --fix**: Auto-fix safe issues
- **Check Dependencies**: Run regularly for CVEs
- **Review Secrets**: Never commit keys/tokens

> 📎 [Troubleshooting](references/troubleshooting.md)


> 📎 [Exit Codes](references/exit-codes.md)
