---
name: plan
description: Create tier-based implementation plan (MVP -> Core -> Product -> RFP)
argument-hint: <feature-name> [--tier <mvp|core|product|rfp>] [--21questions]
allowed-tools: Read, Write, Edit, Glob
model: sonnet
skills: gido, gido/plan
---

# /gido:plan - Implementation Planning

Create implementation plan based on spec tiers.

## Usage

```bash
/gido:plan <feature>              # Full plan (all tiers)
/gido:plan <feature> --tier mvp   # MVP tier only
/gido:plan <feature> --tier core  # Up to Core tier
/gido:plan <feature> --21questions  # Detailed planning
```

## Planning Process

1. Load spec from `.gido/specs/{feature}/requirements.md`
2. Classify requirements by tier (MVP/Core/Product/RFP)
3. Decompose requirements into tasks
4. Establish dependencies between tasks
5. Generate implementation order

## Output Format

```markdown
## Implementation Plan: {feature}

### Tier Summary
| Tier | Requirements | Tasks | Complexity |
|------|--------------|-------|------------|
| MVP | 3 | 5 | Medium |
| Core | 2 | 4 | Low |

### Phase 1: MVP
| ID | Task | Priority | Dependencies |
|----|------|----------|--------------|
| 1.1 | Data model | MUST | - |
| 1.2 | API scaffold | MUST | 1.1 |
```

## Output Location

`.gido/specs/{feature}/tasks.md`

## Next Steps

1. `/gido:amen {feature}` - Start TDD implementation
2. `/gido:implement {feature}` - Sequential implementation
