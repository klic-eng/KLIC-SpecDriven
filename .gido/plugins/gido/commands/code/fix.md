---
name: gido:code:fix
description: 품질 이슈 LLM 자동 수정
cli_command: gido code fix [path] [options]
category: code
arguments:
  - name: path
    description: File or directory to fix (default: .)
    required: false
    type: string
  - name: --dry-run
    description: Preview changes without modifying files
    required: false
    type: boolean
  - name: --severity
    description: Maximum severity to auto-fix (low, medium, high)
    required: false
    type: string
  - name: --fix-all
    description: Fix all safe issues (including formatting)
    required: false
    type: boolean
examples:
  - command: gido code fix --dry-run
    description: Preview fixes before applying
  - command: gido code fix src/
    description: Fix safe issues in src directory
  - command: gido code fix . --fix-all
    description: Fix all safe issues including formatting
related:
  - gido:check:quality
  - gido:check:security
  - gido:code:review
workflows:
  - name: "Auto-Fix Workflow"
    steps:
      - gido:check:quality
      - gido:code:fix --dry-run
      - Review changes
      - gido:code:fix
      - gido:check:quality (verify)
---

# /gido:code:fix - Auto-Fix Quality Issues

## Overview

Automatically fix safe quality issues like console.log statements, TODO comments, and formatting problems. Uses dry-run by default for safe preview.

**Core principle**: Auto-fix the safe, manual-fix the critical. Preview first, fix second.

## When to Use
- After quality check finds LOW severity issues
- Removing debug statements
- Cleaning up TODO/FIXME comments

> 📎 [Code Fix (Reference)](references/code-fix-reference.md)

## Tips

- **Always Dry Run**: Preview changes before applying
- **Fix in Stages**: Fix LOW first, then MEDIUM with `--fix-all`
- **Review Diff**: Check `git diff` after auto-fix
- **Run Tests**: Ensure tests still pass after fixes
- **Commit Separately**: Auto-fix changes in separate commit

> 📎 [Troubleshooting](references/troubleshooting.md)


> 📎 [Exit Codes](references/exit-codes.md)
