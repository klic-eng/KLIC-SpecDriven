---
name: gido:hooks:register
description: GIDO 이벤트 훅 신규 등록
cli_command: gido hooks register [options]
category: hooks
arguments:
  - name: --file
    description: JSON file path with hook configuration
    required: false
    type: string
  - name: --id
    description: Hook identifier
    required: false
    type: string
  - name: --name
    description: Hook name
    required: false
    type: string
  - name: --event
    description: Event type (PreToolUse, PostToolUse, Stop)
    required: false
    type: string
  - name: --script
    description: Script path to execute
    required: false
    type: string
examples:
  - command: gido hooks register --file my-hook.json
    description: Register hook from JSON file
  - command: gido hooks register --id fmt-01 --name "Format Rust" --event PostToolUse
    description: Register hook interactively
related:
  - gido:hooks:list
  - gido:hooks:run
  - gido:hooks:remove
workflows:
  - name: "Hook Registration Workflow"
    steps:
      - Create hook configuration
      - gido hooks register
      - gido hooks run (test)
      - Verify hook triggers correctly
---

# /gido:hooks:register - Register Hooks

## Overview

Register Claude Code-compatible event hooks. Hooks automate actions based on tool usage events.

**Core principle**: Event-driven automation. Trigger actions automatically during development.

## When to Use
- Setting up code formatting automation
- Adding validation checks
- Configuring session workflows

> 📎 [Hooks Register (Reference)](references/hooks-register-reference.md)

## Tips

- **Use JSON Files**: For complex hooks, use `--file` for better configuration
- **Test After Registering**: Always test with `gido hooks run`
- **Descriptive Names**: Use clear names for easy identification
- **Specific Triggers**: Narrow triggers for better control
- **Handle Failures**: Configure `failure` behavior

> 📎 [Troubleshooting](references/troubleshooting.md)


> 📎 [Exit Codes](references/exit-codes.md)
