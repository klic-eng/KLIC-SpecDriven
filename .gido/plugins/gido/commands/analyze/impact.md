---
name: gido:analyze:impact
description: 스펙 변경 시 코드 영향 범위 분석
cli_command: gido analyze impact <target>
category: analyze
arguments:
  - name: target
    description: Target to analyze (spec:<name> or file:<path>)
    required: true
    type: string
  - name: --simulate
    description: Simulation mode without actual changes
    required: false
    type: boolean
  - name: --reverse
    description: Reverse analysis (what affects this target)
    required: false
    type: boolean
  - name: --depth
    description: Analysis depth level (1-5)
    required: false
    type: number
  - name: --format
    description: Output format (text, json, mermaid, graphviz)
    required: false
    type: string
examples:
  - command: gido analyze impact spec:user-auth
    description: Analyze impact of user-auth spec changes
  - command: gido analyze impact file:src/auth.rs --reverse
    description: Reverse analysis - what affects auth.rs
  - command: gido analyze impact file:src/auth.rs --format mermaid
    description: Generate mermaid dependency graph
related:
  - gido:analyze:mapping
  - gido:analyze:gap
  - gido:analyze:diff
workflows:
  - name: "Impact Analysis Workflow"
    steps:
      - Plan changes
      - gido:analyze:impact (forward)
      - gido:analyze:impact (reverse)
      - Review affected components
      - Implement with confidence
---

# /gido:analyze:impact - Change Impact Analysis

## Overview

Analyze the impact scope of spec or code changes. Identifies directly and indirectly affected components, tests, and dependencies.

**Core principle**: Know before changing. Impact analysis prevents breaking changes.

## When to Use
- Planning spec changes
- Modifying core components
- Before refactoring

> 📎 [Reference](references/analyze-impact-reference.md)

## Tips

- **Analyze Both Directions**: Forward and reverse for complete picture
- **Check Depth**: Higher depth = more comprehensive but slower
- **Review Tests**: Always check test impact
- **Estimate Effort**: Use impact count for time estimation
- **Document Dependencies**: Update docs after changes

> 📎 [Troubleshooting](references/troubleshooting.md)

> 📎 [Reference](references/analyze-impact-reference.md)

## Use Cases

> 📎 [Reference](references/analyze-impact-reference.md)
