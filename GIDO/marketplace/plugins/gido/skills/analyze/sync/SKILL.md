---
name: gido:analyze:sync
description: 스펙과 코드 간 동기화 상태 확인
cli_command: gido analyze sync [spec]
category: analyze
arguments:
  - name: spec
    description: Spec name to check (checks all if omitted)
    required: false
    type: string
  - name: --verbose
    description: Detailed output with file listings
    required: false
    type: boolean
  - name: --fix
    description: Auto-fix sync issues where possible
    required: false
    type: boolean
  - name: --output
    description: Save sync status to file
    required: false
    type: string
examples:
  - command: gido analyze sync
    description: Check sync status for all specs
  - command: gido analyze sync user-auth --verbose
    description: Detailed sync status for user-auth
  - command: gido analyze sync user-auth --fix
    description: Auto-fix sync issues
related:
  - gido:analyze:gap
  - gido:analyze:mapping
  - gido:code:create
  - gido:verify
workflows:
  - name: "Sync Check Workflow"
    steps:
      - gido:analyze:sync
      - (issues) → gido:code:create or gido:spec edit
      - gido:verify
---

# /gido:analyze:sync - Spec-Code Synchronization Status

## Overview

Check synchronization status between specs and implementation code. Identifies where specs and code have diverged.

**Core principle**: Specs and code should stay in sync. Divergence creates technical debt.

## When to Use
- After feature implementation
- Before code review
- Sprint health checks

> 📎 [Reference](references/analyze-sync-reference.md)

## Tips

- **Check Regularly**: Run sync check weekly or after PRs
- **Fix AHEAD First**: Easier to update spec than remove code
- **Use --fix**: Auto-fix handles simple cases
- **Document Decisions**: For diverged items, document why
- **Track Trends**: Monitor sync health over time

> 📎 [Troubleshooting](references/troubleshooting.md)

> 📎 [Reference](references/analyze-sync-reference.md)

## Best Practices
- After each PR merge
- Weekly team review
- Before releases

> 📎 [Reference](references/analyze-sync-reference.md)
