---
name: gido:analyze:reverse
description: 기존 코드에서 스펙 역추출
cli_command: gido analyze reverse <action> [target]
category: analyze
arguments:
  - name: action
    description: Action to perform (scan, binary, review, approve, finalize, languages)
    required: false
    type: string
  - name: target
    description: Path or file to analyze
    required: false
    type: string
  - name: --name
    description: Spec name for generated output
    required: false
    type: string
  - name: --min-confidence
    description: Minimum confidence threshold (0.0-1.0)
    required: false
    type: number
examples:
  - command: gido analyze reverse scan src/ --name my-project
    description: Scan source code and generate spec
  - command: gido analyze reverse binary ./app --all --graph
    description: Analyze binary with decompilation graph
  - command: gido analyze reverse review my-project
    description: Review generated spec before approval
related:
  - gido:spec
  - gido:check:spec
  - gido:code:create
workflows:
  - name: "Reverse Engineering Workflow"
    steps:
      - gido:analyze:reverse scan
      - gido:analyze:reverse review
      - gido:analyze:reverse approve
      - gido:analyze:reverse finalize
---

# /gido:analyze:reverse - Legacy Code Reverse Engineering

## Overview

Reverse-engineer legacy codebases to extract EARS + RFC 2119 spec documents. Analyzes source code or binaries to generate structured requirements.

**Core principle**: Understand the past to document the future. Legacy code deserves specs too.

## When to Use
- Documenting legacy codebase
- Onboarding to existing projects
- Spec-driven adoption for legacy systems

> 📎 [Reference](references/analyze-reverse-reference.md)

## Supported Languages

> 📎 [Reference](references/analyze-reverse-reference.md)

## Confidence Levels

> 📎 [Reference](references/analyze-reverse-reference.md)

## Tips

- **High Confidence Target**: Aim for 80%+ confidence for auto-acceptance
- **Review Low Items**: Always review <60% confidence requirements
- **Document Decisions**: Add notes for manual modifications
- **Incremental**: Start with smaller modules for better accuracy
- **Preserve Context**: Keep original code structure in spec

> 📎 [Troubleshooting](references/troubleshooting.md)

> 📎 [Reference](references/analyze-reverse-reference.md)
