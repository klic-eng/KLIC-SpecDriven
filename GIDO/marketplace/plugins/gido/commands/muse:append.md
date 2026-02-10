---
name: gido:muse:append
description: Use when adding new entries to MUSE memory files
cli_command: gido muse append --type <type> --title <title> --content <content>
category: muse
arguments:
  - name: --type
    description: File type (soul, memory, heartbeat)
    required: true
    type: string
  - name: --title
    description: Entry title
    required: true
    type: string
  - name: --content
    description: Entry content
    required: true
    type: string
  - name: --tags
    description: Entry tags (comma-separated)
    required: false
    type: string
examples:
  - command: gido muse append --type memory --title "JWT Pattern" --content "JWT tokens with 15min expiration"
    description: Add pattern to memory
  - command: gido muse append --type heartbeat --title "Analysis Complete" --content "Learned 12 patterns"
    description: Log activity
related:
  - gido:muse:read
  - gido:muse:write
  - gido:muse:list
workflows:
  - name: "MUSE Update Workflow"
    steps:
      - gido:muse:analyze
      - gido:muse:append
      - gido:muse:read
      - Verify entry added
---

# /gido:muse:append - Append to MUSE Files

## Overview

Add new entries to MUSE memory files. Supports adding to soul.md, memory.md, and heartbeat.md with structured formatting.

**Core principle**: Grow MUSE knowledge organically. Append learnings as patterns are discovered.

## When to Use

**Use when:**
- Adding learned patterns to memory
- Logging MUSE activities
- Updating project soul
- Recording new insights
- Documenting lessons learned

**Don't use when:**
- Overwriting entire file (use `/gido:muse:write` instead)
- Adding instinct patterns (use `/gido:muse:analyze` instead)
- Creating new files (use `gido muse init` instead)

## CLI Command

```bash
gido muse append --type <type> --title <title> --content <content> [options]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `--type` | string | Yes | File type: soul, memory, heartbeat |
| `--title` | string | Yes | Entry title/header |
| `--content` | multi | Yes | Entry content |
| `--tags` | string | No | Comma-separated tags |

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--timestamp` | flag | Add timestamp automatically | true |
| `--author` | string | Author attribution | current user |
| `--priority` | string | Entry priority (high, medium, low) | medium |

## Entry Formats by Type

### soul.md Format

```bash
gido muse append --type soul --title "Core Value" --content "Quality is non-negotiable" --tags philosophy
```

**Appends to soul.md:**
```markdown
## Core Value

Quality is non-negotiable

*Added: 2026-02-09 17:30*
*Tags: philosophy*
```

### memory.md Format

```bash
gido muse append --type memory --title "JWT Pattern" --content "Use JWT tokens with 15min expiration for authentication" --tags auth,security
```

**Appends to memory.md:**
```markdown
### JWT Pattern

**Date**: 2026-02-09 17:30
**Tags**: auth, security
**Priority**: High

Use JWT tokens with 15min expiration for authentication

**Occurrences**: 42
**Confidence**: 95%
**Source**: Code analysis
```

### heartbeat.md Format

```bash
gido muse append --type heartbeat --title "Pattern Learning" --content "Learned 12 new patterns from authentication domain" --priority high
```

**Appends to heartbeat.md:**
```markdown
| 2026-02-09 17:30 | Pattern Learning | Learned 12 new patterns from authentication domain | High |
```

## Usage Examples

### Add to Memory

```bash
gido muse append --type memory \
  --title "Error Propagation Pattern" \
  --content "Use ? operator for Result type error propagation in Rust" \
  --tags rust,error-handling
```

**Output:**
```markdown
✅ Appending to memory.md...

### Entry Added
**Type**: memory
**Title**: Error Propagation Pattern
**Tags**: rust, error-handling
**Timestamp**: 2026-02-09 17:30:00

### Entry Preview:
```markdown
### Error Propagation Pattern

**Date**: 2026-02-09 17:30
**Tags**: rust, error-handling
**Priority**: Medium

Use ? operator for Result type error propagation in Rust
```
```

### Log Activity

```bash
gido muse append --type heartbeat \
  --title "Skill Extraction" \
  --content "Extracted error-handling skill from 67 code occurrences" \
  --priority high
```

**Output:**
```markdown
✅ Appending to heartbeat.md...

### Activity Logged
| 2026-02-09 17:30 | Skill Extraction | Extracted error-handling skill from 67 code occurrences | High |
```

### Add to Soul

```bash
gido muse append --type soul \
  --title "New Value" \
  --content "Accessibility matters - tools should be usable by PMs and planners" \
  --tags philosophy,identity
```

**Output:**
```markdown
✅ Appending to soul.md...

### Soul Updated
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

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:muse:read` | Read MUSE files |
| `/gido:muse:write` | Write entire file |
| `/gido:muse:list` | List MUSE files |
| `/gido:muse:analyze` | Auto-analyze and learn patterns |

## Tips

- **Be Specific**: Use descriptive titles for easy retrieval
- **Use Tags**: Add relevant tags for filtering and search
- **Set Priority**: Mark important entries with `--priority high`
- **Add Context**: Include confidence % and source for patterns
- **Regular Updates**: Append to memory as you learn

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "File not found" | Run `gido muse init` first |
| "Append failed" | Check file permissions |
| "Entry too long" | Content may be truncated, consider shorter content |
| "Invalid format" | Ensure content is properly quoted |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Entry appended successfully | Continue working |
| 1 | File not found | Run `gido muse init` |
| 2 | Invalid type | Use valid type: soul, memory, heartbeat |
| 3 | Write error | Check permissions and disk space |

## Entry Templates

### Pattern Entry Template

```bash
gido muse append --type memory \
  --title "Pattern: <name>" \
  --content '<description>

**Occurrences**: <number>
**Confidence**: <percentage>%
**Source**: <code/session analysis>
**Domain**: <auth/database/api/testing>' \
  --tags <domain>,<language>
```

### Lesson Learned Entry

```bash
gido muse append --type memory \
  --title "Session <date>: <topic>" \
  --content '**Pattern Learned**: <what>

**Key Insight**: <why it matters>

**Impact**: <how it affects work>' \
  --tags lessons-learned,<topic>
```

### Activity Log Entry

```bash
gido muse append --type heartbeat \
  --title "<event name>" \
  --content '<description of what happened>' \
  --priority <high/medium/low>
```

## Searching Entries

After appending entries, you can search them:

```bash
# Read memory and filter
gido muse read --type memory --filter "JWT"

# List files to see growth
gido muse list
```
