---
name: gido:tools:list
description: Use when listing available GIDO tools and analyzers
cli_command: gido tools list [options]
category: tools
arguments:
  - name: --category
    description: Filter by category (analyzer, builder, test, export)
    required: false
    type: string
  - name: --verbose
    description: Show detailed tool information
    required: false
    type: boolean
examples:
  - command: gido tools list
    description: List all available tools
  - command: gido tools list --category analyzer
    description: List code analysis tools
related:
  - gido:util:list
  - gido:help
workflows:
  - name: "Tools Discovery Workflow"
    steps:
      - gido:tools:list
      - Review tool capabilities
      - Use tool in workflow
---

# /gido:tools:list - Available Tools

## Overview

List all available GIDO tools including analyzers, builders, test runners, and exporters. Shows tool status, capabilities, and version information.

**Core principle**: Know your tools. Understanding available capabilities enables better workflow design.

## When to Use

**Use when:**
- Discovering available tools
- Checking tool installation status
- Understanding tool capabilities
- Planning workflows
- Troubleshooting tool issues

**Don't use when:**
- Running specific tool (use tool directly instead)
- Listing specs (use `gido util list specs` instead)

## CLI Command

```bash
gido tools list [options]
```

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--category` | string | Filter: analyzer, builder, test, export | All |
| `--verbose` | flag | Detailed tool information | false |
| `--format` | string | Output: text, json, markdown | text |

## Tool Categories

### 1. Analyzers

Code analysis and parsing tools:

```bash
gido tools list --category analyzer
```

**Output:**
```markdown
## Code Analyzers

| Tool | Language | Status | Version | Purpose |
|------|----------|--------|---------|---------|
| tree-sitter | Multi | ✅ Installed | 0.20.0 | AST parsing |
| syn | Rust | ✅ Installed | 2.0 | Native Rust AST |
| goblin | Binary | ✅ Installed | 0.7 | Binary analysis |
| capstone | Binary | ✅ Available | 4.0 | Disassembly |
| Rizin | Binary | ⚠️ Optional | 0.3 | Advanced binary |

### Details (Verbose)
- **tree-sitter**: Supports Python, TS, JS, Go, Java, Rust
- **syn**: Native Rust parsing, 100% accurate
- **goblin**: ELF/PE/Mach-O binary parsing
```

### 2. Builders

Build and compilation tools:

```bash
gido tools list --category builder
```

**Output:**
```markdown
## Build Tools

| Tool | Language | Status | Purpose |
|------|----------|--------|---------|
| cargo | Rust | ✅ Available | Rust build tool |
| npm | Node | ✅ Available | Node.js build |
| pytest | Python | ✅ Available | Python test runner |
| wasm-pack | Rust | ✅ Available | WebAssembly build |
```

### 3. Test Tools

Testing and verification tools:

```bash
gido tools list --category test
```

**Output:**
```markdown
## Test Tools

| Tool | Language | Status | Purpose |
|------|----------|--------|---------|
| cargo-test | Rust | ✅ Available | Rust tests |
| pytest | Python | ✅ Available | Python tests |
| jest | JS/TS | ✅ Available | JS/TS tests |
| playwright | E2E | ✅ Available | E2E tests |
```

### 4. Exporters

Documentation and export tools:

```bash
gido tools list --category export
```

**Output:**
```markdown
## Export Tools

| Tool | Format | Status | Purpose |
|------|--------|--------|---------|
| pandoc | All | ✅ Available | Document conversion |
| wkhtmltopdf | HTML/PDF | ⚠️ Optional | PDF generation |
| chromium | HTML/PDF | ✅ Available | Headless PDF |
```

## Detailed Information

### Verbose Mode

```bash
gido tools list --verbose
```

**Output:**
```markdown
## GIDO Tools - Detailed

### tree-sitter (Analyzer)
- **Version**: 0.20.0
- **Status**: ✅ Installed
- **Languages**: Python, TypeScript, JavaScript, Go, Java, Rust, C, C++
- **Accuracy**: 95%
- **Use Cases**: AST parsing, code analysis, syntax highlighting
- **Location**: /usr/lib/tree-sitter/

### syn (Analyzer)
- **Version**: 2.0.0
- **Status**: ✅ Installed (Rust native)
- **Languages**: Rust
- **Accuracy**: 100%
- **Use Cases**: Native Rust AST, proc-macro parsing
- **Crate**: syn (Rust dependency)

### goblin (Analyzer)
- **Version**: 0.7.0
- **Status**: ✅ Installed
- **Formats**: ELF, PE, Mach-O
- **Use Cases**: Binary parsing, reverse engineering
- **Crate**: goblin (Rust dependency)
```

## Tool Status

| Status | Icon | Description |
|--------|------|-------------|
| Installed | ✅ | Tool available and ready |
| Available | 📦 | Can be installed on demand |
| Optional | ⚠️ | Optional enhancement |
| Missing | ❌ | Not available |

## Usage Examples

### List All Tools

```bash
gido tools list
```

Shows all tools by category.

### Find Analyzer

```bash
gido tools list --category analyzer
```

Shows code analysis tools.

### Check Installation

```bash
gido tools list --verbose | grep Rust
```

Shows all Rust-related tools.

### JSON Export

```bash
gido tools list --format json
```

Machine-readable for automation.

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:util:list` | List project resources |
| `/gido:help` | Command help |
| `/gido:analyze:reverse` | Uses analyzers |

## Tips

- **Check Before Use**: Verify tool availability before workflows
- **Verbose for Details**: Use `--verbose` for tool information
- **Category Filter**: Focus on specific tool types
- **Status Check**: Ensure critical tools are installed
- **Export List**: Use `--format json` for automation

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Tool not found" | Install tool or check availability |
| "Version mismatch" | Update tool to required version |
| "Missing optional tool" | Tool is not required |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Tools listed | Review output |
| 1 | Invalid category | Use valid category |
| 2 | Tool check failed | Install missing tools |

## Tool Requirements

### Minimum Required Tools

For basic GIDO functionality:
- tree-sitter (analyzer)
- syn (Rust analyzer)
- cargo (Rust build)

### Optional Tools

Enhanced functionality:
- Rizin (advanced binary analysis)
- pandoc (all export formats)
- wkhtmltopdf (PDF export)

## Tool Integration

Tools are integrated into GIDO workflows:

```bash
# Code analysis uses tree-sitter
gido analyze reverse src/  # Uses tree-sitter

# Rust analysis uses syn
gido analyze reverse src/  # Uses syn for Rust

# Binary analysis uses goblin
gido analyze reverse binary  # Uses goblin
```
