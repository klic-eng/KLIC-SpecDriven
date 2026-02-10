---
name: gido:help
description: Use when viewing GIDO command help, discovering available commands
cli_command: gido help [command]
category: help
arguments:
  - name: command
    description: Specific command for detailed help
    required: false
    type: string
  - name: --category
    description: Show help for category only
    required: false
    type: string
  - name: --examples
    description: Show usage examples
    required: false
    type: boolean
examples:
  - command: gido help
    description: Show general help
  - command: gido help spec
    description: Show detailed help for spec command
  - command: gido help --category analyze
    description: Show all analyze commands
related:
  - gido:index
  - gido:spec
workflows:
  - name: "Help Workflow"
    steps:
      - gido:help
      - Discover command
      - Execute with confidence
---

# /gido:help - GIDO Command Help

## Overview

Display comprehensive help for GIDO CLI commands, including usage examples, arguments, and related commands.

**Core principle**: Help should be helpful. Discoverability reduces learning curve.

## When to Use

**Use when:**
- Learning GIDO commands
- Checking command syntax
- Finding related commands
- Understanding command options
- Discovering new features

**Don't use when:**
- Executing commands (run command directly instead)
- Quick reference (use `/gido:index` for command overview)

## CLI Command

```bash
gido help [command] [options]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `command` | string | No | Specific command for detailed help |

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--category` | string | Filter by category | All |
| `--examples` | flag | Show usage examples | false |
| `--verbose` | flag | Detailed help output | false |

## Core Concepts

```
기도 (Prayer) = 스펙/요구사항  →  gido spec
아멘 (Amen)   = 코드 구현      →  gido code create
기도북        = 스펙 대시보드   →  gido project status
```

## Command Categories

### Spec Management

| Command | Description |
|---------|-------------|
| `gido spec new <name>` | Create new spec |
| `gido spec validate` | Validate spec format |
| `gido spec edit <name>` | Edit existing spec |
| `gido spec delete <name>` | Delete spec |

### Code Management

| Command | Description |
|---------|-------------|
| `gido code create <spec>` | Implement from spec (TDD) |
| `gido code review [target]` | Review code |
| `gido code fix [name]` | Auto-fix issues |
| `gido code analyze <path>` | Analyze code structure |

### Quality & Compliance

| Command | Description |
|---------|-------------|
| `gido check compliance <file>` | AI Basic Law compliance |
| `gido check quality <path>` | Code quality analysis |
| `gido check security <path>` | Security vulnerability scan |
| `gido check spec [name]` | Spec validation |
| `gido check gate` | CI/CD quality gates |

### Analysis

| Command | Description |
|---------|-------------|
| `gido analyze gap <spec>` | Spec vs implementation gap |
| `gido analyze impact <target>` | Change impact analysis |
| `gido analyze sync [spec]` | Spec-code sync status |
| `gido analyze diff <spec>` | Git-based spec diff |
| `gido analyze mapping` | Spec-to-code mapping |
| `gido analyze reverse <path>` | Legacy code → spec |
| `gido analyze muse` | MUSE pattern analysis |

### Utilities

| Command | Description |
|---------|-------------|
| `gido util search <query>` | Search specs/code |
| `gido util list <target>` | List resources |
| `gido util export <format>` | Export specs |

### Project Management

| Command | Description |
|---------|-------------|
| `gido project init <name>` | Initialize project |
| `gido project status` | Project status |
| `gido project workflow <action>` | Workflow management |
| `gido project plan <spec>` | Create implementation plan |

## Usage Examples

### General Help

```bash
gido help
```

**Output:**
```markdown
# GIDO - Spec-Driven Development CLI

## Quick Start
1. gido project init my-project    # Initialize
2. gido spec new user-auth         # Create spec
3. gido code create user-auth      # Implement (TDD)
4. gido verify                     # Verify

## Command Categories
- spec: Spec management
- code: Code management
- check: Quality & compliance
- analyze: Analysis tools
- util: Utilities
- project: Project management

## Help
gido help <command>    # Detailed command help
gido help --examples   # Show examples
```

### Command-Specific Help

```bash
gido help spec
```

**Output:**
```markdown
# gido spec - Spec Management

## Usage
gido spec <action> [arguments]

## Actions
- new <name>     Create new spec
- validate       Validate spec
- edit <name>    Edit spec
- delete <name>  Delete spec
- list           List all specs

## Examples
gido spec new user-auth
gido spec validate user-auth
gido spec edit user-auth

## Related
- gido check spec - Validate spec format
- gido code create - Implement from spec
```

### Category Help

```bash
gido help --category analyze
```

Shows all analysis commands.

### Examples Mode

```bash
gido help --examples
```

Shows usage examples for all commands.

## EARS + RFC 2119 Reference

### EARS Format

```
WHEN [condition/event] THE SYSTEM SHALL [behavior] (MUST/SHOULD/MAY)
```

### RFC 2119 Keywords

| Keyword | Meaning | Exceptions |
|---------|---------|------------|
| MUST/SHALL | Absolute requirement | Not allowed |
| SHOULD | Strongly recommended | Valid reasons to skip |
| MAY | Optional | - |

## Tier System

| Icon | Tier | Priority |
|------|------|----------|
| ✅ | MVP | 1st - Must have |
| 🔵 | Core | 2nd - Should have |
| 🟡 | Product | 3rd - Nice to have |
| 🔴 | RFP | 4th - Future |

## Constitution Rules

| Rule | Description | Severity |
|------|-------------|----------|
| K-TDD-001 | Tests before code | CRITICAL |
| K-TDD-002 | No merge without tests | CRITICAL |
| K-SPEC-001 | Only spec features | CRITICAL |
| K-SEC-001 | No hardcoded secrets | CRITICAL |

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:index` | Command index |
| `/gido:spec` | Spec management |
| `/gido:code:create` | Code implementation |

## Tips

- **Start with Examples**: Use `--examples` flag for practical help
- **Category Browse**: Use `--category` to discover related commands
- **Progressive Learning**: Start with `gido help`, then `gido help <command>`
- **Related Commands**: Help output shows related commands for exploration

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Unknown command" | Check command name or use `gido help` for list |
| "No examples found" | Some commands may not have examples yet |
| "Too much output" | Use `--category` to filter |

## Exit Codes

| Code | Meaning |
|------|---------|
| 0 | Help displayed |
| 1 | Command not found |
| 2 | Invalid category |

## Learning Path

### Beginner

```bash
# 1. Overview
gido help

# 2. Create first spec
gido help spec new

# 3. Implement
gido help code create

# 4. Verify
gido help verify
```

### Intermediate

```bash
# 1. Analysis
gido help --category analyze

# 2. Quality
gido help --category check

# 3. Workflow
gido help project workflow
```

### Advanced

```bash
# 1. All commands
gido help --verbose

# 2. Specific help
gido help analyze reverse

# 3. Integration
gido help util export
```
