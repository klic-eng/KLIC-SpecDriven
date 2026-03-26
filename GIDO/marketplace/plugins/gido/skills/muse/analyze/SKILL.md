---
name: muse:analyze
description: MUSE 코드베이스 패턴 추출·분석
cli_command: gido muse analyze [options]
category: muse
arguments:
  - name: action
    description: Action to perform (analyze, extract, learn, suggest)
    required: false
    type: string
  - name: --domain
    description: Domain to analyze (authentication, database, api, etc.)
    required: false
    type: string
  - name: --pattern
    description: Pattern type (instinct, skill, rule, hook)
    required: false
    type: string
  - name: --confidence
    description: Minimum confidence threshold (0.0-1.0)
    required: false
    type: number
  - name: --output
    description: Save analysis results to file
    required: false
    type: string
  - name: --format
    description: Output format (json, jsonl, markdown)
    required: false
    type: string
  - name: --jaccard
    description: Jaccard similarity threshold for pattern clustering
    required: false
    type: number
  - name: --support
    description: Minimum support count for pattern extraction
    required: false
    type: number
  - name: --json
    description: Output in JSON format
    required: false
    type: boolean
examples:
  - command: gido analyze muse analyze --domain authentication
    description: Analyze authentication domain patterns
  - command: gido analyze muse extract --pattern skill --output SKILL.md
    description: Extract reusable skill from patterns
  - command: gido analyze muse learn --confidence 0.8
    description: Learn patterns with 80%+ confidence
related:
  - gido:muse:suggest
  - gido:muse:status
  - gido:spec
  - gido:quality:report
workflows:
  - name: "MUSE Learning Workflow"
    steps:
      - gido:muse:analyze
      - gido:muse:extract
      - gido:muse:learn
      - gido:muse:suggest
---

# /gido:muse:analyze - MUSE Pattern Analysis

## Overview

Analyze development patterns for self-reinforcement learning. Extract reusable knowledge (instincts, skills, rules, hooks) from code and sessions.

**Core principle**: Learn from every session. Patterns become knowledge. Knowledge becomes automation.

**MUSE** = Meta-cognitive Universal Self-improvement Engine - A system that observes, learns, and evolves from development patterns.

## When to Use

**Use when:**
- Extracting reusable patterns from code
- Creating skills from successful implementations
- Learning coding habits and instincts
- Building automated suggestions
- Analyzing domain-specific patterns
- Post-session knowledge extraction

**Don't use when:**
- Just viewing code (use editor instead)
- Quick code review (use `/gido:code:review` instead)
- Spec validation (use `/gido:check:spec` instead)

## CLI Command

```bash
gido muse analyze [options]
```

## Actions

| Action | Description | Default |
|--------|-------------|---------|
| `analyze` | Analyze patterns in codebase | analyze |
| `extract` | Extract specific pattern type | - |
| `learn` | Learn patterns into MUSE memory | - |
| `suggest` | Generate suggestions from patterns | - |
| `status` | Show MUSE learning status | - |

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `action` | string | No | Action to perform |

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--domain` | string | Domain to analyze | All domains |
| `--pattern` | string | Pattern type: instinct, skill, rule, hook | All types |
| `--confidence` | number | Minimum confidence (0.0-1.0) | 0.5 |
| `--output` | string | Save results to file | stdout |
| `--format` | string | Output: json, jsonl, markdown | jsonl |
| `--verbose` | flag | Detailed analysis output | false |
| `--jaccard` | number | Jaccard similarity threshold | 0.3 |
| `--support` | number | Minimum support count | 2 |
| `--json` / `-j` | flag | Output in JSON format | false |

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

## Pattern: Authentication Flow

### When to Use
User login, token validation, session management

### Implementation
1. Validate credentials
2. Generate JWT token
3. Return to client

### Files
- src/auth/login.rs
- src/auth/token.rs
- tests/auth_test.rs
```

**Examples:**
- API endpoint patterns
- Database query patterns
- Frontend component patterns
- Test organization patterns

### 3. Rules (코딩 규칙)

Enforceable coding standards:

```json
{
  "rule": "K-QUAL-001",
  "name": "Cyclomatic Complexity Limit",
  "check": "count decision points in function",
  "limit": 10,
  "severity": "high",
  "autofix": "extract smaller functions"
}
```

**Examples:**
- Complexity limits
- Security requirements
- Performance guidelines
- Testing standards

### 4. Hooks (이벤트 후크)

Trigger points for automation:

```json
{
  "event": "pre_tool_use",
  "condition": "tool == 'Write' && file.endsWith('.ts')",
  "action": "run_prettier",
  "enabled": true
}
```

**Examples:**
- Pre-commit validation
- Post-edit formatting
- Test execution triggers
- Documentation generation

## Usage Examples

### Analyze Domain Patterns

```bash
gido analyze muse analyze --domain authentication
```

**Output:**
```markdown
## MUSE Analysis: authentication

### Patterns Found: 12

#### Instincts (8)
| Pattern | Confidence | Occurrences |
|---------|------------|-------------|
| JWT token creation | 95% | 42 |
| Password hashing with Argon2id | 88% | 15 |
| Error propagation with ? operator | 92% | 67 |
| Early return on validation failure | 85% | 23 |

#### Skills (3)
| Skill | Files | Reusability |
|-------|-------|-------------|
| Login flow | auth/login.rs, api/auth.rs | HIGH |
| Token refresh | auth/refresh.rs, tests/ | MEDIUM |
| Password reset | auth/reset.rs | HIGH |

#### Rules (1)
| Rule | Severity | Enforcement |
|------|----------|-------------|
| No plaintext passwords | CRITICAL | ✅ Active |

### Learning Opportunities
- Extract login flow as reusable skill
- Create rule for token expiration handling
- Add instinct for OAuth integration

### Next Steps
1. Extract: `gido analyze muse extract --pattern skill --domain auth`
2. Learn: `gido analyze muse learn --confidence 0.8`
3. Suggest: `gido analyze muse suggest --domain auth`
```

### Extract Patterns

```bash
gido analyze muse extract --pattern skill --domain authentication --output SKILL.md
```

Extracts reusable skill from analyzed patterns.

### Learn Patterns

```bash
gido analyze muse learn --confidence 0.8
```

**Output:**
```markdown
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

## Confidence Levels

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

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:muse:suggest` | Generate suggestions from learned patterns |
| `/gido:muse:status` | Show MUSE learning status |
| `/gido:spec` | Create new specs |
| `/gido:quality:report` | Quality metrics |
| `/gido:code:review` | Review code patterns |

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

## Tips

- **Start with Instincts**: Extract micro-patterns first, they're most reliable
- **High Confidence Only**: Only auto-apply 90%+ confidence patterns
- **Domain-Specific**: Analyze by domain for better relevance
- **Regular Learning**: Run learn command weekly to update memory
- **Review Suggestions**: Always review suggestions before applying

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "No patterns found" | Domain may be too new, try broader domain |
| "Low confidence" | Pattern not consistent, needs more occurrences |
| "Too many suggestions" | Increase `--confidence` threshold |
| "Pattern extraction failed" | Check pattern syntax, review manual extraction |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Analysis complete | Review results |
| 1 | Domain not found | Check domain name |
| 2 | Invalid pattern type | Use instinct, skill, rule, or hook |
| 3 | Memory write failed | Check permissions |

## Use Cases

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

## Best Practices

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
