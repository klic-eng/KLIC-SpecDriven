## MUSE Pattern Types

### 1. Instincts (본능적 패턴)

Subconscious coding habits and micro-patterns:

```json
{
  "id": "instinct_001",
  "pattern": "error_handling",
  "trigger": "function that returns Result",
  "action": "use ? operator for propagation",
  "confidence": 0.95,
  "occurrences": 42
}
```

**Examples:**
- Error handling patterns (Result/Option propagation)
- Naming conventions (snake_case for Rust)
- Import ordering patterns
- Comment style preferences

### 2. Skills (재사용 가능한 스킬)

High-level reusable capabilities:

```markdown
# SKILL.md

> 📎 [Pattern examples](references/pattern-examples.md)

> 📎 [Example MUSE output](references/example-output.md)

## MUSE Learning Status

### New Patterns Learned: 8

#### High Confidence (≥80%)
- ✅ JWT token creation (95%)
- ✅ Password hashing with Argon2id (88%)
- ✅ Error propagation (92%)

#### Medium Confidence (60-79%)
- ⚠️ Token refresh rotation (75%)
- ⚠️ OAuth integration (68%)

### Memory Update
- instincts.jsonl: +8 entries
- skills/: +3 new skills
- rules/: +1 new rule

### Confidence Score: 82/100
```

### Generate Suggestions

```bash
gido analyze muse suggest --domain authentication
```

**Output:**
```markdown
## MUSE Suggestions: authentication

Based on your patterns, I suggest:

### 1. Implement Token Refresh Rotation
**Confidence**: 95% (42 occurrences)
**Pattern**: Always rotate refresh tokens on use

```rust
// Pattern detected in auth/refresh.rs
pub fn rotate_refresh_token(old: Token) -> NewToken {
    // Your consistent approach
}
```

### 2. Standardize Error Responses
**Confidence**: 88% (23 occurrences)
**Pattern**: Use ApiError enum for auth failures

```rust
// Standardized pattern
pub enum AuthError {
    InvalidCredentials,
    TokenExpired,
    AccountLocked,
}
```

### 3. Add OAuth Integration
**Similarity**: 78% to existing auth patterns
**Confidence**: Medium - needs manual review
```

### Status Report

```bash
gido analyze muse status
```

**Output:**
```markdown
## MUSE Learning Status

### Memory
| Type | Count | Last Updated |
|------|-------|--------------|
| Instincts | 156 | 2 minutes ago |
| Skills | 42 | 1 hour ago |
| Rules | 15 | Yesterday |
| Hooks | 8 | 3 days ago |

### Confidence Distribution
| Range | Count |
|-------|-------|
| 90-100% | 45 |
| 80-89% | 38 |
| 70-79% | 27 |
| < 70% | 46 |

### Top Domains
| Domain | Patterns | Avg Confidence |
|--------|----------|----------------|
| authentication | 42 | 85% |
| database | 38 | 82% |
| api | 35 | 78% |
| testing | 31 | 91% |

### Learning Trend
```
Patterns Learned
      |
  180  |                    ●
      |               ●
  120  |          ●
      |     ●
   60  |●
      +---------------------
        W1  W2  W3  W4  Today
```


| Level | Range | Description | Action |
|-------|-------|-------------|--------|
| **Mastery** | 90-100% | Consistent, proven pattern | Auto-apply |
| **Strong** | 80-89% | Reliable pattern | Suggest proactively |
| **Emerging** | 70-79% | Developing pattern | Suggest with confirmation |
| **Exploring** | < 70% | Experimental pattern | Manual review only |

## MUSE Data Structure

### Instincts (`.gido/muse/instincts.jsonl`)

```json
{"id": "instinct_001", "pattern": "jwt_creation", "trigger": "user_authenticated", "action": "generate_token", "confidence": 0.95, "created_at": "2026-02-09T14:30:00Z"}
{"id": "instinct_002", "pattern": "error_propagation", "trigger": "Result_return", "action": "use_question_operator", "confidence": 0.92, "created_at": "2026-02-09T14:31:00Z"}
```

### Skills (`.gido/muse/skills/*.md`)

Markdown files with reusable patterns.

### Rules (`.gido/muse/rules/*.toml`)

```toml
[[rule]]
id = "K-AUTH-001"
name = "JWT Expiration Check"
severity = "critical"
check = "token.expires_at > now()"
autofix = "return Err(AuthError::TokenExpired)"
```

### Hooks (`.gido/muse/hooks/*.json`)

```json
{
  "event": "pre_commit",
  "condition": "files_changed('*.rs')",
  "action": ["cargo test", "cargo fmt --check"],
  "enabled": true
}
```

## MUSE Learning Cycle

```
┌─────────────────────────────────────────────────────────────┐
│                    MUSE Learning Cycle                      │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│   1. ANALYZE          2. EXTRACT       3. LEARN            │
│   ┌─────────┐        ┌─────────┐      ┌─────────┐         │
│   │ Pattern │  ──▶   │ Reusable│  ──▶  │ Memory  │         │
│   │ Detection│       │ Format  │      │ Storage │         │
│   └─────────┘        └─────────┘      └─────────┘         │
│        │                  │                 │               │
│        ▼                  ▼                 ▼               │
│   Code + Sessions    SKILL.md       instincts.jsonl        │
│   Observation        Extracted      Learned Patterns        │
│                                             │               │
│                                             ▼               │
│                                       4. SUGGEST            │
│                                       ┌─────────┐           │
│                                       │Proactive│           │
│                                       │Hints    │           │
│                                       └─────────┘           │
│                                             │               │
│                                             ▼               │
│                                       Better Code           │
│                                       (Feedback Loop)       │
└─────────────────────────────────────────────────────────────┘
```

## Constitution Compliance

MUSE learning enforces:

| Rule | Check |
|------|-------|
| **K-THINK-001** | AI thinking in English |
| **K-SPEC-002** | EARS + RFC 2119 format |
| **K-QUAL-001** | Complexity limits |
| **K-TDD-001** | Test-first patterns |

## Workflow Context

```mermaid
graph LR
    A[Code/Session] --> B["/gido:muse:analyze"]
    B --> C[Patterns Found]
    C --> D[Extract Skills]
    D --> E[Learn Patterns]
    E --> F[Memory Updated]
    F --> G["/gido:muse:suggest"]
    G --> H[Better Code]
    H --> A
```


### Use Case 1: Extract Reusable Skill

```bash
# After implementing authentication
gido analyze muse analyze --domain authentication
# Shows consistent patterns

gido analyze muse extract --pattern skill --domain auth --output auth-skill.md
# Creates reusable skill file
```

### Use Case 2: Learn Coding Habits

```bash
# Learn your error handling patterns
gido analyze muse learn --confidence 0.8

# Result: Extracts 23 error handling instincts
# - Use ? operator for Result propagation (95%)
# - Early return on validation failure (88%)
# - Custom error types for domain errors (76%)
```

### Use Case 3: Generate Suggestions

```bash
# Before implementing new feature
gido analyze muse suggest --domain authentication

# Result: Get 5 suggestions based on learned patterns
# - Use JWT with 15min expiration
# - Hash passwords with Argon2id
# - Return consistent error responses
```


### 1. Incremental Learning

Start with high-confidence patterns:
```bash
# Only learn proven patterns (90%+)
gido analyze muse learn --confidence 0.9

# Later expand to emerging patterns
gido analyze muse learn --confidence 0.7
```

### 2. Domain Organization

Organize by domain for better context:
```bash
# Analyze specific domains
gido analyze muse analyze --domain authentication
gido analyze muse analyze --domain database
gido analyze muse analyze --domain testing
```

### 3. Regular Updates

Keep MUSE memory current:
```bash
# Weekly learning
gido analyze muse learn --all

# After major features
gido analyze muse analyze --domain <new-feature>
gido analyze muse extract --pattern skill
```

### 4. Validation

Always validate learned patterns:
```bash
# Review before applying
gido analyze muse suggest --domain auth

# Manually verify high-impact patterns
gido analyze muse status --verbose
```

## MUSE System Architecture

```
.gido/muse/
├── instincts.jsonl       # Atomic patterns (one per line)
├── skills/               # Reusable skills (Markdown)
│   ├── authentication.md
│   ├── database.md
│   └── testing.md
├── rules/                # Enforceable rules (TOML)
│   ├── quality.toml
│   └── security.toml
├── hooks/                # Event hooks (JSON)
│   ├── pre-commit.json
│   └── post-edit.json
└── memory.md             # Human-readable memory summary
```

> 📎 [Exit Codes](references/exit-codes.md)
