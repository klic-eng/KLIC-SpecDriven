---
name: gido:code:debug
description: 체계적 디버깅
cli_command: gido code debug [file] [options]
claude_only: true
category: debug
arguments:
  - name: file
    description: File to debug (optional, auto-detects)
    required: false
    type: string
  - name: --error
    description: Specific error message to debug
    required: false
    type: string
  - name: --trace
    description: Analyze stack trace
    required: false
    type: boolean
examples:
  - command: gido debug
    description: Debug with auto-detection
  - command: gido debug src/auth.rs
    description: Debug specific file
  - command: gido debug --error "TypeError"
    description: Debug specific error
related:
  - gido:fix
  - gido:code:review
  - gido:validate
workflows:
    - name: "Debug Workflow"
    steps:
      - gido:debug
      - Identify root cause
      - Apply minimal fix
      - gido:validate
      - Test
---

# /gido:debug - Systematic Debugging

## Overview

5-step systematic debugging process for isolating and fixing bugs. Structured approach replaces trial-and-error with methodical problem-solving.

**Core principle**: Debug systematically. Reproduce → Analyze → Hypothesize → Verify → Fix.

## When to Use
- Investigating bugs
- Analyzing errors
- Understanding failures

> 📎 [Code Debug (Reference)](references/code-debug-reference.md)

## Steps

1. **Step 0 — Change Trace**: `git log --oneline -10` + `git diff HEAD~1` to identify what changed
2. **Reproduce**: Consistently reproduce the bug; capture stack trace and document steps
3. **Analyze**: Rank hypotheses by probability; examine relevant code paths
4. **Verify**: Test each hypothesis with minimal code changes; confirm root cause
5. **Fix**: Apply narrowest fix for root cause; add regression test; verify no side effects

## Tips

- **Reproduce First**: Consistent reproduction is key
- **Take Notes**: Document each step and observation
- **One Change at a Time**: Isolate variables
- **Use Version Control**: Git bisect to find when bug introduced
- **Add Logging**: Strategic logging for investigation

> 📎 [Troubleshooting](references/troubleshooting.md)


> 📎 [Exit Codes](references/exit-codes.md)
