# `/gido:analyze` namespace

**역할**: 갭·영향·매핑·리뷰 분석

**커맨드 수**: 8

> ⚠️ Auto-generated from `GIDO/marketplace/plugins/gido/commands/analyze/*.md`.
> 편집은 소스 파일에서 하고 `python3 GIDO/scripts/gen-namespace-docs.py`를 다시 실행하세요.

## 🗺️ 한눈에 보는 흐름

```mermaid
flowchart TD
    spec_only([스펙만 있음]) --> gap([/gido:analyze:gap/])
    spec_only --> impact([/gido:analyze:impact/])
    code_only([코드만 있음]) --> reverse([/gido:analyze:reverse/])
    code_only --> learn([/gido:analyze:learn/])
    both([스펙+코드]) --> sync([/gido:analyze:sync/])
    sync --> diff([/gido:analyze:diff/])
    sync --> mapping([/gido:analyze:mapping/])
    both --> review([/gido:analyze:review/])
```

## 🔎 빠른 인덱스

| 커맨드 | 설명 |
|--------|------|
| [`/gido:analyze:diff`](#gido-analyze-diff) | 스펙 변경사항 Git diff 비교 |
| [`/gido:analyze:gap`](#gido-analyze-gap) | 스펙 대비 구현 누락 갭 분석 |
| [`/gido:analyze:impact`](#gido-analyze-impact) | 스펙 변경 시 코드 영향 범위 분석 |
| [`/gido:analyze:learn`](#gido-analyze-learn) | 코드베이스를 인터랙티브 HTML 강좌로 변환 |
| [`/gido:analyze:mapping`](#gido-analyze-mapping) | 스펙↔코드 매핑 현황 조회 |
| [`/gido:analyze:reverse`](#gido-analyze-reverse) | 기존 코드에서 스펙 역추출 |
| [`/gido:analyze:review`](#gido-analyze-review) | 주간 회고(retrospective) — 커밋 히스토리, 스펙 진행률, Sponte 실험 결과 종합 분석. 코드 리뷰가 아님 (코드 리뷰는 gido:code:review) |
| [`/gido:analyze:sync`](#gido-analyze-sync) | 스펙과 코드 간 동기화 상태 확인 |

---

## `/gido:analyze:diff`

> Compare spec changes across Git history. Tracks requirement additions, modifications, and deletions over time.

**CLI**: `gido analyze diff <spec>`

**💡 사용 시점**:

- Reviewing spec changes before commit
- Understanding spec evolution
- Tracking requirement history

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `spec` | string | ✅ | Spec name to compare |
| `--commit` | string | — | Compare against specific commit (default: HEAD~1) |
| `--format` | string | — | Output format (text, json, html) |
| `--stat` | boolean | — | Summary statistics only |

**예시**:

```bash
# Compare user-auth spec with previous commit
gido analyze diff user-auth
# Compare against 3 commits ago
gido analyze diff user-auth --commit HEAD~3
# Generate HTML diff report
gido analyze diff user-auth --format html
```

**연관 커맨드**: `/gido:analyze:gap` · `/gido:analyze:sync` · `/gido:util:export`

**워크플로우** — *Spec Diff Workflow*:

`/Make spec changes` → `/gido:analyze:diff` → `/Review evolution` → `/Commit or adjust`

---

## `/gido:analyze:gap`

> Analyze the gap between spec requirements and actual implementation. Calculates match percentage and identifies missing, extra, or partially implemented features.

**CLI**: `gido analyze gap [spec]`

**💡 사용 시점**:

- After feature implementation
- Before code review
- Verifying spec compliance

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `spec` | string | — | Spec name to analyze (analyzes all if omitted) |
| `--output` | string | — | Save analysis result to file |
| `--format` | string | — | Output format (markdown, json, html) |
| `--detailed` | boolean | — | Include detailed gap breakdown |

**예시**:

```bash
# Analyze user-auth spec vs implementation gap
gido analyze gap user-auth
# Export gap analysis as JSON
gido analyze gap --format json --output gap.json
# Detailed breakdown of missing requirements
gido analyze gap user-auth --detailed
```

**연관 커맨드**: `/gido:analyze:mapping` · `/gido:analyze:sync` · `/gido:code:create` · `/gido:code:review`

**워크플로우** — *Gap Analysis Workflow*:

`/gido:spec` → `/gido:code:create` → `/gido:analyze:gap` → `/(gap found) → gido:code:create or gido:code:tdd` → `/gido:harness:verify`

---

## `/gido:analyze:impact`

> Analyze the impact scope of spec or code changes. Identifies directly and indirectly affected components, tests, and dependencies.

**CLI**: `gido analyze impact <target>`

**💡 사용 시점**:

- Planning spec changes
- Modifying core components
- Before refactoring

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `target` | string | ✅ | Target to analyze (spec:<name> or file:<path>) |
| `--simulate` | boolean | — | Simulation mode without actual changes |
| `--reverse` | boolean | — | Reverse analysis (what affects this target) |
| `--depth` | number | — | Analysis depth level (1-5) |
| `--format` | string | — | Output format (text, json, mermaid, graphviz) |

**예시**:

```bash
# Analyze impact of user-auth spec changes
gido analyze impact spec:user-auth
# Reverse analysis - what affects auth.rs
gido analyze impact file:src/auth.rs --reverse
# Generate mermaid dependency graph
gido analyze impact file:src/auth.rs --format mermaid
```

**연관 커맨드**: `/gido:analyze:mapping` · `/gido:analyze:gap` · `/gido:analyze:diff`

**워크플로우** — *Impact Analysis Workflow*:

`/Plan changes` → `/gido:analyze:impact (forward)` → `/gido:analyze:impact (reverse)` → `/Review affected components` → `/Implement with confidence`

---

## `/gido:analyze:learn`

> 코드베이스를 인터랙티브 HTML 강좌로 변환

**CLI**: `gido analyze learn <path|url>`

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `target` | string | — | 대상 코드베이스 경로 또는 GitHub URL (생략 시 현재 디렉토리) |

**예시**:

```bash
# 현재 프로젝트를 인터랙티브 강좌로 변환
gido analyze learn
# 지정 경로의 프로젝트를 강좌로 변환
gido analyze learn ../my-project
# GitHub 레포를 클론하여 강좌로 변환
gido analyze learn https://github.com/user/repo
```

**연관 커맨드**: `/gido:analyze:reverse` · `/gido:analyze:gap` · `/gido:code:review`

---

## `/gido:analyze:mapping`

> View and query spec-to-code mappings. Find where requirements are implemented and which code implements which requirements.

**CLI**: `gido analyze mapping [options]`

**💡 사용 시점**:

- Finding where a requirement is implemented
- Understanding what a code file implements
- Code navigation

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `--spec` | string | — | Filter by spec name |
| `--code` | string | — | Filter by code file path |
| `--requirement` | string | — | Filter by requirement ID |
| `--output` | string | — | Export mapping to file |

**예시**:

```bash
# Show all mappings for user-auth spec
gido analyze mapping --spec user-auth
# Show what requirements auth.rs implements
gido analyze mapping --code src/auth.rs
# Find where G-SFR-001 is implemented
gido analyze mapping --requirement G-SFR-001
```

**연관 커맨드**: `/gido:analyze:gap` · `/gido:analyze:sync` · `/gido:code:create` · `/gido:code:review`

**워크플로우** — *Mapping Query Workflow*:

`/gido:analyze:mapping` → `/Review implementation locations` → `/Navigate to code` → `/Verify or update`

---

## `/gido:analyze:reverse`

> Reverse-engineer legacy codebases to extract EARS + RFC 2119 spec documents. Analyzes source code or binaries to generate structured requirements.

**CLI**: `gido analyze reverse <action> [target]`

**💡 사용 시점**:

- Documenting legacy codebase
- Onboarding to existing projects
- Spec-driven adoption for legacy systems

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `action` | string | — | Action to perform (scan, binary, review, approve, finalize, languages) |
| `target` | string | — | Path or file to analyze |
| `--name` | string | — | Spec name for generated output |
| `--min-confidence` | number | — | Minimum confidence threshold (0.0-1.0) |

**예시**:

```bash
# Scan source code and generate spec
gido analyze reverse scan src/ --name my-project
# Analyze binary with decompilation graph
gido analyze reverse binary ./app --all --graph
# Review generated spec before approval
gido analyze reverse review my-project
```

**연관 커맨드**: `/gido:spec` · `/gido:check:spec` · `/gido:code:create`

**워크플로우** — *Reverse Engineering Workflow*:

`/gido:analyze:reverse scan` → `/gido:analyze:reverse review` → `/gido:analyze:reverse approve` → `/gido:analyze:reverse finalize`

---

## `/gido:analyze:review`

> 주간 회고(retrospective) — 커밋 히스토리, 스펙 진행률, Sponte 실험 결과 종합 분석. 코드 리뷰가 아님 (코드 리뷰는 gido:code:review)

**CLI**: `gido analyze review [period] [options]`

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `period` | string | — | Time period (7d\|14d\|24h\|30d, default: 7d) |
| `--compare` | boolean | — | Compare with previous same-length window |
| `--sponte` | boolean | — | Include Sponte experiment results |
| `--spec-coverage` | boolean | — | Include spec progress tracking |
| `--team` | boolean | — | Include per-team-member breakdown |

**예시**:

```bash
# Last 7 days review
gido analyze review
# 2-week review with comparison
gido analyze review 14d --compare
# Full review with experiments and specs
gido analyze review 7d --sponte --spec-coverage
```

**연관 커맨드**: `/gido:sponte:status` · `/gido:project:status`

---

## `/gido:analyze:sync`

> Check synchronization status between specs and implementation code. Identifies where specs and code have diverged.

**CLI**: `gido analyze sync [spec]`

**💡 사용 시점**:

- After feature implementation
- Before code review
- Sprint health checks

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `spec` | string | — | Spec name to check (checks all if omitted) |
| `--verbose` | boolean | — | Detailed output with file listings |
| `--fix` | boolean | — | Auto-fix sync issues where possible |
| `--output` | string | — | Save sync status to file |

**예시**:

```bash
# Check sync status for all specs
gido analyze sync
# Detailed sync status for user-auth
gido analyze sync user-auth --verbose
# Auto-fix sync issues
gido analyze sync user-auth --fix
```

**연관 커맨드**: `/gido:analyze:gap` · `/gido:analyze:mapping` · `/gido:code:create` · `/gido:harness:verify`

**워크플로우** — *Sync Check Workflow*:

`/gido:analyze:sync` → `/(issues) → gido:code:create or gido:spec edit` → `/gido:harness:verify`

---

**상위 인덱스**: [docs/COMMANDS.md](../COMMANDS.md) · **워크플로우**: [README.md](../../README.md)
