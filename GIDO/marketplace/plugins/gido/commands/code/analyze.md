---
name: gido:code:analyze
description: 코드 구조·의존성·복잡도 분석
cli_command: gido code analyze <path> [options]
category: analysis
arguments:
  - name: path
    description: Code path to analyze
    required: true
    type: string
  - name: --format
    description: Output format (text, json, dot, svg)
    required: false
    type: string
  - name: --depth
    description: Analysis depth level
    required: false
    type: number
examples:
  - command: gido code analyze src/
    description: Analyze source code dependencies
  - command: gido code analyze lib/ --format dot
    description: Generate DOT graph for visualization
related:
  - gido:analyze:mapping
  - gido:analyze:gap
  - gido:analyze:impact
workflows:
  - name: "Code Analysis Workflow"
    steps:
      - gido code analyze <path>
      - Review dependency graph
      - Identify circular dependencies
      - gido code analyze <path> --format svg
---

# /gido:code:analyze - Code Dependency Analysis

## Overview

Analyze codebase dependency structures and relationships. Detects circular dependencies, visualizes module structures, and generates dependency graphs.

**Core principle**: Understand code structure. Visual analysis reveals architectural insights and code quality issues.

## When to Use
- Analyzing code dependencies
- Detecting circular dependencies
- Understanding module structure

> 📎 [Reference](references/code-analyze-reference.md)

## Tips

- **Visualize First**: Use `--format dot` or `--format svg` for visual insights
- **Check Circularity**: Circular dependencies indicate design issues
- **Group by Layer**: Understand architectural organization
- **JSON for Scripts**: Use `--format json` for programmatic analysis

> 📎 [Troubleshooting](references/troubleshooting.md)

> 📎 [Reference](references/code-analyze-reference.md)

## Integration with Other Tools

> 📎 [Reference](references/code-analyze-reference.md)
