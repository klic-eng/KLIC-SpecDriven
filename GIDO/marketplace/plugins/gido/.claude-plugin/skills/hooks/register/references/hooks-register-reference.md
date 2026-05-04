## Hook Events

| Event | Description | Use Case |
|-------|-------------|----------|
| PreToolUse | Before tool execution | Validation, checks |
| PostToolUse | After tool execution | Formatting, notifications |
| Stop | Session end | Summary, cleanup |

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

> 📎 [Exit Codes](references/exit-codes.md)
