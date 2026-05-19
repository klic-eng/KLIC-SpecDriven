---
name: gido:util:search
description: 스펙 키워드 전문 검색
cli_command: gido util search <query> [options]
category: util
arguments:
  - name: query
    description: Search query (keyword, requirement ID, or tag)
    required: true
    type: string
  - name: --in
    description: Search target (spec, code, all)
    required: false
    type: string
  - name: --type
    description: Search type (keyword, id, tag, regex)
    required: false
    type: string
  - name: --tier
    description: Filter by tier (mvp, core, product, rfp)
    required: false
    type: string
  - name: --category
    description: Filter by requirement category (SFR, DAR, SER, PER, TER)
    required: false
    type: string
  - name: --format
    description: Output format (text, json, markdown)
    required: false
    type: string
examples:
  - command: gido util search "authentication" --in spec
    description: Search specs for authentication keyword
  - command: gido util search "G-SFR-AUTH-001" --type id
    description: Find specific requirement by ID
  - command: gido util search "security" --type tag --tier mvp
    description: Search MVP security requirements
related:
  - gido:util:list
  - gido:spec
  - gido:analyze:mapping
workflows:
  - name: "Search Workflow"
    steps:
      - gido:util:search
      - Review results
      - Navigate to spec or code
      - Edit or implement
---

# /gido:util:search - Spec and Code Search

## Overview

Search across specs, requirements, and code by keyword, requirement ID, or tag. Quickly find where features are specified or implemented.

**Core principle**: Find anything, instantly. Search is the primary navigation method.

## When to Use
- Finding a specific requirement
- Locating where a feature is implemented
- Searching by keyword across all specs

> 📎 [Util Search (Reference)](references/util-search-reference.md)

## Tips

- **Start Broad**: Use single keyword first, then refine
- **Use IDs**: Exact ID search is fastest
- **Filter Early**: Use `--tier` and `--category` to reduce results
- **Save Queries**: Use `--format json --output results.json` for documentation
- **Combine Filters**: `--tier mvp --category SFR` for precise results

> 📎 [Troubleshooting](references/troubleshooting.md)


> 📎 [Exit Codes](references/exit-codes.md)
