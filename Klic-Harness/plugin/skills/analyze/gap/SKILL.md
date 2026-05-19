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
examples:
  - command: gido analyze gap user-auth
    description: Analyze user-auth spec vs implementation gap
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
      - (gap found) → gido:code:create or gido:code:tdd
      - gido:verify
---

# /gido:analyze:gap - Spec vs Implementation Gap Analysis

## Overview

Analyze the gap between spec requirements and actual implementation. Calculates match percentage and identifies missing, extra, or partially implemented features.

**Core principle**: What's specified must be implemented. What's implemented must be specified.

## When to Use
- After feature implementation
- Before code review
- Verifying spec compliance

> 📎 [Analyze Gap (Reference)](references/analyze-gap-reference.md)

## Tips

- **Analyze Early**: Check gap during development
- **Match Rate 90%+**: Target before verification
- **Extra Features**: Violates K-SPEC-001, remove or document
- **Missing Requirements**: Use `/gido:code:create` to implement
- **Track Progress**: Compare match rates over time

> 📎 [Troubleshooting](references/troubleshooting.md)


> 📎 [Exit Codes](references/exit-codes.md)
