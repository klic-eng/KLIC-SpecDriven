---
name: gido:muse:write
description: MUSE 메모리 파일 작성·수정
cli_command: gido muse write --type <type> --content <content>
category: muse
arguments:
  - name: --type
    description: File type (soul, memory, heartbeat)
    required: true
    type: string
  - name: --content
    description: File content (Markdown formatted)
    required: true
    type: string
  - name: --file
    description: Content file path (alternative to --content)
    required: false
    type: string
examples:
  - command: gido muse write --type soul --content "# Project Soul\n\n## Vision\n..."
    description: Write project soul directly
  - command: gido muse write --type memory --file memory-backup.md
    description: Write memory from file
related:
  - gido:muse:read
  - gido:muse:append
  - gido:muse:list
workflows:
  - name: "MUSE Restore Workflow"
    steps:
      - Read backup file
      - gido:muse:write
      - Verify content restored
  - name: "MUSE Bulk Update Workflow"
    steps:
      - Prepare content
      - gido:muse:write
      - gido:muse:read
      - Confirm update
---

# /gido:muse:write - Write MUSE Files

## Overview

Write entire MUSE memory file contents. Replaces existing file content with new content.

**Core principle**: Direct file control. Write entire MUSE files when you need complete replacement.

## When to Use
- Restoring MUSE from backup
- Bulk updating memory content
- Replacing entire file contents

> 📎 [Reference](references/muse-write-reference.md)

## Learning Velocity

> 📎 [Reference](references/muse-write-reference.md)

## Tips

- **Always Backup**: Keep backups enabled for safety
- **Validate First**: Use `--validate` to check format
- **Dry Run**: Preview changes with `--dry-run`
- **Use Files**: For large content, use `--file` instead of `--content`
- **Version Control**: Commit backups for history

> 📎 [Troubleshooting](references/troubleshooting.md)

> 📎 [Reference](references/muse-write-reference.md)
