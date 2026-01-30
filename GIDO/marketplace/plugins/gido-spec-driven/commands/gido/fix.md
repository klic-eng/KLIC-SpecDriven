---
name: fix
description: Fix build, type, or runtime errors
argument-hint: [--type <build|type|runtime|test>] [--error <message>]
allowed-tools: Read, Write, Edit, Bash, Glob, Grep
model: sonnet
skills: gido
---

# /gido:fix - Error Fixing

Fix build errors or bugs with minimal changes.

## Usage

```bash
/gido:fix                      # Auto-detect and fix
/gido:fix --type build         # Fix build errors
/gido:fix --type type          # Fix type errors
/gido:fix --error "Cannot find module"  # Fix specific error
```

## Error Types

| Type | Description | Example |
|------|-------------|---------|
| build | Build/compile errors | Cannot find module |
| type | Type errors | Type 'X' not assignable |
| runtime | Runtime errors | undefined is not a function |
| test | Test failures | Expected X to equal Y |

## Fix Principles

- **Minimal change**: Only what's needed
- **Preserve architecture**: No structural changes
- **Test required**: Run tests after fix
- **Spec compliance**: No new features

## Next Steps

After fixing:
1. Run tests to verify
2. `/gido:verify` if needed
