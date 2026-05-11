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

# MUSE 메모리 파일 작성·수정

## Overview

Write entire MUSE memory file contents. Replaces existing file content with new content.

**Core principle**: Direct file control. Write entire MUSE files when you need complete replacement.

## When to Use
- Restoring MUSE from backup
- Bulk updating memory content
- Replacing entire file contents

> 📎 [Muse Write (Reference)](references/muse-write-reference.md)

## Steps

> **CLI 미구현 안내**: `gido muse write`는 현재 Rust CLI에 구현되지 않은 변형이다.
> 이 스킬은 Claude Code가 Write 도구로 직접 수행한다.

1. `--type`으로 파일 유형 결정 (`soul`, `memory`, `heartbeat` — frontmatter 정의와 일치)
2. 내용 유효성 검증 — 빈 내용 거부, 필수 섹션(헤더) 존재 확인
3. Write 도구로 `.gido/muse/<file>` 직접 쓰기 (덮어쓰기, 기존 파일은 백업 권장)
4. 완료 확인: 파일 크기 및 마지막 수정 시각을 Bash `ls -la`로 출력

## Tips

- **Always Backup**: Keep backups enabled for safety
- **Validate First**: Use `--validate` to check format
- **Dry Run**: Preview changes with `--dry-run`
- **Use Files**: For large content, use `--file` instead of `--content`
- **Version Control**: Commit backups for history

> 📎 [Troubleshooting](references/troubleshooting.md)




> 📎 [Exit Codes](references/exit-codes.md)
