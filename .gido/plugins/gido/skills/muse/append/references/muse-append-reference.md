## New Value

Accessibility matters - tools should be usable by PMs and planners

*Added: 2026-02-09 17:30*
*Tags: philosophy, identity*
```

### Multi-line Content

```bash
gido muse append --type memory \
  --title "API Endpoint Pattern" \
  --content 'Axum router pattern:
- Use `/:id` for resource parameters
- Return consistent JSON format
- Use ApiError enum for errors' \
  --tags api,rust
```

**Output:**
```markdown
✅ Appending to memory.md...

### Entry Added
**Type**: memory
**Title**: API Endpoint Pattern
**Tags**: api, rust
**Timestamp**: 2026-02-09 17:30:00

### Entry Preview:
```markdown
### API Endpoint Pattern

**Date**: 2026-02-09 17:30
**Tags**: api, rust
**Priority**: Medium

Axum router pattern:
- Use `/:id` for resource parameters
- Return consistent JSON format
- Use ApiError enum for errors
```
```

## Content Formatting

### Markdown Content

For multi-line content with formatting:

```bash
gido muse append --type memory \
  --title "Testing Best Practices" \
  --content '## Test Organization
- Name test files: `*_test.rs`
- Use descriptive test names
- Group related tests with `mod tests { ... }`'
```

### Code Snippets

For code examples:

```bash
gido muse append --type memory \
  --title "Rust Iterator Pattern" \
  --content '```rust
for item in collection {
    // Process item
}
```'
```

### Lists

For bullet points:

```bash
gido muse append --type memory \
  --title "Code Review Checklist" \
  --content '- Check spec compliance
- Review test coverage
- Verify error handling
- Check for security issues'
```

## Tags

Tags organize entries for retrieval:

| Tag | Category | Examples |
|-----|----------|----------|
| rust | Language | rust, error-handling, async |
| typescript | Language | typescript, react, api |
| python | Language | python, async, type-hints |
| auth | Domain | auth, jwt, session, password |
| database | Domain | database, query, transaction |
| testing | Practice | testing, unit, integration |
| philosophy | Category | philosophy, values, identity |

### Tag Usage

```bash
# Single tag
--tags rust

# Multiple tags
--tags rust,error-handling

# Domain + practice
--tags auth,security

# Philosophy
--tags philosophy,values
```

## Priority Levels

| Priority | When to Use | Icon |
|----------|-------------|------|
| high | Critical patterns, security issues | 🔴 |
| medium | Common practices, standard patterns | 🟡 |
| low | Nice-to-know, optional patterns | 🟢 |

## Searching Entries

After appending entries, you can search them:

```bash
# Read memory and filter
gido muse read --type memory --filter "JWT"

# List files to see growth
gido muse list
```

> 📎 [Exit Codes](references/exit-codes.md)
