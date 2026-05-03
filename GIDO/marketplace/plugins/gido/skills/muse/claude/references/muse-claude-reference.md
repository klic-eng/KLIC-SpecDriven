## Pattern: Result Propagation

Use `?` operator for Result type error propagation.

**Confidence**: 95% (67 occurrences)

```rust
fn authenticate(user_id: Uuid) -> Result<Token, Error> {
    let user = get_user(user_id)?;
    create_token(user)
}
```

## Pattern: Error Mapping

Map errors at module boundaries.

**Confidence**: 88% (23 occurrences)

```rust
.map_err(|e| Error::Authentication(e.to_string()))?
```

### Next Steps:
  1. Review SKILL.md
  2. Test in Claude Code
  3. Commit to repository

### Use in Claude Code:
  Claude Code will now use this skill for Rust error handling
```

### Export for Claude Code

```bash
gido claude muse export
```

**Output:**
```markdown
✅ Exporting MUSE knowledge for Claude Code...

### Export Contents
  Patterns: 142
  Skills: 5
  Rules: 3
  Hooks: 4

### Export File: .claude/muse-export.json

### Import to Claude Code:
  1. Copy export file to Claude Code project
  2. Add to skills directory
  3. Restart Claude Code

### Direct Integration:
  gido claude inject-context
```

### Show Memory

```bash
gido claude muse memory
```

**Output:**
```markdown
## MUSE Memory for Claude Code

### Recent Learning (24h)

- **JWT Pattern**: 15min expiration, 95% confidence
- **Error Handling**: Result propagation, 92% confidence
- **Database**: Transaction blocks, 85% confidence

### Domain Knowledge

#### Authentication (42 patterns)
Most confident: jwt_creation (95%)
Key insight: Always use short-lived tokens

#### Error Handling (10 patterns)
Most confident: result_propagation (92%)
Key insight: Use `?` operator consistently

### Available for Context Injection
  Run: gido claude inject-context --query "error handling"
```


### Skill Format

Exported skills follow Claude Code SKILL.md format:

```markdown
---
name: error-handling
description: Rust error handling patterns
confidence: 92
---

# Error Handling

## Patterns
[Pattern details]
```

### Context Injection

```bash
# Inject specific context
gido claude inject-context --query "authentication"

# Inject high-confidence patterns
gido claude inject-context --confidence 90

# Inject by domain
gido claude inject-context --domain rust
```


```bash
# 1. Analyze code
gido muse analyze

# 2. Show patterns
gido claude muse patterns

# 3. Evolve to skill
gido claude muse evolve error-handling

# 4. Inject context
gido claude inject-context

# 5. Use in Claude Code
# Claude Code now has access to learned patterns
```

> 📎 [Pattern selection guide](references/pattern-selection.md)

