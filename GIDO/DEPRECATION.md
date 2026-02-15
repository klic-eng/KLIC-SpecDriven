# GIDO CLI Deprecation Guide

This document lists deprecated CLI commands and their Skill replacements.

## Deprecated Commands

| CLI Command | Replacement Skill | Migration |
|-------------|-------------------|-----------|
| `gido amen <spec>` | `/gido:code:create` | Use skill for TDD code generation |
| `gido code create` | `/gido:code:create` | Same skill |
| `gido code review` | `/gido:code:review` | Same skill |
| `gido code fix` | `/gido:code:fix` | Same skill |
| `gido check compliance` | `/gido:check:compliance` | Same skill |
| `gido check quality` | `/gido:check:quality` | Same skill |
| `gido check security` | `/gido:check:security` | Same skill |
| `gido check spec` | `/gido:check:spec` | Same skill |
| `gido analyze gap` | `/gido:analyze:gap` | Same skill |
| `gido analyze impact` | `/gido:analyze:impact` | Same skill |
| `gido project plan` | `/gido:project:plan` | Same skill |
| `gido project implement` | `/gido:project:implement` | Same skill |
| `gido project status` | `/gido:project:status` | Same skill |
| `gido spec new --questions` | `/gido:spec` | Use skill for interactive spec |
| `gido util search` | `gido spec list --filter` | Built-in filtering |
| `gido util list` | `gido spec list` | Same command |
| `gido util export` | `gido spec export` | Moved under spec |

## Benefits of Skills

1. **Full LLM Context**: Skills have access to full conversation context
2. **Interactive Workflow**: Better user interaction via chat
3. **Better Error Handling**: Skills can ask clarifying questions
4. **Consistent Experience**: Unified interface via Claude Code

## Timeline

- **Phase 1 (Current)**: Deprecation warnings added
- **Phase 2**: Commands show warning, suggest skill
- **Phase 3**: Commands removed, skills only

## Questions?

See `.gido/plugins/gido/skills/` for available skills.
