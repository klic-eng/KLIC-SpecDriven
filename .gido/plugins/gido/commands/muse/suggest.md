---
name: gido:muse:suggest
description: MUSE 패턴 기반 스킬·규칙·훅 제안
cli_command: gido muse suggest [options]
category: muse
arguments:
  - name: --analyze
    description: Analyze patterns before suggesting
    required: false
    type: boolean
  - name: --type
    description: Suggestion type (skill, rule, hook, all)
    required: false
    type: string
  - name: --confidence
    description: Minimum confidence threshold (0-100)
    required: false
    type: number
examples:
  - command: gido muse suggest --analyze
    description: Analyze and generate suggestions
  - command: gido muse suggest --type skill --confidence 90
    description: Suggest only high-confidence skills
related:
  - gido:muse:analyze
  - gido:muse:suggestions
  - gido:muse:evolve
workflows:
  - name: "MUSE Suggestion Workflow"
    steps:
      - gido:muse:analyze
      - gido:muse:suggest
      - Review suggestions
      - gido:muse:evolve or gido:muse:append
---

# /gido:muse:suggest - Generate Suggestions

## Overview

Generate suggestions from learned MUSE patterns. Creates SKILL.md files, rules, and hooks based on high-confidence patterns.

**Core principle**: Pattern-driven automation. Transform learned patterns into actionable suggestions.

## When to Use
- Converting patterns to reusable skills
- Creating enforceable rules from patterns
- Setting up automation hooks

## Suggestion Types

## Suggestion Criteria

## Suggestion Format

> 📎 [Reference](references/muse-suggest-reference.md)

## Tips

- **High Confidence**: Use `--confidence 90` for production-ready suggestions
- **Interactive Mode**: Use `--interactive` for selective application
- **Review First**: List suggestions before applying with `--apply`
- **Pattern Quality**: Higher confidence = more reliable patterns
- **Domain Focus**: Use `--type` to focus on specific areas

> 📎 [Troubleshooting](references/troubleshooting.md)

## Confidence Levels

> 📎 [Reference](references/muse-suggest-reference.md)
