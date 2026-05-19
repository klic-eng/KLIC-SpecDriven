---
name: gido:util:export
description: 스펙을 Markdown/JSON으로 내보내기
cli_command: gido util export <format> <spec> [options]
category: util
arguments:
  - name: format
    description: Export format (html, json, csv, pdf, markdown)
    required: true
    type: string
  - name: spec
    description: Spec name to export (exports all if omitted)
    required: false
    type: string
  - name: --output
    description: Output file or directory path
    required: false
    type: string
  - name: --include
    description: Sections to include (requirements, design, tasks, acceptance, all)
    required: false
    type: string
  - name: --template
    description: Template name for styling
    required: false
    type: string
examples:
  - command: gido util export html user-auth
    description: Export user-auth spec as HTML
  - command: gido util export json --all --output specs.json
    description: Export all specs as JSON
  - command: gido util export pdf user-auth --template corporate
    description: Export PDF with corporate template
related:
  - gido:spec
  - gido:util:list
  - gido:project:status
workflows:
  - name: "Export Workflow"
    steps:
      - Complete spec
      - gido:util:export
      - Share documentation
      - Archive
---

# /gido:util:export - Spec Export

## Overview

Export specs to various formats for documentation, sharing, or archival purposes.

**Core principle**: Specs should be shareable. Export enables collaboration and documentation.

## When to Use
- Creating documentation
- Sharing specs with stakeholders
- Archiving completed specs

> 📎 [Util Export (Reference)](references/util-export-reference.md)

## Tips

- **HTML for Documentation**: Best for sharing with non-technical stakeholders
- **JSON for Integration**: Import into other tools or systems
- **PDF for Archival**: Permanent record with specific formatting
- **CSV for Tracking**: Import into JIRA, Trello, or project management tools
- **Markdown for Docs**: Include in existing documentation systems

> 📎 [Troubleshooting](references/troubleshooting.md)


> 📎 [Exit Codes](references/exit-codes.md)
