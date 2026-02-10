---
name: gido:muse:list
description: Use when listing MUSE memory files and their contents
cli_command: gido muse list [options]
category: muse
arguments: []
options:
  - name: --content
    description: Show file contents preview
    required: false
    type: boolean
  - name: --format
    description: Output format (text, json, markdown)
    required: false
    type: string
  - name: --type
    description: Filter by type (soul, memory, heartbeat, instincts, skills, rules, hooks)
    required: false
    type: string
examples:
  - command: gido muse list
    description: List all MUSE files
  - command: gido muse list --type skills
    description: List skill files
  - command: gido muse list --content
    description: Show file contents
related:
  - gido:muse:read
  - gido:muse:init
  - gido:muse:analyze
workflows:
  - name: "MUSE Discovery Workflow"
    steps:
      - gido:muse:list
      - Select file to read
      - gido:muse:read
      - Update or append
---

# /gido:muse:list - List MUSE Files

## Overview

List all MUSE memory files and their metadata. Shows file sizes, modification times, and content previews.

**Core principle**: Know what's in MUSE memory. Visibility into learned patterns and knowledge.

## When to Use

**Use when:**
- Exploring MUSE memory contents
- Finding specific pattern files
- Checking memory size and status
- Previewing file contents before reading

**Don't use when:**
- Reading specific file (use `/gido:muse:read` instead)
- Adding new entries (use `/gido:muse:append` instead)
- Running analysis (use `/gido:muse:analyze` instead)

## CLI Command

```bash
gido muse list [options]
```

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--content` | flag | Show file contents preview | false |
| `--format` | string | Output: text, json, markdown | text |
| `--type` | string | Filter: soul, memory, heartbeat, instincts, skills, rules, hooks | All |

## Usage Examples

### List All Files

```bash
gido muse list
```

**Output:**
```markdown
## MUSE Memory Files

### Core Files (3)
| File | Size | Last Modified | Entries |
|------|------|---------------|---------|
| soul.md | 1.2 KB | 2026-02-09 14:30 | 1 |
| memory.md | 8.5 KB | 2026-02-09 16:45 | 142 |
| heartbeat.md | 2.1 KB | 2026-02-09 17:00 | 12 |

### Pattern Files
| File | Size | Entries | Last Modified |
|------|------|---------|---------------|
| instincts.jsonl | 45 KB | 156 | 2026-02-09 17:00 |

### Skills (5)
| File | Size | Domain | Last Modified |
|------|------|--------|---------------|
| authentication.md | 2.3 KB | auth | 2026-02-08 |
| database.md | 3.1 KB | db | 2026-02-08 |
| testing.md | 1.8 KB | test | 2026-02-07 |
| api-endpoint.md | 2.7 KB | api | 2026-02-09 |
| error-handling.md | 1.5 KB | general | 2026-02-09 |

### Rules (3)
| File | Severity | Last Modified |
|------|----------|---------------|
| quality.toml | high | 2026-02-05 |
| security.toml | critical | 2026-02-06 |
| performance.toml | medium | 2026-02-07 |

### Hooks (4)
| File | Event | Enabled | Last Modified |
|------|-------|---------|---------------|
| pre-commit.json | pre_commit | ✅ | 2026-02-09 |
| post-edit.json | post_tool_use | ✅ | 2026-02-09 |
| session-start.json | session_start | ✅ | 2026-02-05 |
| session-end.json | session_end | ✅ | 2026-02-05 |

### Summary
- Total Files: 13
- Total Size: 71.2 KB
- Patterns Learned: 156 instincts
- Skills Extracted: 5
```

### List by Type

```bash
gido muse list --type skills
```

**Output:**
```markdown
## MUSE Skills (5)

| Name | Domain | Patterns | Confidence | Last Updated |
|------|--------|----------|------------|--------------|
| authentication | auth | 12 | 85% | 2026-02-08 |
| database | db | 18 | 92% | 2026-02-08 |
| testing | test | 8 | 78% | 2026-02-07 |
| api-endpoint | api | 15 | 88% | 2026-02-09 |
| error-handling | general | 9 | 95% | 2026-02-09 |

### Total Skills: 5
### Average Confidence: 87%
```

### List with Content Preview

```bash
gido muse list --content
```

**Output:**
```markdown
## MUSE Files with Content Preview

### soul.md (1.2 KB)
```markdown
# Project Soul

## Vision
A spec-driven development tool that makes TDD accessible to everyone.

## Philosophy
- Simple specs, formal implementation
- PM creates Chobo → Developer implements GIDO
- Quality through automation

## Identity
GIDO CLI: Get It Done with Order
Rust-based, EARS + RFC 2119, TDD workflow

## Values
- Quality first
- Automation everywhere
- Learning continuously
```

### memory.md (8.5 KB)
```markdown
# MUSE Memory

[... 142 patterns documented ...]
```

### heartbeat.md (2.1 KB)
```markdown
# MUSE Heartbeat

[... 12 activity events ...]
```
```

### JSON Format

```bash
gido muse list --format json
```

**Output:**
```json
{
  "total_files": 13,
  "total_size_bytes": 71200,
  "files": {
    "core": [
      {
        "name": "soul.md",
        "size_bytes": 1200,
        "last_modified": "2026-02-09T14:30:00Z",
        "entries": 1
      },
      {
        "name": "memory.md",
        "size_bytes": 8500,
        "last_modified": "2026-02-09T16:45:00Z",
        "entries": 142
      }
    ],
    "patterns": {
      "instincts": {
        "file": "instincts.jsonl",
        "size_bytes": 45000,
        "entries": 156
      }
    },
    "skills": [
      {
        "name": "authentication.md",
        "domain": "auth",
        "size_bytes": 2300,
        "last_modified": "2026-02-08T10:00:00Z"
      }
    ]
  }
}
```

## File Types

| Type | Description | Files |
|------|-------------|-------|
| soul | Project identity | soul.md |
| memory | Learned knowledge | memory.md |
| heartbeat | Activity tracking | heartbeat.md |
| instincts | Atomic patterns | instincts.jsonl |
| skills | Reusable skills | skills/*.md |
| rules | Coding rules | rules/*.toml |
| hooks | Event hooks | hooks/*.json |

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:muse:read` | Read specific MUSE file |
| `/gido:muse:write` | Write MUSE file directly |
| `/gido:muse:append` | Add entries to MUSE files |
| `/gido:muse:analyze` | Analyze and learn patterns |

## Tips

- **Use Filters**: Focus on specific file types with `--type`
- **Preview Content**: Use `--content` to see file contents
- **JSON for Scripts**: Use `--format json` for automation
- **Check Regularly**: Monitor memory growth and learning velocity

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "No files found" | Run `gido muse init` first |
| "File not readable" | Check file permissions |
| "Empty list" | MUSE not initialized or no data yet |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Files listed | Review output |
| 1 | MUSE not initialized | Run `gido muse init` |
| 2 | Type not found | Use valid type name |

## Memory Statistics

```bash
# Get memory statistics
gido muse list --format json | jq '{
  total_files: .total_files,
  total_size: .total_size_bytes,
  instincts: .files.patterns.instincts.entries,
  skills: (.files.skills | length),
  rules: (.files.rules | length),
  hooks: (.files.hooks | length)
}'
```

**Output:**
```json
{
  "total_files": 13,
  "total_size": 71200,
  "instincts": 156,
  "skills": 5,
  "rules": 3,
  "hooks": 4
}
```
