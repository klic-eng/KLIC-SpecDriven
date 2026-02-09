---
name: gido:claude:muse
description: Use when integrating MUSE with Claude Code skills
cli_command: gido claude muse <cmd> [args]
category: muse
arguments:
  - name: cmd
    description: MUSE command (patterns, instincts, memory, search, evolve)
    required: true
    type: string
  - name: args
    description: Command arguments
    required: false
    type: string
examples:
  - command: gido claude muse patterns
    description: Show learned patterns
  - command: gido claude muse evolve error-handling
    description: Evolve patterns to skill
related:
  - gido:muse:analyze
  - gido:muse:evolve
  - gido:claude:inject-context
workflows:
  - name: "Claude Code MUSE Workflow"
    steps:
      - gido claude muse patterns
      - gido claude muse evolve
      - gido claude inject-context
      - Use in Claude Code
---

# /gido:claude:muse - Claude Code MUSE Integration

## Overview

Integrate MUSE learned patterns with Claude Code skills. Provides commands for patterns, instincts, memory, search, and evolution.

**Core principle**: Bridge MUSE knowledge to Claude Code. Make learned patterns available during development.

## When to Use

**Use when:**
- Showing learned patterns to Claude Code
- Evolving patterns into Claude Code skills
- Searching MUSE memory from Claude Code
- Injecting MUSE context into sessions

**Don't use when:**
- Direct MUSE operations (use `gido muse` commands instead)
- Analyzing code patterns (use `/gido:muse:analyze` instead)
- Managing MUSE files (use `/gido:muse:write` instead)

## CLI Command

```bash
gido claude muse <cmd> [args]
```

## Commands

| Command | Description | Output |
|---------|-------------|--------|
| `patterns` | Show learned patterns | Pattern list with confidence |
| `instincts` | Show raw instincts | JSONL format |
| `memory` | Show MUSE memory | Formatted memory content |
| `search` | Search patterns | Search results |
| `evolve` | Evolve to skill | SKILL.md file |
| `export` | Export for Claude Code | Formatted export |

## Usage Examples

### Show Patterns

```bash
gido claude muse patterns
```

**Output:**
```markdown
## MUSE Patterns (142)

### High Confidence (90%+)

1. **jwt_creation** (95%, 42 occurrences)
   Trigger: User authenticated
   Action: Create JWT token with 15min expiration
   Domain: authentication

2. **result_propagation** (92%, 67 occurrences)
   Trigger: Function returns Result
   Action: Use `?` operator for propagation
   Domain: rust

### Medium Confidence (80-89%)

3. **transaction_handling** (85%, 23 occurrences)
   Trigger: Database write
   Action: Use transaction blocks
   Domain: database

4. **error_mapping** (88%, 15 occurrences)
   Trigger: Module boundary
   Action: Map errors with .map_err()
   Domain: rust

### Available for Claude Code
  High confidence patterns ready for evolution
  Run: gido claude muse evolve <pattern>
```

### Show Instincts

```bash
gido claude muse instincts
```

**Output:**
```json
{"id": "instinct_001", "pattern": "jwt_creation", "trigger": "user_authenticated", "action": "create_jwt_token_with_15min_expiration", "confidence": 0.95, "occurrences": 42, "created_at": "2026-02-09T10:00:00Z", "source": "code_analysis"}
{"id": "instinct_002", "pattern": "result_propagation", "trigger": "function_returns_result", "action": "use_question_operator_for_propagation", "confidence": 0.92, "occurrences": 67, "created_at": "2026-02-09T10:05:00Z", "source": "code_analysis"}
```

### Search Patterns

```bash
gido claude muse search "authentication"
```

**Output:**
```markdown
## Search Results: "authentication"

### 5 patterns found

1. **jwt_creation** (95%)
   Create JWT token with 15min expiration
   42 occurrences in authentication code

2. **password_hashing** (88%)
   Hash passwords with bcrypt (12+ rounds)
   15 occurrences in user management

3. **token_validation** (82%)
   Validate JWT tokens on protected routes
   28 occurrences in API handlers

### Related Skills:
  - authentication.md (92% confidence)
  Consider: gido claude muse evolve authentication
```

### Evolve Pattern to Skill

```bash
gido claude muse evolve error-handling
```

**Output:**
```markdown
✅ Evolving error-handling patterns to Claude Code skill...

### Analyzing patterns
  Found 10 related patterns
  Average confidence: 92%
  Total occurrences: 67

### Creating SKILL.md
  ✅ Patterns extracted
  ✅ Examples generated
  ✅ Frontmatter created

### Created: .claude/skills/error-handling/SKILL.md

### Skill Content:
---
name: error-handling
description: Rust error handling patterns with Result types
confidence: 92
patterns: 10
---

# Rust Error Handling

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

## Claude Code Integration

### Skill Format

Exported skills follow Claude Code SKILL.md format:

```markdown
---
name: error-handling
description: Rust error handling patterns
confidence: 92
---

# Error Handling

## When to Use
- Working with Result types
- Propagating errors in Rust
- Mapping errors at boundaries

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

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:muse:analyze` | Analyze code patterns |
| `/gido:muse:evolve` | Evolve patterns to skills |
| `gido claude inject-context` | Inject MUSE context |

## Tips

- **Evolve High Confidence**: Focus on 90%+ patterns for Claude Code skills
- **Search First**: Use search to find relevant patterns before evolving
- **Export Regularly**: Keep Claude Code skills in sync with MUSE learning
- **Test Skills**: Verify evolved skills work in Claude Code

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "No patterns found" | Run `gido muse analyze` first |
| "Evolution failed" | Check pattern count and confidence |
| "Export empty" | Verify MUSE has learned patterns |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Command succeeded | Review output |
| 1 | Command not found | Use valid command |
| 2 | No patterns | Run analysis first |
| 3 | Evolution failed | Check pattern quality |

## Claude Code Workflow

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

## Pattern Selection for Claude Code

| Confidence | Action |
|------------|--------|
| 95-100% | Auto-evolve to skill |
| 90-94% | Evolve with review |
| 80-89% | Manual review only |
| <80% | Not suitable for automation |
