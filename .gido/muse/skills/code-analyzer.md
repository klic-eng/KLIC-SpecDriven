# SKILL: Code Analyzer Trait

## Domain
GIDO Code Analysis - Multi-Language Parser Support

## When to Use
Adding new language analyzers (Python, TypeScript, Go, Java, etc.)

## Pattern

### 1. Analyzer Trait

```rust
pub trait Analyzer: Send + Sync {
    fn analyze(&self, code: &str, path: &Path) -> Result<AnalysisReport, AnalyzerError>;
    fn language(&self) -> &str;
    fn extract_dependencies(&self, code: &str, path: &Path) -> Vec<Dependency>;
}
```

### 2. Tree-sitter Integration

```rust
use tree_sitter::Parser;

pub struct TreeSitterAnalyzer {
    language: Language,
}

impl Analyzer for TreeSitterAnalyzer {
    fn analyze(&self, code: &str, path: &Path) -> Result<AnalysisReport, AnalyzerError> {
        let mut parser = Parser::new();
        let tree = parser.parse(code, self.language)?;
        // Tree traversal
    }
}
```

### 3. Specific Implementations

- `treesitter.rs` - Generic tree-sitter wrapper (1 occurrence)
- `rust_analyzer.rs` - Rust with syn crate (2 occurrences)
- `rust5.rs` - Rust 2024 edition (2 occurrences)
- `spec_trust5.rs` - GIDO spec format (2 occurrences)
- `binary.rs` - ELF/PE/Mach-O (8 occurrences)
- `graph.rs` - Dependency graph analysis (5 occurrences)

## Confidence
88% (11 analyzer implementations)

## Validation
- Consistent trait usage
- Error handling with AnalyzerError
- Language identification
