---
name: muse:collect
description: 컨텍스트 수집
cli_command: gido muse collect [options]
category: muse
arguments:
  - name: --layer
    short: -l
    description: Specific observation layer to collect from
    required: false
    type: string
  - name: --parallel
    short: -p
    description: Run layers in parallel
    required: false
    type: boolean
  - name: --reset
    short: -r
    description: Clear existing context before collecting
    required: false
    type: boolean
  - name: --format
    description: Output format (text, json, markdown)
    required: false
    type: string
examples:
  - command: gido muse collect
    description: Collect context from all observation layers
  - command: gido muse collect --layer git
    description: Collect from git layer only
  - command: gido muse collect --parallel --reset
    description: Parallel collection with fresh start
  - command: gido muse collect -l errors -l sessions
    description: Collect from error and session layers
related:
  - gido:muse:analyze
  - gido:muse:suggest
  - gido:muse:list
  - gido:muse:inject-context
workflows:
  - name: "MUSE Collection Workflow"
    steps:
      - gido:muse:collect
      - gido:muse:analyze
      - gido:muse:suggest
      - Review and apply
---

# /gido:muse:collect - Context Collection

## Overview

Run context collection from multiple observation layers. Gathers raw data from git history, file changes, session logs, and error patterns to feed into MUSE analysis.

**Core principle**: Observe first, then learn. Collect rich context from every development activity.

## When to Use

**Use when:**
- Starting a new MUSE learning cycle
- Updating context after significant development activity
- Refreshing stale context data
- Collecting domain-specific observations

**Don't use when:**
- Analyzing already-collected data (use `/gido:muse:analyze` instead)
- Searching existing patterns (use `/gido:muse:search` instead)
- Just listing MUSE files (use `/gido:muse:list` instead)

## CLI Command

```bash
gido muse collect [options]
```

## Options

| Option | Short | Type | Description | Default |
|--------|-------|------|-------------|---------|
| `--layer` | `-l` | string | Specific layer: git, files, sessions, errors | All layers |
| `--parallel` | `-p` | flag | Run layers in parallel | false |
| `--reset` | `-r` | flag | Clear existing context before collecting | false |
| `--format` | | string | Output: text, json, markdown | text |

## Observation Layers

| Layer | Source | Collects |
|-------|--------|----------|
| `git` | Git history | Commits, diffs, branch patterns, file change frequency |
| `files` | File system | Code structure, imports, function signatures, dependencies |
| `sessions` | Session logs | Tool usage patterns, command sequences, timing |
| `errors` | Error logs | Build failures, test failures, runtime errors |

## Usage Examples

### Collect All Layers

```bash
gido muse collect
```

**Output:**
```markdown
## MUSE Context Collection

### Layers Collected: 4/4

#### git (2.3s)
  Commits analyzed: 156
  Files tracked: 89
  Patterns detected: 23
  Branch patterns: 4

#### files (1.8s)
  Files scanned: 234
  Functions indexed: 567
  Import patterns: 45
  Dependencies: 32

#### sessions (0.9s)
  Sessions analyzed: 12
  Tool invocations: 342
  Command sequences: 28
  Average duration: 45min

#### errors (0.5s)
  Build errors: 8
  Test failures: 15
  Runtime errors: 3
  Common patterns: 5

### Summary
  Total observations: 1,096
  New since last collection: 234
  Collection time: 5.5s
  Context file: .gido/muse/context.jsonl
```

### Single Layer Collection

```bash
gido muse collect --layer git
```

**Output:**
```markdown
## MUSE Context Collection (layer: git)

### git (2.3s)
  Commits analyzed: 156
  Recent commits (7d): 23
  Files changed: 45
  Hotspots: src/commands/muse/ (18 changes)

### Patterns Detected
| Pattern | Frequency | Confidence |
|---------|-----------|------------|
| feat-then-test | 12 | 85% |
| fix-with-test | 8 | 90% |
| refactor-batch | 5 | 72% |

### Context Updated
  Added: 23 new observations
  File: .gido/muse/context.jsonl
```

### Parallel Collection with Reset

```bash
gido muse collect --parallel --reset
```

**Output:**
```markdown
## MUSE Context Collection (parallel, reset)

### Previous context cleared

### Layers Collected: 4/4 (parallel)
| Layer | Time | Observations |
|-------|------|-------------|
| git | 2.3s | 156 |
| files | 1.8s | 234 |
| sessions | 0.9s | 342 |
| errors | 0.5s | 26 |

### Total: 758 observations in 2.5s (parallel)
  Sequential estimate: 5.5s
  Speedup: 2.2x
```

### JSON Output

```bash
gido muse collect --layer errors --format json
```

**Output:**
```json
{
  "layer": "errors",
  "elapsed_ms": 500,
  "observations": 26,
  "patterns": [
    {
      "type": "build_error",
      "pattern": "missing_import",
      "frequency": 8,
      "files": ["src/commands/muse/mod.rs", "src/commands/web/mod.rs"],
      "suggestion": "Add use statement for missing module"
    },
    {
      "type": "test_failure",
      "pattern": "assertion_mismatch",
      "frequency": 5,
      "common_cause": "String comparison with trailing whitespace"
    }
  ]
}
```

## Collection Pipeline

```
┌──────────┐    ┌──────────┐    ┌──────────┐    ┌──────────┐
│   git    │    │  files   │    │ sessions │    │  errors  │
│  layer   │    │  layer   │    │  layer   │    │  layer   │
└────┬─────┘    └────┬─────┘    └────┬─────┘    └────┬─────┘
     │               │               │               │
     └───────┬───────┴───────┬───────┘               │
             │               │                       │
             ▼               ▼                       ▼
       ┌──────────────────────────────────────────────┐
       │          context.jsonl (raw observations)     │
       └──────────────────────┬────────────────────────┘
                              │
                              ▼
                    gido muse analyze
```

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:muse:analyze` | Analyze collected context |
| `/gido:muse:suggest` | Generate suggestions from patterns |
| `/gido:muse:inject-context` | Inject context into sessions |
| `/gido:muse:list` | List MUSE files |

## Tips

- **Regular Collection**: Run after each development session for fresh data
- **Parallel Mode**: Use `--parallel` for faster collection on large codebases
- **Selective Layers**: Use `--layer` to focus on specific data sources
- **Reset Sparingly**: Only use `--reset` when context is stale or corrupted
- **Pipeline**: Follow collection with `gido muse analyze` for pattern extraction

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "No git history" | Ensure you're in a git repository |
| "Session logs empty" | Session logging may not be enabled |
| "Collection timeout" | Use `--layer` to collect one layer at a time |
| "Permission denied" | Check read access to .gido/ directory |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Collection complete | Proceed to `gido muse analyze` |
| 1 | Layer not found | Use valid layer name: git, files, sessions, errors |
| 2 | No data collected | Check data sources exist |
| 3 | Write failed | Check .gido/ directory permissions |
