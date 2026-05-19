---
name: quality
description: 종합 품질 검사
cli_command: gido quality <action> [options]
category: quality
arguments:
  - name: action
    description: Quality action (trust, check, fix, report, ddd, security)
    required: true
    type: string
  - name: path
    description: Target file or directory
    required: false
    type: string
  - name: --strict
    description: Strict mode (80+ score required)
    required: false
    type: boolean
  - name: --threshold
    description: Minimum passing score (0-100)
    required: false
    type: number
examples:
  - command: gido quality trust
    description: Check spec quality (TRUST+ 5)
  - command: gido quality check src/
    description: Check code quality (10 rules)
  - command: gido quality report --format html
    description: Generate quality report
related:
  - gido:check:quality
  - gido:check:compliance
  - gido:check:security
  - gido:quality:report
workflows:
  - name: "Quality Workflow"
    steps:
      - gido:quality trust
      - gido:quality check
      - gido:quality fix
      - gido:quality report
---

# /gido:quality - Quality Management Hub

## Overview

Comprehensive quality management using the TRUST+ 5 framework. Covers spec quality, code quality, security analysis, and automated fixing.

**Core principle**: Quality is measurable. TRUST+ 5 provides objective quality metrics.

## When to Use
- Assessing overall project quality
- Running quality gates
- Generating quality reports

> 📎 [Quality (Reference)](references/quality-reference.md)

## Tips

- **TRUST+ First**: Run `trust` to assess spec quality
- **Fix What You Can**: Use `fix` for auto-fixable issues
- **Generate Reports**: Use `report` for documentation
- **Set Thresholds**: Use `--threshold` for quality gates
- **Track Trends**: Run regularly to measure improvement

> 📎 [Troubleshooting](references/troubleshooting.md)


> 📎 [Exit Codes](references/exit-codes.md)
