---
name: gido:muse:analyze
description: MUSE 코드베이스 패턴 추출·분석
cli_command: gido analyze muse [action] [options]
category: muse
arguments:
  - name: action
    description: Action to perform (analyze, extract, learn, suggest)
    required: false
    type: string
  - name: --domain
    description: Domain to analyze (authentication, database, api, etc.)
    required: false
    type: string
  - name: --pattern
    description: Pattern type (instinct, skill, rule, hook)
    required: false
    type: string
  - name: --confidence
    description: Minimum confidence threshold (0.0-1.0)
    required: false
    type: number
  - name: --output
    description: Save analysis results to file
    required: false
    type: string
  - name: --format
    description: Output format (json, jsonl, markdown)
    required: false
    type: string
examples:
  - command: gido analyze muse analyze --domain authentication
    description: Analyze authentication domain patterns
  - command: gido analyze muse extract --pattern skill --output SKILL.md
    description: Extract reusable skill from patterns
  - command: gido analyze muse learn --confidence 0.8
    description: Learn patterns with 80%+ confidence
related:
  - gido:muse:suggest
  - gido:muse:status
  - gido:spec
  - gido:quality:report
workflows:
  - name: "MUSE Learning Workflow"
    steps:
      - gido:muse:analyze
      - gido:muse:extract
      - gido:muse:learn
      - gido:muse:suggest
---

# /gido:muse:analyze - MUSE Pattern Analysis

## Overview

Analyze development patterns for self-reinforcement learning. Extract reusable knowledge (instincts, skills, rules, hooks) from code and sessions.

**Core principle**: Learn from every session. Patterns become knowledge. Knowledge becomes automation.

**MUSE** = Meta-cognitive Universal Self-improvement Engine - A system that observes, learns, and evolves from development patterns.

## When to Use
- Extracting reusable patterns from code
- Creating skills from successful implementations
- Learning coding habits and instincts

## Actions

| Action | Description | Default |
|--------|-------------|---------|
| `analyze` | Analyze patterns in codebase | analyze |
| `extract` | Extract specific pattern type | - |
| `learn` | Learn patterns into MUSE memory | - |
| `suggest` | Generate suggestions from patterns | - |
| `status` | Show MUSE learning status | - |

> 📎 [Reference](references/muse-analyze-reference.md)

## Confidence Levels

> 📎 [Reference](references/muse-analyze-reference.md)

## Tips

- **Start with Instincts**: Extract micro-patterns first, they're most reliable
- **High Confidence Only**: Only auto-apply 90%+ confidence patterns
- **Domain-Specific**: Analyze by domain for better relevance
- **Regular Learning**: Run learn command weekly to update memory
- **Review Suggestions**: Always review suggestions before applying

> 📎 [Troubleshooting](references/troubleshooting.md)

## Use Cases

## Best Practices

> 📎 [Reference](references/muse-analyze-reference.md)
