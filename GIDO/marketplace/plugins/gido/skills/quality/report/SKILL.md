---
name: quality:report
description: 프로젝트 전체 품질 종합 리포트
cli_command: gido quality report [options]
category: quality
arguments:
  - name: --format
    description: Output format (json, markdown, html)
    required: false
    type: string
  - name: --output
    description: Output file path
    required: false
    type: string
  - name: --path
    description: Spec directory to analyze
    required: false
    type: string
  - name: --include-details
    description: Include detailed violation lists
    required: false
    type: boolean
examples:
  - command: gido quality report
    description: Generate markdown quality report
  - command: gido quality report --format html --output report.html
    description: Generate HTML report file
  - command: gido quality report --format json --output quality.json
    description: Export JSON for CI/CD
related:
  - gido:check:quality
  - gido:check:compliance
  - gido:check:security
  - gido:code:review
workflows:
  - name: "Quality Reporting Workflow"
    steps:
      - gido:check:quality
      - gido:quality:report
      - Share report with team
      - Track improvements over time
---

# /gido:quality:report - Quality Report Generation

## Overview

Generate comprehensive quality reports with TRUST+ 5 metrics, spec compliance analysis, and actionable recommendations. Multiple output formats for different use cases.

**Core principle**: Measure to improve. Quality reports drive continuous improvement.

## Reporting Rules

품질 리포트는 장황한 설명보다, 확인 가능한 근거와 우선순위가 드러나는 구조를 우선한다.
감상적 요약이나 중복 서술은 줄이고, 관리자가 바로 판단할 수 있는 정보만 남긴다.

## Density Rule

핵심 결론은 가능한 한 짧고 밀도 높게 유지한다.
같은 의미의 반복, 완충 표현, 장식적 문장은 제거하고, 관리 판단에 필요한 정보만 남긴다.

## When to Use

**Use when:**
- Sprint reviews and retrospectives
- Management reporting
- Pull request summary
- Trend analysis over time
- CI/CD quality tracking
- Stakeholder communication

**Don't use when:**
- Quick quality check (use `/gido:check:quality` instead)
- Real-time verification (use `/gido:verify` instead)

## Output Format

품질 리포트는 다음 순서를 따른다:

1. **Evidence** — 관측된 문제, 영향 범위, 관련 규칙 또는 측정 결과
2. **Risk / Limits** — 과대해석 가능성, 예외, 추가 검토 필요 사항
3. **Conclusion** — 우선순위, 권장 조치, 즉시 대응 필요 여부

## CLI Command

```bash
gido quality report [options]
```

## Arguments

No positional arguments. All options are flags.

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--format` | string | Output format: json, markdown, html | markdown |
| `--output` | string | Output file path | stdout |
| `--path` | string | Spec directory to analyze | .gido/specs |
| `--include-details` | flag | Include detailed violation lists | false |

## Report Structure

### 1. Executive Summary
- Overall score (0-100)
- Spec count
- Total violations
- Status (Excellent/Good/Fair/Poor)

### 2. TRUST+ 10 Detailed Scores
- Traceability (Requirements → Code mapping)
- Tested (Test coverage)
- Rapid (CI/CD speed)
- Readable (Code clarity)
- User-centric (User value focus)
- Unified (Consistent patterns)
- Standard (EARS + RFC 2119)
- Secured (Security requirements)
- Test-driven (TDD compliance)
- Trackable (Progress tracking)

### 3. TRUST+ 5 Weighted Scores (20% each)
| Category | Weight | Description |
|----------|--------|-------------|
| **T_map** | 20% | Traceability - Requirements mapped to code |
| **R_syntax** | 20% | EARS + RFC 2119 syntax compliance |
| **U_std** | 20% | Standard templates and structure |
| **S_sec** | 20% | Security requirements coverage |
| **T_cov** | 20% | Test coverage and quality |

### 4. Spec-by-Spec Breakdown
- Spec ID, name, tier
- Individual TRUST+ 5 scores
- Violation counts by severity

### 5. Recommendations
- Prioritized improvement actions
- Low-scoring categories focus
- Best practice suggestions

## Usage Examples

### Markdown Report (Default)

```bash
gido quality report
```

**출력:**
```markdown
# 품질 보고서

**생성일**: 2026-02-09 14:30:00
**프로젝트**: MyProject
**분석된 스펙**: 8개

## 경영진 요약

### 전체 점수: 72/100 (보통)

| 메트릭 | 점수 |
|--------|-------|
| 전체 스펙 | 8개 |
| 위반 | 15개 (치명적: 2, 높음: 5, 중간: 5, 낮음: 3) |
| 상태 | ⚠️ 보통 - 개선 필요 |

## TRUST+ 5 가중 점수

| 카테고리 | 점수 | 가중치 | 기여도 | 상태 |
|----------|-------|--------|--------------|--------|
| **T_map** (추적가능성) | 85 | 20% | 17.0 | ✅ 좋음 |
| **R_syntax** (EARS 문법) | 90 | 20% | 18.0 | ✅ 우수 |
| **U_std** (표준) | 65 | 20% | 13.0 | ⚠️ 보통 |
| **S_sec** (보안) | 40 | 20% | 8.0 | 🔴 나쁨 |
| **T_cov** (커버리지) | 80 | 20% | 16.0 | ✅ 좋음 |

**전체**: 72/100

## TRUST+ 10 Detailed Scores

| Category | Score | Status |
|----------|-------|--------|
| Traceability | 85 | ✅ Good |
| Tested | 80 | ✅ Good |
| Rapid | 75 | ⚠️ Fair |
| Readable | 70 | ⚠️ Fair |
| User-centric | 85 | ✅ Good |
| Unified | 60 | ⚠️ Fair |
| Standard | 90 | ✅ Excellent |
| Secured | 40 | 🔴 Poor |
| Test-driven | 85 | ✅ Good |
| Trackable | 80 | ✅ Good |

## Spec Breakdown

| Spec | Tier | T_map | R_syntax | U_std | S_sec | T_cov | Total |
|------|------|-------|----------|-------|-------|-------|-------|
| user-auth | MVP | 90 | 95 | 85 | 30 | 85 | 77 |
| payment-api | Core | 80 | 90 | 70 | 40 | 80 | 72 |
| admin-panel | Product | 70 | 85 | 60 | 45 | 70 | 66 |

## Top Issues

1. **Security (S_sec: 40/100)** - Critical
   - 2 CRITICAL security violations
   - Missing OWASP Top 10 requirements
   - **Action**: Add G-SER-* security requirements

2. **Standards (U_std: 65/100)** - High
   - Inconsistent template usage
   - 5 specs missing metadata
   - **Action**: Apply standard templates

3. **Unified (Unified: 60/100)** - High
   - Mixed naming conventions
   - Inconsistent tier icons
   - **Action**: Standardize naming

## Recommendations

### Priority 1: Security (Critical)
- [ ] Add G-SER-AUTH-001: Input validation
- [ ] Add G-SER-AUTH-002: OWASP Top 10 compliance
- [ ] Add G-SER-PII-001: PII protection

### Priority 2: Standards (High)
- [ ] Apply EARS template to all specs
- [ ] Add metadata to 5 specs
- [ ] Standardize tier icons

### Priority 3: Consistency (Medium)
- [ ] Unify naming conventions
- [ ] Standardize ID formats
- [ ] Add constitution compliance

## Trend Analysis

| Date | Score | Change |
|------|-------|--------|
| 2026-02-09 | 72 | +5 ↑ |
| 2026-02-08 | 67 | -2 ↓ |
| 2026-02-07 | 69 | Baseline |
```

### HTML Report

```bash
gido quality report --format html --output quality-report.html
```

Generates styled HTML report with:
- Interactive charts
- Color-coded scores
- Expandable sections
- Print-friendly layout

### JSON Report (CI/CD)

```bash
gido quality report --format json --output quality.json
```

**Output:**
```json
{
  "generated": "2026-02-09T14:30:00Z",
  "project": "MyProject",
  "summary": {
    "overall_score": 72,
    "total_specs": 8,
    "violations": {
      "critical": 2,
      "high": 5,
      "medium": 5,
      "low": 3
    },
    "status": "fair"
  },
  "trust5": {
    "T_map": { "score": 85, "weight": 20, "contribution": 17.0 },
    "R_syntax": { "score": 90, "weight": 20, "contribution": 18.0 },
    "U_std": { "score": 65, "weight": 20, "contribution": 13.0 },
    "S_sec": { "score": 40, "weight": 20, "contribution": 8.0 },
    "T_cov": { "score": 80, "weight": 20, "contribution": 16.0 }
  },
  "recommendations": [
    {
      "priority": "critical",
      "category": "Security",
      "action": "Add G-SER-* security requirements"
    }
  ]
}
```

### Detailed Report

```bash
gido quality report --include-details
```

Includes full violation lists with file locations and line numbers.

## Web API

```bash
# REST API endpoints
curl http://localhost:5555/api/quality/report?format=markdown
curl http://localhost:5555/api/quality/report?format=html
curl http://localhost:5555/api/quality/report?format=json
```

## Score Interpretation

| Score | Rating | Color | Action |
|-------|--------|-------|--------|
| 90-100 | Excellent | 🟢 | Maintain |
| 75-89 | Good | 🟢 | Monitor |
| 60-74 | Fair | 🟡 | Improve |
| < 60 | Poor | 🔴 | Critical |

## TRUST+ 5 Calculation

```
Overall Score = T_map × 0.2 + R_syntax × 0.2 + U_std × 0.2 + S_sec × 0.2 + T_cov × 0.2

Example:
T_map: 85 × 0.2 = 17.0
R_syntax: 90 × 0.2 = 18.0
U_std: 65 × 0.2 = 13.0
S_sec: 40 × 0.2 = 8.0
T_cov: 80 × 0.2 = 16.0
────────────────────────
Total: 72.0 / 100
```

## Report Formats Comparison

| Format | Best For | Features |
|--------|----------|----------|
| **Markdown** | GitHub, documentation, code review | Plain text, diff-friendly |
| **HTML** | Presentations, sharing, archiving | Styled, interactive, printable |
| **JSON** | CI/CD, API integration, automation | Machine-readable, parseable |

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:check:quality` | Detailed quality analysis |
| `/gido:check:compliance` | Constitution compliance |
| `/gido:code:review` | Code review after quality check |
| `/gido:code:fix` | Auto-fix quality issues |

## Workflow Context

```mermaid
graph LR
    A[Code Changes] --> B[Quality Checks]
    B --> C[Generate Report]
    C --> D[Share Team]
    C --> E[Track Trends]
    D --> F[Plan Improvements]
    F --> A
```

## Tips

- **Schedule Regular Reports**: Weekly or monthly for trend tracking
- **Use HTML for Stakeholders**: Best for presentations
- **JSON for CI/CD**: Integrates with pipelines
- **Track Trends**: Compare scores over time
- **Focus on Low Scores**: Prioritize improvement areas

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "No specs found" | Check `.gido/specs/` directory exists |
| "Score seems wrong" | Verify weight calculations (20% each) |
| "Missing details" | Use `--include-details` flag |
| "HTML file empty" | Check write permissions for output path |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Report generated | All good |
| 1 | No specs found | Create specs first |
| 2 | Invalid format | Use json, markdown, or html |
| 3 | Write failed | Check output path permissions |

## Report Automation

### Weekly Scheduled Report

```yaml
# .github/workflows/weekly-quality-report.yml
name: Weekly Quality Report
on:
  schedule:
    - cron: '0 9 * * 1'  # 9 AM Monday
  workflow_dispatch:

jobs:
  report:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - name: Generate Report
        run: |
          cargo install gido
          gido quality report --format html --output reports/quality-$(date +%Y%m%d).html
      - name: Upload Report
        uses: actions/upload-artifact@v4
        with:
          name: quality-report
          path: reports/*.html
```

### PR Comment Report

```yaml
# .github/workflows/pr-quality-comment.yml
name: PR Quality Comment
on: [pull_request]

jobs:
  comment:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - name: Generate Report
        run: |
          cargo install gido
          gido quality report --format markdown --output pr-quality.md
      - name: Comment on PR
        uses: actions/github-script@v7
        with:
          script: |
            const fs = require('fs');
            const report = fs.readFileSync('pr-quality.md', 'utf8');
            github.rest.issues.createComment({
              issue_number: context.issue.number,
              owner: context.repo.owner,
              repo: context.repo.repo,
              body: report
            });
```

## Quality Trend Tracking

Store reports over time to track improvements:

```bash
# Store JSON reports for trend analysis
gido quality report --format json --output reports/trend-$(date +%Y%m%d).json

# Analyze trends
ls -lt reports/*.json | head -10  # Last 10 reports
```
