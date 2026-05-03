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
> 📎 [Skill catalog](references/skill-catalog.md)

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

> 📎 [Exit Codes](references/exit-codes.md)
