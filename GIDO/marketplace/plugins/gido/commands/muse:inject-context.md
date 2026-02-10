---
name: gido:claude:inject-context
description: Use when injecting MUSE context into Claude Code sessions
cli_command: gido claude inject-context [options]
category: muse
arguments: []
options:
  - name: --query
    description: Search query for filtering patterns
    required: false
    type: string
  - name: --domain
    description: Filter by domain (rust, auth, database, etc.)
    required: false
    type: string
  - name: --confidence
    description: Minimum confidence threshold (0-100)
    required: false
    type: number
  - name: --format
    description: Output format (markdown, json, compact)
    required: false
    type: string
examples:
  - command: gido claude inject-context --query "authentication"
    description: Inject authentication context
  - command: gido claude inject-context --confidence 90
    description: Inject high-confidence patterns only
related:
  - gido:claude:muse
  - gido:muse:analyze
  - gido:muse:search
workflows:
  - name: "Context Injection Workflow"
    steps:
      - gido muse analyze
      - gido claude inject-context --query <topic>
      - Review injected context
      - Start Claude Code with context
---

# /gido:claude:inject-context - Inject Context

## Overview

Inject MUSE learned patterns into Claude Code sessions. Provides contextual knowledge for improved AI assistance.

**Core principle**: Context-aware AI. Give Claude Code access to learned patterns for better suggestions.

## When to Use

**Use when:**
- Starting Claude Code with domain knowledge
- Providing context for specific tasks
- Injecting high-confidence patterns
- Sharing learned patterns with Claude Code

**Don't use when:**
- Managing MUSE files (use `/gido:muse:write` instead)
- Analyzing new patterns (use `/gido:muse:analyze` instead)
- Evolving patterns to skills (use `gido claude muse evolve` instead)

## CLI Command

```bash
gido claude inject-context [options]
```

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--query` | string | Search query for filtering | All patterns |
| `--domain` | string | Filter: rust, auth, database, api, test | All domains |
| `--confidence` | number | Minimum confidence (0-100) | 70 |
| `--format` | string | Output: markdown, json, compact | markdown |
| `--limit` | number | Maximum patterns to inject | 50 |
| `--output` | path | Write to file instead of stdout | - |

## Usage Examples

### Inject All Context

```bash
gido claude inject-context
```

**Output:**
```markdown
## MUSE Context for Claude Code

### Project Identity (soul.md)
GIDO CLI: Spec-driven development tool using EARS + RFC 2119

### Learned Patterns (142)

#### High Confidence (90%+)

1. **JWT Authentication** (95%)
   - Create tokens with 15min expiration
   - Use for API authentication
   - Domain: authentication

2. **Error Propagation** (92%)
   - Use `?` operator for Result types
   - Map errors at boundaries
   - Domain: rust

3. **Password Hashing** (88%)
   - Use bcrypt with 12+ rounds
   - Never store plain passwords
   - Domain: authentication

#### Medium Confidence (80-89%)

4. **Transaction Blocks** (85%)
   - Wrap database writes in transactions
   - Use Diesel transaction API
   - Domain: database

5. **Test Organization** (82%)
   - Name tests: `*_test.rs`
   - Group with `mod tests`
   - Domain: testing

### Project Rules
- K-TDD-001: Write tests first
- K-SPEC-001: Follow requirements.md
- K-THINK-001: Think in English

### Domain Summary
- Authentication: 42 patterns
- Database: 38 patterns
- API Design: 35 patterns
- Testing: 31 patterns
```

### Inject by Query

```bash
gido claude inject-context --query "authentication"
```

**Output:**
```markdown
## MUSE Context: Authentication

### Related Patterns (5)

1. **JWT Token Creation** (95%, 42 occurrences)
   ```rust
   let token = create_jwt_token(user.id, Duration::from_secs(900));
   ```
   When user authenticates, create JWT with 15min expiration

2. **Password Hashing** (88%, 15 occurrences)
   ```rust
   let hash = bcrypt::hash(password, bcrypt::DEFAULT_COST)?;
   ```
   Always hash passwords before storage

3. **Token Validation** (82%, 28 occurrences)
   ```rust
   let claims = validate_token(token)?;
   ```
   Validate JWT on protected routes

### Related Skills
- `.gido/muse/skills/authentication.md` (92% confidence)

### Domain Rules
- Never store plain passwords
- Use short-lived tokens (15min)
- Validate tokens on every request

### Key Insights
- JWT tokens with 15min expiration balance security and UX
- bcrypt with 12+ rounds is industry standard
- Token validation should happen at middleware layer
```

### Inject High Confidence Only

```bash
gido claude inject-context --confidence 90
```

**Output:**
```markdown
## High-Confidence MUSE Context (90%+)

### Selected Patterns (3)

1. **JWT Token Creation** (95%)
   Domain: authentication
   Trigger: User authenticated
   Action: Create token with 15min expiration

2. **Result Propagation** (92%)
   Domain: rust
   Trigger: Function returns Result
   Action: Use `?` operator

3. **API Response Format** (91%)
   Domain: api
   Trigger: Returning JSON response
   Action: Use consistent ApiResponse<T> struct

### Ready for Claude Code
  These patterns are proven and reliable
  Use them with confidence
```

### Inject by Domain

```bash
gido claude inject-context --domain rust
```

**Output:**
```markdown
## MUSE Context: Rust

### Rust Patterns (67)

#### Error Handling (10 patterns)
- **Result Propagation** (92%): Use `?` operator
- **Error Mapping** (88%): `.map_err()` at boundaries
- **Custom Errors** (82%): Use `thiserror` derive

#### Async (12 patterns)
- **Tokio Runtime** (89%): `#[tokio::main]` for entry point
- **Async Traits** (85%): Use `async_trait` for trait methods
- **Spawn Tasks** (87%): `tokio::spawn()` for concurrency

#### Data Structures (15 patterns)
- **Builder Pattern** (84%): For complex structs
- **Clone vs Copy** (81%): Implement Copy for small types
- **HashMap Usage** (86%): Prefer over BTreeMap for general use

### Code Examples

#### Error Handling
```rust
fn authenticate(id: Uuid) -> Result<Token, Error> {
    let user = get_user(id)?;           // ? operator (92%)
    create_token(user)
}
```

#### Async Handler
```rust
#[tokio::main]
async fn main() {
    let listener = TcpListener::bind(...).await?;
    // ... (89%)
}
```

### Rust-Specific Rules
- Use Result<T, E> for fallible operations
- Prefer `?` over `match` for error propagation
- Implement `Debug` for all error types
```

### JSON Format

```bash
gido claude inject-context --format json
```

**Output:**
```json
{
  "project": {
    "name": "GIDO CLI",
    "identity": "Spec-driven development tool",
    "philosophy": "EARS + RFC 2119 for clear requirements"
  },
  "patterns": [
    {
      "id": "jwt_creation",
      "confidence": 0.95,
      "domain": "authentication",
      "trigger": "user_authenticated",
      "action": "create_jwt_token_with_15min_expiration",
      "occurrences": 42
    },
    {
      "id": "result_propagation",
      "confidence": 0.92,
      "domain": "rust",
      "trigger": "function_returns_result",
      "action": "use_question_operator",
      "occurrences": 67
    }
  ],
  "rules": [
    {
      "id": "K-TDD-001",
      "severity": "critical",
      "description": "Write tests before code"
    }
  ],
  "stats": {
    "total_patterns": 142,
    "high_confidence": 67,
    "injected_patterns": 50
  }
}
```

### Write to File

```bash
gido claude inject-context --query "database" --output db-context.md
```

**Output:**
```markdown
✅ Injecting database context to file...

### Patterns found: 18
### Confidence threshold: 70%
### Output: db-context.md

### File content preview:
```markdown
## MUSE Context: Database

### Diesel ORM Patterns (38 occurrences)
- Query structure pattern
- Transaction blocks
- Connection pooling

[...]
```

### Use in Claude Code:
  cat db-context.md | pbcopy  # Copy to clipboard
  # Then paste into Claude Code
```

### Compact Format

```bash
gido claude inject-context --format compact
```

**Output:**
```markdown
MUSE Context:
- jwt_creation(95%,auth): 15min JWT tokens
- result_propagation(92%,rust): ? operator
- password_hashing(88%,auth): bcrypt 12+
- transaction_blocks(85%,db): Diesel tx
- api_response(91%,api): ApiResponse<T>

Rules: K-TDD-001(tests first), K-SPEC-001(follow spec)
Total: 142 patterns, 67 high-confidence
```

## Context Formats

### Markdown Format
Best for: Human review, documentation, direct input

**Features:**
- Structured sections
- Code examples
- Readable formatting

### JSON Format
Best for: Programmatic use, API integration

**Features:**
- Machine-readable
- Structured data
- Easy parsing

### Compact Format
Best for: Quick reference, minimal context

**Features:**
- Concise
- Token-efficient
- Quick scan

## Related Commands

| Command | Purpose |
|---------|---------|
| `gido claude muse` | MUSE integration commands |
| `/gido:muse:analyze` | Analyze code patterns |
| `/gido:muse:search` | Search specific patterns |

## Tips

- **Use Queries**: Filter by topic for relevant context
- **High Confidence**: Use `--confidence 90` for proven patterns
- **Domain Filter**: Use `--domain` for specific language/area
- **JSON Output**: Use for programmatic Claude Code integration
- **Compact**: Use when token count matters

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "No patterns found" | Lower `--confidence` or broaden query |
| "Context too large" | Use `--limit` or `--format compact` |
| "No results for domain" | Check available domains with `gido muse list` |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Context injected | Use in Claude Code |
| 1 | No matching patterns | Adjust filters |
| 2 | Write failed | Check file permissions |

## Claude Code Integration

### Manual Integration

```bash
# 1. Generate context
gido claude inject-context --query "rust" > rust-context.md

# 2. In Claude Code, paste:
"""
I'm working on a Rust project with these established patterns:

[Content of rust-context.md]

Please follow these patterns when suggesting code.
"""
```

### Programmatic Integration

```bash
# Export as JSON
gido claude inject-context --format json > context.json

# Use with Claude Code API (if available)
claude-code --context context.json
```

### Session Template

```bash
# Create session with context
gido claude inject-context --query "authentication" \
  --output auth-context.txt

# Start Claude Code with context
cat <<EOF | pbcopy
I'm working on authentication in GIDO CLI.

## Established Patterns:
$(cat auth-context.txt)

Please follow these patterns.
EOF

# Paste into Claude Code
```

## Context Best Practices

1. **Be Specific**: Use `--query` for focused context
2. **High Quality**: Use `--confidence 90` for production
3. **Token Efficient**: Use `--format compact` for large context
4. **Keep Updated**: Regenerate after significant changes
5. **Version Control**: Commit context files for reproducibility

## Domain Keywords

| Domain | Keywords | Example Patterns |
|--------|----------|------------------|
| rust | rust, error, async, tokio | Result propagation, async traits |
| auth | auth, jwt, password, token | JWT creation, password hashing |
| database | db, sql, diesel, transaction | Transaction blocks, connection pooling |
| api | api, endpoint, handler, response | API response format, error responses |
| test | test, spec, mock, assert | Test organization, assertion patterns |
