---
name: gido:hooks:run
description: GIDO 이벤트 훅 수동 실행
cli_command: gido hooks run <id> [options]
category: hooks
arguments:
  - name: id
    description: Hook identifier
    required: true
    type: string
options:
  - name: --event
    description: Simulate specific event type
    required: false
    type: string
  - name: --file
    description: Test file path for $FILE variable
    required: false
    type: string
  - name: --dry-run
    description: Show what would run without executing
    required: false
    type: boolean
examples:
  - command: gido hooks run fmt-rust-01
    description: Test hook execution
  - command: gido hooks run validate-spec --dry-run
    description: Preview hook without running
related:
  - gido:hooks:list
  - gido:hooks:register
  - gido:hooks:remove
workflows:
  - name: "Hook Testing Workflow"
    steps:
      - gido hooks register
      - gido hooks run --dry-run
      - gido hooks run
      - Verify hook works correctly
---

# /gido:hooks:run - Run Hooks

## Overview

Execute registered hooks for testing. Simulates hook triggers and runs actions with test data.

**Core principle**: Test before trusting. Verify hooks work correctly before relying on them.

## When to Use
- Testing newly registered hooks
- Verifying hook configuration
- Debugging hook behavior

> 📎 [Hooks Run (Reference)](references/hooks-run-reference.md)

## Tips

- **Dry Run First**: Use `--dry-run` to preview execution
- **Test Files**: Use `--file` to test with specific files
- **Verbose Mode**: Use `--verbose` for debugging
- **Different Events**: Use `--event` to test various scenarios

> 📎 [Troubleshooting](references/troubleshooting.md)


> 📎 [Exit Codes](references/exit-codes.md)
