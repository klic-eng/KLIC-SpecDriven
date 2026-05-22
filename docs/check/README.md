# `/gido:check` namespace

**역할**: 품질·보안·규제·합리화 검사

**커맨드 수**: 6

> ⚠️ Auto-generated from `GIDO/marketplace/plugins/gido/commands/check/*.md`.
> 편집은 소스 파일에서 하고 `python3 GIDO/scripts/gen-namespace-docs.py`를 다시 실행하세요.

## 🗺️ 한눈에 보는 흐름

```mermaid
flowchart TD
    target([구현 완료]) --> spec([/gido:check:spec/])
    target --> quality([/gido:check:quality/])
    target --> security([/gido:check:security/])
    target --> compliance([/gido:check:compliance/])
    target --> redflags([/gido:check:red-flags/])
    spec --> gate([/gido:check:gate/])
    quality --> gate
    security --> gate
    compliance --> gate
    redflags --> gate
    gate -->|pass| ship([code:ship])
    gate -.->|fail| target
```

## 🔎 빠른 인덱스

| 커맨드 | 설명 |
|--------|------|
| [`/gido:check:compliance`](#gido-check-compliance) | AI 기본법(K-LAW) 준수 검사 |
| [`/gido:check:gate`](#gido-check-gate) | CI/CD 품질 게이트 통과 여부 검사 |
| [`/gido:check:quality`](#gido-check-quality) | 코드 품질 분석 — 복잡도, 중복, 린트 |
| [`/gido:check:red-flags`](#gido-check-red-flags) | 합리화 패턴 감지 및 차단 |
| [`/gido:check:security`](#gido-check-security) | OWASP Top 10 기반 보안 취약점 검사 |
| [`/gido:check:spec`](#gido-check-spec) | EARS + RFC 2119 스펙 문법 검증 |

---

## `/gido:check:compliance`

> Verify code complies with GIDO Constitution v3.0 (Chapter 9: Development Principles) and Korean AI Basic Law 2026 (Chapter 10: AI Ethics & Safety).

**CLI**: `gido check compliance <action> [path]`

**💡 사용 시점**:

- After implementing feature
- Before creating pull request
- In CI/CD pipeline as quality gate

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `action` | string | — | Action to perform (check, pii, deepfake, scan, project, report, constitution) |
| `path` | string | — | File or directory to check |
| `--chapter9` | boolean | — | Check Chapter 9 GIDO development principles only |
| `--chapter10` | boolean | — | Check Chapter 10 Korean AI Basic Law only |
| `--strict` | boolean | — | Strict mode (warnings as errors) |
| `--verbose` | boolean | — | Detailed output |

**예시**:

```bash
# Check entire project compliance
gido check compliance project
# PII scan on user directory
gido check compliance pii src/user/
# Full constitution check in strict mode
gido check compliance constitution . --strict
```

**연관 커맨드**: `/gido:check:quality` · `/gido:check:security` · `/gido:harness:verify`

**워크플로우** — *Compliance Workflow*:

`/gido:code:create` → `/gido:check:compliance` → `/gido:check:security` → `/gido:harness:verify`

---

## `/gido:check:gate`

> Rust CLI의 `gido check gate` 명령으로 품질 게이트를 실행한다. TRUST 점수, 커버리지, critical/high 위반 수를 기준으로 자동화 파이프라인에서 PASS/FAIL을 판단한다.

**CLI**: `gido check gate [options]`

**💡 사용 시점**:

- In CI/CD pipeline (pre-merge)
- Before creating pull request
- Automated quality enforcement
**Note**: See skill file for additional references.

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `--path` | string | — | 검사 대상 경로 (기본값 현재 디렉토리) |
| `--strict` | boolean | — | 엄격 모드로 품질 게이트 실행 |
| `--min-trust` | number | — | 최소 TRUST 점수 임계값 |
| `--min-coverage` | number | — | 최소 테스트 커버리지 임계값 |
| `--max-critical` | number | — | 허용할 최대 critical 위반 수 |
| `--max-high` | number | — | 허용할 최대 high 위반 수 |
| `--json` | boolean | — | 결과를 JSON으로 출력 |
| `--continue-on-fail` | boolean | — | 게이트 실패 시에도 프로세스 종료 코드를 0으로 유지 |

**예시**:

```bash
# 기본 품질 게이트 실행
gido check gate
# 엄격 모드와 최소 TRUST 점수로 검사
gido check gate --strict --min-trust 0.8
# 특정 경로를 JSON 출력으로 검사
gido check gate --path GIDO/src --json
```

**연관 커맨드**: `/gido:check:quality` · `/gido:check:compliance` · `/gido:check:security` · `/gido:harness:verify`

**워크플로우** — *CI/CD Quality Gate*:

`/gido:check:gate` → `/(pass) → Build & Deploy` → `/(fail) → Block merge`

---

## `/gido:check:quality`

> Analyze code quality against 10 rules covering complexity, security, maintainability, and best practices. Provides actionable improvement suggestions.

**CLI**: `gido check quality [path]`

**💡 사용 시점**:

- After implementing feature
- Before code review
- When complexity increases

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `path` | string | — | File or directory to check (default: .) |
| `--max-complexity` | number | — | Maximum cyclomatic complexity threshold |
| `--max-nesting` | number | — | Maximum nesting depth threshold |
| `--max-function-size` | number | — | Maximum function size in lines |
| `--severity` | string | — | Minimum severity to report (low, medium, high, critical) |
| `--verbose` | boolean | — | Detailed output with line numbers |

**예시**:

```bash
# Check entire project quality
gido check quality
# Check src with stricter complexity limit
gido check quality src/ --max-complexity 8
# Report only high and critical issues
gido check quality . --severity high
```

**연관 커맨드**: `/gido:check:compliance` · `/gido:check:security` · `/gido:code:review` · `/gido:code:fix`

**워크플로우** — *Quality Check Workflow*:

`/gido:code:create` → `/gido:check:quality` → `/gido:code:fix` → `/gido:code:review`

---

## `/gido:check:red-flags`

> AI 에이전트가 프로세스를 우회하려 할 때 감지하고 차단합니다. superpowers의 "Red Flags" 철학을 기반으로 합니다.

**CLI**: `gido check red-flags`

**💡 사용 시점**:

- 모든 작업 시작 전
- 코드 작성 전
- "건너뛰기" 제안 시

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `--context` | string | — | Current context to check for red flags |

**예시**:

```bash
# Check current work for red flags
gido check red-flags
# Check specific context
gido check red-flags --context "skipping tests for now"
```

**연관 커맨드**: `/gido:code:tdd` · `/gido:code:debug` · `/gido:harness:verify`

**워크플로우** — *Red Flag Detection*:

`/Detect rationalization pattern` → `/Alert user` → `/Suggest correct approach`

---

## `/gido:check:security`

> Scan code for security vulnerabilities including OWASP Top 10, injection attacks, hardcoded secrets, and common security anti-patterns.

**CLI**: `gido check security <path>`

**💡 사용 시점**:

- After implementing authentication/authorization
- Handling user input
- Working with secrets/API keys

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `path` | string | ✅ | File or directory to scan |
| `--severity` | string | — | Minimum severity to report (low, medium, high, critical) |
| `--owasp` | boolean | — | Check OWASP Top 10 only |
| `--secrets` | boolean | — | Check hardcoded secrets only |
| `--fix` | boolean | — | Auto-fix safe issues only |
| `--verbose` | boolean | — | Detailed output with line numbers |

**예시**:

```bash
# Security scan on src directory
gido check security src/
# Report only high and critical issues
gido check security src/ --severity high
# Scan for hardcoded secrets only
gido check security . --secrets
```

**연관 커맨드**: `/gido:check:compliance` · `/gido:check:quality` · `/gido:code:review`

**워크플로우** — *Security Check Workflow*:

`/gido:code:create` → `/gido:check:security` → `/gido:code:fix` → `/gido:check:compliance`

---

## `/gido:check:spec`

> Validate spec files for EARS + RFC 2119 format compliance, completeness, and clarity. Catches common issues before implementation.

**CLI**: `gido check spec [name]`

**💡 사용 시점**:

- After writing or editing spec requirements
- Before starting implementation
- After modifying existing spec

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `name` | string | — | Spec name to validate |
| `--strict` | boolean | — | Treat warnings as errors |
| `--fix` | boolean | — | Auto-fix common issues |

**예시**:

```bash
# Validate user-auth spec format
gido check spec user-auth
# Validate all specs with strict mode
gido check spec --strict
```

**연관 커맨드**: `/gido:spec` · `/gido:code:create` · `/gido:harness:plan`

**워크플로우** — *Spec Validation Workflow*:

`/gido:spec` → `/gido:check:spec` → `/gido:harness:plan` → `/gido:code:create`

---

**상위 인덱스**: [docs/COMMANDS.md](../COMMANDS.md) · **워크플로우**: [README.md](../../README.md)
