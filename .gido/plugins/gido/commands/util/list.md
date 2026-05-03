---
name: gido:util:list
description: 스펙·매핑·템플릿 목록 조회
cli_command: gido util list <target> [options]
category: util
arguments:
  - name: target
    description: List target (specs, tools, domains, tiers, categories)
    required: true
    type: string
  - name: --status
    description: Filter by status (draft, review, approved, implemented)
    required: false
    type: string
  - name: --tier
    description: Filter by tier (mvp, core, product, rfp)
    required: false
    type: string
  - name: --format
    description: Output format (text, json, markdown)
    required: false
    type: string
  - name: --sort
    description: Sort order (name, date, status, tier)
    required: false
    type: string
examples:
  - command: gido util list specs
    description: List all specs
  - command: gido util list specs --status implemented
    description: List implemented specs only
  - command: gido util list tools
    description: List available tools
related:
  - gido:util:search
  - gido:spec
  - gido:project:status
workflows:
  - name: "List Workflow"
    steps:
      - gido:util:list
      - Select item
      - View details or edit
---

# /gido:util:list - Resource Listing

## Overview

List specs, tools, domains, and other project resources with filtering and sorting options.

**Core principle**: Know what you have. Visibility enables planning.

## When to Use
- Browsing all specs
- Finding specs by status
- Checking available tools

> 📎 [Util List (Reference)](references/util-list-reference.md)

## Tips

- **Status First**: Use `--status` to focus on relevant items
- **Sort Smart**: Sort by status to see what needs attention
- **Save Lists**: Use `--format markdown --output` for documentation
- **Combine Filters**: `--tier mvp --status draft` for precision
- **Verbose Mode**: Use `--verbose` for more details

> 📎 [Troubleshooting](references/troubleshooting.md)


> 📎 [Exit Codes](references/exit-codes.md)
