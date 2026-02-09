---
name: gido:hooks:register
description: Use when registering new event hooks (JSON file or interactive)
cli_command: gido hooks register [options]
category: hooks
arguments:
  - name: --file
    description: JSON file path with hook configuration
    required: false
    type: string
  - name: --id
    description: Hook identifier
    required: false
    type: string
  - name: --name
    description: Hook name
    required: false
    type: string
  - name: --event
    description: Event type (PreToolUse, PostToolUse, Stop)
    required: false
    type: string
  - name: --script
    description: Script path to execute
    required: false
    type: string
examples:
  - command: gido hooks register --file my-hook.json
    description: Register hook from JSON file
  - command: gido hooks register --id fmt-01 --name "Format Rust" --event PostToolUse
    description: Register hook interactively
related:
  - gido:hooks:list
  - gido:hooks:run
  - gido:hooks:remove
workflows:
  - name: "Hook Registration Workflow"
    steps:
      - Create hook configuration
      - gido hooks register
      - gido hooks run (test)
      - Verify hook triggers correctly
---

# /gido:hooks:register - Register Hooks

## Overview

Register Claude Code-compatible event hooks. Hooks automate actions based on tool usage events.

**Core principle**: Event-driven automation. Trigger actions automatically during development.

## When to Use

**Use when:**
- Setting up code formatting automation
- Adding validation checks
- Configuring session workflows
- Creating custom triggers

**Don't use when:**
- Listing existing hooks (use `/gido:hooks:list` instead)
- Testing hooks (use `/gido:hooks:run` instead)
- Removing hooks (use `/gido:hooks:remove` instead)

## CLI Command

```bash
gido hooks register [options]
```

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--file` | path | JSON file with hook config | Interactive mode |
| `--id` | string | Hook identifier | Auto-generated |
| `--name` | string | Hook name | Required |
| `--event` | string | Event: PreToolUse, PostToolUse, Stop | Required |
| `--script` | path | Script file to execute | - |
| `--command` | string | Command to execute | - |
| `--trigger-tool` | string | Tool to trigger on | All tools |
| `--trigger-ext` | string | File extension filter | All files |
| `--enabled` | flag | Register as enabled | true |

## Hook Events

| Event | Description | Use Case |
|-------|-------------|----------|
| PreToolUse | Before tool execution | Validation, checks |
| PostToolUse | After tool execution | Formatting, notifications |
| Stop | Session end | Summary, cleanup |

## Usage Examples

### Register from JSON File

```bash
gido hooks register --file format-hook.json
```

**format-hook.json:**
```json
{
  "id": "fmt-rust-01",
  "name": "Format Rust Code",
  "event": "PostToolUse",
  "trigger": {
    "tool": "Write",
    "extension": ".rs"
  },
  "action": {
    "type": "command",
    "command": "rustfmt",
    "args": ["$FILE"]
  },
  "enabled": true
}
```

**Output:**
```markdown
✅ Registering hook from file...

### Reading configuration
  File: format-hook.json
  ID: fmt-rust-01
  Name: Format Rust Code
  Event: PostToolUse

### Validating configuration
  ✅ Event type valid
  ✅ Trigger conditions valid
  ✅ Action command valid

### Registering hook
  ✅ Created: .gido/muse/hooks/fmt-rust-01.json
  ✅ Registered to hook system
  ✅ Enabled

### Hook Summary
  ID: fmt-rust-01
  Triggers: Write tool on .rs files
  Action: rustfmt $FILE
  Status: Active

### Test the hook:
  gido hooks run fmt-rust-01

### List all hooks:
  gido hooks list
```

### Interactive Registration

```bash
gido hooks register --id "validate-spec" --name "Spec Validation" --event PreToolUse
```

**Output:**
```markdown
✅ Interactive hook registration...

### Hook Configuration
  ID: validate-spec
  Name: Spec Validation
  Event: PreToolUse

### Configure trigger conditions:
  Tool to trigger on? (Write/Edit/Read/All): Write
  File extension filter? (.md/.rs/.ts/All): .md
  Path pattern? (src/tests/All): All

### Configure action:
  Action type? (command/script/validate): command
  Command to run: gido
  Arguments: spec validate $FILE

### Summary:
  Trigger: Write tool on .md files
  Action: gido spec validate $FILE

### Register? [Y/n]: Y

✅ Hook registered: validate-spec
  Location: .gido/muse/hooks/validate-spec.json

### Test with:
  gido hooks run validate-spec
```

### Register Script Hook

```bash
gido hooks register \
  --id "session-summary" \
  --name "Session Summary" \
  --event Stop \
  --script ./scripts/session-summary.sh
```

**Output:**
```markdown
✅ Registering script hook...

### Hook Configuration
  ID: session-summary
  Name: Session Summary
  Event: Stop
  Script: ./scripts/session-summary.sh

### Validating script
  ✅ Script exists
  ✅ Executable: Yes

### Registering hook
  ✅ Created: .gido/muse/hooks/session-summary.json
  ✅ Script registered
  ✅ Enabled

### Hook triggers on: Session end
### Script will run: ./scripts/session-summary.sh
```

### Register Command Hook

```bash
gido hooks register \
  --id "ts-check" \
  --name "TypeScript Check" \
  --event PostToolUse \
  --trigger-tool Edit \
  --trigger-ext .ts \
  --command "tsc --noEmit"
```

**Output:**
```markdown
✅ Registering command hook...

### Hook Configuration
  ID: ts-check
  Name: TypeScript Check
  Event: PostToolUse
  Trigger: Edit tool on .ts files
  Command: tsc --noEmit

### Registering hook
  ✅ Created: .gido/muse/hooks/ts-check.json
  ✅ Registered
  ✅ Enabled

### Hook will run TypeScript check after editing .ts files
```

### Register Disabled Hook

```bash
gido hooks register \
  --id "future-hook" \
  --name "Future Feature" \
  --event PostToolUse \
  --command "echo 'not ready'" \
  --no-enabled
```

**Output:**
```markdown
✅ Registering disabled hook...

### Hook Configuration
  ID: future-hook
  Name: Future Feature
  Status: Disabled (registered but inactive)

### Registering hook
  ✅ Created: .gido/muse/hooks/future-hook.json
  ⚠️  Status: Disabled

### Enable with:
  gido hooks enable future-hook
```

## Hook Configuration Format

### Complete Hook JSON

```json
{
  "id": "hook-id",
  "name": "Hook Name",
  "description": "What this hook does",
  "event": "PostToolUse",
  "enabled": true,
  "priority": 10,
  "trigger": {
    "tool": "Write",
    "extension": ".rs",
    "path_pattern": "src/",
    "condition": "file_exists"
  },
  "action": {
    "type": "command",
    "command": "rustfmt",
    "args": ["$FILE", "--emit", "files"],
    "timeout": 30,
    "env": {
      "RUST_BACKTRACE": "1"
    }
  },
  "failure": {
    "on_error": "continue",
    "log": true,
    "notify": false
  }
}
```

### Trigger Fields

| Field | Type | Description | Examples |
|-------|------|-------------|----------|
| tool | string | Tool name | Write, Edit, Read, Bash |
| extension | string | File extension | .rs, .ts, .md |
| path_pattern | string | Path regex | src/, tests/, .* |
| condition | string | Custom condition | file_exists, spec_complete |

### Action Types

#### Command Action
```json
{
  "type": "command",
  "command": "rustfmt",
  "args": ["$FILE"]
}
```

#### Script Action
```json
{
  "type": "script",
  "script": "./scripts/check.sh",
  "args": ["$FILE"]
}
```

#### Validate Action
```json
{
  "type": "validate",
  "check": "spec_compliance",
  "on_fail": "warn"
}
```

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:hooks:list` | List registered hooks |
| `/gido:hooks:run` | Test hook execution |
| `/gido:hooks:remove` | Remove hook |

## Tips

- **Use JSON Files**: For complex hooks, use `--file` for better configuration
- **Test After Registering**: Always test with `gido hooks run`
- **Descriptive Names**: Use clear names for easy identification
- **Specific Triggers**: Narrow triggers for better control
- **Handle Failures**: Configure `failure` behavior

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Invalid event" | Use: PreToolUse, PostToolUse, Stop |
| "Script not found" | Check script path and permissions |
| "Hook already exists" | Use different ID or remove existing first |
| "Command not found" | Verify command is in PATH |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Hook registered | Test with `gido hooks run` |
| 1 | Configuration error | Fix JSON or parameters |
| 2 | Hook exists | Use different ID |
| 3 | File not found | Check script path |
| 4 | Write failed | Check permissions |

## Common Hook Templates

### Pre-Commit Spec Validation
```json
{
  "id": "pre-spec-validate",
  "name": "Pre-commit Spec Validation",
  "event": "PreToolUse",
  "trigger": {
    "tool": "Write",
    "extension": ".md"
  },
  "action": {
    "type": "command",
    "command": "gido",
    "args": ["spec", "validate", "$FILE"]
  }
}
```

### Post-Edit Rust Format
```json
{
  "id": "post-rustfmt",
  "name": "Auto-format Rust",
  "event": "PostToolUse",
  "trigger": {
    "tool": "Write",
    "extension": ".rs"
  },
  "action": {
    "type": "command",
    "command": "rustfmt",
    "args": ["$FILE"]
  }
}
```

### Session Summary
```json
{
  "id": "session-summary",
  "name": "Session Summary",
  "event": "Stop",
  "trigger": {
    "always": true
  },
  "action": {
    "type": "command",
    "command": "gido",
    "args": ["session", "summary"]
  }
}
```

## Hook Variables

| Variable | Description | Example |
|----------|-------------|---------|
| $FILE | Affected file path | /path/to/file.rs |
| $TOOL | Tool used | Write, Edit |
| $EVENT | Event type | PostToolUse |
| $SESSION | Session ID | abc-123 |
| $TIMESTAMP | Event timestamp | 2026-02-09T17:00:00Z |
