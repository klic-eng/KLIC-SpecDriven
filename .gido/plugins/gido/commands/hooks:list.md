---
name: gido:hooks:list
description: Use when listing registered event hooks
cli_command: gido hooks list [options]
category: hooks
arguments: []
options:
  - name: --event
    description: Filter by event type (PreToolUse, PostToolUse, Stop)
    required: false
    type: string
  - name: --enabled
    description: Show only enabled hooks
    required: false
    type: boolean
  - name: --format
    description: Output format (text, json, markdown)
    required: false
    type: string
examples:
  - command: gido hooks list
    description: List all registered hooks
  - command: gido hooks list --event PostToolUse
    description: List post-tool hooks
related:
  - gido:hooks:register
  - gido:hooks:run
  - gido:hooks:remove
workflows:
  - name: "Hooks Management Workflow"
    steps:
      - gido hooks list
      - Select hook to manage
      - gido hooks run (test) or gido hooks remove
---

# /gido:hooks:list - List Hooks

## Overview

List registered Claude Code-compatible event hooks. Shows hook configuration, status, and trigger conditions.

**Core principle**: Visibility into automation. Know what hooks are active and when they trigger.

## When to Use

**Use when:**
- Checking active hooks
- Reviewing hook configuration
- Troubleshooting hook behavior
- Planning hook management

**Don't use when:**
- Registering new hooks (use `/gido:hooks:register` instead)
- Testing hooks (use `/gido:hooks:run` instead)
- Removing hooks (use `/gido:hooks:remove` instead)

## CLI Command

```bash
gido hooks list [options]
```

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--event` | string | Filter: PreToolUse, PostToolUse, Stop | All events |
| `--enabled` | flag | Show only enabled hooks | All hooks |
| `--format` | string | Output: text, json, markdown | text |
| `--verbose` | flag | Show hook details | false |

## Hook Events

| Event | Description | Trigger Timing |
|-------|-------------|----------------|
| PreToolUse | Before tool execution | Prior to any tool use |
| PostToolUse | After tool execution | Following tool completion |
| Stop | Session end | When session terminates |

## Usage Examples

### List All Hooks

```bash
gido hooks list
```

**Output:**
```markdown
## Registered Hooks (4)

### PreToolUse Hooks (1)

| ID | Name | Event | Trigger | Enabled |
|----|------|-------|---------|---------|
| pre-commit-01 | Validate Spec | PreToolUse | tool:Write, ext:.md | ✅ |

### PostToolUse Hooks (2)

| ID | Name | Event | Trigger | Enabled |
|----|------|-------|---------|---------|
| post-edit-01 | Format Code | PostToolUse | tool:Write, ext:.rs | ✅ |
| post-edit-02 | TypeScript Check | PostToolUse | tool:Edit, ext:.ts | ✅ |

### Stop Hooks (1)

| ID | Name | Event | Trigger | Enabled |
|----|------|-------|---------|---------|
| stop-01 | Session Summary | Stop | always | ✅ |

### Summary
  Total: 4 hooks
  Enabled: 4
  Disabled: 0
```

### Filter by Event

```bash
gido hooks list --event PostToolUse
```

**Output:**
```markdown
## PostToolUse Hooks (2)

### post-edit-01: Format Code
- **ID**: post-edit-01
- **Event**: PostToolUse
- **Enabled**: Yes
- **Trigger**: Write tool on .rs files
- **Action**: Run rustfmt $FILE
- **Created**: 2026-02-09 10:00

### post-edit-02: TypeScript Check
- **ID**: post-edit-02
- **Event**: PostToolUse
- **Enabled**: Yes
- **Trigger**: Edit tool on .ts files
- **Action**: Run tsc --noEmit
- **Created**: 2026-02-09 10:05
```

### Show Enabled Only

```bash
gido hooks list --enabled
```

**Output:**
```markdown
## Enabled Hooks (4)

1. **pre-commit-01** - Validate Spec (PreToolUse)
   Triggers on: Write .md files
   Action: gido spec validate

2. **post-edit-01** - Format Code (PostToolUse)
   Triggers on: Write .rs files
   Action: rustfmt $FILE

3. **post-edit-02** - TypeScript Check (PostToolUse)
   Triggers on: Edit .ts files
   Action: tsc --noEmit

4. **stop-01** - Session Summary (Stop)
   Triggers on: Session end
   Action: Generate summary report
```

### Verbose Details

```bash
gido hooks list --verbose
```

**Output:**
```markdown
## Hook Details

### post-edit-01: Format Code

**Metadata**
- ID: post-edit-01
- Name: Format Code
- Event: PostToolUse
- Enabled: Yes
- Priority: 10
- Created: 2026-02-09 10:00:00Z

**Trigger Conditions**
- Tool: Write
- File Extension: .rs
- Path Pattern: src/

**Action**
- Type: command
- Command: rustfmt
- Arguments: $FILE
- Timeout: 30s

**Statistics**
- Times Triggered: 42
- Last Triggered: 2026-02-09 16:45
- Success Rate: 100%
- Avg Duration: 0.3s

**Configuration**
```json
{
  "id": "post-edit-01",
  "event": "PostToolUse",
  "trigger": {
    "tool": "Write",
    "extension": ".rs",
    "path_pattern": "src/"
  },
  "action": {
    "type": "command",
    "command": "rustfmt",
    "args": ["$FILE"]
  }
}
```
```

### JSON Format

```bash
gido hooks list --format json
```

**Output:**
```json
{
  "total": 4,
  "enabled": 4,
  "hooks": [
    {
      "id": "post-edit-01",
      "name": "Format Code",
      "event": "PostToolUse",
      "enabled": true,
      "trigger": {
        "tool": "Write",
        "extension": ".rs"
      },
      "action": {
        "command": "rustfmt",
        "args": ["$FILE"]
      },
      "stats": {
        "triggered": 42,
        "success_rate": 100
      }
    }
  ]
}
```

## Hook Configuration

### Trigger Types

| Trigger Type | Description | Example |
|--------------|-------------|---------|
| tool | Specific tool | Write, Edit, Read |
| extension | File extension | .rs, .ts, .md |
| path_pattern | Path pattern | src/, tests/ |
| always | Always trigger | For Stop hooks |

### Action Types

| Action Type | Description | Example |
|-------------|-------------|---------|
| command | Execute command | rustfmt $FILE |
| script | Run script file | ./scripts/check.sh |
| validate | Check condition | spec validation |
| notify | Send notification | Slack message |

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:hooks:register` | Register new hook |
| `/gido:hooks:run` | Test hook execution |
| `/gido:hooks:remove` | Remove hook |

## Tips

- **Filter by Event**: Use `--event` to focus on specific hooks
- **Verbose Mode**: Use `--verbose` for detailed configuration
- **JSON Output**: Use `--format json` for programmatic access
- **Check Stats**: Review trigger counts and success rates

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "No hooks found" | Register hooks with `gido hooks register` |
| "Hook not triggering" | Check trigger conditions with `--verbose` |
| "High failure rate" | Test hook with `gido hooks run` |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Hooks listed | Review output |
| 1 | No hooks found | Register hooks first |
| 2 | Invalid event type | Use valid event name |

## Hook File Location

```
.gido/muse/hooks/
├── pre-commit-01.json
├── post-edit-01.json
├── post-edit-02.json
└── stop-01.json
```

## Hook Status

| Status | Description | Action |
|--------|-------------|--------|
| enabled | Active and triggering | Monitor performance |
| disabled | Registered but inactive | Enable if needed |
| error | Configuration error | Fix and re-register |
| failed | Last execution failed | Check logs |

## Common Hook Patterns

### Pre-Commit Validation
```json
{
  "event": "PreToolUse",
  "trigger": {"tool": "Write", "extension": ".md"},
  "action": {"command": "gido", "args": ["spec", "validate"]}
}
```

### Post-Edit Formatting
```json
{
  "event": "PostToolUse",
  "trigger": {"tool": "Write", "extension": ".rs"},
  "action": {"command": "rustfmt", "args": ["$FILE"]}
}
```

### Session Summary
```json
{
  "event": "Stop",
  "trigger": {"always": true},
  "action": {"command": "gido", "args": ["session", "summary"]}
}
```
