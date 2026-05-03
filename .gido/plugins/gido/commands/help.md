---
name: gido:help
description: 도움말
cli_command: gido help [command]
category: help
arguments:
  - name: command
    description: Specific command for detailed help
    required: false
    type: string
  - name: --category
    description: Show help for category only
    required: false
    type: string
  - name: --examples
    description: Show usage examples
    required: false
    type: boolean
examples:
  - command: gido help
    description: Show general help
  - command: gido help spec
    description: Show detailed help for spec command
  - command: gido help --category analyze
    description: Show all analyze commands
related:
  - gido:index
  - gido:spec
workflows:
  - name: "Help Workflow"
    steps:
      - gido:help
      - Discover command
      - Execute with confidence
---

# /gido:help - GIDO Command Help

## Overview

Display comprehensive help for GIDO CLI commands, including usage examples, arguments, and related commands.

**Core principle**: Help should be helpful. Discoverability reduces learning curve.

## When to Use
- Learning GIDO commands
- Checking command syntax
- Finding related commands

> 📎 [Help (Reference)](references/help-reference.md)

## Tips

- **Start with Examples**: Use `--examples` flag for practical help
- **Category Browse**: Use `--category` to discover related commands
- **Progressive Learning**: Start with `gido help`, then `gido help <command>`
- **Related Commands**: Help output shows related commands for exploration

> 📎 [Troubleshooting](references/troubleshooting.md)


> 📎 [Exit Codes](references/exit-codes.md)
