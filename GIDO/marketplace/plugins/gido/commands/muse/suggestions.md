---
name: gido:muse:suggestions
description: MUSE 미처리 제안 목록 조회
cli_command: gido muse suggestions [options]
category: muse
arguments: []
options:
  - name: --type
    description: Filter by type (skill, rule, hook, all)
    required: false
    type: string
  - name: --pending
    description: Show only pending (not applied) suggestions
    required: false
    type: boolean
  - name: --format
    description: Output format (text, json, markdown)
    required: false
    type: string
examples:
  - command: gido muse suggestions
    description: List all pending suggestions
  - command: gido muse suggestions --type skill
    description: List only skill suggestions
related:
  - gido:muse:suggest
  - gido:muse:analyze
  - gido:muse:evolve
workflows:
  - name: "MUSE Review Workflow"
    steps:
      - gido:muse:suggest
      - gido:muse:suggestions
      - Review and select
      - Apply or dismiss
---

# /gido:muse:suggestions - List Suggestions

## Overview

List pending MUSE suggestions. Shows generated SKILL.md files, rules, and hooks awaiting review.

**Core principle**: Visibility into pending improvements. Review suggestions before applying.

## When to Use
- Reviewing generated suggestions
- Checking pending items
- Filtering suggestions by type

> 📎 [Reference](references/muse-suggestions-reference.md)

## Suggestion Status

## Tips

- **Review Details**: Use `--details` to see full suggestion content
- **Filter by Type**: Use `--type` to focus on specific areas
- **JSON Output**: Use `--format json` for programmatic access
- **Age Matters**: Older suggestions may be stale

> 📎 [Troubleshooting](references/troubleshooting.md)

## Suggestion Lifecycle

## Bulk Operations

## Integration with Claude Code


> 📎 [Exit Codes](references/exit-codes.md)
