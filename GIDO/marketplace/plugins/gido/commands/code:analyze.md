---
name: gido:code:analyze
description: Use when analyzing code dependency structures and relationships
cli_command: gido code analyze <path> [options]
category: analysis
arguments:
  - name: path
    description: Code path to analyze
    required: true
    type: string
  - name: --format
    description: Output format (text, json, dot, svg)
    required: false
    type: string
  - name: --depth
    description: Analysis depth level
    required: false
    type: number
examples:
  - command: gido code analyze src/
    description: Analyze source code dependencies
  - command: gido code analyze lib/ --format dot
    description: Generate DOT graph for visualization
related:
  - gido:analyze:mapping
  - gido:analyze:gap
  - gido:analyze:impact
workflows:
  - name: "Code Analysis Workflow"
    steps:
      - gido code analyze <path>
      - Review dependency graph
      - Identify circular dependencies
      - gido code analyze <path> --format svg
---

# /gido:code:analyze - Code Dependency Analysis

## Overview

Analyze codebase dependency structures and relationships. Detects circular dependencies, visualizes module structures, and generates dependency graphs.

**Core principle**: Understand code structure. Visual analysis reveals architectural insights and code quality issues.

## When to Use

**Use when:**
- Analyzing code dependencies
- Detecting circular dependencies
- Understanding module structure
- Planning refactoring
- Documenting architecture

**Don't use when:**
- Analyzing spec compliance (use `/gido:analyze:gap` instead)
- Checking code quality (use `gido check quality` instead)
- Running gap analysis (use `/gido:analyze:gap` instead)

## CLI Command

```bash
gido code analyze <path> [options]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `path` | string | Yes | Code path to analyze |

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--format` | string | Output: text, json, dot, svg | text |
| `--depth` | number | Analysis depth (1-10) | 5 |
| `--include-external` | flag | Include external dependencies | false |
| `--group-by` | string | Group modules by (module, domain, layer) | module |
| `--output` | path | Write output to file | stdout |

## Usage Examples

### Basic Analysis

```bash
gido code analyze src/
```

**Output:**
```markdown
## Code Dependency Analysis: src/

### Overview
  Modules: 12
  Dependencies: 47
  Circular Dependencies: 2
  Max Depth: 4

### Module Structure

#### Core Layer (3 modules)
  - main.rs (root)
  - lib.rs (exports)
  - mod.rs (internal)

#### Service Layer (5 modules)
  - auth.rs → user.rs, token.rs
  - user.rs → database.rs
  - token.rs → crypto.rs
  - content.rs → user.rs
  - database.rs → [external: diesel]

#### API Layer (4 modules)
  - handlers.rs → service layer (all)
  - middleware.rs → auth.rs
  - routes.rs → handlers.rs
  - ws.rs → handlers.rs

### Circular Dependencies ⚠️

1. **auth.rs ↔ user.rs**
   - auth.rs uses: user::User, user::find_by_id
   - user.rs uses: auth::authenticate, auth::Token
   - Impact: Medium
   - Suggestion: Extract authentication to separate module

2. **content.rs ↔ handlers.rs**
   - content.rs uses: handlers::Response
   - handlers.rs uses: content::Content
   - Impact: Low
   - Suggestion: Create shared types module

### Dependency Metrics
  - Average dependencies per module: 3.9
  - Max dependencies: auth.rs (8)
  - Min dependencies: lib.rs (0)
  - Coupling: Medium

### Recommendations
  - [ ] Break auth.rs ↔ user.rs circular dependency
  - [ ] Extract shared types to reduce coupling
  - [ ] Consider dependency injection for services
```

### Generate DOT Graph

```bash
gido code analyze src/ --format dot
```

**Output:**
```dot
digraph "Code Dependencies" {
  rankdir=TB;
  node [shape=box, style=rounded];

  // Core Layer
  main [label="main.rs", layer=core];
  lib [label="lib.rs", layer=core];

  // Service Layer
  auth [label="auth.rs", layer=service];
  user [label="user.rs", layer=service];
  token [label="token.rs", layer=service];

  // API Layer
  handlers [label="handlers.rs", layer=api];
  routes [label="routes.rs", layer=api];

  // Dependencies
  auth -> user;
  auth -> token;
  user -> database;
  handlers -> auth;
  handlers -> user;
  routes -> handlers;

  // Circular dependencies (highlighted)
  auth -> user [color=red, penwidth=2];
  user -> auth [color=red, penwidth=2];
}
```

### Generate SVG Visualization

```bash
gido code analyze src/ --format svg --output deps.svg
```

**Output:**
```markdown
✅ Generating SVG visualization...

### Analysis complete
  Modules: 12
  Dependencies: 47

### Creating SVG
  Writing to: deps.svg
  Format: SVG
  Size: 800x600

### Visualization features:
  - Color-coded by layer
  - Highlighted circular dependencies
  - Directional arrows
  - Module size based on LOC

### Open in browser:
  open deps.svg
  # or
  xdg-open deps.svg
```

### JSON Format

```bash
gido code analyze src/ --format json
```

**Output:**
```json
{
  "path": "src/",
  "modules": [
    {
      "name": "auth.rs",
      "layer": "service",
      "dependencies": ["user.rs", "token.rs", "crypto.rs"],
      "dependents": ["handlers.rs", "middleware.rs"],
      "lines_of_code": 245,
      "circular": true
    }
  ],
  "metrics": {
    "total_modules": 12,
    "total_dependencies": 47,
    "circular_dependencies": 2,
    "max_depth": 4,
    "avg_coupling": 3.9
  },
  "issues": [
    {
      "type": "circular_dependency",
      "severity": "medium",
      "modules": ["auth.rs", "user.rs"],
      "suggestion": "Extract authentication to separate module"
    }
  ]
}
```

### Group by Domain

```bash
gido code analyze src/ --group-by domain
```

**Output:**
```markdown
## Code Analysis by Domain

### Authentication Domain
  Modules: auth.rs, token.rs, crypto.rs
  Internal Dependencies: 5
  External Dependencies: 2

### User Domain
  Modules: user.rs, profile.rs
  Internal Dependencies: 3
  External Dependencies: 1

### Content Domain
  Modules: content.rs, draft.rs, publish.rs
  Internal Dependencies: 7
  External Dependencies: 3

### Cross-Domain Dependencies
  auth → user (circular)
  content → user
  publish → auth
```

## Dependency Types

| Type | Symbol | Description |
|------|--------|-------------|
| Internal | → | Within codebase |
| External | ⇒ | External library |
| Circular | ↔ | Two-way dependency |
| Test | → (test) | Test-only dependency |

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:analyze:mapping` | Spec-to-code mapping |
| `/gido:analyze:gap` | Gap analysis |
| `/gido:analyze:impact` | Impact analysis |

## Tips

- **Visualize First**: Use `--format dot` or `--format svg` for visual insights
- **Check Circularity**: Circular dependencies indicate design issues
- **Group by Layer**: Understand architectural organization
- **JSON for Scripts**: Use `--format json` for programmatic analysis

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Path not found" | Check path exists and contains code files |
| "No dependencies found" | Check language is supported |
| "Graphviz not found" | Install graphviz for SVG output |
| "Too many modules" | Use `--depth` to limit analysis |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Analysis complete | Review results |
| 1 | Path not found | Check path |
| 2 | No code files | Verify directory contents |
| 3 | Analysis error | Check file format |

## Architecture Insights

### Healthy Architecture

**Characteristics:**
- Unidirectional dependencies
- Clear layer separation
- Minimal circular dependencies
- Low coupling between modules

**Example:**
```
API → Service → Repository → Database
```

### Problematic Architecture

**Warning Signs:**
- Circular dependencies
- Bidirectional dependencies
- Deep dependency chains
- High coupling

**Example:**
```
API ↔ Service ↔ Repository (cyclic)
```

## Refactoring Recommendations

### Break Circular Dependencies

```rust
// Before (circular)
// auth.rs uses user::User
// user.rs uses auth::Token

// After (decoupled)
// auth.rs uses user::UserId
// user.rs uses auth::TokenId
// Create shared types module
```

### Extract Services

```rust
// Before: High coupling
handlers.rs → auth, user, content, database

// After: Service layer
handlers.rs → services
services → auth, user, content, database
```

## Analysis Depth

| Depth | Scope | Use Case |
|-------|-------|----------|
| 1 | Direct dependencies only | Quick checks |
| 3 | Module-level analysis | Standard review |
| 5 | Deep dependency chains | Full analysis |
| 10 | Complete transitive closure | Comprehensive audit |

## Integration with Other Tools

```bash
# Analyze then visualize
gido code analyze src/ --format dot | dot -Tsvg > deps.svg

# Compare with spec
gido code analyze src/ --format json > code-deps.json
gido analyze mapping --format json > spec-mapping.json
# Compare both files
```
