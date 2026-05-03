---
name: gido:hooks:list
description: GIDO 이벤트 훅 등록 목록 조회
cli_command: gido hooks list [options]
category: hooks
arguments: []
options:
  - name: --event
    description: Filter by event type (PreToolUse, PostToolUse, Stop)
    required: false
    type: string
  - name: --enabled
    description: Show only enabled hooks
    required: false
    type: boolean
  - name: --format
    description: Output format (text, json, markdown)
    required: false
    type: string
examples:
  - command: gido hooks list
    description: List all registered hooks
  - command: gido hooks list --event PostToolUse
    description: List post-tool hooks
related:
  - gido:hooks:register
  - gido:hooks:run
  - gido:hooks:remove
workflows:
  - name: "Hooks Management Workflow"
    steps:
      - gido hooks list
      - Select hook to manage
      - gido hooks run (test) or gido hooks remove
---

# /gido:hooks:list - List Hooks

## Overview

List registered Claude Code-compatible event hooks. Shows hook configuration, status, and trigger conditions.

**Core principle**: Visibility into automation. Know what hooks are active and when they trigger.

## When to Use
- Checking active hooks
- Reviewing hook configuration
- Troubleshooting hook behavior

> 📎 [Hooks List (Reference)](references/hooks-list-reference.md)

## Tips

- **Filter by Event**: Use `--event` to focus on specific hooks
- **Verbose Mode**: Use `--verbose` for detailed configuration
- **JSON Output**: Use `--format json` for programmatic access
- **Check Stats**: Review trigger counts and success rates

> 📎 [Troubleshooting](references/troubleshooting.md)


> 📎 [Exit Codes](references/exit-codes.md)
