---
name: gido:tools:list
description: GIDO 사용 가능 도구·스킬 전체 목록
cli_command: gido tools list [options]
category: tools
arguments:
  - name: --category
    description: Filter by category (analyzer, builder, test, export)
    required: false
    type: string
  - name: --verbose
    description: Show detailed tool information
    required: false
    type: boolean
examples:
  - command: gido tools list
    description: List all available tools
  - command: gido tools list --category analyzer
    description: List code analysis tools
related:
  - gido:util:list
  - gido:help
workflows:
  - name: "Tools Discovery Workflow"
    steps:
      - gido:tools:list
      - Review tool capabilities
      - Use tool in workflow
---

# /gido:tools:list - Available Tools

## Overview

List all available GIDO tools including analyzers, builders, test runners, and exporters. Shows tool status, capabilities, and version information.

**Core principle**: Know your tools. Understanding available capabilities enables better workflow design.

## When to Use
- Discovering available tools
- Checking tool installation status
- Understanding tool capabilities

> 📎 [Tools List (Reference)](references/tools-list-reference.md)

## Tips

- **Check Before Use**: Verify tool availability before workflows
- **Verbose for Details**: Use `--verbose` for tool information
- **Category Filter**: Focus on specific tool types
- **Status Check**: Ensure critical tools are installed
- **Export List**: Use `--format json` for automation

> 📎 [Troubleshooting](references/troubleshooting.md)


> 📎 [Exit Codes](references/exit-codes.md)
