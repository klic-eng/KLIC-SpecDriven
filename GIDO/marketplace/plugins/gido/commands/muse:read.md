---
name: gido:muse:read
description: Use when reading MUSE memory files (soul, memory, heartbeat)
cli_command: gido muse read --type <type>
category: muse
arguments:
  - name: --type
    description: File type to read (soul, memory, heartbeat, instincts)
    required: true
    type: string
  - name: --format
    description: Output format (text, markdown, json)
    required: false
    type: string
examples:
  - command: gido muse read --type soul
    description: Read project soul
  - command: gido muse read --type memory --format json
    description: Read memory as JSON
related:
  - gido:muse:list
  - gido:muse:write
  - gido:muse:append
workflows:
  - name: "MUSE Read Workflow"
    steps:
      - gido:muse:list
      - gido:muse:read
      - Review content
      - gido:muse:append or gido:muse:write
---

# /gido:muse:read - Read MUSE Files

## Overview

Read and display MUSE memory files. Access project soul, learned memory, activity heartbeat, or instinct patterns.

**Core principle**: Access learned knowledge. Read memory to understand what has been learned.

## When to Use

**Use when:**
- Reviewing project identity and vision
- Checking learned patterns and knowledge
- Viewing activity history
- Reading instinct patterns for analysis

**Don't use when:**
- Adding new entries (use `/gido:muse:append` instead)
- Writing file content (use `/gido:muse:write` instead)
- Running pattern analysis (use `/gido:muse:analyze` instead)

## CLI Command

```bash
gido muse read --type <type> [options]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `--type` | string | Yes | File type: soul, memory, heartbeat, instincts |

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--format` | string | Output: text, markdown, json | text |
| `--limit` | number | Limit output lines (for large files) | 100 |
| `--filter` | string | Filter content by keyword | - |

## Usage Examples

### Read Project Soul

```bash
gido muse read --type soul
```

**Output:**
```markdown
# Project Soul

## Vision
A spec-driven development tool that makes Test-Driven Development accessible to everyone through simplified workflows.

## Philosophy
- **Simple specs, formal implementation**: PMs write Chobo (PDCA), developers implement GIDO (EARS + RFC 2119)
- **Bridge worlds**: Translate between non-technical requirements and formal specifications
- **Quality through automation**: Automated validation, testing, and compliance checking
- **Learning continuously**: MUSE system learns from every session and codebase

## Identity
**GIDO CLI**: Get It Done with Order

We are a Rust-based command-line tool for spec-driven development. We use:
- EARS (Easy Approach to Requirements Syntax) for clear requirements
- RFC 2119 keywords (MUST/SHOULD/MAY) for unambiguous specifications
- TDD (Test-Driven Development) for quality code
- PDCA workflow for non-developers

## Values
- **Quality First**: No compromise on code quality, ever
- **Automation Everywhere**: If it can be automated, it should be
- **Learning Continuously**: Every session teaches us something new
- **User Empathy**: Make tools accessible to PMs and planners, not just developers
- **Standards Compliance**: Follow Korean AI Basic Law and constitutional rules

## Goals

### Short-term (0-3 months)
- Complete Tier 1-5 skill refinement (44/58 skills)
- Integrate MUSE learning system
- Achieve 168+ test coverage
- Polish web dashboard

### Medium-term (3-6 months)
- Full MUSE automation with Claude Code
- Multi-language support (beyond Rust)
- Enterprise features (team collaboration)
- Integration with popular tools

### Long-term (6+ months)
- Self-improving AI system
- Autonomous pattern discovery
- Cross-project knowledge transfer
- Industry-standard spec-driven development

## Core Principles

1. **K-SPEC-001**: Requirements drive implementation
2. **K-TDD-001**: Tests before code
3. **K-THINK-001**: Think in English, output in Korean
4. **KLAW compliance**: Follow Korean AI Basic Law

---
*Last Updated: 2026-02-09*
```

### Read Learned Memory

```bash
gido muse read --type memory
```

**Output:**
```markdown
# MUSE Memory

## Learning Statistics

- **Total Patterns**: 142
- **Skills Extracted**: 5
- **Rules Established**: 3
- **Learning Velocity**: 12 patterns/day

## Domain Knowledge

### Authentication (42 patterns)
**Most Common Patterns:**
- JWT token creation with 15min expiration (95% confidence)
- Password hashing using bcrypt (88% confidence)
- Error propagation with `?` operator (92% confidence)

**Learned from:**
- `src/auth/login.rs` (23 occurrences)
- `src/auth/token.rs` (15 occurrences)
- `src/api/auth.rs` (4 occurrences)

### Database (38 patterns)
**Most Common Patterns:**
- Diesel ORM query structure (91% confidence)
- Transaction handling with blocks (85% confidence)
- Connection pooling configuration (78% confidence)

### API Design (35 patterns)
**Most Common Patterns:**
- Axum router with `/:id` parameters (87% confidence)
- JSON response format consistency (94% confidence)
- Error handling with `ApiError` enum (89% confidence)

### Testing (31 patterns)
**Most Common Patterns:**
- Unit test file naming: `*_test.rs` (98% confidence)
- Integration test setup with Testcontainers (76% confidence)
- Test case description format (82% confidence)

## Code Patterns

### Rust Patterns (67 patterns)
- Result type error handling
- Async/await with tokio
- Builder pattern for complex structs
- Clone vs Copy semantics
- Lifetime annotations

### TypeScript Patterns (28 patterns)
- Interface-first design
- Async/await patterns
- React hooks patterns
- Type guards for discriminated unions

### Python Patterns (15 patterns)
- Type hints for all functions
- Context managers for resources
- Dataclass for structured data
- Generator patterns for sequences

## Lessons Learned

### Session 2026-02-09: Spec Refinement Project
**Pattern Learned**: Enhanced skill template format
- **Before**: Simple frontmatter
- **After**: Comprehensive frontmatter with name, description, cli_command, category, arguments, examples, related, workflows
- **Result**: Better discoverability and usage

**Key Insight**: Users need:
- Clear "Use when" guidance
- Comprehensive examples
- Related command references
- Workflow diagrams

### Session 2026-02-08: Chobo PDCA Implementation
**Pattern Learned**: PDCA for non-developers
- Chobo (simplified) → GIDO (formal) conversion
- 5-file structure: requirements, design, tasks, acceptance, report
- Successfully tested with PM users

**Key Insight**: Language and complexity matter
- Non-developers find EARS + RFC 2119 intimidating
- Simple conversational format works better for PMs
- Conversion bridge enables developer handoff

### Session 2026-02-07: MUSE System Design
**Pattern Learned**: Self-reinforcement learning
- instincts.jsonl for atomic patterns
- skills/ for reusable capabilities
- rules/ for enforceable standards
- hooks/ for automation triggers

**Key Insight**: Systematic pattern capture
- Every session produces learnable patterns
- Confidence scores indicate reliability
- High confidence (90%+) = auto-apply
- Medium confidence (70-89%) = suggest with confirmation
- Low confidence (<70%) = manual review only

---
*Total Patterns: 142*
*Last Updated: 2026-02-09 17:00*
```

### Read Activity Heartbeat

```bash
gido muse read --type heartbeat
```

**Output:**
```markdown
# MUSE Heartbeat

## Activity Log

| Date | Event | Details | Impact |
|------|-------|---------|--------|
| 2026-02-09 17:00 | Pattern Learning | Learned 12 new patterns from code analysis | +12 instincts |
| 2026-02-09 16:45 | Skill Extraction | Extracted error-handling skill | +1 skill |
| 2026-02-09 15:30 | Spec Refinement | Completed Tier 5 skills (9 Chobo commands) | +9 skills |
| 2026-02-09 14:30 | MUSE Init | Initialized MUSE memory system | System ready |
| 2026-02-08 10:00 | Chobo Creation | Created PDCA workflow for PMs | +1 workflow |
| 2026-02-07 09:15 | Rule Addition | Added K-THINK-001 (English thinking) | +1 rule |

## Learning Velocity

| Period | Patterns | Skills | Rules | Average Confidence |
|--------|----------|--------|-------|-------------------|
| Week 1 | 45 | 2 | 1 | 82% |
| Week 2 | 67 | 3 | 1 | 85% |
| Week 3 | 30 | 0 | 1 | 88% |
| **Total** | **142** | **5** | **3** | **85%** |

## Milestones

- [x] MUSE system initialized
- [x] First pattern learned
- [x] First skill extracted
- [x] 100 patterns milestone
- [x] First automation hook active
- [ ] 200 patterns milestone
- [ ] 10 skills extracted
- [ ] Full Claude Code integration

## Learning Trend

```
Patterns Learned
      |
  180  |                    ● Latest
      |               ●
  120  |          ● ●
      |     ● ● ●
   60  |● ● ● ● ●
      +---------------------
        W1  W2  W3  W4  W5
```

## Health Status

**Overall**: 🟢 Healthy
- **Learning Rate**: 12 patterns/day (active)
- **Pattern Quality**: 85% avg confidence (high)
- **Memory Growth**: Sustainable
- **Automation**: 4 hooks active

---
*Last Heartbeat: 2026-02-09 17:00*
```

### Read Instinct Patterns

```bash
gido muse read --type instincts --limit 20
```

**Output:**
```json
{"id": "instinct_001", "pattern": "jwt_creation", "trigger": "user_authenticated", "action": "create_jwt_token_with_15min_expiration", "confidence": 0.95, "occurrences": 42, "created_at": "2026-02-08T10:00:00Z", "source": "code_analysis"}
{"id": "instinct_002", "pattern": "error_propagation", "trigger": "function_returns_result", "action": "use_question_operator_for_propagation", "confidence": 0.92, "occurrences": 67, "created_at": "2026-02-08T10:05:00Z", "source": "code_analysis"}
{"id": "instinct_003", "pattern": "password_hashing", "trigger": "storing_password", "action": "use_bcrypt_with_minimum_12_rounds", "confidence": 0.88, "occurrences": 15, "created_at": "2026-02-08T10:10:00Z", "source": "code_analysis"}
{"id": "instinct_004", "pattern": "transaction_handling", "trigger": "database_write_operation", "action": "use_transaction_blocks", "confidence": 0.85, "occurrences": 23, "created_at": "2026-02-08T10:15:00Z", "source": "code_analysis"}
```

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:muse:list` | List all MUSE files |
| `/gido:muse:write` | Write MUSE file directly |
| `/guse:muse:append` | Add entries to MUSE files |
| `/gido:muse:analyze` | Analyze patterns for learning |

## Tips

- **Use --limit**: For large files like instincts.jsonl, use `--limit` to preview
- **Filter Content**: Use `--filter` to search for specific keywords
- **JSON Format**: Use `--format json` for programmatic access
- **Regular Reviews**: Read memory weekly to refresh on learned patterns

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "File not found" | Run `gido muse init` first |
| "File empty" | No patterns learned yet, run `gido muse analyze` |
| "Permission denied" | Check file permissions |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | File read successfully | Review content |
| 1 | File not found | Run `gido muse init` |
| 2 | Invalid type | Use valid type: soul, memory, heartbeat, instincts |
| 3 | Read error | Check permissions and file format

## Filtering Examples

### Filter Memory by Keyword

```bash
gido muse read --type memory --filter "authentication"
```

Shows only authentication-related patterns.

### Limit Output

```bash
gido muse read --type instincts --limit 10
```

Shows only first 10 instinct patterns.
