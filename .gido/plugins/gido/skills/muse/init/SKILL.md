---
name: muse:init
description: MUSE 메모리 디렉토리 초기화
cli_command: gido muse init [options]
category: muse
arguments: []
options:
  - name: --force
    description: Force reinitialize even if MUSE already exists
    required: false
    type: boolean
  - name: --template
    description: Template to use (default, minimal, full)
    required: false
    type: string
examples:
  - command: gido muse init
    description: Initialize MUSE memory system
  - command: gido muse init --force
    description: Force reinitialize
related:
  - gido:muse:read
  - gido:muse:list
  - gido:muse:write
workflows:
  - name: "MUSE Setup Workflow"
    steps:
      - gido:muse:init
      - Write initial entries
      - gido:muse:analyze
      - Build pattern knowledge
---

# /gido:muse:init - Initialize MUSE Memory

## Overview

Initialize the MUSE (Meta-cognitive Universal Self-improvement Engine) memory system. Creates the core Markdown files for storing learned patterns, instincts, skills, and knowledge.

**Core principle**: Start with organized memory. Proper structure enables effective pattern learning and knowledge retention.

## When to Use

**Use when:**
- Setting up MUSE for the first time
- Reinitializing corrupted MUSE files
- Creating fresh MUSE structure
- Starting new project with MUSE integration

**Don't use when:**
- MUSE already initialized (use `--force` to override)
- Just reading MUSE data (use `/gido:muse:read` instead)
- Adding entries (use `/gido:muse:append` instead)

## CLI Command

```bash
gido muse init [options]
```

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--force` | flag | Reinitialize even if exists | false |
| `--template` | string | Template: default, minimal, full | default |
| `--location` | string | MUSE directory | `.gido/muse/` |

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
├── hooks/            # Event hooks (JSON)
└── domains/          # Domain-specific memory partitions
    └── <domain>/     # Per-domain instincts and config
        ├── instincts.jsonl
        └── config.toml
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
| domains/ | Domain partitions | Per-domain instincts and thresholds |

## Usage Examples

### Basic Initialization

```bash
gido muse init
```

**Output:**
```markdown
✅ Initializing MUSE memory system...

### Created Files:
  ✅ .gido/muse/soul.md          # Project identity
  ✅ .gido/muse/memory.md        # Learned patterns
  ✅ .gido/muse/heartbeat.md     # Activity tracking
  ✅ .gido/muse/instincts.jsonl  # Pattern observations
  ✅ .gido/muse/skills/          # Skills directory
  ✅ .gido/muse/rules/           # Rules directory
  ✅ .gido/muse/hooks/           # Hooks directory
  ✅ .gido/muse/domains/         # Domain partitions

### MUSE System Ready

### Next Steps:
1. Define project identity in soul.md
2. Start learning patterns: gido muse analyze
3. Extract reusable skills: gido muse extract
4. Set up automation hooks: gido hooks register

### Quick Start:
  cat .gido/muse/soul.md
  # Edit to define your project's essence
```

### Force Reinitialize

```bash
gido muse init --force
```

**Output:**
```markdown
⚠️  Force reinitializing MUSE...

### Backing up existing files:
  → .gido/muse/soul.md → .gido/muse/soul.md.backup
  → .gido/muse/memory.md → .gido/muse/memory.md.backup
  → .gido/muse/heartbeat.md → .gido/muse/heartbeat.md.backup
  → .gido/muse/instincts.jsonl → .gido/muse/instincts.jsonl.backup

### Creating fresh MUSE structure...
  ✅ All files created

### Restore backup if needed:
  mv .gido/muse/soul.md.backup .gido/muse/soul.md
```

### Minimal Template

```bash
gido muse init --template minimal
```

Creates only essential files:
- soul.md
- memory.md
- heartbeat.md

Skips skills/, rules/, hooks/ directories.

### Full Template

```bash
gido muse init --template full
```

Creates complete structure with example files:
- soul.md (with prompts)
- memory.md (with sections)
- heartbeat.md (with tracking)
- instincts.jsonl (with examples)
- skills/ (with example skills)
- rules/ (with quality rules)
- hooks/ (with example hooks)
- domains/ (with empty domain directory)

**Note:** To convert an existing flat MUSE structure to domain-based partitions, use `gido muse migrate`.

## File Templates

### soul.md Template

```markdown
# Project Soul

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

## Learning Velocity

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

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:muse:read` | Read MUSE files |
| `/gido:muse:write` | Write MUSE files directly |
| `/gido:muse:append` | Add entries to MUSE files |
| `/gido:muse:analyze` | Analyze patterns for learning |
| `/gido:muse:suggest` | Get suggestions from learned patterns |

## Tips

- **Start with soul.md**: Define project identity before learning patterns
- **Initialize Early**: Set up MUSE at project start for maximum learning
- **Backups**: Use `--force` carefully, it overwrites existing files
- **Templates**: Use `--template minimal` for simple projects
- **Full Template**: Use `--template full` for comprehensive setup with examples

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Already exists" | Use `--force` to reinitialize |
| "Directory not writable" | Check permissions for `.gido/muse/` |
| "Template not found" | Use available template: default, minimal, full |
| "Partial init" | Check file permissions, re-run with `--force` |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Initialized successfully | Start using MUSE |
| 1 | Already exists (no --force) | Use `--force` or skip |
| 2 | Write error | Check permissions |
| 3 | Template error | Use valid template name |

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

## Integration with Claude Code

MUSE integrates with Claude Code through:

```bash
# Inject MUSE context into Claude Code
gido claude inject-context

# Use MUSE suggestions in Claude Code
gido muse suggest
```

This enables:
- Pattern-aware code suggestions
- Consistent coding style
- Automated quality checks
- Learned best practices
