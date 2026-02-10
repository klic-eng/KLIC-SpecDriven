---
name: gido:init
description: Use when initializing a new GIDO project or setting up spec-driven development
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

**Use when:**
- Starting a new project
- Setting up spec-driven development
- Creating a GIDO workspace
- Migrating to spec-driven workflow

**Don't use when:**
- Project already initialized (use `gido project status` instead)
- Just creating a spec (use `gido spec new` instead)

## CLI Command

```bash
gido init [path] [options]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `path` | string | No | Path to initialize (default: current directory) |

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--name` | string | Project name | Directory name |
| `--global` | flag | Global install to ~/.gido/ | false |
| `--platform` | string | Platform: claude, gemini, codex, all | claude |
| `--template` | string | Template: default, minimal, full | default |
| `--force` | flag | Overwrite existing .gido | false |
| `--skip-hooks` | flag | Skip Claude Code hooks setup | false |

## Project Structure

```
project/
├── .gido/                           # GIDO core
│   ├── config/                      # Configuration
│   │   ├── constitution.toml        # Development rules
│   │   ├── preferences.toml         # User preferences
│   │   └── quality.toml             # Quality thresholds
│   ├── templates/                   # Spec templates
│   │   ├── spec.md                  # Standard spec
│   │   ├── constitution.md          # Constitution template
│   │   └── tier-{mvp,core,product}/ # Tier-specific templates
│   ├── specs/                       # Project specs
│   │   └── .gitkeep
│   ├── mappings/                    # Spec-to-code mappings
│   ├── plugins/                     # GIDO plugins
│   ├── data/                        # Project data
│   └── web.pid                      # Web server PID
├── .claude/                         # Claude Code integration
│   └── skills/gido/                 # Symlinked skills
├── CLAUDE.md                        # Project guidelines
└── .gitignore                       # Git ignores
```

## Usage Examples

### Initialize Current Directory

```bash
gido init .
```

**Output:**
```markdown
## Initializing GIDO...

✓ Created .gido/config/constitution.toml
✓ Created .gido/config/preferences.toml
✓ Created .gido/templates/
✓ Created .gido/specs/
✓ Created .gido/mappings/
✓ Created CLAUDE.md
✓ Created .gitignore

## ✨ GIDO project initialized!

### Next Steps:
1. Create a spec:  gido spec new <name>
2. Make a plan:    gido project plan <spec>
3. Implement:      gido code create <spec>
4. Verify:         gido verify

### Web Dashboard:
gido web start → http://localhost:5555
```

### Initialize New Project

```bash
gido init ./my-project --name my-project
cd my-project
```

Creates new project directory.

### With Platform Selection

```bash
gido init . --platform claude
```

Sets up for Claude Code only.

### Minimal Template

```bash
gido init . --template minimal
```

Creates minimal structure without extras.

### Global Installation

```bash
gido init . --global
```

Sets up global GIDO configuration in ~/.gido/

## Templates

### Default Template

Standard GIDO setup with:
- Full configuration
- All templates
- Claude Code integration
- Web dashboard

### Minimal Template

Lightweight setup with:
- Basic configuration
- Core templates only
- No web dashboard

### Full Template

Complete setup with:
- All configurations
- All templates
- All integrations
- Examples and demos

## Configuration Files

### constitution.toml

```toml
[project]
name = "my-project"
version = "0.1.0"

[development]
# K-TDD-001: Tests before code
test_first = true
# K-TDD-002: No merge without tests
require_tests = true

[quality]
# Minimum test coverage
min_coverage = 80
# Max complexity
max_complexity = 10
```

### preferences.toml

```toml
[cli]
default_tier = "mvp"
auto_save = true
confirm_destructive = true

[export]
default_format = "html"
output_dir = "docs/"

[editor]
spec_format = "ears"
rfc2119_strict = true
```

## Claude Code Integration

Automatically creates symlinks to GIDO skills:

```bash
.claude/skills/gido → .gido/plugins/gido/commands/
```

This makes all GIDO commands available as `/gido:*` skills in Claude Code.

## Web Dashboard

Initialize sets up the web dashboard:

```bash
gido web start
```

Opens at http://localhost:5555 with:
- Spec browser
- Progress tracking
- Quality metrics
- Interactive editor

## Git Integration

Creates `.gitignore`:

```
.gido/web.pid
.gido/data/
.gido/mappings/*.json
.gido/*.pid
```

And recommends:

```
.gido/specs/          # Track specs
.gido/config/          # Track configuration
.gido/templates/       # Track templates
```

## Platform-Specific Setup

### Claude Code

```bash
gido init . --platform claude
```

- Creates skill symlinks
- Sets up hooks
- Configures for Claude Code

### Gemini

```bash
gido init . --platform gemini
```

- Gemini-specific templates
- API configuration
- Model settings

### All Platforms

```bash
gido init . --platform all
```

Sets up for all available platforms.

## Usage Workflow

```mermaid
graph LR
    A[New Project] --> B["gido init ."]
    B --> C["gido spec new feature"]
    C --> D["gido project plan feature"]
    D --> E["gido code create feature"]
    E --> F["gido verify"]
```

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:spec` | Create first spec |
| `/gido:project:status` | Check project status |
| `/gido:help` | Learn commands |

## Tips

- **Start Simple**: Use default template for most projects
- **Current Directory**: `gido init .` is most common
- **Platform Choice**: Use `--platform claude` for Claude Code
- **Global Setup**: Use `--global` once for system-wide config
- **Force Overwrite**: Use `--force` to reinitialize existing project

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Already initialized" | Use `--force` to overwrite |
| "Permission denied" | Check directory write permissions |
| "Platform not found" | Use `--platform all` or available platform |
| "Hooks not created" | Check Claude Code installation |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Initialization successful | Start creating specs |
| 1 | Directory not found | Create directory first |
| 2 | Already initialized | Use `--force` |
| 3 | Write permission denied | Check permissions |
| 4 | Invalid template | Use default, minimal, or full |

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

## Next Steps

1. **Create Spec**: `gido spec new <name>`
2. **Make Plan**: `gido project plan <spec>`
3. **Implement**: `gido code create <spec>`
4. **Start Dashboard**: `gido web start`
5. **View Progress**: `gido project status`
