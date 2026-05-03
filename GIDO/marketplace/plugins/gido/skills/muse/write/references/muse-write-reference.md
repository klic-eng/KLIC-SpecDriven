## File Types

| Type | File | Purpose |
|------|------|---------|
| soul | soul.md | Project identity, vision, philosophy |
| memory | memory.md | Learned patterns and knowledge |
| heartbeat | heartbeat.md | Activity tracking and pulse |

## Vision
Building tools that make TDD accessible to everyone.

## Philosophy
- Quality first
- Automation everywhere
- Learning continuously

## Identity
GIDO CLI: Spec-driven development tool
'
```

**Output:**
```markdown
✅ Writing to soul.md...

### Backup created
  → soul.md.backup

### Writing content (245 bytes)
  ✅ Format validated
  ✅ Content written

### File Updated
  Type: soul
  Size: 245 bytes
  Backup: soul.md.backup
```

### Write Memory from File

```bash
gido muse write --type memory --file memory-backup.md
```

**Output:**
```markdown
✅ Writing to memory.md from file...

### Reading source
  File: memory-backup.md
  Size: 8.5 KB

### Backup created
  → memory.md.backup

### Writing content
  ✅ 8,432 bytes written

### File Updated
  Type: memory
  Size: 8.4 KB
  Entries: 142 patterns
```

### Dry Run (Preview)

```bash
gido muse write --type soul --content '# New Soul' --dry-run
```

**Output:**
```markdown
⚠️  Dry run mode - no changes made

### Would write to soul.md:

```markdown
# New Soul
```

### File info:
  Size: 10 bytes
  Lines: 1

### Use --no-dry-run to apply changes
```

### Bulk Update Heartbeat

```bash
gido muse write --type heartbeat --content '# MUSE Heartbeat

## Activity Log

| Date | Event | Details | Impact |
|------|-------|---------|--------|
| 2026-02-09 | Pattern Learning | Learned 12 new patterns | +12 instincts |
| 2026-02-09 | Skill Extraction | Extracted error-handling skill | +1 skill |
'
```

**Output:**
```markdown
✅ Writing to heartbeat.md...

### Writing content (312 bytes)
  ✅ Table format validated
  ✅ Content written

### File Updated
  Type: heartbeat
  Size: 312 bytes
  Entries: 2 activities
```

> 📎 [Content format spec](references/content-format.md)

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

### memory.md Format

```markdown
# MUSE Memory

## Learning Statistics

- **Total Patterns**: 142
- **Skills Extracted**: 5
- **Rules Established**: 3

## Domain Knowledge

### Authentication (42 patterns)
### Database (38 patterns)
### API Design (35 patterns)

## Code Patterns

### Rust Patterns (67 patterns)
### TypeScript Patterns (28 patterns)

## Lessons Learned

### Session 2026-02-09
**Pattern Learned**: Enhanced skill template format
**Key Insight**: Users need clear guidance
```

### heartbeat.md Format

```markdown
# MUSE Heartbeat

## Activity Log

| Date | Event | Details | Impact |
|------|-------|---------|--------|
| 2026-02-09 | Pattern Learning | Learned 12 patterns | +12 |


| Period | Patterns | Skills | Average Confidence |
|--------|----------|--------|-------------------|
| Week 1 | 45 | 2 | 82% |

## Milestones

- [x] MUSE system initialized
- [x] First pattern learned
- [ ] 200 patterns milestone
```

## Backup Behavior

By default, `gido muse write` creates backups:

```
.gido/muse/
├── soul.md          # Current file
├── soul.md.backup   # Backup before write
├── memory.md
├── memory.md.backup
├── heartbeat.md
└── heartbeat.md.backup
```

Disable backup:
```bash
gido muse write --type soul --content '...' --no-backup
```

## Validation

### Format Validation

```bash
gido muse write --type memory --content 'Invalid format' --validate
```

Validates:
- Markdown syntax
- Required sections present
- Table format (heartbeat)
- Header structure

### Validation Errors

```markdown
❌ Validation failed

### Errors:
  - Missing required section: ## Learning Statistics
  - Invalid table format in heartbeat
  - Markdown syntax error at line 15

### Fix issues or use --no-validate to skip
```

## Restore from Backup

```bash
# Restore backup
mv .gido/muse/soul.md.backup .gido/muse/soul.md

# Or use write command
gido muse write --type soul --file .gido/muse/soul.md.backup
```

## Migrate from Another System

```bash
# Export from old system
old-system export > my-memory.md

# Import to MUSE
gido muse write --type memory --file my-memory.md

# Verify import
gido muse read --type memory
```

## Content Templates

### Minimal Soul

```bash
gido muse write --type soul --content '# Project Soul

## Vision
<!-- Your vision -->

## Philosophy
<!-- Your principles -->

## Identity
<!-- Who you are -->

## Values
<!-- What matters -->'
```

### Minimal Memory

```bash
gido muse write --type memory --content '# MUSE Memory

## Learning Statistics

- **Total Patterns**: 0
- **Skills Extracted**: 0

## Domain Knowledge

<!-- Add domains as you learn -->'
```

### Minimal Heartbeat

```bash
gido muse write --type heartbeat --content '# MUSE Heartbeat

## Activity Log

| Date | Event | Details | Impact |
|------|-------|---------|--------|
| $(date +%Y-%m-%d) | Init | MUSE initialized | System ready |'
```

> 📎 [Exit Codes](references/exit-codes.md)
