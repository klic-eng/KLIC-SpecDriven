---
name: gido:hooks:remove
description: GIDO 이벤트 훅 삭제
cli_command: gido hooks remove <id>
category: hooks
arguments:
  - name: id
    description: Hook identifier
    required: true
    type: string
options:
  - name: --force
    description: Remove without confirmation
    required: false
    type: boolean
  - name: --backup
    description: Create backup before removal
    required: false
    type: boolean
examples:
  - command: gido hooks remove fmt-rust-01
    description: Remove hook with confirmation
  - command: gido hooks remove fmt-rust-01 --force
    description: Remove hook without confirmation
related:
  - gido:hooks:list
  - gido:hooks:register
  - gido:hooks:run
workflows:
  - name: "Hook Removal Workflow"
    steps:
      - gido hooks list
      - Identify hook to remove
      - gido hooks run (final test)
      - gido hooks remove
---

# /gido:hooks:remove - Remove Hooks

## Overview

Remove registered event hooks from the system. Deletes hook configuration and stops execution.

**Core principle**: Clean removal. Remove hooks that are no longer needed or don't work correctly.

## When to Use
- Removing unused hooks
- Replacing broken hooks
- Cleaning up test hooks

> 📎 [Hooks Remove (Reference)](references/hooks-remove-reference.md)

## Tips

- **List First**: Use `gido hooks list` to see hook IDs
- **Test Removal**: Try disabling hook before removing
- **Keep Backups**: Default backups allow recovery
- **Force Carefully**: Use `--force` only when certain

> 📎 [Troubleshooting](references/troubleshooting.md)


> 📎 [Exit Codes](references/exit-codes.md)
