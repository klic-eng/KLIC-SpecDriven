---
name: gido:analyze:diff
description: 스펙 변경사항 Git diff 비교
cli_command: gido analyze diff <spec>
category: analyze
arguments:
  - name: spec
    description: Spec name to compare
    required: true
    type: string
  - name: --commit
    description: Compare against specific commit (default: HEAD~1)
    required: false
    type: string
  - name: --format
    description: Output format (text, json, html)
    required: false
    type: string
  - name: --stat
    description: Summary statistics only
    required: false
    type: boolean
examples:
  - command: gido analyze diff user-auth
    description: Compare user-auth spec with previous commit
  - command: gido analyze diff user-auth --commit HEAD~3
    description: Compare against 3 commits ago
  - command: gido analyze diff user-auth --format html
    description: Generate HTML diff report
related:
  - gido:analyze:gap
  - gido:analyze:sync
  - gido:util:export
workflows:
  - name: "Spec Diff Workflow"
    steps:
      - Make spec changes
      - gido:analyze:diff
      - Review evolution
      - Commit or adjust
---

# /gido:analyze:diff - Git-Based Spec Change Comparison

## Overview

Compare spec changes across Git history. Tracks requirement additions, modifications, and deletions over time.

**Core principle**: History matters. Understand how specs evolved.

## When to Use
- Reviewing spec changes before commit
- Understanding spec evolution
- Tracking requirement history

> 📎 [Reference](references/analyze-diff-reference.md)

## Tips

- **Review Before Commit**: Check diff before committing spec changes
- **Use HTML for Reviews**: Best for sharing with team
- **Track Evolution**: Compare with tags for release history
- **Statistics First**: Use `--stat` for quick overview
- **Understand Context**: Know why requirements changed

> 📎 [Troubleshooting](references/troubleshooting.md)

## Use Cases

> 📎 [Reference](references/analyze-diff-reference.md)
