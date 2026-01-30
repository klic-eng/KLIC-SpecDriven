---
name: debug
description: Systematic debugging with 5-step process
argument-hint: [<file>] [--error <message>] [--trace]
allowed-tools: Read, Bash, Glob, Grep
model: sonnet
skills: gido
---

# /gido:debug - Systematic Debugging

5-step systematic debugging process.

## Usage

```bash
/gido:debug                    # Auto debugging
/gido:debug src/auth.ts        # Debug specific file
/gido:debug --error "TypeError"  # Debug specific error
/gido:debug --trace            # Stack trace analysis
```

## 5-Step Process

```
1. Reproduce -> Confirm bug reproduction
      |
2. Analyze -> Error message/stack trace
      |
3. Hypothesize -> List possible causes
      |
4. Verify -> Test each hypothesis
      |
5. Fix -> Apply minimal fix
```

## Output Format

```markdown
## Debug Results

### Bug Summary
- Symptom: Login fails with special chars
- Cause: Missing input sanitization
- Severity: HIGH

### Fix Applied
- File: src/auth.ts:42
- Change: Added sanitizeInput()

### Verification
- Bug no longer reproducible
- Tests: 24/24 passing
```
