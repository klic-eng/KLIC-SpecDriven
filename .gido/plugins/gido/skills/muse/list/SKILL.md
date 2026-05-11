---
name: gido:muse:list
description: MUSE 메모리 파일 목록 조회
cli_command: gido muse list [options]
category: muse
arguments: []
options:
  - name: --content
    description: Show file contents preview
    required: false
    type: boolean
  - name: --format
    description: Output format (text, json, markdown)
    required: false
    type: string
  - name: --type
    description: Filter by type (soul, memory, heartbeat, instincts, skills, rules, hooks)
    required: false
    type: string
examples:
  - command: gido muse list
    description: List all MUSE files
  - command: gido muse list --type skills
    description: List skill files
  - command: gido muse list --content
    description: Show file contents
related:
  - gido:muse:read
  - gido:muse:init
  - gido:muse:analyze
workflows:
  - name: "MUSE Discovery Workflow"
    steps:
      - gido:muse:list
      - Select file to read
      - gido:muse:read
      - Update or append
---

# MUSE 메모리 파일 목록 조회

## Overview

List all MUSE memory files and their metadata. Shows file sizes, modification times, and content previews.

**Core principle**: Know what's in MUSE memory. Visibility into learned patterns and knowledge.

## When to Use
- Exploring MUSE memory contents
- Finding specific pattern files
- Checking memory size and status

> 📎 [Reference](references/muse-list-reference.md)

## Tips

- **Use Filters**: Focus on specific file types with `--type`
- **Preview Content**: Use `--content` to see file contents
- **JSON for Scripts**: Use `--format json` for automation
- **Check Regularly**: Monitor memory growth and learning velocity

> 📎 [Troubleshooting](references/troubleshooting.md)

## Memory Statistics

- 파일 수: <memory/ 디렉토리 파일 수>
- 총 크기: <KB>
- 마지막 업데이트: <memory.md mtime>
- 주요 패턴 수: <memory.md의 패턴 엔트리 수>

> 📎 [Exit Codes](references/exit-codes.md)
