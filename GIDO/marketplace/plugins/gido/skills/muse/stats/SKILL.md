---
name: muse:stats
description: MUSE 통계 조회
cli_command: gido muse stats
category: muse
arguments: []
examples:
  - command: gido muse stats
    description: Show MUSE statistics with confidence distribution
related:
  - gido:muse:status
  - gido:muse:list
  - gido:muse:analyze
workflows:
  - name: "MUSE Review Workflow"
    steps:
      - gido:muse:stats
      - gido:muse:status
      - gido:muse:evolve
---

# /gido:muse:stats - MUSE Statistics

## Overview

Show MUSE statistics including total instincts, domain breakdown, and confidence distribution histogram. Provides a data-driven view of the learning engine's knowledge base.

**Core principle**: Measure what matters. Statistics reveal learning progress and quality.

## When to Use

**Use when:**
- Reviewing overall learning progress
- Understanding confidence distribution across instincts
- Comparing domain sizes and quality
- Preparing for weekly/monthly reviews
- Assessing data quality before evolution

**Don't use when:**
- Checking promotion readiness (use `/gido:muse:status` instead)
- Generating evolution proposals (use `/gido:muse:evolve` instead)
- Listing individual files (use `/gido:muse:list` instead)

## CLI Command

```bash
gido muse stats
```

## Options

No options. Shows complete statistics.

## Usage Examples

### View Statistics

```bash
gido muse stats
```

**Output:**
```markdown
## MUSE Statistics

### Summary
  Total Instincts: 156
  Total Domains: 5
  Total Skills: 12
  Avg Confidence: 84%

### Confidence Distribution
  95-100% |======          | 23 (15%)
  90-94%  |========        | 28 (18%)
  85-89%  |==========      | 35 (22%)
  80-84%  |========        | 27 (17%)
  75-79%  |=====           | 18 (12%)
  70-74%  |====            | 13 (8%)
  < 70%   |===             | 12 (8%)

### Domain Breakdown
| Domain | Instincts | Avg Confidence | Total Occurrences |
|--------|-----------|----------------|-------------------|
| rust-error-handling | 42 | 96% | 520 |
| authentication | 38 | 92% | 380 |
| database | 28 | 88% | 210 |
| testing | 25 | 91% | 180 |
| api-design | 23 | 78% | 150 |

### Top Patterns by Occurrences
| Pattern | Domain | Occurrences | Confidence |
|---------|--------|-------------|------------|
| result_propagation | rust-error-handling | 180 | 98% |
| jwt_creation | authentication | 142 | 95% |
| error_mapping | rust-error-handling | 120 | 95% |
| transaction_handling | database | 98 | 88% |
| test_isolation | testing | 85 | 91% |

### Learning Velocity
  Last 24h: +8 instincts
  Last 7d: +34 instincts
  Last 30d: +89 instincts

### Quality Metrics
  High confidence (90%+): 51 (33%)
  Medium confidence (80-89%): 62 (40%)
  Low confidence (<80%): 43 (28%)
```

### Empty MUSE

```bash
gido muse stats
```

**Output:**
```markdown
## MUSE Statistics

### Summary
  Total Instincts: 0
  Total Domains: 0
  Total Skills: 0

### No data available
  Run: gido muse analyze to start learning
  Run: gido muse init to initialize MUSE memory
```

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:muse:status` | System status with promotion readiness |
| `/gido:muse:list` | List MUSE files |
| `/gido:muse:analyze` | Analyze code for new patterns |
| `/gido:muse:evolve` | Generate evolution proposals |

## Tips

- **Weekly Review**: Run `gido muse stats` weekly to track learning progress
- **Confidence Focus**: Aim for 80%+ average confidence across domains
- **Domain Balance**: Ensure no single domain dominates excessively
- **Velocity Tracking**: Monitor learning velocity to detect stalls
- **Quality Over Quantity**: High confidence instincts are more valuable than many low ones

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "No data available" | Run `gido muse analyze` first |
| "Confidence too low" | Review instinct sources, filter noisy patterns |
| "Missing domain" | Domain may not have enough instincts yet |
| "Stats outdated" | Re-run analysis to refresh data |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Statistics displayed | Review output |
| 1 | MUSE not initialized | Run `gido muse init` |
| 2 | Data read failed | Check file permissions |
