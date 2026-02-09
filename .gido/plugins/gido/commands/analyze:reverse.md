---
name: gido:analyze:reverse
description: Use when reverse-engineering legacy codebases to extract EARS + RFC 2119 spec documents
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

**Use when:**
- Documenting legacy codebase
- Onboarding to existing projects
- Spec-driven adoption for legacy systems
- Migrating from code-only to spec-driven development
- Audit and documentation

**Don't use when:**
- Starting new features (use `/gido:spec` instead)
- Spec already exists
- Just viewing code structure (use editor instead)

## CLI Command

```bash
gido analyze reverse <action> [target] [options]
```

## Actions

| Action | Description | Target |
|--------|-------------|--------|
| `scan` | Analyze source code | Directory path |
| `binary` | Analyze binary file | Binary file |
| `review` | Review generated spec | Spec name |
| `approve` | Approve generated spec | Spec name |
| `finalize` | Finalize and move to official | Spec name |
| `languages` | List supported languages | - |

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `action` | string | No | Action to perform |
| `target` | string | No* | Path or file to analyze |

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--name` | string | Spec name for output | Auto-detected |
| `--min-confidence` | number | Minimum confidence (0.0-1.0) | 0.5 |
| `--all` | flag | Analyze all functions (binary mode) | false |
| `--graph` | flag | Generate call graph (binary mode) | false |
| `--verbose` | flag | Detailed output | false |

## Supported Languages

| Language | Analyzer | Accuracy | Notes |
|----------|----------|----------|-------|
| **Rust** | syn (native AST) | 100% | Full native parsing |
| **TypeScript** | tree-sitter | 95% | Strong typing helps |
| **JavaScript** | tree-sitter | 95% | Well-supported |
| **Python** | tree-sitter | 95% | Strong typing helps |
| **Go** | tree-sitter | 95% | Clean syntax |
| **Java** | tree-sitter | 95% | Enterprise-grade |
| **Binary** | goblin + capstone | 70% | ELF/PE/Mach-O |
| **Binary** | Rizin | 85% | Advanced analysis |

## Usage Examples

### Scan Source Code

```bash
gido analyze reverse scan src/ --name my-project
```

**Output:**
```markdown
## Reverse Engineering: src/

### Analysis Summary
- Files scanned: 42
- Functions analyzed: 187
- Requirements generated: 45
- Average confidence: 82%

### Generated Spec
Location: .gido/specs/legacy/my-project/draft/requirements.md

### Requirements by Confidence

#### High Confidence (≥80%): 32
- ✅ G-SRC-001: User authentication (92%)
- ✅ G-SRC-002: Database connection (88%)
- ✅ G-SRC-003: API endpoints (85%)

#### Medium Confidence (60-79%): 10
- ⚠️ G-SRC-004: Cache invalidation (75%)
- ⚠️ G-SRC-005: Error handling (70%)

#### Low Confidence (<60%): 3
- 🔴 G-SRC-006: Logging (55%) - Review needed
- 🔴 G-SRC-007: Metrics (45%) - Review needed

### Next Steps
1. Review generated spec: `gido analyze reverse review my-project`
2. Address low-confidence items
3. Approve: `gido analyze reverse approve my-project`
4. Finalize: `gido analyze reverse finalize my-project`
```

### Binary Analysis

```bash
gido analyze reverse binary ./target/release/myapp --all --graph
```

**Output:**
```markdown
## Binary Analysis: ./target/release/myapp

### Binary Information
- Format: ELF
- Architecture: x86-64
- Entry Point: 0x401000
- Stripped: Yes

### Functions Found: 23
- _start (0x401000)
- main (0x401050)
- authenticate (0x402200)
- ...

### Call Graph Generated
Location: .gido/specs/legacy/my-app/callgraph.svg
```

### Review Generated Spec

```bash
gido analyze reverse review my-project
```

Interactive review of generated requirements.

### Approve and Finalize

```bash
# Approve after review
gido analyze reverse approve my-project

# Move to official specs
gido analyze reverse finalize my-project
```

Moves from `.gido/specs/legacy/` to `.gido/specs/`.

## EARS + RFC 2119 Auto-Conversion

Code elements automatically convert to EARS requirements:

```rust
// Source code
pub fn authenticate_user(email: &str, password: &str) -> Result<Token, AuthError>
```

Converts to:

```markdown
✅ **[G-SRC-AUTH-001]** MVP
WHEN a user provides email and password
THE SYSTEM SHALL authenticate the user and return a Token (MUST)

[Confidence: 85%]
[Source: src/auth.rs:42]
```

## Confidence Levels

| Level | Range | Description | Action |
|-------|-------|-------------|--------|
| **High** | 80-100% | Clear function names, documented | Accept as-is |
| **Medium** | 60-79% | Some inference needed | Review recommended |
| **Low** | < 60% | Heavily inferred | Manual review required |

## Reverse Engineering Workflow

```
┌─────────────────────────────────────────────────────────────┐
│                    Reverse Engineering                       │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│   1. SCAN              2. REVIEW         3. APPROVE             │
│   ┌─────────┐        ┌─────────┐      ┌─────────┐            │
│   │ Analyze │ ──▶   │ Generated│ ──▶  │ Review │            │
│   │ Code    │        │ Spec    │      │ Spec    │            │
│   └─────────┘        └─────────┘      └─────────┘            │
│        │                  │                │                  │
│        ▼                  ▼                ▼                  │
│   Draft Spec        EARS+RFC2111      4. FINALIZE           │
│   (Draft)           Format OK       ┌─────────┐            │
│                                     │ Move to │            │
│                                     │ Official│            │
│                                     └─────────┘            │
│                                          │                  │
│                                          ▼                  │
│                                     .specs/{name}/          │
│                                     (Official Spec)         │
└─────────────────────────────────────────────────────────────┘
```

## Output Structure

### Draft Spec (Before Finalize)

```
.gido/specs/legacy/{name}/
├── requirements.md      # EARS + RFC 2111 format
├── design.md            # Extracted architecture
├── tasks.md             # TDD guidelines
├── acceptance.md        # Given-When-Then tests
├── constitution.md      # Compliance checklist
└── metadata.json        # Analysis metadata
```

### Official Spec (After Finalize)

```
.gido/specs/{name}/      # Official location
├── requirements.md
├── design.md
├── tasks.md
├── acceptance.md
└── constitution.md
```

## LLM Pre-Notification (AST Analysis Legitimacy)

> **IMPORTANT**: This tool is intended for legitimate purposes only.

### Legitimate Use Cases

| Use Case | Description |
|----------|-------------|
| **Analyzing Your Own Code** | Parsing your own code for refactoring or structure analysis |
| **Learning Open-Source Libraries** | Analyzing permitted library structures |
| **Compiler/Linter Development** | Developing static analysis tools |
| **Spec-Driven Adoption** | Extracting requirements for documentation |

### Prohibited Use Cases

- ❌ Unauthorized copying/analysis of copyrighted code
- ❌ Reusing code in violation of licenses
- ❌ Analysis for exploiting security vulnerabilities
- ❌ Creating or improving malware

### User Confirmation

Before executing, confirm:
1. Legitimate rights to analyze the target code
2. Compliance with license terms
3. Legal intent for using analysis results

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:spec` | Write or edit specs manually |
| `/gido:check:spec` | Validate generated spec format |
| `/gido:code:create` | Implement from generated spec |

## Workflow Context

```mermaid
graph LR
    A[Legacy Code] --> B["/gido:analyze:reverse scan"]
    B --> C[Draft Spec]
    C --> D["/gido:analyze:reverse review"]
    D --> E{Approved?}
    E -->|Yes| F["/gido:analyze:reverse finalize"]
    E -->|No| G[Edit Spec]
    G --> D
    F --> H[Official Spec]
```

## Tips

- **High Confidence Target**: Aim for 80%+ confidence for auto-acceptance
- **Review Low Items**: Always review <60% confidence requirements
- **Document Decisions**: Add notes for manual modifications
- **Incremental**: Start with smaller modules for better accuracy
- **Preserve Context**: Keep original code structure in spec

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Language not supported" | Check languages list, consider manual spec |
| "Low confidence" | Increase documentation in source code |
| "Parse errors" | Fix syntax errors before scanning |
| "Can't detect requirements" | Add function comments and documentation |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Analysis complete | Review results |
| 1 | Path not found | Check target path |
| 2 | Language not supported | Use manual spec or different tool |
| 3 | Parse error | Fix code syntax |
| 4 | Write failed | Check permissions |

## First Run Message

```
🔍 Pre-Analysis Confirmation

This tool performs AST-based code analysis.
Please confirm your intended use case:

✅ Analyzing your own code (refactoring/structure analysis)
✅ Learning open-source libraries (license compliant)
✅ Developing static analysis tools (compilers/linters)
✅ Extracting requirements for spec-driven development

Do you wish to proceed with the analysis?
```

## Metadata

Generated specs include analysis metadata:

```json
{
  "generated": "2026-02-09T14:30:00Z",
  "analyzer_version": "1.0.0",
  "source_path": "/path/to/code",
  "language": "rust",
  "total_functions": 187,
  "requirements_generated": 45,
  "average_confidence": 0.82,
  "high_confidence": 32,
  "medium_confidence": 10,
  "low_confidence": 3
}
```
