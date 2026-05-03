---
name: gido:muse:claude
description: MUSE 학습 결과를 Claude 스킬로 연동
cli_command: gido claude muse <cmd> [args]
category: muse
arguments:
  - name: cmd
    description: MUSE command (patterns, instincts, memory, search, evolve)
    required: true
    type: string
  - name: args
    description: Command arguments
    required: false
    type: string
examples:
  - command: gido claude muse patterns
    description: Show learned patterns
  - command: gido claude muse evolve error-handling
    description: Evolve patterns to skill
related:
  - gido:muse:analyze
  - gido:muse:evolve
  - gido:claude:inject-context
workflows:
  - name: "Claude Code MUSE Workflow"
    steps:
      - gido claude muse patterns
      - gido claude muse evolve
      - gido claude inject-context
      - Use in Claude Code
---

# /gido:claude:muse - Claude Code MUSE Integration

## Overview

Integrate MUSE learned patterns with Claude Code skills. Provides commands for patterns, instincts, memory, search, and evolution.

**Core principle**: Bridge MUSE knowledge to Claude Code. Make learned patterns available during development.

## When to Use
- Showing learned patterns to Claude Code
- Evolving patterns into Claude Code skills
- Searching MUSE memory from Claude Code

## Commands

| Command | Description | Output |
|---------|-------------|--------|
| `patterns` | Show learned patterns | Pattern list with confidence |
| `instincts` | Show raw instincts | JSONL format |
| `memory` | Show MUSE memory | Formatted memory content |
| `search` | Search patterns | Search results |
| `evolve` | Evolve to skill | SKILL.md file |
| `export` | Export for Claude Code | Formatted export |

> 📎 [Pattern Catalog (Reference)](references/pattern-catalog.md)

> 📎 [Muse Claude (Reference)](references/muse-claude-reference.md)

## Claude Code Integration

## When to Use
- Working with Result types
- Propagating errors in Rust
- Mapping errors at boundaries


## Tips

- **Evolve High Confidence**: Focus on 90%+ patterns for Claude Code skills
- **Search First**: Use search to find relevant patterns before evolving
- **Export Regularly**: Keep Claude Code skills in sync with MUSE learning
- **Test Skills**: Verify evolved skills work in Claude Code

> 📎 [Troubleshooting](references/troubleshooting.md)

## Claude Code Workflow


> 📎 [Exit Codes](references/exit-codes.md)
