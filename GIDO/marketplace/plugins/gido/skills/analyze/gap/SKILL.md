---
name: analyze:gap
description: 스펙 대비 구현 누락 갭 분석
cli_command: gido analyze gap [spec]
category: analyze
arguments:
  - name: spec
    description: Spec name to analyze (analyzes all if omitted)
    required: false
    type: string
  - name: --output
    description: Save analysis result to file
    required: false
    type: string
  - name: --format
    description: Output format (markdown, json, html)
    required: false
    type: string
  - name: --detailed
    description: Include detailed gap breakdown
    required: false
    type: boolean
  - name: --flat
    description: Flat list output without Lacuna ladder (legacy compatible)
    required: false
    type: boolean
  - name: --json
    description: JSON output for CI/CD integration
    required: false
    type: boolean
examples:
  - command: gido analyze gap user-auth
    description: Analyze user-auth spec with Lacuna ladder display
  - command: gido analyze gap user-auth --flat
    description: Flat list output without ladder (legacy compatible)
  - command: gido analyze gap user-auth --json
    description: JSON output for CI/CD pipelines
  - command: gido analyze gap --format json --output gap.json
    description: Export gap analysis as JSON
  - command: gido analyze gap user-auth --detailed
    description: Detailed breakdown of missing requirements
related:
  - gido:analyze:mapping
  - gido:analyze:sync
  - gido:code:create
  - gido:code:review
workflows:
  - name: "Gap Analysis Workflow"
    steps:
      - gido:spec
      - gido:code:create
      - gido:analyze:gap
      - (gap found) → gido:code:create or gido:tdd
      - gido:verify
---

# /gido:analyze:gap - Spec vs Implementation Gap Analysis

## Overview

Analyze the gap between spec requirements and actual implementation. Calculates match percentage and identifies missing, extra, or partially implemented features.

**Core principle**: What's specified must be implemented. What's implemented must be specified.

## Gap Analysis Rules

갭 분석은 추측이 아니라 스펙과 구현의 차이를 근거로 판단한다.
각 갭 판단에는 최소한 다음 중 두 가지 이상 근거를 제시해야 한다:

- 스펙 요구사항
- 실제 코드 구현 상태
- 테스트 또는 실행 결과
- 누락/부분구현을 보여주는 직접 증거

## When to Use

**Use when:**
- After feature implementation
- Before code review
- Verifying spec compliance
- Sprint completion checks
- Legacy code documentation

**Don't use when:**
- Just checking test coverage (use test runner directly)
- Spec doesn't exist yet (use `/gido:spec` first)
- Quick quality check (use `/gido:check:quality` instead)

## Output Format

갭 분석 결과는 다음 순서를 따른다:

1. **Evidence** — 어떤 요구사항이 있고, 현재 구현이 어디까지 와 있는지
2. **Rebuttal / Limits** — 이미 구현되었을 가능성, 해석 차이, 추가 확인 필요 부분
3. **Conclusion** — 미구현, 부분구현, 구현완료 중 최종 판단

## Counter-Check

각 갭 판정에 대해, "실은 이미 다른 위치에서 구현된 것 아닌가?"를 최소 한 번 검토한다.
반례 가능성이 크면 확정 판정 대신 추가 확인 대상으로 남긴다.

## CLI Command

```bash
gido analyze gap [spec] [options]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `spec` | string | No | Spec name to analyze (analyzes all if omitted) |

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--output` | string | Save analysis result to file | stdout |
| `--format` | string | Output format: markdown, json, html | markdown |
| `--detailed` | flag | Include detailed gap breakdown | false |
| `--flat` | flag | Flat list without Lacuna ladder | false |
| `--json` | flag | JSON output for CI/CD | false |

## Match Rate Criteria

| Match Rate | Status | Color | Action |
|------------|--------|-------|--------|
| **90%+** | ✅ Matched | Green | Complete |
| **70-89%** | ⚠️ Partial Match | Yellow | Improvement recommended |
| **< 70%** | 🔴 Mismatch | Red | Auto-improvement recommended |

## Gap Categories

### 1. Missing Requirements

Specified in requirements.md but NOT implemented:

```markdown
### Missing: 2 requirements

| ID | Requirement | Tier | Status |
|----|-------------|------|--------|
| G-SFR-AUTH-003 | Token refresh mechanism | Core | Not implemented |
| G-SER-API-002 | Rate limiting on login | Core | Not implemented |

**Action**: Implement using `/gido:code:create` or `/gido:tdd`
```

### 2. Extra Features

Implemented but NOT in requirements.md:

```markdown
### Extra: 1 feature

| Feature | Location | Issue |
|---------|----------|-------|
| Caching layer | src/cache.rs | Not in spec (G-SPEC-001 violation) |

**Action**: Remove or add to requirements.md
```

### 3. Partially Implemented

Requirements partially met:

```markdown
### Partial: 1 requirement

| ID | Requirement | Progress | Missing |
|----|-------------|----------|---------|
| G-SFR-AUTH-002 | Password hashing | 70% | No salt, weak rounds |

**Action**: Complete implementation
```

## Usage Examples

### Single Spec Analysis

```bash
gido analyze gap user-auth
```

**출력:**
```markdown
## 갭 분석: user-auth

### 요약
| 메트릭 | 값 |
|--------|-------|
| 스펙의 요구사항 | 8 |
| 구현된 요구사항 | 6 |
| 추가 기능 | 1 |
| 일치율 | 75% |
| 상태 | ⚠️ 부분 일치 |

### 갭 분석

#### 누락된 요구사항 (2)
| ID | 요구사항 | 티어 |
|----|-------------|------|
| G-SFR-AUTH-003 | 토큰 갱신 메커니즘 | Core |
| G-SER-API-002 | 로그인 속도 제한 | Core |

#### 추가 기능 (1)
| 기능 | 위치 |
|---------|----------|
| 캐싱 계층 | src/cache.rs |

#### 부분적으로 구현됨 (0)
부분 구현 없음.

### 권장사항
1. 누락된 요구사항 구현 (G-SFR-AUTH-003, G-SER-API-002)
2. 캐싱 계층 제거 또는 스펙에 추가
3. 누락된 기능에 `/gido:code:create user-auth --tier core` 실행
```

### All Specs Analysis

```bash
gido analyze gap
```

Analyzes gap for all specs in `.gido/specs/`.

### Detailed Analysis

```bash
gido analyze gap user-auth --detailed
```

Includes line-by-line mapping of requirements to code.

### Export as JSON

```bash
gido analyze gap user-auth --format json --output gap.json
```

**출력:**
```json
{
  "spec": "user-auth",
  "match_rate": 75,
  "status": "partial",
  "requirements": {
    "total": 8,
    "implemented": 6,
    "missing": 2,
    "partial": 0
  },
  "extra_features": 1,
  "gaps": [
    {
      "id": "G-SFR-AUTH-003",
      "requirement": "토큰 갱신 메커니즘",
      "status": "missing",
      "tier": "core"
    }
  ]
}
```

## Lacuna Ladder (Eros Algorithm)

Gap analysis includes the **Lacuna 6-Layer Ladder** — a hierarchical quality assessment inspired by Plato's Symposium.

### Layer Structure

| Layer | Name | Category Prefix | Unlock Threshold |
|-------|------|-----------------|-----------------|
| 0 | 기능 (Functional) | G-SFR | - (always unlocked) |
| 1 | 데이터 (Data) | G-DAR | Layer 0 ≥ 70% |
| 2 | 비기능 (Non-Functional) | G-SNR | Layer 1 ≥ 70% |
| 3 | 보안 (Security) | G-SER | Layer 2 ≥ 70% |
| 4 | 검증 (Verification) | G-TER | Layer 3 ≥ 70% |
| 5 | 준수 (Compliance) | G-COR | Layer 4 ≥ 70% |

### Ladder Display (Default)

```
  ╔══ Lacuna Ladder: user-auth ══╗
  ║ ▓▓▓▓▓▓▓▓░░  기능      70%  ║
  ║ ▓▓▓▓░░░░░░  데이터    40%  🔒 ║
  ║ ░░░░░░░░░░  비기능     0%  🔒 ║
  ║ ░░░░░░░░░░  보안       0%  🔒 ║
  ║ ░░░░░░░░░░  검증       0%  🔒 ║
  ║ ░░░░░░░░░░  준수       0%  🔒 ║
  ╚═══════════════════════════════╝
```

### DeficiencySuggestion

Each gap analysis generates actionable suggestions:

| Type | Priority | Condition |
|------|----------|-----------|
| `AddRequirement` | 1 (Critical) | MUST severity + Open |
| `FixLayer` | 2 (Important) | Locked layer with deficiencies |
| `BacklogDefer` | 3 (Backlog) | SHOULD/MAY severity |

### Output Modes

```bash
# Default: Lacuna ladder with suggestions
gido analyze gap user-auth

# Flat: Legacy-compatible list output
gido analyze gap user-auth --flat

# JSON: Machine-readable for CI/CD
gido analyze gap user-auth --json
```

### Eros Cycle

The Eros Algorithm tracks deficiency resolution across cycles:
- Each cycle starts from the lowest layer
- Deficiencies resolved at each layer unlock the next
- Escalated (unresolvable) deficiencies are tracked separately
- Cycle history stored in `.gido/data/deficiency/history.jsonl`

## Gap Analysis Process

### 1. Load Spec

```bash
# Reads .gido/specs/{spec}/requirements.md
```

### 2. Parse Requirements

Extracts all requirements with:
- Requirement ID (G-XXX-YYY-ZZZ)
- Tier (MVP/Core/Product/RFP)
- Priority (MUST/SHOULD/MAY)

### 3. Scan Code

Searches implementation for:
- Function names matching requirements
- Test cases covering requirements
- API endpoints for requirements
- Data models for requirements

### 4. Calculate Match

```
Match Rate = (Implemented / Total) × 100

Penalties:
- Missing requirement: -10%
- Extra feature: -5%
- Partial implementation: -5%
```

### 5. Generate Report

Outputs gap analysis with actionable recommendations.

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:analyze:mapping` | View spec-code mappings |
| `/gido:analyze:sync` | Check sync status |
| `/gido:code:create` | Generate missing code |
| `/gido:code:review` | Review before verification |

## Workflow Context

```mermaid
graph LR
    A["/gido:spec"] --> B["/gido:code:create"]
    B --> C["/gido:analyze:gap"]
    C -->|90%+| D["/gido:verify"]
    C -->|<90%| E["Fix Gaps"]
    E --> B
```

## Tips

- **Analyze Early**: Check gap during development
- **Match Rate 90%+**: Target before verification
- **Extra Features**: Violates K-SPEC-001, remove or document
- **Missing Requirements**: Use `/gido:code:create` to implement
- **Track Progress**: Compare match rates over time

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Spec not found" | Check `.gido/specs/{name}/requirements.md` exists |
| "No code found" | Check implementation exists in `src/` |
| "Low match rate" | Implement missing requirements |
| "Extra features detected" | Remove or add to spec |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Analysis complete | Review results |
| 1 | Spec not found | Create spec first |
| 2 | No requirements found | Add requirements to spec |
| 3 | Code not found | Implement feature first |

## Gap Resolution Strategies

### Strategy 1: Implement Missing

```bash
# Auto-generate missing requirements
gido code create user-auth --tier core
```

### Strategy 2: Update Spec

```bash
# Add extra features to spec
gido spec edit user-auth
# Add G-SFR-CACHE-001 for caching layer
```

### Strategy 3: Remove Extra

```bash
# Remove features not in spec
# Manually delete extra code
```

## Match Rate Tracking

Track match rate over time to measure improvement:

```markdown
## Match Rate History

| Date | user-auth | payment-api | admin-panel | Overall |
|------|-----------|-------------|-------------|---------|
| 2026-02-09 | 75% | 60% | 85% | 73% |
| 2026-02-08 | 70% | 55% | 80% | 68% |
| 2026-02-07 | 65% | 50% | 75% | 63% |

**Trend**: +5% weekly improvement 📈
```

## Constitution Compliance

During gap analysis, verify:

| Rule | Check |
|------|-------|
| **K-SPEC-001** | Only spec features implemented |
| **K-SPEC-003** | Scope limited to target tier |
| **K-TDD-002** | Tests exist for implemented features |
