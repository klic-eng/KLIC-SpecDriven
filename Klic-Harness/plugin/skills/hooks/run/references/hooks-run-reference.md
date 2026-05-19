## Test Context Variables

| Variable | Description | Default |
|----------|-------------|---------|
| $FILE | File path | Current directory |
| $TOOL | Tool name | Write |
| $EVENT | Event type | Hook's event |
| $SESSION | Session ID | test-session-{random} |
| $TIMESTAMP | Event time | Current time |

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

> 📎 [Exit Codes](references/exit-codes.md)
