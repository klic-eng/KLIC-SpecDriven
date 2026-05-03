## MUSE File Structure

After initialization:

```
.gido/muse/
├── soul.md           # Project essence, vision, philosophy
├── memory.md         # Learned patterns and knowledge
├── heartbeat.md      # Activity tracking and pulse
├── instincts.jsonl   # Atomic coding patterns (one per line)
├── skills/           # Reusable skills (Markdown)
├── rules/            # Coding rules (TOML)
└── hooks/            # Event hooks (JSON)
```

### File Descriptions

| File | Purpose | Content |
|------|---------|---------|
| soul.md | Project identity | Vision, philosophy, core principles |
| memory.md | Learned knowledge | Patterns extracted from code/sessions |
| heartbeat.md | Activity log | Timestamps of learning events |
| instincts.jsonl | Micro-patterns | Line-by-line pattern observations |
| skills/ | Reusable skills | Named skill files with patterns |
| rules/ | Enforceable rules | Quality, security, performance rules |
| hooks/ | Event triggers | Pre/post tool automation |

> 📎 [File templates](references/file-templates.md)

## Vision
What does this project aim to achieve?

## Philosophy
What are our core principles?

## Identity
Who are we? What makes us unique?

## Values
What do we care about?

## Goals
- Short-term (0-3 months)
- Medium-term (3-6 months)
- Long-term (6+ months)
```

### memory.md Template

```markdown
# MUSE Memory

## Learning History

### Patterns Learned
*Updated by `gido muse learn`*

### Skills Extracted
*Updated by `gido muse extract`*

### Rules Established
*Updated by `gido muse validate`*

## Domain Knowledge

### Authentication
### Database
### API Design
### Testing
### Performance

## Code Patterns

### Rust Patterns
### TypeScript Patterns
### Python Patterns

## Lessons Learned

### Session 2026-02-09
- Pattern: JWT authentication with 15min expiration
- Learning: Use `?` operator for error propagation
```

### heartbeat.md Template

```markdown
# MUSE Heartbeat

## Activity Log

| Date | Event | Details |
|------|-------|---------|
| 2026-02-09 | Init | MUSE system initialized |
| | | |


| Period | Patterns Learned | Skills Created |
|--------|----------------|---------------|
| Week 1 | 0 | 0 |
| | | |

## Milestones

- [ ] First pattern learned
- [ ] First skill extracted
- [ ] 100 patterns milestone
- [ ] First automation hook active
```

### instincts.jsonl Template

```json
{"id": "instinct_001", "pattern": "jwt_creation", "trigger": "user_authenticated", "action": "generate_token", "confidence": 0.95, "created_at": "2026-02-09T14:30:00Z", "source": "manual"}
```

## MUSE Philosophy

**MUSE** = Meta-cognitive Universal Self-improvement Engine

The MUSE system learns from:
1. **Code patterns** - Repeated implementation approaches
2. **Session patterns** - Successful problem-solving methods
3. **User preferences** - Coding style and choices
4. **Domain knowledge** - Best practices for specific areas

**Learning Cycle:**
```
Code/Session → Analyze → Extract → Learn → Suggest → Better Code → (repeat)
```

## Initial Setup Checklist

After running `gido muse init`:

- [ ] Edit soul.md with project vision
- [ ] Review memory.md structure
- [ ] Run first pattern analysis: `gido muse analyze`
- [ ] Extract first reusable skill
- [ ] Set up automation hooks
- [ ] Configure regular learning schedule


MUSE integrates with Claude Code through:

```bash
# Inject MUSE context into Claude Code
gido claude inject-context

# Use MUSE suggestions in Claude Code
gido muse suggest
```

This enables:
- Learned best practices

> 📎 [Exit Codes](references/exit-codes.md)
