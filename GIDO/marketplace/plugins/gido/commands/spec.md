---
name: gido:spec
description: 스펙 작성
cli_command: gido spec new <name>
category: spec
arguments:
  - name: name
    description: Feature/project name
    required: true
    type: string
  - name: --template
    description: Use specific template (api, ui, backend, etc.)
    required: false
    type: string
  - name: --strict
    description: Strict validation mode
    required: false
    type: boolean
  - name: --chobo
    description: Non-developer PDCA mode
    required: false
    type: boolean
  - name: --interactive
    description: Interactive mode with 5-stage prompts (steering, requirements, design, tasks, acceptance)
    required: false
    type: boolean
  - name: --auto-classify
    description: Auto-classify task size and PDCA level
    required: false
    type: boolean
examples:
  - command: gido spec new user-auth
    description: Create new user authentication spec
  - command: gido spec new api-gateway --template api
    description: Create API spec using template
  - command: gido spec new user-auth --interactive
    description: Create spec with interactive 5-stage prompts
  - command: gido spec edit user-auth --file steering
    description: Edit steering.md document
  - command: gido spec edit user-auth --file requirements
    description: Edit requirements.md document
  - command: gido spec edit user-auth --file design
    description: Edit design.md document
  - command: gido spec edit user-auth --file tasks
    description: Edit tasks.md document
  - command: gido spec edit user-auth --file acceptance
    description: Edit acceptance.md document
related:
  - gido:check:spec
  - gido:project:init
  - gido:project:plan
workflows:
  - name: "Spec Writing Workflow"
    steps:
      - gido:project:init
      - gido:spec
      - gido:check:spec
      - gido:project:plan
---

# /gido:spec - Spec (기도) Writing

## Overview

Write spec requirements using EARS (Easy Approach to Requirements Syntax) + RFC 2119 notation. This is the core documentation for all feature development.

**Core principle**: Clear requirements = less rework.

> **기도(祈禱)** = Spec/Requirements Document

## When to Use
- Writing new feature requirements
- Adding requirements to existing spec
- Converting user stories to formal specs

## Commands

| Command | Purpose |
|----------|---------|
| `gido spec edit <name>` | Edit spec files (opens in editor) |
| `gido spec new <name>` | Create new spec |
| `gido spec validate [name]` | Validate spec format |
| `gido spec list` | List all specs |

> 📎 [Reference](references/spec-reference.md)

## Overview
- **Purpose**: Enable users to authenticate with email/password
- **Scope**: Login, logout, password reset

> 📎 [Reference](references/spec-reference.md)

## Tips

- **Be Specific**: Vague requirements = implementation debates
- **Use Tiers**: Not everything needs to be MVP
- **Reference Templates**: Don't start from scratch
- **Validate Early**: Catch EARS issues before implementation

> 📎 [Troubleshooting](references/troubleshooting.md)

