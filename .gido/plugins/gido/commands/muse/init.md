---
name: gido:muse:init
description: MUSE 메모리 디렉토리 초기화
cli_command: gido muse init [options]
category: muse
arguments: []
options:
  - name: --force
    description: Force reinitialize even if MUSE already exists
    required: false
    type: boolean
  - name: --template
    description: Template to use (default, minimal, full)
    required: false
    type: string
examples:
  - command: gido muse init
    description: Initialize MUSE memory system
  - command: gido muse init --force
    description: Force reinitialize
related:
  - gido:muse:read
  - gido:muse:list
  - gido:muse:write
workflows:
  - name: "MUSE Setup Workflow"
    steps:
      - gido:muse:init
      - Write initial entries
      - gido:muse:analyze
      - Build pattern knowledge
---

# /gido:muse:init - Initialize MUSE Memory

## Overview

Initialize the MUSE (Meta-cognitive Universal Self-improvement Engine) memory system. Creates the core Markdown files for storing learned patterns, instincts, skills, and knowledge.

**Core principle**: Start with organized memory. Proper structure enables effective pattern learning and knowledge retention.

## When to Use
- Setting up MUSE for the first time
- Reinitializing corrupted MUSE files
- Creating fresh MUSE structure

> 📎 [Reference](references/muse-init-reference.md)

## Learning Velocity

> 📎 [Reference](references/muse-init-reference.md)

## Tips

- **Start with soul.md**: Define project identity before learning patterns
- **Initialize Early**: Set up MUSE at project start for maximum learning
- **Backups**: Use `--force` carefully, it overwrites existing files
- **Templates**: Use `--template minimal` for simple projects
- **Full Template**: Use `--template full` for comprehensive setup with examples

> 📎 [Troubleshooting](references/troubleshooting.md)

> 📎 [Reference](references/muse-init-reference.md)

## Integration with Claude Code
- Pattern-aware code suggestions
- Consistent coding style
- Automated quality checks

