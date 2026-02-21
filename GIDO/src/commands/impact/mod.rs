//! Impact Analysis - 스펙/코드 변경 영향 범위 분석
//!
//! 스펙 또는 코드 변경 시 영향받는 파일/함수/테스트를 분석합니다.

use colored::Colorize;

pub mod file;
pub mod graph;
pub mod helpers;
pub mod spec;
pub mod symbol;
pub mod types;

pub use types::ImpactAction;

use file::handle_file_impact;
use graph::handle_dependency_graph;
use spec::handle_spec_impact;
use symbol::handle_symbol_impact;

/// Impact 명령어 핸들러
pub fn handle_impact(action: ImpactAction) -> Result<(), String> {
    eprintln!(
        "\n{}",
        "💡 TIP: For AI-powered impact analysis, use Skill instead:".yellow()
    );
    eprintln!("     {}\n", "/gido:analyze:impact".cyan());

    match action {
        ImpactAction::Spec {
            name,
            simulate,
            compare,
            no_diff,
            verbose,
        } => handle_spec_impact(&name, simulate, &compare, no_diff, verbose),
        ImpactAction::File {
            path,
            reverse,
            verbose,
        } => handle_file_impact(&path, reverse, verbose),
        ImpactAction::Symbol {
            name,
            path,
            verbose,
        } => handle_symbol_impact(&name, &path, verbose),
        ImpactAction::Graph {
            path,
            format,
            output,
        } => handle_dependency_graph(&path, &format, output.as_deref()),
    }
}

#[cfg(test)]
mod tests {
    use super::graph::extract_imports;
    use super::helpers::normalize_path;
    use super::spec::{extract_spec_keywords, is_common_word};

    #[test]
    fn test_extract_spec_keywords() {
        let content = r#"
## Requirements
1. THE SYSTEM SHALL authenticate users
2. THE SYSTEM MUST `validate_token`
3. When UserLogin occurs
"#;
        let keywords = extract_spec_keywords(content);
        assert!(keywords.contains(&"authenticate".to_string()));
        assert!(keywords.contains(&"validate_token".to_string()));
    }

    #[test]
    fn test_is_common_word() {
        assert!(is_common_word("the"));
        assert!(is_common_word("return"));
        assert!(!is_common_word("authenticate"));
    }

    #[test]
    fn test_extract_imports() {
        let rust_code = r#"
use crate::utils::helper;
use super::parent;
mod child;
"#;
        let imports = extract_imports(rust_code, "test.rs");
        assert!(imports.len() >= 2);
    }

    #[test]
    fn test_normalize_path() {
        assert_eq!(normalize_path("src\\utils\\mod.rs"), "src/utils/mod.rs");
    }
}
