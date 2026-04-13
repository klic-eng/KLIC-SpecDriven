//! Code Indexer — scans Rust source files for pub items.
//!
//! Creates Code nodes and Implements/RelatedTo edges without requiring syn.

use std::path::{Path, PathBuf};

use crate::muse::copula::types::{Confidence, CopulaEdge, CopulaNode, EdgeType, NodeType};
use crate::muse::copula::uri::CopulaUriBuilder;
use super::classify_domain;

/// A parsed public item from a Rust source file.
struct CodeItem {
    name: String,
    kind: &'static str, // "fn", "struct", "trait", "mod", "enum", "impl"
    summary: String,
}

pub struct CodeIndexer;

impl CodeIndexer {
    /// Scan source directory for public Rust items.
    ///
    /// Returns (nodes, edges).
    pub fn index(project_root: &Path) -> Result<(Vec<CopulaNode>, Vec<CopulaEdge>), String> {
        let src_dir = project_root.join("src");
        if !src_dir.exists() {
            return Ok((vec![], vec![]));
        }

        let mut nodes = Vec::new();
        let mut edges = Vec::new();
        let now = chrono::Utc::now().to_rfc3339();
        let mut edge_counter = 0u64;

        // Collect all .rs files
        let files = Self::collect_rs_files(&src_dir);

        for file_path in files {
            let rel = file_path
                .strip_prefix(project_root)
                .unwrap_or(&file_path)
                .to_string_lossy()
                .to_string();

            let content = match std::fs::read_to_string(&file_path) {
                Ok(c) => c,
                Err(_) => continue,
            };

            let items = Self::parse_pub_items(&content);
            if items.is_empty() {
                continue;
            }

            // Create nodes (dedup by name+kind within same file — handles impl blocks)
            let mut seen_names: std::collections::HashSet<(String, &str)> = std::collections::HashSet::new();
            let mut prev_id: Option<String> = None;
            for item in &items {
                let dedup_key = (item.name.clone(), item.kind);
                if !seen_names.insert(dedup_key) {
                    continue; // skip duplicate (e.g., same fn name in multiple impl blocks)
                }

                let id = CopulaUriBuilder::node_uri(&NodeType::Code, &format!("{}::{}", rel.replace('\\', "/"), item.name));
                let node = CopulaNode {
                    id: id.clone(),
                    label: format!("{} {}", item.kind, item.name),
                    node_type: NodeType::Code,
                    confidence: Confidence::Extracted,
                    confidence_score: 1.0,
                    source: rel.clone(),
                    domain: classify_domain(&rel, &item.name),
                    community: None,
                    tier: None,
                    summary: format!("pub {} {} in {}", item.kind, item.name, rel),
                    fingerprint: None,
                    created_at: now.clone(),
                    updated_at: now.clone(),
                };

                // Chain consecutive items in the same file with RelatedTo
                if let Some(prev) = prev_id.as_ref() {
                    edge_counter += 1;
                    edges.push(CopulaEdge {
                        id: format!("edge-code-{}", edge_counter),
                        source: prev.clone(),
                        target: id.clone(),
                        edge_type: EdgeType::RelatedTo,
                        confidence: Confidence::Inferred,
                        confidence_score: 0.4,
                        evidence: Some(format!("Same file: {}", rel)),
                        created_at: now.clone(),
                    });
                }

                prev_id = Some(id);
                nodes.push(node);
            }
        }

        Ok((nodes, edges))
    }

    /// Create Implements edges from code nodes to spec nodes by keyword matching.
    ///
    /// Each code node is linked to at most `MAX_SPECS_PER_CODE` specs to prevent
    /// explosion from short generic spec names.
    const MAX_SPECS_PER_CODE: usize = 3;

    pub fn link_to_specs(
        code_nodes: &[CopulaNode],
        spec_nodes: &[CopulaNode],
        edges: &mut Vec<CopulaEdge>,
    ) {
        let now = chrono::Utc::now().to_rfc3339();

        for code_node in code_nodes {
            let name_lower = code_node.label.to_lowercase();
            let source_lower = code_node.source.to_lowercase();
            let mut match_count = 0;

            for spec in spec_nodes {
                if match_count >= Self::MAX_SPECS_PER_CODE {
                    break;
                }
                // Check if code source file matches spec's source path
                let spec_source = spec.source.to_lowercase();
                if !spec_source.contains("specs/") {
                    continue;
                }
                // Extract spec name from source: .gido/specs/{spec_name}/requirements.md
                let spec_name = spec_source
                    .trim_start_matches(".gido/specs/")
                    .trim_end_matches("/requirements.md")
                    .trim_end_matches("/requirements.md");

                // Match by: code file in spec directory, or code name contains spec name
                if source_lower.contains(&spec_name.replace('-', "_"))
                    || source_lower.contains(&spec_name)
                    || name_lower.contains(&spec_name.replace('-', "_"))
                    || name_lower.contains(&spec_name)
                {
                    // Verify it's a meaningful match (at least 3 chars of spec name)
                    if spec_name.len() >= 3 {
                        let edge_id = format!("edge-impl-{}-{}", code_node.id, spec.id);
                        edges.push(CopulaEdge {
                            id: edge_id,
                            source: code_node.id.clone(),
                            target: spec.id.clone(),
                            edge_type: EdgeType::Implements,
                            confidence: Confidence::Inferred,
                            confidence_score: 0.6,
                            evidence: Some(format!(
                                "Code '{}' may implement spec '{}'",
                                code_node.label,
                                spec.id.split('/').last().unwrap_or("?"),
                            )),
                            created_at: now.clone(),
                        });
                        match_count += 1;
                    }
                }
            }
        }
    }

    /// Collect all .rs files recursively.
    fn collect_rs_files(dir: &Path) -> Vec<PathBuf> {
        let mut files = Vec::new();
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    files.extend(Self::collect_rs_files(&path));
                } else if path.extension().map(|e| e == "rs") == Some(true) {
                    // Skip generated files and test files
                    let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                    if !name.contains("generated") && !name.starts_with("test_") && name != "tests.rs" {
                        files.push(path);
                    }
                }
            }
        }
        files.sort();
        files
    }

    /// Parse public items from Rust source content.
    fn parse_pub_items(content: &str) -> Vec<CodeItem> {
        let mut items = Vec::new();

        for line in content.lines() {
            let trimmed = line.trim();

            // Skip doc comments and attributes
            if trimmed.starts_with("///") || trimmed.starts_with("//!") || trimmed.starts_with('#') {
                continue;
            }

            // Parse pub items: pub fn, pub struct, pub trait, pub mod, pub enum, pub type
            let kind = if trimmed.starts_with("pub async fn") {
                Some("fn")
            } else if trimmed.starts_with("pub fn ") {
                Some("fn")
            } else if trimmed.starts_with("pub struct ") {
                Some("struct")
            } else if trimmed.starts_with("pub trait ") {
                Some("trait")
            } else if trimmed.starts_with("pub mod ") {
                Some("mod")
            } else if trimmed.starts_with("pub enum ") {
                Some("enum")
            } else if trimmed.starts_with("pub type ") {
                Some("type")
            } else if trimmed.starts_with("pub const ") || trimmed.starts_with("pub static ") {
                Some("const")
            } else {
                None
            };

            if let Some(kind) = kind {
                if let Some(name) = Self::extract_item_name(trimmed) {
                    // Skip generic noise for structs/traits/enums
                    let clean_name = name.split('<').next().unwrap_or(&name);
                    let summary = format!("{} {}", kind, clean_name);
                    items.push(CodeItem {
                        name: clean_name.to_string(),
                        kind,
                        summary,
                    });
                }
            }
        }

        items
    }

    /// Extract item name from a pub declaration line.
    fn extract_item_name(line: &str) -> Option<String> {
        // Must start with "pub"
        if !line.starts_with("pub ") && !line.starts_with("pub(") {
            return None;
        }
        // Remove "pub " prefix and any visibility modifier
        let rest = line.strip_prefix("pub ").unwrap_or(line);
        let rest = rest.strip_prefix("(").unwrap_or(rest); // pub(crate) etc
        let rest = rest.strip_prefix("super)").unwrap_or(rest);

        // Skip to the keyword
        for kw in &["async fn ", "fn ", "struct ", "trait ", "mod ", "enum ", "type ", "const ", "static "] {
            if let Some(after) = rest.strip_prefix(kw) {
                // Take the identifier (may be followed by <, (, :, =)
                let name: String = after.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
                if !name.is_empty() {
                    return Some(name);
                }
            }
        }
        None
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_pub_items() {
        let content = r#"
//! Module doc

/// Item doc
pub fn hello_world() -> String { "hello".to_string() }

pub async fn fetch_data() -> Result<Vec<u8>> { todo!() }

pub struct AppConfig {
    name: String,
}

pub trait Processor {
    fn process(&self, input: &str) -> String;
}

mod internal { }

pub enum Status { Active, Inactive }

fn private_fn() {}
"#;
        let items = CodeIndexer::parse_pub_items(content);
        assert_eq!(items.len(), 5); // hello_world, fetch_data, AppConfig, Processor, Status
        assert_eq!(items[0].name, "hello_world");
        assert_eq!(items[0].kind, "fn");
        assert_eq!(items[1].name, "fetch_data");
        assert_eq!(items[1].kind, "fn");
        assert_eq!(items[2].name, "AppConfig");
        assert_eq!(items[2].kind, "struct");
        assert_eq!(items[3].name, "Processor");
        assert_eq!(items[3].kind, "trait");
        assert_eq!(items[4].name, "Status");
        assert_eq!(items[4].kind, "enum");
    }

    #[test]
    fn test_node_labels_include_kind() {
        let dir = tempfile::TempDir::new().unwrap();
        let src = dir.path().join("src");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(src.join("lib.rs"), "pub fn hello() {}\npub struct Foo {}\n").unwrap();

        let (nodes, _) = CodeIndexer::index(dir.path()).unwrap();
        assert_eq!(nodes.len(), 2);
        assert_eq!(nodes[0].label, "fn hello");
        assert!(nodes[0].summary.contains("pub fn hello"));
        assert_eq!(nodes[1].label, "struct Foo");
    }

    #[test]
    fn test_extract_item_name() {
        assert_eq!(CodeIndexer::extract_item_name("pub fn foo() -> bool"), Some("foo".to_string()));
        assert_eq!(CodeIndexer::extract_item_name("pub async fn bar()"), Some("bar".to_string()));
        assert_eq!(CodeIndexer::extract_item_name("pub struct Baz<T>"), Some("Baz".to_string()));
        assert_eq!(CodeIndexer::extract_item_name("pub trait Display"), Some("Display".to_string()));
        assert_eq!(CodeIndexer::extract_item_name("fn private()"), None);
    }

    #[test]
    fn test_collect_rs_files() {
        let dir = tempfile::TempDir::new().unwrap();
        let sub = dir.path().join("sub");
        std::fs::create_dir_all(&sub).unwrap();
        std::fs::write(sub.join("mod.rs"), "").unwrap();
        std::fs::write(sub.join("test_skip.rs"), "").unwrap();
        std::fs::write(dir.path().join("lib.rs"), "").unwrap();

        let files = CodeIndexer::collect_rs_files(dir.path());
        assert_eq!(files.len(), 2); // mod.rs + lib.rs (test_skip.rs skipped)
    }

    #[test]
    fn test_index_nonexistent() {
        let dir = tempfile::TempDir::new().unwrap();
        let (nodes, edges) = CodeIndexer::index(dir.path()).unwrap();
        assert!(nodes.is_empty());
        assert!(edges.is_empty());
    }
}
