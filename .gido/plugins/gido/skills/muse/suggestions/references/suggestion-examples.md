## S001: error-handling (SKILL)

### Metadata
- **ID**: S001
- **Type**: SKILL
- **Confidence**: 95%
- **Patterns**: 10
- **Occurrences**: 67
- **Domain**: rust
- **Created**: 2026-02-09 15:30
- **Source**: Code analysis

### Patterns

1. **Result Propagation** (95%, 67 occurrences)
   ```rust
   let result = operation()?;
   ```
   Use `?` operator for Result type error propagation

2. **Error Mapping** (88%, 23 occurrences)
   ```rust
   .map_err(|e| Error::Authentication(e.to_string()))?
   ```
   Convert errors at module boundaries

3. **Custom Error Types** (82%, 15 occurrences)
   ```rust
   #[derive(Debug, thiserror::Error)]
   enum Error { ... }
   ```
   Define domain-specific error types

### Recommended SKILL.md

```markdown
# Rust Error Handling

> 📎 [Pattern examples](references/pattern-examples.md)

