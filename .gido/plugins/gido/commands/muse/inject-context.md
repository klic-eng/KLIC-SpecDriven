---
name: gido:muse:inject-context
description: MUSE 학습 컨텍스트를 세션에 주입
cli_command: gido claude inject-context [options]
category: muse
arguments: []
options:
  - name: --query
    description: Search query for filtering patterns
    required: false
    type: string
  - name: --domain
    description: Filter by domain (rust, auth, database, etc.)
    required: false
    type: string
  - name: --confidence
    description: Minimum confidence threshold (0-100)
    required: false
    type: number
  - name: --format
    description: Output format (markdown, json, compact)
    required: false
    type: string
examples:
  - command: gido claude inject-context --query "authentication"
    description: Inject authentication context
  - command: gido claude inject-context --confidence 90
    description: Inject high-confidence patterns only
related:
  - gido:claude:muse
  - gido:muse:analyze
  - gido:muse:search
workflows:
  - name: "Context Injection Workflow"
    steps:
      - gido muse analyze
      - gido claude inject-context --query <topic>
      - Review injected context
      - Start Claude Code with context
---

# /gido:claude:inject-context - Inject Context

## Overview

Inject MUSE learned patterns into Claude Code sessions. Provides contextual knowledge for improved AI assistance.

**Core principle**: Context-aware AI. Give Claude Code access to learned patterns for better suggestions.

## When to Use
- Starting Claude Code with domain knowledge
- Providing context for specific tasks
- Injecting high-confidence patterns

> 📎 [Reference](references/muse-inject-context-reference.md)

## Tips

- **Use Queries**: Filter by topic for relevant context
- **High Confidence**: Use `--confidence 90` for proven patterns
- **Domain Filter**: Use `--domain` for specific language/area
- **JSON Output**: Use for programmatic Claude Code integration
- **Compact**: Use when token count matters

> 📎 [Troubleshooting](references/troubleshooting.md)

## Claude Code Integration

## Established Patterns:

## Context Best Practices


> 📎 [Exit Codes](references/exit-codes.md)
