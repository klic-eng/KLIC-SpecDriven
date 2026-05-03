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
> 📎 [Context examples](references/context-examples.md)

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

$(cat auth-context.txt)

Please follow these patterns.
EOF

# Paste into Claude Code
```


1. **Be Specific**: Use `--query` for focused context
2. **High Quality**: Use `--confidence 90` for production
3. **Token Efficient**: Use `--format compact` for large context
4. **Keep Updated**: Regenerate after significant changes
5. **Version Control**: Commit context files for reproducibility

> 📎 [Domain keyword reference](references/domain-keywords.md)

