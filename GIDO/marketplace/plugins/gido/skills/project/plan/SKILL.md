---
name: project:plan
description: 티어별 계획
cli_command: gido project plan [feature]
category: project
arguments:
  - name: feature
    description: Feature or spec name to plan
    required: false
    type: string
  - name: --tier
    description: Target tier only (mvp, core, product, rfp)
    required: false
    type: string
  - name: --output
    description: Output format (tasks, markdown, json)
    required: false
    type: string
examples:
  - command: gido project plan user-auth
    description: Create full implementation plan for user-auth
  - command: gido project plan payment --tier mvp
    description: Plan MVP tier only
  - command: gido project plan --output json
    description: Export plan as JSON
related:
  - gido:project:init
  - gido:spec
  - gido:check:spec
  - gido:code:create
  - gido:tdd
workflows:
  - name: "Planning Workflow"
    steps:
      - gido:spec
      - gido:check:spec
      - gido:project:plan
      - gido:tdd
      - gido:code:create
---

# /gido:project:plan - Tier-Based Implementation Planning

## Overview

Create tier-based implementation plans from validated specs. Organizes requirements into phased development approach (MVP → Core → Product → RFP).

**Core principle**: Plan before code. Never start implementation without a plan.

> 📎 [Reference](references/project-plan-reference.md)

## When to Use
- After spec validation passes
- Before starting implementation
- When scoping feature work

> 📎 [Reference](references/project-plan-reference.md)

## Tips

- **Validate First**: Always run `/gido:check:spec` before planning
- **Start Small**: MVP first, add features iteratively
- **Consider Dependencies**: Order tasks by dependency graph
- **Include Testing**: Every task has TDD cycle
- **Document Decisions**: Record architecture choices
- **Review Risks**: Identify blockers early

> 📎 [Troubleshooting](references/troubleshooting.md)

> 📎 [Reference](references/project-plan-reference.md)
