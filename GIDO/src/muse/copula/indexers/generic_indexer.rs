//! Generic Source Indexer — indexes custom source directories from copula.toml
//!
//! Supports multiple languages: Rust, TypeScript, JavaScript, Markdown, Python.

use std::path::{Path, PathBuf};

use crate::muse::copula::config::{ResolvedSource, SourceLanguage};
use crate::muse::copula::indexers::classify_domain;
use crate::muse::copula::types::{Confidence, CopulaEdge, CopulaNode, EdgeType, NodeType};
use crate::muse::copula::uri::CopulaUriBuilder;

pub struct GenericSourceIndexer;

impl GenericSourceIndexer {
    /// Index all custom sources from copula.toml.
    ///
    /// Returns (nodes, edges).
    pub fn index(sources: &[ResolvedSource]) -> Result<(Vec<CopulaNode>, Vec<CopulaEdge>), String> {
        let mut all_nodes = Vec::new();
        let mut all_edges = Vec::new();

        for source in sources {
            let files = source.collect_files();
            let (nodes, edges) = Self::index_files(&files, source)?;
            all_nodes.extend(nodes);
            all_edges.extend(edges);
        }

        Ok((all_nodes, all_edges))
    }

    fn index_files(
        files: &[PathBuf],
        source: &ResolvedSource,
    ) -> Result<(Vec<CopulaNode>, Vec<CopulaEdge>), String> {
        let mut nodes = Vec::new();
        let mut edges = Vec::new();
        let now = chrono::Utc::now().to_rfc3339();
        let mut edge_counter = 0u64;
        let project_root = crate::gido_paths::project_root();

        for file_path in files {
            if !is_real_file(file_path) {
                continue;
            }
            let content = match std::fs::read_to_string(file_path) {
                Ok(c) => c,
                Err(_) => continue,
            };

            let rel = file_path
                .strip_prefix(&project_root)
                .unwrap_or(file_path)
                .to_string_lossy()
                .to_string();

            let items = match source.language {
                SourceLanguage::Rust => Self::parse_rust(&content),
                SourceLanguage::Typescript | SourceLanguage::Javascript => {
                    Self::parse_typescript(&content)
                }
                SourceLanguage::Markdown => Self::parse_markdown(&content),
                SourceLanguage::Python => Self::parse_python(&content),
                SourceLanguage::Generic => Self::parse_generic(file_path, &content),
            };

            if items.is_empty() {
                continue;
            }

            let node_type = match source.language {
                SourceLanguage::Markdown => NodeType::Decision,
                _ => NodeType::Code,
            };

            let mut prev_id: Option<String> = None;
            for item in &items {
                let id = CopulaUriBuilder::node_uri(
                    &node_type,
                    &format!("{}::{}", rel.replace('\\', "/"), item.name),
                );
                let node = CopulaNode {
                    id: id.clone(),
                    label: format!("{} {}", item.kind, item.name),
                    node_type: node_type.clone(),
                    confidence: Confidence::Extracted,
                    confidence_score: item.confidence,
                    source: rel.clone(),
                    domain: classify_domain(&rel, &item.name),
                    community: None,
                    tier: None,
                    summary: item.summary.clone(),
                    fingerprint: None,
                    created_at: now.clone(),
                    updated_at: now.clone(),
                };

                // Chain consecutive items in the same file
                if let Some(prev) = prev_id.as_ref() {
                    edge_counter += 1;
                    edges.push(CopulaEdge {
                        id: format!("edge-generic-{}", edge_counter),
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

    // -- Language-specific parsers ---------------------------------------------

    fn parse_rust(content: &str) -> Vec<ParsedItem> {
        let mut items = Vec::new();
        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with("///") || trimmed.starts_with("//!") || trimmed.starts_with('#')
            {
                continue;
            }
            let kind = if trimmed.starts_with("pub async fn") || trimmed.starts_with("pub fn ") {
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
                if let Some(name) = Self::extract_ident_after(trimmed, kind) {
                    items.push(ParsedItem {
                        name: name.split('<').next().unwrap_or(&name).to_string(),
                        kind: kind.to_string(),
                        summary: format!("pub {} {}", kind, name),
                        confidence: 1.0,
                    });
                }
            }
        }
        items
    }

    fn parse_typescript(content: &str) -> Vec<ParsedItem> {
        let mut items = Vec::new();
        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with("//") || trimmed.starts_with('*') || trimmed.starts_with("/*") {
                continue;
            }
            // export function, export const, export class, export interface, export type, export default
            let kind = if trimmed.starts_with("export async function ")
                || trimmed.starts_with("export function ")
            {
                Some("function")
            } else if trimmed.starts_with("export const ") || trimmed.starts_with("export const(") {
                Some("const")
            } else if trimmed.starts_with("export class ") {
                Some("class")
            } else if trimmed.starts_with("export interface ") {
                Some("interface")
            } else if trimmed.starts_with("export type ") {
                Some("type")
            } else if trimmed.starts_with("export enum ") {
                Some("enum")
            } else {
                None
            };
            if let Some(kind) = kind {
                if let Some(name) = Self::extract_ident_after(trimmed, kind) {
                    let clean = name.split('<').next().unwrap_or(&name).to_string();
                    items.push(ParsedItem {
                        name: clean,
                        kind: kind.to_string(),
                        summary: format!("export {} {}", kind, name),
                        confidence: 1.0,
                    });
                }
            }
        }
        items
    }

    fn parse_markdown(content: &str) -> Vec<ParsedItem> {
        let mut items = Vec::new();
        let title = Self::extract_md_title(content);
        let summary = Self::extract_md_summary(content);

        if let Some(title) = title {
            items.push(ParsedItem {
                name: title.clone(),
                kind: "document".to_string(),
                summary,
                confidence: 0.8,
            });
        }
        items
    }

    fn parse_python(content: &str) -> Vec<ParsedItem> {
        let mut items = Vec::new();
        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with('#') || trimmed.starts_with("\"\"\"") {
                continue;
            }
            let kind = if trimmed.starts_with("def ") {
                Some("def")
            } else if trimmed.starts_with("class ") {
                Some("class")
            } else if trimmed.starts_with("async def ") {
                Some("def")
            } else {
                None
            };
            if let Some(kind) = kind {
                if let Some(name) = Self::extract_ident_after(trimmed, kind) {
                    let clean = name.split('(').next().unwrap_or(&name).to_string();
                    items.push(ParsedItem {
                        name: clean,
                        kind: kind.to_string(),
                        summary: format!("{} {}", kind, name),
                        confidence: 1.0,
                    });
                }
            }
        }
        items
    }

    fn parse_generic(path: &Path, content: &str) -> Vec<ParsedItem> {
        // Try language-specific parsers based on extension
        match path.extension().and_then(|e| e.to_str()) {
            Some("rs") => Self::parse_rust(content),
            Some("ts") | Some("tsx") | Some("js") | Some("jsx") => Self::parse_typescript(content),
            Some("md") => Self::parse_markdown(content),
            Some("py") => Self::parse_python(content),
            _ => {
                // Fallback: create a single node for the file
                let name = path
                    .file_stem()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_default();
                vec![ParsedItem {
                    name,
                    kind: "file".to_string(),
                    summary: format!("File: {}", path.display()),
                    confidence: 0.5,
                }]
            }
        }
    }

    // -- Helpers --------------------------------------------------------------

    fn extract_ident_after(line: &str, keyword: &str) -> Option<String> {
        // Find keyword in line, then take identifier after it
        if let Some(pos) = line.find(keyword) {
            let after = line[pos + keyword.len()..].trim_start();
            let ident: String = after
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            if !ident.is_empty() {
                return Some(ident);
            }
        }
        None
    }

    fn extract_md_title(content: &str) -> Option<String> {
        for line in content.lines() {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("# ") {
                return Some(rest.trim().to_string());
            }
        }
        None
    }

    fn extract_md_summary(content: &str) -> String {
        let mut in_paragraph = false;
        let mut summary = String::new();
        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                if in_paragraph && !summary.is_empty() {
                    break;
                }
                continue;
            }
            if trimmed.starts_with('#') || trimmed.starts_with("---") {
                continue;
            }
            in_paragraph = true;
            if summary.is_empty() {
                summary = trimmed.to_string();
            } else if summary.len() < 200 {
                summary.push(' ');
                summary.push_str(trimmed);
            } else {
                break;
            }
        }
        if summary.len() > 200 {
            let mut cut = 197.min(summary.len());
            while !summary.is_char_boundary(cut) {
                cut -= 1;
            }
            summary.truncate(cut);
            summary.push_str("...");
        }
        summary
    }
}

fn is_real_file(path: &Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| metadata.file_type().is_file())
        .unwrap_or(false)
}

struct ParsedItem {
    name: String,
    kind: String,
    summary: String,
    confidence: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_rust() {
        let content = r#"
pub fn hello() -> String { "hi".to_string() }
pub struct Foo { x: i32 }
pub trait Bar {}
fn private() {}
"#;
        let items = GenericSourceIndexer::parse_rust(content);
        assert_eq!(items.len(), 3);
        assert_eq!(items[0].name, "hello");
        assert_eq!(items[0].kind, "fn");
    }

    #[test]
    fn test_parse_typescript() {
        let content = r#"
export function greet(name: string) { return `Hello ${name}`; }
export const API_URL = "https://api.example.com";
export class AppComponent { name = "app"; }
"#;
        let items = GenericSourceIndexer::parse_typescript(content);
        assert_eq!(items.len(), 3);
        assert_eq!(items[0].kind, "function");
        assert_eq!(items[2].kind, "class");
    }

    #[test]
    fn test_parse_markdown() {
        let content = "# My Doc\n\nThis is the first paragraph.";
        let items = GenericSourceIndexer::parse_markdown(content);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].name, "My Doc");
        assert!(items[0].summary.contains("first paragraph"));
    }

    #[test]
    fn test_parse_python() {
        let content = r#"
def calculate(x: int) -> int:
    return x * 2

class DataProcessor:
    def process(self): pass
"#;
        let items = GenericSourceIndexer::parse_python(content);
        // parse_python extracts top-level defs AND class methods (3 items)
        assert_eq!(items.len(), 3);
        assert_eq!(items[0].kind, "def");
        assert_eq!(items[0].name, "calculate");
        assert_eq!(items[1].kind, "class");
        assert_eq!(items[1].name, "DataProcessor");
        assert_eq!(items[2].kind, "def");
        assert_eq!(items[2].name, "process");
        assert_eq!(items[1].kind, "class");
    }

    #[cfg(unix)]
    #[test]
    fn index_files_skips_symlinked_files() {
        let dir = tempfile::TempDir::new().unwrap();
        let outside = tempfile::NamedTempFile::new().unwrap();
        let local = dir.path().join("local.rs");
        let link = dir.path().join("linked.rs");
        std::fs::write(&local, "pub fn local() {}").unwrap();
        std::fs::write(outside.path(), "pub fn leaked() {}").unwrap();
        std::os::unix::fs::symlink(outside.path(), &link).unwrap();
        let source = ResolvedSource {
            name: "test".to_string(),
            absolute_path: dir.path().to_path_buf(),
            relative_path: "src".to_string(),
            language: SourceLanguage::Rust,
        };

        let (nodes, _) = GenericSourceIndexer::index_files(&[link, local], &source).unwrap();

        assert_eq!(nodes.len(), 1);
        assert!(nodes[0].label.contains("local"));
    }
}
