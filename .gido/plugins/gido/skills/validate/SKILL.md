---
name: validate
description: 스펙 검증
cli_command: gido validate [feature] [options]
category: check
arguments:
  - name: feature
    description: Spec name to validate (validates all if omitted)
    required: false
    type: string
  - name: --all
    description: Validate all specs
    required: false
    type: boolean
  - name: --strict
    description: Strict mode (warnings treated as errors)
    required: false
    type: boolean
  - name: --fix
    description: Auto-fix common issues
    required: false
    type: boolean
  - name: --format
    description: Output format (text, json, markdown)
    required: false
    type: string
examples:
  - command: gido validate user-auth
    description: Validate user-auth spec
  - command: gido validate --all --strict
    description: Validate all specs in strict mode
  - command: gido validate user-auth --fix
    description: Validate and auto-fix issues
related:
  - gido:check:spec
  - gido:spec
  - gido:quality:report
workflows:
  - name: "Validation Workflow"
    steps:
      - Write spec
      - gido:validate
      - Fix issues
      - gido:check:spec
---

# /gido:validate - Spec Validation

## Overview

Validate spec documents for EARS + RFC 2119 format compliance. Ensures requirements are well-formed, testable, and unambiguous.

**Core principle**: Quality starts with specs. Invalid specs produce invalid code.

## When to Use
- After writing or editing specs
- Before implementation
- During spec review

> 📎 [Reference](references/validate-reference.md)

## Tips

- **Run Early**: Validate after writing each spec
- **Use Strict**: `--strict` for quality gates
- **Auto-Fix First**: Use `--fix` for quick fixes
- **Review Output**: Check detailed results for issues
- **Fix Ambiguity**: Replace vague terms with metrics

> 📎 [Troubleshooting](references/troubleshooting.md)

> 📎 [Reference](references/validate-reference.md)

## Best Practices

> 📎 [Reference](references/validate-reference.md)
