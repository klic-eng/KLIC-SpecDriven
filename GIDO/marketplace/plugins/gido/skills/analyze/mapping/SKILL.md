---
name: gido:analyze:mapping
description: 스펙↔코드 매핑 현황 조회
cli_command: gido analyze mapping [options]
category: analyze
arguments:
  - name: --spec
    description: Filter by spec name
    required: false
    type: string
  - name: --code
    description: Filter by code file path
    required: false
    type: string
  - name: --requirement
    description: Filter by requirement ID
    required: false
    type: string
  - name: --output
    description: Export mapping to file
    required: false
    type: string
examples:
  - command: gido analyze mapping --spec user-auth
    description: Show all mappings for user-auth spec
  - command: gido analyze mapping --code src/auth.rs
    description: Show what requirements auth.rs implements
  - command: gido analyze mapping --requirement G-SFR-001
    description: Find where G-SFR-001 is implemented
related:
  - gido:analyze:gap
  - gido:analyze:sync
  - gido:code:create
  - gido:code:review
workflows:
  - name: "Mapping Query Workflow"
    steps:
      - gido:analyze:mapping
      - Review implementation locations
      - Navigate to code
      - Verify or update
---

# /gido:analyze:mapping - Spec-to-Code Mapping Viewer

## Overview

View and query spec-to-code mappings. Find where requirements are implemented and which code implements which requirements.

**Core principle**: Every requirement should map to code. Every code should map to requirements.

## When to Use
- Finding where a requirement is implemented
- Understanding what a code file implements
- Code navigation

## Query Types

> 📎 [Reference](references/analyze-mapping-reference.md)

## Tips

- **Use Specific Queries**: Filter by spec, code, or requirement for precision
- **Check Coverage**: Mapping shows test coverage for each requirement
- **Update Mappings**: Run after code changes to refresh mappings
- **Document Public APIs**: Mapping helps understand code structure
- **Refactoring Guide**: Check mappings before refactoring

> 📎 [Troubleshooting](references/troubleshooting.md)

> 📎 [Reference](references/analyze-mapping-reference.md)
