---
name: gido:muse:append
description: MUSE 메모리에 학습 엔트리 추가
cli_command: gido muse append --type <type> --title <title> --content <content>
category: muse
arguments:
  - name: --type
    description: File type (soul, memory, heartbeat)
    required: true
    type: string
  - name: --title
    description: Entry title
    required: true
    type: string
  - name: --content
    description: Entry content
    required: true
    type: string
  - name: --tags
    description: Entry tags (comma-separated)
    required: false
    type: string
examples:
  - command: gido muse append --type memory --title "JWT Pattern" --content "JWT tokens with 15min expiration"
    description: Add pattern to memory
  - command: gido muse append --type heartbeat --title "Analysis Complete" --content "Learned 12 patterns"
    description: Log activity
related:
  - gido:muse:read
  - gido:muse:write
  - gido:muse:list
workflows:
  - name: "MUSE Update Workflow"
    steps:
      - gido:muse:analyze
      - gido:muse:append
      - gido:muse:read
      - Verify entry added
---

# /gido:muse:append - Append to MUSE Files

## Overview

Add new entries to MUSE memory files. Supports adding to soul.md, memory.md, and heartbeat.md with structured formatting.

**Core principle**: Grow MUSE knowledge organically. Append learnings as patterns are discovered.

## When to Use
- Adding learned patterns to memory
- Logging MUSE activities
- Updating project soul

> 📎 [Entry Formats (Reference)](references/entry-formats.md)

## Core Value

Quality is non-negotiable

*Added: 2026-02-09 17:30*
*Tags: philosophy*
```

### memory.md Format

```bash
gido muse append --type memory --title "JWT Pattern" --content "Use JWT tokens with 15min expiration for authentication" --tags auth,security
```

**Appends to memory.md:**
```markdown
### JWT Pattern

**Date**: 2026-02-09 17:30
**Tags**: auth, security
**Priority**: High

Use JWT tokens with 15min expiration for authentication

**Occurrences**: 42
**Confidence**: 95%
**Source**: Code analysis
```

### heartbeat.md Format

```bash
gido muse append --type heartbeat --title "Pattern Learning" --content "Learned 12 new patterns from authentication domain" --priority high
```

**Appends to heartbeat.md:**
```markdown
| 2026-02-09 17:30 | Pattern Learning | Learned 12 new patterns from authentication domain | High |
```

> 📎 [Muse Append (Reference)](references/muse-append-reference.md)

## Tips

- **Be Specific**: Use descriptive titles for easy retrieval
- **Use Tags**: Add relevant tags for filtering and search
- **Set Priority**: Mark important entries with `--priority high`
- **Add Context**: Include confidence % and source for patterns
- **Regular Updates**: Append to memory as you learn

> 📎 [Troubleshooting](references/troubleshooting.md)

> 📎 [Entry Templates (Reference)](references/entry-templates.md)


> 📎 [Exit Codes](references/exit-codes.md)
