---
name: gido:hooks:run
description: Use when testing hook execution
cli_command: gido hooks run <id> [options]
category: hooks
arguments:
  - name: id
    description: Hook identifier
    required: true
    type: string
options:
  - name: --event
    description: Simulate specific event type
    required: false
    type: string
  - name: --file
    description: Test file path for $FILE variable
    required: false
    type: string
  - name: --dry-run
    description: Show what would run without executing
    required: false
    type: boolean
examples:
  - command: gido hooks run fmt-rust-01
    description: Test hook execution
  - command: gido hooks run validate-spec --dry-run
    description: Preview hook without running
related:
  - gido:hooks:list
  - gido:hooks:register
  - gido:hooks:remove
workflows:
  - name: "Hook Testing Workflow"
    steps:
      - gido hooks register
      - gido hooks run --dry-run
      - gido hooks run
      - Verify hook works correctly
---

# /gido:hooks:run - Run Hooks

## Overview

Execute registered hooks for testing. Simulates hook triggers and runs actions with test data.

**Core principle**: Test before trusting. Verify hooks work correctly before relying on them.

## When to Use

**Use when:**
- Testing newly registered hooks
- Verifying hook configuration
- Debugging hook behavior
- Validating hook scripts

**Don't use when:**
- Registering hooks (use `/gido:hooks:register` instead)
- Listing hooks (use `/gido:hooks:list` instead)
- Removing hooks (use `/gido:hooks:remove` instead)

## CLI Command

```bash
gido hooks run <id> [options]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `id` | string | Yes | Hook identifier |

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--event` | string | Simulate event: PreToolUse, PostToolUse, Stop | Hook's event |
| `--file` | path | Test file path for $FILE variable | Current file |
| `--tool` | string | Simulate tool: Write, Edit, Read | Write |
| `--dry-run` | flag | Show what would run | false |
| `--verbose` | flag | Show detailed output | false |

## Usage Examples

### Run Hook

```bash
gido hooks run fmt-rust-01
```

**Output:**
```markdown
✅ Running hook: fmt-rust-01

### Hook Configuration
  Name: Format Rust Code
  Event: PostToolUse
  Trigger: Write tool on .rs files

### Test Context
  File: src/main.rs
  Tool: Write
  Event: PostToolUse
  Timestamp: 2026-02-09T17:00:00Z

### Executing Action
  Command: rustfmt
  Args: src/main.rs

### Execution
  Started: 2026-02-09 17:00:00
  Duration: 0.3s
  Exit Code: 0

### Output
  (rustfmt output if any)

### Result: ✅ Success
  Hook executed successfully
  File formatted
```

### Dry Run (Preview)

```bash
gido hooks run fmt-rust-01 --dry-run
```

**Output:**
```markdown
⚠️  Dry run mode - no changes made

### Hook: fmt-rust-01
  Name: Format Rust Code
  Event: PostToolUse

### Would execute:
  Command: rustfmt
  Args: src/main.rs
  Working Dir: /mnt/d/DEV/KLIC-SpecDriven/GIDO

### Environment variables:
  $FILE = src/main.rs
  $TOOL = Write
  $EVENT = PostToolUse
  $SESSION = test-session-123
  $TIMESTAMP = 2026-02-09T17:00:00Z

### Use without --dry-run to execute
```

### Run with Custom File

```bash
gido hooks run validate-spec --file .gido/specs/example/requirements.md
```

**Output:**
```markdown
✅ Running hook: validate-spec

### Hook Configuration
  Name: Spec Validation
  Event: PreToolUse
  Trigger: Write tool on .md files

### Test Context
  File: .gido/specs/example/requirements.md
  Tool: Write
  Event: PreToolUse

### Executing Action
  Command: gido
  Args: spec validate .gido/specs/example/requirements.md

### Execution
  Started: 2026-02-09 17:00:00
  Duration: 1.2s
  Exit Code: 0

### Output
  ✅ Spec is valid
  All requirements follow EARS format
  RFC 2119 keywords used correctly

### Result: ✅ Success
  Spec validation passed
```

### Simulate Different Event

```bash
gido hooks run session-summary --event Stop
```

**Output:**
```markdown
✅ Running hook: session-summary

### Hook Configuration
  Name: Session Summary
  Event: Stop
  Trigger: Always

### Test Context
  Event: Stop
  Timestamp: 2026-02-09T17:00:00Z

### Executing Action
  Command: gido
  Args: session summary

### Execution
  Started: 2026-02-09 17:00:00
  Duration: 0.8s
  Exit Code: 0

### Output
  Session Summary:
  - Tools used: 42
  - Files edited: 15
  - Duration: 2h 30m

### Result: ✅ Success
  Session summary generated
```

### Verbose Output

```bash
gido hooks run fmt-rust-01 --verbose
```

**Output:**
```markdown
✅ Running hook: fmt-rust-01 (verbose mode)

### Hook Details
  ID: fmt-rust-01
  Name: Format Rust Code
  Event: PostToolUse
  Priority: 10
  Created: 2026-02-09 10:00:00Z

### Trigger Conditions
  Tool: Write ✅
  Extension: .rs ✅
  Path Pattern: src/ ✅
  File: src/main.rs ✅

### Hook matched trigger conditions

### Action Configuration
  Type: command
  Command: rustfmt
  Args: ["$FILE"]
  Timeout: 30s

### Environment
  PWD: /mnt/d/DEV/KLIC-SpecDriven/GIDO
  PATH: /usr/local/bin:/usr/bin:/...
  RUST_BACKTRACE: 1

### Variables Expanded
  $FILE → src/main.rs
  $TOOL → Write
  $EVENT → PostToolUse
  $SESSION → test-session-123
  $TIMESTAMP → 2026-02-09T17:00:00Z

### Command to Execute
  rustfmt src/main.rs

### Execution Timeline
  [0.000s] Command started
  [0.100s] Reading file...
  [0.250s] Formatting...
  [0.300s] Writing file...
  [0.300s] Command completed

### Result: ✅ Success
  Exit Code: 0
  Duration: 0.300s
  Output: 42 lines
  Errors: 0
```

### Run Failed Hook

```bash
gido hooks run broken-hook
```

**Output:**
```markdown
❌ Running hook: broken-hook

### Hook Configuration
  Name: Broken Hook
  Event: PostToolUse

### Test Context
  File: src/test.rs
  Tool: Write

### Executing Action
  Command: nonexistent-command
  Args: src/test.rs

### Execution
  Started: 2026-02-09 17:00:00
  Duration: 0.0s
  Exit Code: 127

### Error Output
  bash: nonexistent-command: command not found

### Result: ❌ Failed
  Hook execution failed
  Exit code: 127
  Reason: Command not found

### Fix:
  1. Verify command exists
  2. Check PATH
  3. Use absolute path if needed
```

## Test Context Variables

| Variable | Description | Default |
|----------|-------------|---------|
| $FILE | File path | Current directory |
| $TOOL | Tool name | Write |
| $EVENT | Event type | Hook's event |
| $SESSION | Session ID | test-session-{random} |
| $TIMESTAMP | Event time | Current time |

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:hooks:list` | List registered hooks |
| `/gido:hooks:register` | Register new hook |
| `/gido:hooks:remove` | Remove hook |

## Tips

- **Dry Run First**: Use `--dry-run` to preview execution
- **Test Files**: Use `--file` to test with specific files
- **Verbose Mode**: Use `--verbose` for debugging
- **Different Events**: Use `--event` to test various scenarios

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Hook not found" | Check hook ID with `gido hooks list` |
| "Command not found" | Verify command exists in PATH |
| "Permission denied" | Check script permissions |
| "Hook timeout" | Increase timeout in hook config |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Hook executed successfully | Hook works |
| 1 | Hook not found | Check ID |
| 2 | Hook execution failed | Fix hook config |
| 3 | Timeout error | Increase timeout |
| 4 | Permission denied | Check permissions |

## Testing Workflow

### Before Using Hook

```bash
# 1. List hooks to get ID
gido hooks list

# 2. Dry run to preview
gido hooks run <id> --dry-run

# 3. Test with actual execution
gido hooks run <id> --verbose

# 4. Test with specific file
gido hooks run <id> --file path/to/file.rs

# 5. If successful, hook is ready
```

### Testing Different Scenarios

```bash
# Test with different file types
gido hooks run fmt-rust-01 --file src/lib.rs
gido hooks run fmt-rust-01 --file tests/integration_test.rs

# Test with different events
gido hooks run validate-spec --event PreToolUse
gido hooks run session-summary --event Stop

# Test edge cases
gido hooks run fmt-rust-01 --file /tmp/test.rs
gido hooks run fmt-rust-01 --file ""
```

## Hook Testing Checklist

Before relying on a hook:

- [ ] Dry run succeeds
- [ ] Actual execution succeeds
- [ ] Tested with correct file type
- [ ] Tested with different scenarios
- [ ] Verbose output shows correct behavior
- [ ] Error handling works
- [ ] Performance is acceptable
- [ ] Logs are clear and useful

## Common Hook Tests

### Format Hook Test
```bash
gido hooks run fmt-rust-01 --file src/main.rs --verbose
# Verify file is formatted correctly
```

### Validation Hook Test
```bash
gido hooks run validate-spec --file specs/feature/requirements.md
# Check validation output
```

### Script Hook Test
```bash
gido hooks run custom-script --file test.data
# Verify script runs with correct arguments
```

## Batch Testing

```bash
# Test all hooks
gido hooks list --format json | \
  jq -r '.hooks[].id' | \
  xargs -I {} gido hooks run {} --dry-run

# Test only PostToolUse hooks
gido hooks list --event PostToolUse --format json | \
  jq -r '.hooks[].id' | \
  xargs -I {} gido hooks run {} --dry-run
```
