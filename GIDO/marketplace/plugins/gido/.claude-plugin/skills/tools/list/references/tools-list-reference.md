## Tool Categories

### 1. Analyzers

Code analysis and parsing tools:

```bash
gido tools list --category analyzer
```

**출력:**
```markdown
## 코드 분석기

| 도구 | 언어 | 상태 | 버전 | 용도 |
|------|----------|--------|---------|---------|
| tree-sitter | 다중 | ✅ 설치됨 | 0.20.0 | AST 파싱 |
| syn | Rust | ✅ 설치됨 | 2.0 | 네이티브 Rust AST |
| goblin | 바이너리 | ✅ 설치됨 | 0.7 | 바이너리 분석 |
| capstone | 바이너리 | ✅ 사용 가능 | 4.0 | 디스어셈블리 |
| Rizin | 바이너리 | ⚠️ 선택 사항 | 0.3 | 고급 바이너리 |

### 상세 (상세 모드)
- **tree-sitter**: Python, TS, JS, Go, Java, Rust 지원
- **syn**: 네이티브 Rust 파싱, 100% 정확
- **goblin**: ELF/PE/Mach-O 바이너리 파싱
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

> 📎 [Exit Codes](references/exit-codes.md)
