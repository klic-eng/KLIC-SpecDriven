---
name: fix
description: 빌드/타입 오류 수정
cli_command: gido fix [type] [options]
category: fix
arguments:
  - name: type
    description: Error type (build, type, runtime, test, all)
    required: false
    type: string
  - name: --error
    description: Specific error message to fix
    required: false
    type: string
  - name: --file
    description: File containing the error
    required: false
    type: string
  - name: --dry-run
    description: Preview fixes without applying
    required: false
    type: boolean
examples:
  - command: gido fix build
    description: Fix build errors
  - command: gido fix type --file src/auth.rs
    description: Fix type errors in auth.rs
  - command: gido fix --error "Cannot find module"
    description: Fix specific error message
related:
  - gido:code:debug
  - gido:code:fix
  - gido:validate
workflows:
  - name: "Fix Workflow"
    steps:
      - gido:fix
      - Apply fixes
      - gido:validate
      - Test
---

# /gido:fix - Error Fixing

## Overview

Fix build errors, type errors, runtime issues, and test failures with systematic analysis and minimal changes.

**Core principle**: Fix the problem, not the code. Minimal changes, maximum effect.

## When to Use
- Build/compilation errors
- Type checking errors
- Runtime exceptions

> 📎 [Fix (Reference)](references/fix-reference.md)

## Tips

- **Dry Run First**: Use `--dry-run` to preview fixes
- **Specific Errors**: Use `--error` to target specific issues
- **File Scope**: Use `--file` to limit fix scope
- **Interactive Mode**: Use `--interactive` for review
- **Verify**: Always run tests after fixes

> 📎 [Troubleshooting](references/troubleshooting.md)


> 📎 [Exit Codes](references/exit-codes.md)
