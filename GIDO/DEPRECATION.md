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

## Migration Examples

### Code Generation

**Before (CLI):**
```bash
gido code create user-auth --tier mvp
```

**After (Skill):**
```
User: /gido:code:create user-auth

AI: .gido/specs/user-auth/ 스펙을 확인했습니다. 8개의 MUST 요구사항이 있습니다.
    어떤 티어까지 구현할까요? (MVP/Core/Product)

User: MVP

AI: MVP 티어 5개 작업으로 분해했습니다. 함께 진행할까요?
```

**Benefits:**
- Full LLM context for better code generation
- Interactive TDD workflow
- Can ask questions during implementation

### Compliance Check

**Before (CLI):**
```bash
gido check compliance src/auth.rs
```

**After (Skill):**
```
User: /gido:check:compliance src/auth.rs

AI: AI 기본법 준수 검사를 시작합니다...
    [분석 결과를 대화형으로 안내]
```

### Gap Analysis

**Before (CLI):**
```bash
gido analyze gap user-auth
```

**After (Skill):**
```
User: /gido:analyze:gap user-auth

AI: user-auth 스펙과 구현 코드의 갭을 분석합니다...
    [발견된 갭에 대해 질문하고 해결 방안 제안]
```

### Project Planning

**Before (CLI):**
```bash
gido project plan user-auth --tier mvp
```

**After (Skill):**
```
User: /gido:project:plan user-auth

AI: .gido/specs/user-auth/ 스펙을 읽었습니다. 12개 요구사항이 있습니다.
    어떤 범위까지 계획할까요?
    A) MVP만 (빠른 출시)
    B) MVP + Core (1차 릴리스)
    C) 전체 (장기 로드맵)

User: B

AI: MVP + Core 8개 작업으로 계획을 수립합니다...
```

## Why Skills?

| Feature | CLI | Skills |
|---------|-----|--------|
| LLM Context | Limited | Full conversation |
| Interactivity | Flags only | Natural dialogue |
| Error Recovery | Manual retry | Ask clarifying questions |
| Customization | Config files | Natural language |
| Workflow | Single command | Multi-step guidance |

## Questions?

See `.gido/plugins/gido/skills/` for available skills.
