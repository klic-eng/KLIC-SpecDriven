use std::path::Path;

use super::classify_domain;
use crate::muse::copula::types::{Confidence, CopulaEdge, CopulaNode, EdgeType, NodeType};
use crate::muse::copula::uri::CopulaUriBuilder;

/// Indexes docs/plans/*.md into Decision nodes.
///
/// Also creates RelatedTo edges between Decision nodes in the same domain.
pub struct DocsIndexer;

impl DocsIndexer {
    pub fn index(base_dir: &Path) -> Result<(Vec<CopulaNode>, Vec<CopulaEdge>), String> {
        let docs_dir = base_dir.join("docs").join("plans");
        if !path_exists_no_follow(&docs_dir) {
            // Try relative to project root
            let alt = base_dir
                .parent()
                .map(|p| p.join("docs").join("plans"))
                .unwrap_or_else(|| docs_dir.clone());
            if path_exists_no_follow(&alt) {
                return Self::scan_dir(&alt);
            }
            return Ok((vec![], vec![]));
        }
        Self::scan_dir(&docs_dir)
    }

    fn scan_dir(dir: &Path) -> Result<(Vec<CopulaNode>, Vec<CopulaEdge>), String> {
        if !is_real_dir(dir) {
            return Err(format!(
                "Docs path is not a real directory: {}",
                dir.display()
            ));
        }

        let mut nodes = Vec::new();
        let now = chrono::Utc::now().to_rfc3339();

        let entries = std::fs::read_dir(dir).map_err(|e| format!("Read docs dir: {}", e))?;

        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().map(|e| e != "md").unwrap_or(true) {
                continue;
            }
            if !entry.file_type().map(|ft| ft.is_file()).unwrap_or(false) {
                return Err(format!("Doc path is not a real file: {}", path.display()));
            }

            let content = std::fs::read_to_string(&path)
                .map_err(|e| format!("Read {}: {}", path.display(), e))?;

            let title = Self::extract_title(&content).unwrap_or_else(|| {
                path.file_stem()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_default()
            });

            let summary = Self::extract_summary(&content);

            let slug = path
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "unknown".to_string());

            let node = CopulaNode {
                id: CopulaUriBuilder::node_uri(&NodeType::Decision, &slug),
                label: title.clone(),
                node_type: NodeType::Decision,
                confidence: Confidence::Inferred,
                confidence_score: 0.6,
                source: path.to_string_lossy().to_string(),
                domain: classify_domain(&path.to_string_lossy(), &title),
                community: None,
                tier: None,
                summary,
                fingerprint: None,
                created_at: now.clone(),
                updated_at: now.clone(),
            };
            nodes.push(node);
        }

        // Create RelatedTo edges between Decision nodes in the same domain
        let edges = Self::chain_by_domain(&nodes, &now);

        Ok((nodes, edges))
    }

    /// Chain Decision nodes within the same domain with RelatedTo edges.
    fn chain_by_domain(nodes: &[CopulaNode], now: &str) -> Vec<CopulaEdge> {
        use std::collections::BTreeMap;

        let mut by_domain: BTreeMap<&str, Vec<&CopulaNode>> = BTreeMap::new();
        for n in nodes {
            by_domain.entry(&n.domain).or_default().push(n);
        }

        let mut edges = Vec::new();
        let mut edge_counter = 0u64;
        for domain_nodes in by_domain.values() {
            for window in domain_nodes.windows(2) {
                edge_counter += 1;
                edges.push(CopulaEdge {
                    id: format!("edge-docs-{}", edge_counter),
                    source: window[0].id.clone(),
                    target: window[1].id.clone(),
                    edge_type: EdgeType::RelatedTo,
                    confidence: Confidence::Inferred,
                    confidence_score: 0.6,
                    evidence: Some(format!("Same domain: {}", window[0].domain)),
                    created_at: now.to_string(),
                });
            }
        }
        edges
    }

    fn extract_title(content: &str) -> Option<String> {
        for line in content.lines() {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("# ") {
                return Some(rest.trim().to_string());
            }
        }
        None
    }

    fn extract_summary(content: &str) -> String {
        // Get first non-empty, non-heading paragraph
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
            if trimmed.starts_with('#') || trimmed.starts_with("---") || trimmed.starts_with('>') {
                continue;
            }
            if !in_paragraph {
                in_paragraph = true;
            }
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
            // Find a safe char boundary at or before byte 197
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

fn path_exists_no_follow(path: &Path) -> bool {
    path.symlink_metadata().is_ok()
}

fn is_real_dir(path: &Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| metadata.file_type().is_dir())
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_title() {
        let content = "# My Design Doc\n\nSome content";
        assert_eq!(
            DocsIndexer::extract_title(content),
            Some("My Design Doc".to_string())
        );
    }

    #[test]
    fn test_extract_title_no_heading() {
        let content = "Just some text\nNo heading";
        assert_eq!(DocsIndexer::extract_title(content), None);
    }

    #[test]
    fn test_extract_summary() {
        let content =
            "# Title\n\nThis is the first paragraph.\nIt has two lines.\n\nSecond paragraph.";
        let summary = DocsIndexer::extract_summary(content);
        assert!(summary.contains("first paragraph"));
    }

    #[test]
    fn test_index_with_docs() {
        let dir = tempfile::TempDir::new().unwrap();
        let docs_dir = dir.path().join("docs").join("plans");
        std::fs::create_dir_all(&docs_dir).unwrap();

        std::fs::write(
            docs_dir.join("2026-04-11-copula-design.md"),
            "# Copula Design\n\nThis is the design document for Copula.",
        )
        .unwrap();

        let (nodes, edges) = DocsIndexer::index(dir.path()).unwrap();
        assert_eq!(nodes.len(), 1);
        assert_eq!(nodes[0].node_type, NodeType::Decision);
        assert_eq!(nodes[0].label, "Copula Design");
        assert_eq!(nodes[0].confidence, Confidence::Inferred);
        assert_eq!(edges.len(), 0); // single node, no edges
    }

    #[test]
    fn test_index_nonexistent() {
        let dir = tempfile::TempDir::new().unwrap();
        let (nodes, edges) = DocsIndexer::index(dir.path()).unwrap();
        assert!(nodes.is_empty());
        assert!(edges.is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn index_rejects_symlinked_docs_dir() {
        let dir = tempfile::TempDir::new().unwrap();
        let outside = tempfile::TempDir::new().unwrap();
        let outside_docs = outside.path().join("plans");
        std::fs::create_dir_all(&outside_docs).unwrap();
        std::fs::write(outside_docs.join("outside.md"), "# Outside\n\nPlan.").unwrap();
        let docs_parent = dir.path().join("docs");
        std::fs::create_dir_all(&docs_parent).unwrap();
        std::os::unix::fs::symlink(&outside_docs, docs_parent.join("plans")).unwrap();

        assert!(DocsIndexer::index(dir.path()).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn index_rejects_symlinked_doc_file() {
        let dir = tempfile::TempDir::new().unwrap();
        let docs_dir = dir.path().join("docs").join("plans");
        std::fs::create_dir_all(&docs_dir).unwrap();
        let outside = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(outside.path(), "# Outside\n\nPlan.").unwrap();
        std::os::unix::fs::symlink(outside.path(), docs_dir.join("outside.md")).unwrap();

        assert!(DocsIndexer::index(dir.path()).is_err());
    }

    #[test]
    fn test_chain_by_domain() {
        let dir = tempfile::TempDir::new().unwrap();
        let docs_dir = dir.path().join("docs").join("plans");
        std::fs::create_dir_all(&docs_dir).unwrap();

        // Two docs with copula domain
        std::fs::write(
            docs_dir.join("copula-design.md"),
            "# Copula Design\n\nPlan A.",
        )
        .unwrap();
        std::fs::write(
            docs_dir.join("copula-sprint.md"),
            "# Copula Sprint\n\nPlan B.",
        )
        .unwrap();
        // One doc with different domain
        std::fs::write(docs_dir.join("other-plan.md"), "# Other Plan\n\nPlan C.").unwrap();

        let (nodes, edges) = DocsIndexer::index(dir.path()).unwrap();
        assert_eq!(nodes.len(), 3);
        // 2 copula docs → 1 edge within domain
        assert_eq!(edges.len(), 1);
        assert_eq!(edges[0].edge_type, EdgeType::RelatedTo);
    }
}
