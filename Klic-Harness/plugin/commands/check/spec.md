---
name: gido:check:spec
description: EARS + RFC 2119 스펙 문법 검증
cli_command: gido check spec [name]
category: check
arguments:
  - name: name
    description: Spec name to validate
    required: false
    type: string
  - name: --strict
    description: Treat warnings as errors
    required: false
    type: boolean
  - name: --fix
    description: Auto-fix common issues
    required: false
    type: boolean
examples:
  - command: gido check spec user-auth
    description: Validate user-auth spec format
  - command: gido check spec --strict
    description: Validate all specs with strict mode
related:
  - gido:spec
  - gido:code:create
  - gido:project:plan
workflows:
  - name: "Spec Validation Workflow"
    steps:
      - gido:spec
      - gido:check:spec
      - gido:project:plan
      - gido:code:create
---

# /gido:check:spec - Spec Format Validation

## Overview

Validate spec files for EARS + RFC 2119 format compliance, completeness, and clarity. Catches common issues before implementation.

**Core principle**: Fix spec issues before writing code.

## When to Use
- After writing or editing spec requirements
- Before starting implementation
- After modifying existing spec

> 📎 [Reference](references/check-spec-reference.md)

## Tips

- **Validate Early**: Catch issues before implementation
- **Use Strict Mode**: In CI/CD for quality gates
- **Auto-Fix First**: Try `--fix` before manual editing
- **Check Tier**: Ensure at least one MVP (✅) requirement
- **Review Warnings**: HIGH issues should be addressed

> 📎 [Troubleshooting](references/troubleshooting.md)

> 📎 [Exit Codes](references/exit-codes.md)
