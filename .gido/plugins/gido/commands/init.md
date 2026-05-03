---
name: gido:init
description: 프로젝트 초기화
cli_command: gido init [path] [options]
category: project
arguments:
  - name: path
    description: Path to initialize (default: current directory)
    required: false
    type: string
  - name: --name
    description: Project name
    required: false
    type: string
  - name: --global
    description: Global installation (~/.gido/)
    required: false
    type: boolean
  - name: --platform
    description: Platform target (claude, gemini, codex, all)
    required: false
    type: string
  - name: --template
    description: Project template (default, minimal, full)
    required: false
    type: string
examples:
  - command: gido init .
    description: Initialize current directory
  - command: gido init ./my-project --name my-project
    description: Initialize new project
  - command: gido init . --platform claude
    description: Initialize for Claude Code
related:
  - gido:spec
  - gido:project:status
  - gido:help
workflows:
  - name: "Init Workflow"
    steps:
      - gido:init
      - gido:spec new
      - gido:project:plan
      - gido:code:create
---

# /gido:init - Project Initialization

## Overview

Initialize a new GIDO Spec-Driven Development project. Creates the directory structure, configuration files, and templates for spec-driven development.

**Core principle**: One command setup. Get started quickly with sensible defaults.

## When to Use
- Starting a new project
- Setting up spec-driven development
- Creating a GIDO workspace

> 📎 [Reference](references/init-reference.md)

## Claude Code Integration

> 📎 [Reference](references/init-reference.md)

## Tips

- **Start Simple**: Use default template for most projects
- **Current Directory**: `gido init .` is most common
- **Platform Choice**: Use `--platform claude` for Claude Code
- **Global Setup**: Use `--global` once for system-wide config
- **Force Overwrite**: Use `--force` to reinitialize existing project

> 📎 [Troubleshooting](references/troubleshooting.md)

## Quick Start

After initialization:

```bash
# 1. Create first spec
gido spec new user-auth

# 2. Edit spec
# Edit .gido/specs/user-auth/requirements.md

# 3. Validate
gido check spec user-auth

# 4. Implement
gido code create user-auth

# 5. Verify
gido verify
```

> 📎 [Reference](references/init-reference.md)
