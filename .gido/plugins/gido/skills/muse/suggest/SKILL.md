---
name: muse:suggest
description: MUSE 패턴 기반 스킬·규칙·훅 제안
cli_command: gido muse suggest [options]
category: muse
arguments:
  - name: --analyze
    description: Analyze patterns before suggesting
    required: false
    type: boolean
  - name: --type
    description: Suggestion type (skill, rule, hook, all)
    required: false
    type: string
  - name: --confidence
    description: Minimum confidence threshold (0-100)
    required: false
    type: number
  - name: --self-correct
    description: Enable self-correction validation (GIDO rules-based)
    required: false
    type: boolean
examples:
  - command: gido muse suggest --analyze
    description: Analyze and generate suggestions
  - command: gido muse suggest --type skill --confidence 90
    description: Suggest only high-confidence skills
related:
  - gido:muse:analyze
  - gido:muse:suggestions
  - gido:muse:evolve
workflows:
  - name: "MUSE Suggestion Workflow"
    steps:
      - gido:muse:analyze
      - gido:muse:suggest
      - Review suggestions
      - gido:muse:evolve or gido:muse:append
---

# /gido:muse:suggest - Generate Suggestions

## Overview

Generate suggestions from learned MUSE patterns. Creates SKILL.md files, rules, and hooks based on high-confidence patterns.

**Core principle**: Pattern-driven automation. Transform learned patterns into actionable suggestions.

## When to Use

**Use when:**
- Converting patterns to reusable skills
- Creating enforceable rules from patterns
- Setting up automation hooks
- Reviewing learned knowledge
- Planning pattern evolution

**Don't use when:**
- Reading existing suggestions (use `/gido:muse:suggestions` instead)
- Analyzing patterns (use `/gido:muse:analyze` instead)
- Directly appending to memory (use `/gido:muse:append` instead)

## CLI Command

```bash
gido muse suggest [options]
```

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--analyze` | flag | Analyze patterns before suggesting | false |
| `--type` | string | Filter: skill, rule, hook, all | all |
| `--confidence` | number | Minimum confidence (0-100) | 70 |
| `--limit` | number | Maximum suggestions to generate | 20 |
| `--interactive` | flag | Interactive mode with confirmations | false |
| `--apply` | flag | Auto-apply high-confidence suggestions | false |
| `--self-correct` | flag | Enable self-correction validation (GIDO rules-based) | false |

## Suggestion Types

| Type | Output | Confidence Threshold | Use Case |
|------|--------|---------------------|----------|
| skill | SKILL.md files | 80%+ | Reusable capabilities |
| rule | .toml rules | 85%+ | Enforceable standards |
| hook | .json hooks | 75%+ | Event automation |

## Usage Examples

### Generate All Suggestions

```bash
gido muse suggest
```

**Output:**
```markdown
✅ Generating suggestions from learned patterns...

### Pattern Analysis
  Total Patterns: 142
  High Confidence (80%+): 67
  Medium Confidence (70-79%): 45

### Suggestions Generated: 8

#### SKILL Suggestions (5)
  ✅ authentication.md (12 patterns, 92% confidence)
  ✅ database.md (18 patterns, 88% confidence)
  ✅ testing.md (8 patterns, 85% confidence)
  ✅ api-endpoint.md (15 patterns, 83% confidence)
  ✅ error-handling.md (9 patterns, 81% confidence)

#### Rule Suggestions (2)
  ✅ K-ERROR-001 (67 occurrences, 95% confidence)
  ✅ K-AUTH-001 (42 occurrences, 88% confidence)

#### Hook Suggestions (1)
  ✅ post-edit:format-code (23 occurrences, 82% confidence)

### Next Steps:
  Review suggestions: gido muse suggestions
  Apply suggestions: gido muse suggest --apply
  Evolve manually: gido muse evolve
```

### Analyze and Suggest

```bash
gido muse suggest --analyze
```

**Output:**
```markdown
✅ Analyzing patterns before suggesting...

### Analysis Phase
  Scanning instincts.jsonl... 156 patterns
  Clustering by domain... 8 domains
  Calculating confidence... Done

### Pattern Clusters Found
  Authentication: 42 patterns (85% avg confidence)
  Database: 38 patterns (82% avg confidence)
  API Design: 35 patterns (78% avg confidence)
  Testing: 31 patterns (75% avg confidence)
  Error Handling: 10 patterns (92% avg confidence)

### Generating Suggestions...

### High-Value Suggestions
  🔥 error-handling.md - 92% confidence, 10 patterns
     → Recommend: Create as SKILL
     → Impact: High (critical practice)

  🔥 authentication.md - 85% confidence, 42 patterns
     → Recommend: Create as SKILL
     → Impact: High (security-critical)
```

### Filter by Type

```bash
gido muse suggest --type skill
```

**Output:**
```markdown
✅ Generating skill suggestions only...

### Skill Suggestions: 5

1. **error-handling** (92% confidence)
   - 10 patterns from 67 occurrences
   - Rust Result type error propagation
   - Recommend: Create SKILL.md

2. **authentication** (85% confidence)
   - 42 patterns from auth module
   - JWT, password hashing, token validation
   - Recommend: Create SKILL.md

3. **database** (88% confidence)
   - 18 patterns from data layer
   - Diesel ORM, transactions, pooling
   - Recommend: Create SKILL.md

### Use --apply to create these skills
```

### High Confidence Only

```bash
gido muse suggest --confidence 90
```

**Output:**
```markdown
✅ Generating high-confidence suggestions (90%+)...

### Qualifying Suggestions: 2

#### SKILL: error-handling (95% confidence)
**Patterns**: 10
**Occurrences**: 67
**Source**: Code analysis

**Recommended Action**: Create SKILL.md
**Reason**: Consistent pattern across codebase

#### RULE: K-ERROR-001 (92% confidence)
**Pattern**: Use `?` operator for Result propagation
**Occurrences**: 67
**Enforceable**: Yes

**Recommended Action**: Create quality.toml rule
**Reason**: Clear, consistent, automated check
```

### Interactive Mode

```bash
gido muse suggest --interactive
```

**Output:**
```markdown
✅ Interactive suggestion mode...

### Suggestion 1/5: error-handling SKILL
Confidence: 92% | Patterns: 10

Based on 67 occurrences of Result error handling:
- Use `?` operator for propagation
- Map errors with `.map_err()`
- Convert errors at boundaries

Create this skill? [Y/n/a/d/?]
  Y = Yes, create
  n = No, skip
  a = Apply all remaining
  d = Show details
  ? = Help

> Y

✅ Created: .gido/muse/skills/error-handling.md

### Suggestion 2/5: authentication SKILL
Confidence: 85% | Patterns: 42

Create this skill? [Y/n/a/d/?]
> d

### Details:
Patterns:
- jwt_creation (95%, 42 occurrences)
- password_hashing (88%, 15 occurrences)
- token_validation (82%, 28 occurrences)

Example:
```rust
let token = create_jwt_token(user.id, Duration::from_secs(900));
```

Create this skill? [Y/n/a/d/?]
> Y

✅ Created: .gido/muse/skills/authentication.md
```

### Self-Correction Mode

```bash
gido muse suggest --self-correct
```

Validates suggestions against GIDO constitution rules before outputting. Filters out suggestions that would violate K-TDD, K-SPEC, or K-SEC rules.

### Auto-Apply High Confidence

```bash
gido muse suggest --confidence 90 --apply
```

**Output:**
```markdown
✅ Auto-applying high-confidence suggestions (90%+)...

### Applying 2 suggestions

1. error-handling SKILL
   ✅ Created: .gido/muse/skills/error-handling.md
   ✅ Added to skills/index.toml

2. K-ERROR-001 rule
   ✅ Created: .gido/muse/rules/error-propagation.toml
   ✅ Added to quality.toml

### Applied: 2/2
### Skipped: 0
### Failed: 0

### Review applied:
  gido muse list --type skills
  gido muse list --type rules
```

## Suggestion Criteria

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

## Suggestion Format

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

## Pattern: Result Propagation

Use `?` operator for Result type error propagation.

**Occurrences**: 67
**Confidence**: 95%

```rust
fn authenticate(user_id: Uuid) -> Result<Token, Error> {
    let user = get_user(user_id)?;  // ? operator
    create_token(user)
}
```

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

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:muse:analyze` | Analyze patterns |
| `/gido:muse:suggestions` | List pending suggestions |
| `/gido:muse:evolve` | Evolve patterns to skills |
| `/gido:muse:append` | Manually add to memory |

## Tips

- **High Confidence**: Use `--confidence 90` for production-ready suggestions
- **Interactive Mode**: Use `--interactive` for selective application
- **Review First**: List suggestions before applying with `--apply`
- **Pattern Quality**: Higher confidence = more reliable patterns
- **Domain Focus**: Use `--type` to focus on specific areas

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "No suggestions" | Run `gido muse analyze` first, or lower `--confidence` |
| "Too many suggestions" | Increase `--confidence` or use `--limit` |
| "Low quality skills" | Review pattern sources, filter by domain |
| "Hook creation failed" | Check script path and permissions |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Suggestions generated | Review and apply |
| 1 | No patterns found | Run `gido muse analyze` |
| 2 | No qualifying suggestions | Lower confidence threshold |
| 3 | Analysis failed | Check MUSE files |
| 4 | Application failed | Check file permissions |

## Confidence Levels

| Level | Range | Action |
|-------|-------|--------|
| Very High | 95-100% | Auto-apply without review |
| High | 90-94% | Auto-apply with logging |
| Medium | 80-89% | Review before applying |
| Low | 70-79% | Manual review only |
| Very Low | <70% | Ignore |

## Workflow Examples

### Daily Learning Workflow

```bash
# 1. Analyze recent code
gido muse analyze

# 2. Generate suggestions
gido muse suggest --confidence 85

# 3. Review suggestions
gido muse suggestions

# 4. Apply high-confidence
gido muse suggest --confidence 90 --apply

# 5. Evolve remaining
gido muse evolve --interactive
```

### Weekly Review Workflow

```bash
# 1. Full analysis
gido muse analyze --full

# 2. All suggestion types
gido muse suggest --type all

# 3. Interactive review
gido muse suggest --interactive

# 4. Update memory
gido muse append --type heartbeat --content "Weekly review: 12 new skills created"
```

## Spec Deficiency Suggestions (Lacuna Integration)

`gido muse suggest` also generates suggestions from **spec gap deficiency patterns** via the Lacuna analysis system.

### How It Works

When specs exist with gap analysis data, MUSE automatically:
1. Runs Lacuna analysis on each spec
2. Generates `DeficiencySuggestion`s from the analysis
3. Displays top suggestions grouped by spec

### Output Example

```markdown
  🔍 Gap 분석: user-auth
    🔴 [P1] MUST 요구사항 미해소: Login — 즉시 구현 필요
    🔒 [P2] 데이터 레이어 잠김 — 먼저 기능 레이어(매치율 50%)를 해결하세요
    📋 [P3] SHOULD 요구사항 미해소: Optimize — 백로그 이관 권고
```

### Suggestion Icons

| Icon | Priority | Type |
|------|----------|------|
| 🔴 | P1 (Critical) | AddRequirement — MUST severity |
| 🔒 | P2 (Important) | FixLayer — Locked layer |
| 📋 | P3 (Backlog) | BacklogDefer — SHOULD/MAY |

### SpecDeficiencyGenerator

The `SpecDeficiencyGenerator` extends the MUSE generator engine to create suggestions from deficiency-related instincts:
- Filters instincts with keywords: `deficiency`, `gap`, `결핍`, `부족`
- Generates `SuggestionType::Rule` suggestions
- Integrates with `GeneratorEngine.generate_all()`

### SkillMaturity Evaluation

MUSE can evaluate the maturity of learned skills using a 4-layer model:

| Layer | Name | Measurement |
|-------|------|-------------|
| 0 | Trigger | Instinct activation rate (occurrences > 0) |
| 1 | Accuracy | Average confidence score |
| 2 | Coverage | Domain diversity + evidence presence |
| 3 | Efficiency | Occurrence frequency (normalized to 10) |

```rust
// Usage in code:
use gido::lacuna::skill_maturity::evaluate_skill_maturity;
let maturity = evaluate_skill_maturity("error-handling", &instincts);
// maturity.overall_score → 0-100
// maturity.layers → [Trigger, Accuracy, Coverage, Efficiency]
// maturity.deficiencies → layers scoring below threshold
```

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
