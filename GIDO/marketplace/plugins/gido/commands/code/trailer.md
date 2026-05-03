---
name: gido:code:trailer
description: Generate structured git trailers for commit metadata (K-EVIDENCE aligned)
cli_command: gido code trailer [options]
claude_only: true
category: code
arguments:
  - name: --constraint
    description: Technical constraints that shaped the solution
    required: false
    type: string
  - name: --rejected
    description: Approaches considered and rejected (with reason)
    required: false
    type: string
  - name: --directive
    description: Intentional deviations from best practices (with justification)
    required: false
    type: string
  - name: --confidence
    description: Confidence level: high | medium | low
    required: false
    type: string
  - name: --scope-risk
    description: Blast radius: narrow | medium | wide
    required: false
    type: string
  - name: --not-tested
    description: What was NOT tested (transparency)
    required: false
    type: string
examples:
  - command: gido code trailer
    description: Interactive trailer generation
  - command: gido code trailer --confidence high --scope-risk narrow
    description: Quick trailer with key fields
related:
  - gido:code:ship
  - gido:code:review
  - gido:check:gate
workflows:
  - name: "Ship Pipeline"
    steps:
      - gido:code:review
      - gido:code:trailer
      - gido:code:ship
---

# /gido:code:trailer - Git Trailer Generator

## Overview

커밋 메시지에 구조화된 git 트레일러를 생성한다. 트레일러는 제약, 의사결정, 리스크에 대한 투명한 메타데이터를 제공한다.

**MANUAL TRIGGER ONLY**: 커밋 전에 실행한다.

## Steps

1. No arguments → interactive mode: ask 6 sequential questions (Constraint, Rejected, Directive, Confidence, Scope-risk, Not-tested)
2. With arguments → fill specified fields, prompt only for missing ones
3. Auto-derive Confidence from test pass rate + coverage (>=90%=high, >=80%=medium, else low)
4. Auto-derive Scope-risk from change blast radius (single module=narrow, cross-module=medium, architectural=wide)
5. Output RFC-compliant trailer block to append to commit message body

> 📎 [Reference](references/code-trailer-reference.md)
