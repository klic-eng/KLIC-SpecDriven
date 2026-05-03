---
name: gido:muse:read
description: MUSE 메모리 파일 내용 읽기
cli_command: gido muse read --type <type>
category: muse
arguments:
  - name: --type
    description: File type to read (soul, memory, heartbeat, instincts)
    required: true
    type: string
  - name: --format
    description: Output format (text, markdown, json)
    required: false
    type: string
examples:
  - command: gido muse read --type soul
    description: Read project soul
  - command: gido muse read --type memory --format json
    description: Read memory as JSON
related:
  - gido:muse:list
  - gido:muse:write
  - gido:muse:append
workflows:
  - name: "MUSE Read Workflow"
    steps:
      - gido:muse:list
      - gido:muse:read
      - Review content
      - gido:muse:append or gido:muse:write
---

# /gido:muse:read - Read MUSE Files

## Overview

Read and display MUSE memory files. Access project soul, learned memory, activity heartbeat, or instinct patterns.

**Core principle**: Access learned knowledge. Read memory to understand what has been learned.

## When to Use
- Reviewing project identity and vision
- Checking learned patterns and knowledge
- Viewing activity history

> 📎 [Reference](references/muse-read-reference.md)

## Learning Velocity

> 📎 [Reference](references/muse-read-reference.md)

## Tips

- **Use --limit**: For large files like instincts.jsonl, use `--limit` to preview
- **Filter Content**: Use `--filter` to search for specific keywords
- **JSON Format**: Use `--format json` for programmatic access
- **Regular Reviews**: Read memory weekly to refresh on learned patterns

> 📎 [Troubleshooting](references/troubleshooting.md)

> 📎 [Reference](references/muse-read-reference.md)
