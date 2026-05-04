
| Type | Output | Confidence Threshold | Use Case |
|------|--------|---------------------|----------|
| skill | SKILL.md files | 80%+ | Reusable capabilities |
| rule | .toml rules | 85%+ | Enforceable standards |
| hook | .json hooks | 75%+ | Event automation |


### Skill Creation

| Criteria | Threshold | Description |
|----------|-----------|-------------|
| Pattern Count | 5+ | Minimum patterns to form skill |
| Confidence | 80%+ | Pattern reliability |
| Occurrences | 10+ | Real-world usage |
| Domain | Distinct | Clear domain boundary |

**Example:**
```
Pattern: JWT token creation
Occurrences: 42
Confidence: 95%
Domain: authentication
→ CREATE: authentication.md SKILL
```

### Rule Creation

| Criteria | Threshold | Description |
|----------|-----------|-------------|
| Pattern Count | 3+ | Minimum patterns |
| Confidence | 85%+ | High reliability |
| Enforceable | Yes | Can check automatically |
| Clear Violation | Yes | Easy to detect |

**Example:**
```
Pattern: Use `?` for Result propagation
Occurrences: 67
Confidence: 92%
Enforceable: Yes (AST check)
→ CREATE: K-ERROR-001 rule
```

### Hook Creation

| Criteria | Threshold | Description |
|----------|-----------|-------------|
| Trigger | Clear | Event type identified |
| Action | Scriptable | Can automate |
| Confidence | 75%+ | Reasonable reliability |
| Safety | High | Won't break workflow |

**Example:**
```
Trigger: Post file edit
Action: Format code with rustfmt
Confidence: 82%
Safety: High (formatting only)
→ CREATE: post-edit:format hook
```


### SKILL.md Template

```markdown
---
name: error-handling
description: Rust error handling patterns
confidence: 92
patterns: 10
occurrences: 67
domain: rust
---

# Error Handling Skill

> 📎 [Pattern examples](references/pattern-examples.md)

## Pattern: Error Mapping

Convert errors at module boundaries.
```

### Rule Template

```toml
[rule]
id = "K-ERROR-001"
name = "result-propagation"
severity = "high"
confidence = 92

[rule.pattern]
description = "Use ? operator for Result propagation"
occurrences = 67

[rule.check]
type = "ast"
pattern = "question_operator"
```

### Hook Template

```json
{
  "id": "post-edit:format",
  "event": "PostToolUse",
  "trigger": {
    "tool": "Write",
    "extension": ".rs"
  },
  "action": {
    "command": "rustfmt",
    "args": ["$FILE"]
  },
  "confidence": 0.82
}
```


| Level | Range | Action |
|-------|-------|--------|
| Very High | 95-100% | Auto-apply without review |
| High | 90-94% | Auto-apply with logging |
| Medium | 80-89% | Review before applying |
| Low | 70-79% | Manual review only |
| Very Low | <70% | Ignore |

> 📎 [Workflow examples](references/workflow-examples.md)

## Pattern Evolution

The suggest command is the first step in pattern evolution:

```
instincts.jsonl (raw patterns)
    ↓
gido muse suggest (generate suggestions)
    ↓
SKILL.md / rules / hooks (structured knowledge)
    ↓
gido muse evolve (full evolution to commands/agents)
```

> 📎 [Exit Codes](references/exit-codes.md)
