# `/gido:code` namespace

**역할**: TDD·디버깅·리뷰·출하

**커맨드 수**: 8

> ⚠️ Auto-generated from `GIDO/marketplace/plugins/gido/commands/code/*.md`.
> 편집은 소스 파일에서 하고 `python3 GIDO/scripts/gen-namespace-docs.py`를 다시 실행하세요.

## 🗺️ 한눈에 보는 흐름

```mermaid
flowchart LR
    spec([스펙 승인됨]) --> create([/gido:code:create/])
    create --> tdd([/gido:code:tdd/])
    tdd -->|test fail| debug([/gido:code:debug/])
    debug --> fix([/gido:code:fix/])
    fix --> tdd
    tdd -->|test pass| review([/gido:code:review/])
    review --> analyze([/gido:code:analyze/])
    analyze --> ship([/gido:code:ship/])
```

## 🔎 빠른 인덱스

| 커맨드 | 설명 |
|--------|------|
| [`/gido:code:analyze`](#gido-code-analyze) | 코드 구조·의존성·복잡도 분석 |
| [`/gido:code:create`](#gido-code-create) | 스펙 기반 TDD 코드 생성 |
| [`/gido:code:debug`](#gido-code-debug) | 체계적 디버깅 |
| [`/gido:code:fix`](#gido-code-fix) | 품질 이슈 LLM 자동 수정 |
| [`/gido:code:review`](#gido-code-review) | 스펙 준수 기반 코드 리뷰 |
| [`/gido:code:ship`](#gido-code-ship) | 코드 출하 파이프라인 (검증→게이트→테스트→버전→PR) |
| [`/gido:code:tdd`](#gido-code-tdd) | TDD enforcer — RED→GREEN→REFACTOR 단계별 게이트 강제 실행 |
| [`/gido:code:trailer`](#gido-code-trailer) | 커밋 메타데이터 Git 트레일러 생성 (K-EVIDENCE) |

---

## `/gido:code:analyze`

> Analyze codebase dependency structures and relationships. Detects circular dependencies, visualizes module structures, and generates dependency graphs.

**CLI**: `gido code analyze <path> [options]`

**💡 사용 시점**:

- Analyzing code dependencies
- Detecting circular dependencies
- Understanding module structure

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `path` | string | ✅ | Code path to analyze |
| `--format` | string | — | Output format (text, json, dot, svg) |
| `--depth` | number | — | Analysis depth level |

**예시**:

```bash
# Analyze source code dependencies
gido code analyze src/
# Generate DOT graph for visualization
gido code analyze lib/ --format dot
```

**연관 커맨드**: `/gido:analyze:mapping` · `/gido:analyze:gap` · `/gido:analyze:impact`

**워크플로우** — *Code Analysis Workflow*:

`/gido code analyze <path>` → `/Review dependency graph` → `/Identify circular dependencies` → `/gido code analyze <path> --format svg`

---

## `/gido:code:create`

> Generate implementation code from spec requirements using Test-Driven Development. Converts "기도" (prayer/spec) into "아멘" (amen/code).

**CLI**: `gido code create <spec>`

**💡 사용 시점**:

- Implementing a feature from validated spec
- Converting requirements to test code
- Running TDD cycle for spec requirements

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `spec` | string | ✅ | Spec name to generate code from |
| `--tier` | string | — | Target tier (mvp\|core\|product\|rfp) |
| `--task` | string | — | Implement specific task only |
| `--continue` | boolean | — | Continue previous implementation |

**예시**:

```bash
# Generate code for user authentication spec
gido code create user-auth
# Implement MVP tier only
gido code create payment-gateway --tier mvp
```

**연관 커맨드**: `/gido:spec` · `/gido:code:tdd` · `/gido:code:review` · `/gido:harness:verify`

**워크플로우** — *Code Generation Workflow*:

`/gido:spec` → `/gido:check:spec` → `/gido:code:create` → `/gido:code:review` → `/gido:harness:verify`

---

## `/gido:code:debug`

> 5-step systematic debugging process for isolating and fixing bugs. Structured approach replaces trial-and-error with methodical problem-solving.

**CLI**: `gido code debug [file] [options]`

**💡 사용 시점**:

- Investigating bugs
- Analyzing errors
- Understanding failures

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `file` | string | — | File to debug (optional, auto-detects) |
| `--error` | string | — | Specific error message to debug |
| `--trace` | boolean | — | Analyze stack trace |

**예시**:

```bash
# Debug with auto-detection
gido code debug
# Debug specific file
gido code debug src/auth.rs
# Debug specific error
gido code debug --error "TypeError"
```

**연관 커맨드**: `/gido:code:fix` · `/gido:code:review` · `/gido:harness:verify`

**워크플로우** — *Debug Workflow*:

`/gido:code:debug` → `/Identify root cause` → `/Apply minimal fix` → `/gido:harness:verify` → `/Test`

---

## `/gido:code:fix`

> Automatically fix safe quality issues like console.log statements, TODO comments, and formatting problems. Uses dry-run by default for safe preview.

**CLI**: `gido code fix [path] [options]`

**💡 사용 시점**:

- After quality check finds LOW severity issues
- Removing debug statements
- Cleaning up TODO/FIXME comments

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `path` | string | — | File or directory to fix (default: .) |
| `--dry-run` | boolean | — | Preview changes without modifying files |
| `--severity` | string | — | Maximum severity to auto-fix (low, medium, high) |
| `--fix-all` | boolean | — | Fix all safe issues (including formatting) |

**예시**:

```bash
# Preview fixes before applying
gido code fix --dry-run
# Fix safe issues in src directory
gido code fix src/
# Fix all safe issues including formatting
gido code fix . --fix-all
```

**연관 커맨드**: `/gido:check:quality` · `/gido:check:security` · `/gido:code:review`

**워크플로우** — *Auto-Fix Workflow*:

`/gido:check:quality` → `/gido:code:fix --dry-run` → `/Review changes` → `/gido:code:fix` → `/gido:check:quality (verify)`

---

## `/gido:code:review`

> Review implemented code for spec compliance, TDD verification, and quality standards. Ensures implementation matches requirements.

**CLI**: `gido code review [path]`

**💡 사용 시점**:

- After implementing feature from spec
- Before committing changes
- Reviewing pull request

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `path` | string | — | File or directory to review |
| `--staged` | boolean | — | Review only staged changes |
| `--strict` | boolean | — | Strict mode (warnings as errors) |

**예시**:

```bash
# Review auth module code
gido code review src/auth/
# Review staged changes only
gido code review --staged
```

**연관 커맨드**: `/gido:code:create` · `/gido:harness:verify` · `/gido:check:quality`

**워크플로우** — *Code Review Workflow*:

`/gido:spec` → `/gido:code:create` → `/gido:code:review` → `/gido:harness:verify`

---

## `/gido:code:ship`

> 코드 출하 파이프라인 (검증→게이트→테스트→버전→PR)

**CLI**: `gido code ship [options]`

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `--spec` | string | — | Target spec to ship (default: all changed specs) |
| `--tier` | string | — | Target tier threshold (mvp\|core\|product\|rfp) |
| `--skip-review` | boolean | — | Skip pre-landing review (NOT recommended) |
| `--skip-tests` | boolean | — | Skip test execution (ONLY for doc-only changes) |
| `--dry-run` | boolean | — | Preview all steps without executing |
| `--base` | string | — | Override base branch detection |
| `--version-bump` | string | — | Force version bump level (micro\|patch\|minor\|major) |

**예시**:

```bash
# Ship all changes with full pipeline
gido code ship
# Ship specific spec at MVP tier
gido code ship --spec user-auth --tier mvp
# Preview ship pipeline without executing
gido code ship --dry-run
```

**연관 커맨드**: `/gido:code:create` · `/gido:code:review` · `/gido:code:fix` · `/gido:check:gate` · `/gido:harness:verify`

**워크플로우** — *Ship Pipeline*:

`/gido:code:review` → `/gido:check:gate --strict` → `/gido:code:ship`

---

## `/gido:code:tdd`

> TDD enforcer — RED→GREEN→REFACTOR 단계별 게이트 강제 실행

**CLI**: `gido code tdd [feature]`

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `feature` | string | — | 구현할 기능 또는 수정할 버그 |
| `--spec` | string | — | 연결할 스펙 이름 (있을 경우) |
| `--lang` | string | — | 테스트 프레임워크 언어 힌트 (rust\|ts\|py\|go) |

**예시**:

```bash
# user-login 기능에 대한 TDD enforcer 시작
/gido:code:tdd user-login
# 스펙 연결 후 TDD 강제 실행
/gido:code:tdd "결제 실패 시 롤백" --spec payment-gateway
# 스펙 기반으로 다음 미구현 요구사항부터 TDD
/gido:code:tdd --spec user-auth
```

**연관 커맨드**: `/gido:code:create` · `/gido:code:review` · `/gido:check:gate`

**워크플로우** — *TDD Enforcement*:

`/gido:code:tdd` → `/gido:code:review` → `/gido:check:gate`

---

## `/gido:code:trailer`

> 커밋 메시지에 구조화된 git 트레일러를 생성한다. 트레일러는 제약, 의사결정, 리스크에 대한 투명한 메타데이터를 제공한다.

**CLI**: `gido code trailer [options]`

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `--constraint` | string | — | Technical constraints that shaped the solution |
| `--rejected` | string | — | Approaches considered and rejected (with reason) |
| `--directive` | string | — | Intentional deviations from best practices (with justification) |
| `--confidence` | string | — | Confidence level: high \| medium \| low |
| `--scope-risk` | string | — | Blast radius: narrow \| medium \| wide |
| `--not-tested` | string | — | What was NOT tested (transparency) |

**예시**:

```bash
# Interactive trailer generation
gido code trailer
# Quick trailer with key fields
gido code trailer --confidence high --scope-risk narrow
```

**연관 커맨드**: `/gido:code:ship` · `/gido:code:review` · `/gido:check:gate`

**워크플로우** — *Ship Pipeline*:

`/gido:code:review` → `/gido:code:trailer` → `/gido:code:ship`

---

**상위 인덱스**: [docs/COMMANDS.md](../COMMANDS.md) · **워크플로우**: [README.md](../../README.md)
