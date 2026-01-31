//! # GIDO Analyzers Module
//!
//! 언어별 최적 분석기를 제공하는 모듈
//! - Rust: syn (native AST, 100% 정확도)
//! - TypeScript/JavaScript: tree-sitter (95% 정확도)
//! - Python/Go/Java: tree-sitter (95% 정확도)
//! - Binary: goblin + capstone (ELF/PE/Mach-O, 70% 정확도)

pub mod traits;
pub mod rust_analyzer;
pub mod treesitter;
pub mod binary;
pub mod graph;
pub mod rizin;
pub mod trust5;
pub mod spec_trust5;

pub use traits::*;
pub use rust_analyzer::RustAnalyzer;
pub use treesitter::TreeSitterAnalyzer;
pub use binary::BinaryAnalyzer;
pub use graph::{GraphGenerator, GraphFormat, GraphType, PdfConverter, GraphvizConverter, ReportGenerator, SensitiveInfo, SensitiveType, BuildInfo};
pub use rizin::{RizinAnalyzer, RizinAnalysis, ControlFlowGraph, BasicBlock, XRef, RzFunction};
pub use trust5::{Trust5Analyzer, Trust5Analysis, Trust5Details};
pub use spec_trust5::SpecTrust5Analyzer;

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

/// 분석기 레지스트리
/// 확장자 기반으로 최적의 분석기를 선택
pub struct AnalyzerRegistry {
    analyzers: Vec<Arc<dyn LanguageAnalyzer>>,
    extension_map: HashMap<String, usize>,
}

impl AnalyzerRegistry {
    /// 기본 분석기들로 레지스트리 초기화
    pub fn new() -> Self {
        let mut registry = Self {
            analyzers: Vec::new(),
            extension_map: HashMap::new(),
        };

        // Rust 분석기 등록 (syn 기반 - 100% 정확도)
        registry.register(Arc::new(RustAnalyzer::new()));

        // Tree-sitter 기반 분석기 등록 (95% 정확도)
        if let Ok(analyzer) = TreeSitterAnalyzer::python() {
            registry.register(Arc::new(analyzer));
        }
        if let Ok(analyzer) = TreeSitterAnalyzer::typescript() {
            registry.register(Arc::new(analyzer));
        }
        if let Ok(analyzer) = TreeSitterAnalyzer::javascript() {
            registry.register(Arc::new(analyzer));
        }
        if let Ok(analyzer) = TreeSitterAnalyzer::go() {
            registry.register(Arc::new(analyzer));
        }
        if let Ok(analyzer) = TreeSitterAnalyzer::java() {
            registry.register(Arc::new(analyzer));
        }

        registry
    }

    /// 분석기 등록
    pub fn register(&mut self, analyzer: Arc<dyn LanguageAnalyzer>) {
        let idx = self.analyzers.len();
        for ext in analyzer.extensions() {
            self.extension_map.insert(ext.to_string(), idx);
        }
        self.analyzers.push(analyzer);
    }

    /// 파일 확장자에 맞는 분석기 선택
    pub fn get_analyzer(&self, path: &Path) -> Option<&Arc<dyn LanguageAnalyzer>> {
        let ext = path.extension()?.to_str()?;
        let idx = self.extension_map.get(ext)?;
        self.analyzers.get(*idx)
    }

    /// 지원하는 확장자 목록
    pub fn supported_extensions(&self) -> Vec<&str> {
        self.extension_map.keys().map(|s| s.as_str()).collect()
    }
}

impl Default for AnalyzerRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_registry_creation() {
        let registry = AnalyzerRegistry::new();
        let exts = registry.supported_extensions();
        assert!(exts.contains(&"rs"));
        assert!(exts.contains(&"py"));
        assert!(exts.contains(&"ts"));
        assert!(exts.contains(&"js"));
        assert!(exts.contains(&"go"));
        assert!(exts.contains(&"java"));
    }

    #[test]
    fn test_get_rust_analyzer() {
        let registry = AnalyzerRegistry::new();
        let path = Path::new("test.rs");
        let analyzer = registry.get_analyzer(path);
        assert!(analyzer.is_some());
        assert_eq!(analyzer.unwrap().language_name(), "Rust");
    }

    #[test]
    fn test_get_python_analyzer() {
        let registry = AnalyzerRegistry::new();
        let path = Path::new("test.py");
        let analyzer = registry.get_analyzer(path);
        assert!(analyzer.is_some());
        assert_eq!(analyzer.unwrap().language_name(), "Python");
    }

    #[test]
    fn test_get_typescript_analyzer() {
        let registry = AnalyzerRegistry::new();
        let path = Path::new("test.ts");
        let analyzer = registry.get_analyzer(path);
        assert!(analyzer.is_some());
        assert_eq!(analyzer.unwrap().language_name(), "TypeScript");
    }

    #[test]
    fn test_get_go_analyzer() {
        let registry = AnalyzerRegistry::new();
        let path = Path::new("test.go");
        let analyzer = registry.get_analyzer(path);
        assert!(analyzer.is_some());
        assert_eq!(analyzer.unwrap().language_name(), "Go");
    }

    #[test]
    fn test_get_java_analyzer() {
        let registry = AnalyzerRegistry::new();
        let path = Path::new("Test.java");
        let analyzer = registry.get_analyzer(path);
        assert!(analyzer.is_some());
        assert_eq!(analyzer.unwrap().language_name(), "Java");
    }
}
