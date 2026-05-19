## Pending MUSE Suggestions

### Summary
  Total: 8 suggestions
  Skills: 5
  Rules: 2
  Hooks: 1

### SKILL Suggestions (5)

| ID | Name | Confidence | Patterns | Domain | Age |
|----|------|------------|----------|--------|-----|
| S001 | error-handling | 95% | 10 | rust | 2h |
| S002 | authentication | 92% | 12 | auth | 2h |
| S003 | database | 88% | 18 | db | 2h |
| S004 | testing | 85% | 8 | test | 2h |
| S005 | api-endpoint | 83% | 15 | api | 2h |

### Rule Suggestions (2)

| ID | Name | Confidence | Occurrences | Severity |
|----|------|------------|-------------|----------|
| R001 | K-ERROR-001 | 95% | 67 | high |
| R002 | K-AUTH-001 | 88% | 42 | high |

### Hook Suggestions (1)

| ID | Event | Confidence | Action |
|----|-------|------------|--------|
| H001 | PostToolUse | 82% | format-code |

### Actions:
  View details: gido muse suggestions --details
  Apply all: gido muse suggest --apply
  Apply by ID: gido muse apply <id>
  Dismiss: gido muse dismiss <id>
```

### Filter by Type

```bash
gido muse suggestions --type skill
```

**Output:**
```markdown
## Skill Suggestions (5)

### S001: error-handling
**Confidence**: 95%
**Patterns**: 10
**Occurrences**: 67
**Domain**: rust
**Age**: 2 hours

**Patterns included:**
- Result propagation with `?` operator (95%, 67 occurrences)
- Error mapping at boundaries (88%, 23 occurrences)
- Custom error types (82%, 15 occurrences)

**Preview:**
```rust
fn authenticate(id: Uuid) -> Result<Token, Error> {
    let user = get_user(id)?;
    create_token(user)
}
```

### S002: authentication
**Confidence**: 92%
**Patterns**: 12
**Domain**: auth

**Patterns included:**
- JWT token creation (95%, 42 occurrences)
- Password hashing (88%, 15 occurrences)
- Token validation (82%, 28 occurrences)

### S003: database
**Confidence**: 88%
**Patterns**: 18
**Domain**: db

**Patterns included:**
- Diesel ORM patterns (91%, 38 occurrences)
- Transaction blocks (85%, 23 occurrences)
- Connection pooling (78%, 12 occurrences)

### S004: testing
**Confidence**: 85%
**Patterns**: 8
**Domain**: test

### S005: api-endpoint
**Confidence**: 83%
**Patterns**: 15
**Domain**: api
```

### Show Details

```bash
gido muse suggestions --details
```

**Output:**
```markdown
> 📎 [Suggestion examples](references/suggestion-examples.md)

## Pattern: Error Mapping

Convert errors at boundaries with `.map_err()`.

## Pattern: Custom Errors

Define domain errors with `thiserror`.
```

### Apply or Dismiss
  Apply: gido muse apply S001
  Dismiss: gido muse dismiss S001
  View raw: gido muse suggestions S001 --raw
```

### JSON Format

```bash
gido muse suggestions --format json
```

**Output:**
```json
{
  "total": 8,
  "skills": [
    {
      "id": "S001",
      "name": "error-handling",
      "type": "skill",
      "confidence": 0.95,
      "patterns": 10,
      "occurrences": 67,
      "domain": "rust",
      "created_at": "2026-02-09T15:30:00Z",
      "status": "pending"
    }
  ],
  "rules": [
    {
      "id": "R001",
      "name": "K-ERROR-001",
      "type": "rule",
      "confidence": 0.95,
      "occurrences": 67,
      "severity": "high",
      "created_at": "2026-02-09T15:30:00Z",
      "status": "pending"
    }
  ],
  "hooks": [
    {
      "id": "H001",
      "name": "post-edit:format",
      "type": "hook",
      "event": "PostToolUse",
      "confidence": 0.82,
      "created_at": "2026-02-09T15:30:00Z",
      "status": "pending"
    }
  ]
}
```

### Show Applied Too

```bash
gido muse suggestions --no-pending
```

**Output:**
```markdown
> 📎 [Suggestion catalog](references/suggestion-catalog.md)


| Status | Description | Action |
|--------|-------------|--------|
| pending | Awaiting review | Apply or dismiss |
| applied | Created and active | View or remove |
| dismissed | Rejected | Can restore |


```
Pattern Analysis
    ↓
Generate (gido muse suggest)
    ↓
Pending (gido muse suggestions)
    ↓
    ├─→ Apply (gido muse apply) → Active
    ├─→ Dismiss (gido muse dismiss) → Dismissed
    └─→ Ignore → Stale
```


```bash
# Apply all high-confidence skills
gido muse suggestions --type skill --format json | \
  jq '.skills[] | select(.confidence >= 0.90)' | \
  xargs -I {} gido muse apply {}

# Dismiss all low-confidence
gido muse suggestions --format json | \
  jq '.[] | select(.confidence < 0.70)' | \
  xargs -I {} gido muse dismiss {}
```


```bash
# Export suggestions for Claude Code review
gido muse suggestions --format json > suggestions.json

# In Claude Code:
# "Review the suggestions in suggestions.json and recommend which to apply"
```

> 📎 [Exit Codes](references/exit-codes.md)
