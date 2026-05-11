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
workflows:
  - name: "MUSE Suggestion Workflow"
    steps:
      - gido:muse:analyze
      - gido:muse:suggest
      - Review suggestions
      - gido:muse:append
---

# MUSE 패턴 기반 스킬·규칙·훅 제안

## Overview

Generate suggestions from learned MUSE patterns. Creates SKILL.md files, rules, and hooks based on high-confidence patterns.

**Core principle**: Pattern-driven automation. Transform learned patterns into actionable suggestions.

## When to Use
- Converting patterns to reusable skills
- Creating enforceable rules from patterns
- Setting up automation hooks

## Suggestion Types

| 유형 | 대상 | 생성 조건 |
|------|------|----------|
| **skill** | SKILL.md 파일 | 동일 패턴 3회 이상 반복 감지 |
| **rule** | constitution.toml 규칙 | 위반 패턴이 2회 이상 발견 |
| **hook** | hooks/ 스크립트 | 반복적인 수동 검증 단계 자동화 가능 시 |

## Suggestion Criteria

| 기준 | 임계값 | 설명 |
|------|--------|------|
| confidence | ≥ 70% | 제안 표시 최소 임계값 |
| production | ≥ 90% | `--apply` 자동 적용 임계값 |
| frequency | ≥ 3회 | 동일 패턴 반복 횟수 |
| recency | ≤ 30일 | 패턴 관찰 기간 제한 |

## Tips

- **High Confidence**: Use `--confidence 90` for production-ready suggestions
- **Interactive Mode**: Use `--interactive` for selective application
- **Review First**: List suggestions before applying with `--apply`
- **Pattern Quality**: Higher confidence = more reliable patterns
- **Domain Focus**: Use `--type` to focus on specific areas

> 📎 [Troubleshooting](references/troubleshooting.md)

> 📎 [muse-suggest-reference](references/muse-suggest-reference.md)


> 📎 [Exit Codes](references/exit-codes.md)
