use std::path::Path;

fn safe_filename(value: &str) -> String {
    value
        .chars()
        .map(|ch| match ch {
            'a'..='z' | 'A'..='Z' | '0'..='9' | '-' | '_' => ch,
            _ => '-',
        })
        .collect::<String>()
        .trim_matches('-')
        .to_string()
}

use serde::Serialize;

use super::community::Community;
use super::store::CopulaStore;
use super::tree::CommunityTree;
use super::types::{CopulaEdge, CopulaNode};

/// Export format options.
#[derive(Debug, Clone)]
pub enum ExportFormat {
    Obsidian,
    Json,
    Html,
}

/// Exports the knowledge graph to various formats.
pub struct CopulaExporter {
    nodes: Vec<CopulaNode>,
    edges: Vec<CopulaEdge>,
    communities: Vec<Community>,
    trees: Vec<CommunityTree>,
}

/// JSON export envelope.
#[derive(Serialize)]
pub struct GraphExport {
    pub metadata: ExportMetadata,
    pub nodes: Vec<CopulaNode>,
    pub edges: Vec<CopulaEdge>,
    pub communities: Vec<CommunityExport>,
}

#[derive(Serialize)]
pub struct ExportMetadata {
    pub exported_at: String,
    pub node_count: usize,
    pub edge_count: usize,
    pub community_count: usize,
}

#[derive(Serialize)]
pub struct CommunityExport {
    pub id: String,
    pub label: String,
    pub node_count: usize,
    pub cohesion: f64,
}

impl CopulaExporter {
    /// Create an exporter from the store (loads all data).
    pub async fn from_store(store: &CopulaStore) -> Self {
        let nodes: Vec<CopulaNode> = store.all_nodes().into_iter().cloned().collect();
        let edges: Vec<CopulaEdge> = store.all_edges().into_iter().cloned().collect();
        let communities = super::community::CommunityDetector::detect(&nodes, &edges);

        let trees: Vec<CommunityTree> = communities
            .iter()
            .map(|c| super::tree::TreeBuilder::build(c, &nodes, &edges))
            .collect();

        Self {
            nodes,
            edges,
            communities,
            trees,
        }
    }

    /// Export to the specified format.
    pub fn export(&self, format: ExportFormat, output_dir: &Path) -> Result<(), String> {
        ensure_real_dir(output_dir, "output dir")?;

        match format {
            ExportFormat::Json => self.export_json(output_dir),
            ExportFormat::Obsidian => self.export_obsidian(output_dir),
            ExportFormat::Html => self.export_html(output_dir),
        }
    }

    fn export_json(&self, output_dir: &Path) -> Result<(), String> {
        let export = GraphExport {
            metadata: ExportMetadata {
                exported_at: chrono::Utc::now().to_rfc3339(),
                node_count: self.nodes.len(),
                edge_count: self.edges.len(),
                community_count: self.communities.len(),
            },
            nodes: self.nodes.clone(),
            edges: self.edges.clone(),
            communities: self
                .communities
                .iter()
                .map(|c| CommunityExport {
                    id: c.id.clone(),
                    label: c.label.clone(),
                    node_count: c.node_ids.len(),
                    cohesion: c.cohesion,
                })
                .collect(),
        };

        let json =
            serde_json::to_string_pretty(&export).map_err(|e| format!("Serialize graph: {}", e))?;

        let path = output_dir.join("graph.json");
        write_file_no_follow(&path, json, "graph.json")?;

        Ok(())
    }

    fn export_obsidian(&self, output_dir: &Path) -> Result<(), String> {
        let wiki_dir = output_dir.join("wiki");
        ensure_real_dir(&wiki_dir, "wiki dir")?;

        // INDEX.md
        let mut index = String::from("# Copula Knowledge Graph\n\n");
        index.push_str(&format!(
            "**{} nodes, {} edges, {} communities**\n\n",
            self.nodes.len(),
            self.edges.len(),
            self.communities.len(),
        ));

        for tree in &self.trees {
            let link = format!("{}-community", tree.community_id);
            index.push_str(&format!(
                "- [[{}|{}]] ({} nodes)\n",
                link, tree.root.title, tree.total_nodes
            ));
        }
        index.push('\n');

        write_file_no_follow(&wiki_dir.join("INDEX.md"), &index, "INDEX.md")?;

        // Community pages
        for tree in &self.trees {
            let base = safe_filename(&tree.community_id);
            let filename = format!(
                "{}-community.md",
                if base.is_empty() { "community" } else { &base }
            );
            let mut page = format!("# {}\n\n", tree.root.title);

            for child in &tree.root.children {
                page.push_str(&format!("## {}\n\n", child.title));
                for leaf in &child.children {
                    let conf = leaf
                        .confidence
                        .as_ref()
                        .map(|c| format!(" `{:?}`", c))
                        .unwrap_or_default();
                    page.push_str(&format!("- {}{}\n", leaf.title, conf));
                }
                page.push('\n');
            }

            write_file_no_follow(&wiki_dir.join(&filename), &page, &filename)?;
        }

        Ok(())
    }

    fn export_html(&self, output_dir: &Path) -> Result<(), String> {
        let nodes_json =
            serde_json::to_string(&self.nodes).map_err(|e| format!("Serialize nodes: {}", e))?;
        let edges_json =
            serde_json::to_string(&self.edges).map_err(|e| format!("Serialize edges: {}", e))?;

        let html = format!(
            r#"<!DOCTYPE html>
<html>
<head>
<meta charset="utf-8">
<title>Copula Knowledge Graph</title>
<style>
body {{ font-family: sans-serif; margin: 0; }}
#graph {{ width: 100vw; height: 100vh; }}
</style>
</head>
<body>
<div id="graph"></div>
<script src="https://unpkg.com/vis-network/standalone/umd/vis-network.min.js"></script>
<script>
var nodes = new vis.DataSet({nodes_json});
var edges = new vis.DataSet({edges_json});
var container = document.getElementById('graph');
var data = {{ nodes: nodes, edges: edges }};
var options = {{
  nodes: {{ shape: 'box', font: {{ size: 12 }} }},
  edges: {{ arrows: 'to', smooth: {{ type: 'continuous' }} }},
  physics: {{ stabilization: {{ iterations: 100 }} }}
}};
new vis.Network(container, data, options);
</script>
</body>
</html>"#,
            nodes_json = nodes_json,
            edges_json = edges_json,
        );

        let path = output_dir.join("graph.html");
        write_file_no_follow(&path, html, "graph.html")?;

        Ok(())
    }
}

fn ensure_real_dir(path: &Path, label: &str) -> Result<(), String> {
    if path.symlink_metadata().is_ok() {
        if is_real_dir(path) {
            return Ok(());
        }
        return Err(format!(
            "{} is not a real directory: {}",
            label,
            path.display()
        ));
    }

    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        ensure_real_dir(parent, "parent dir")?;
    }
    std::fs::create_dir(path).map_err(|e| format!("Create {}: {}", label, e))?;
    Ok(())
}

fn write_file_no_follow(path: &Path, content: impl AsRef<[u8]>, label: &str) -> Result<(), String> {
    if path.symlink_metadata().is_ok() && !is_real_file(path) {
        return Err(format!("{} is not a real file: {}", label, path.display()));
    }
    if let Some(parent) = path.parent() {
        if !is_real_dir(parent) {
            return Err(format!(
                "{} parent is not a real directory: {}",
                label,
                parent.display()
            ));
        }
    }
    std::fs::write(path, content).map_err(|e| format!("Write {}: {}", label, e))
}

fn is_real_file(path: &Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| metadata.file_type().is_file())
        .unwrap_or(false)
}

fn is_real_dir(path: &Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| metadata.file_type().is_dir())
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::muse::copula::types::{Confidence, NodeType};
    use std::sync::Arc;
    use tempfile::TempDir;

    fn make_node(id: &str) -> CopulaNode {
        CopulaNode {
            id: id.to_string(),
            label: format!("Node {}", id),
            node_type: NodeType::Spec,
            confidence: Confidence::Extracted,
            confidence_score: 1.0,
            source: ".gido/specs/test/requirements.md".to_string(),
            domain: "core".to_string(),
            community: None,
            tier: Some("mvp".to_string()),
            summary: "Test".to_string(),
            fingerprint: None,
            created_at: "2026-04-12T00:00:00Z".to_string(),
            updated_at: "2026-04-12T00:00:00Z".to_string(),
        }
    }

    fn make_exporter(nodes: Vec<CopulaNode>) -> CopulaExporter {
        let communities = super::super::community::CommunityDetector::detect(&nodes, &[]);
        let trees: Vec<CommunityTree> = communities
            .iter()
            .map(|c| super::super::tree::TreeBuilder::build(c, &nodes, &[]))
            .collect();
        CopulaExporter {
            nodes,
            edges: vec![],
            communities,
            trees,
        }
    }

    #[test]
    fn test_export_json() {
        let dir = TempDir::new().unwrap();
        let exporter = make_exporter(vec![make_node("n1"), make_node("n2")]);
        exporter.export(ExportFormat::Json, dir.path()).unwrap();

        let json = std::fs::read_to_string(dir.path().join("graph.json")).unwrap();
        assert!(json.contains("n1"));
        assert!(json.contains("n2"));
        assert!(json.contains("exported_at"));
    }

    #[test]
    fn test_export_obsidian() {
        let dir = TempDir::new().unwrap();
        let exporter = make_exporter(vec![make_node("n1")]);
        exporter.export(ExportFormat::Obsidian, dir.path()).unwrap();

        let index = std::fs::read_to_string(dir.path().join("wiki").join("INDEX.md")).unwrap();
        assert!(index.contains("Copula Knowledge Graph"));
    }

    #[test]
    fn test_export_obsidian_sanitizes_filename() {
        let dir = TempDir::new().unwrap();
        let exporter = make_exporter(vec![CopulaNode {
            id: "gido://copula/code/src/lacuna/types.rs::LayerResult".to_string(),
            ..make_node("n1")
        }]);
        exporter.export(ExportFormat::Obsidian, dir.path()).unwrap();

        let wiki_dir = dir.path().join("wiki");
        let entries = std::fs::read_dir(&wiki_dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().to_string())
            .collect::<Vec<_>>();
        assert!(entries.iter().any(|name| name.ends_with("-community.md")));
        assert!(!entries.iter().any(|name| name.contains('/')));
    }

    #[test]
    fn test_export_html() {
        let dir = TempDir::new().unwrap();
        let exporter = make_exporter(vec![make_node("n1")]);
        exporter.export(ExportFormat::Html, dir.path()).unwrap();

        let html = std::fs::read_to_string(dir.path().join("graph.html")).unwrap();
        assert!(html.contains("vis-network"));
        assert!(html.contains("n1"));
    }

    #[test]
    fn test_export_empty_graph() {
        let dir = TempDir::new().unwrap();
        let exporter = make_exporter(vec![]);
        exporter.export(ExportFormat::Json, dir.path()).unwrap();

        let json = std::fs::read_to_string(dir.path().join("graph.json")).unwrap();
        assert!(json.contains("0"));
    }

    #[test]
    fn test_export_creates_directories() {
        let dir = TempDir::new().unwrap();
        let output = dir.path().join("output");
        let exporter = make_exporter(vec![make_node("n1")]);
        exporter.export(ExportFormat::Json, &output).unwrap();

        assert!(output.join("graph.json").exists());
    }

    #[cfg(unix)]
    #[test]
    fn export_rejects_symlinked_output_dir() {
        let dir = TempDir::new().unwrap();
        let outside = TempDir::new().unwrap();
        let output = dir.path().join("linked-output");
        std::os::unix::fs::symlink(outside.path(), &output).unwrap();
        let exporter = make_exporter(vec![make_node("n1")]);

        assert!(exporter.export(ExportFormat::Json, &output).is_err());
        assert!(!outside.path().join("graph.json").exists());
    }

    #[cfg(unix)]
    #[test]
    fn export_json_rejects_symlinked_graph_file() {
        let dir = TempDir::new().unwrap();
        let outside = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(outside.path(), "outside").unwrap();
        std::os::unix::fs::symlink(outside.path(), dir.path().join("graph.json")).unwrap();
        let exporter = make_exporter(vec![make_node("n1")]);

        assert!(exporter.export(ExportFormat::Json, dir.path()).is_err());
        assert_eq!(std::fs::read_to_string(outside.path()).unwrap(), "outside");
    }

    #[cfg(unix)]
    #[test]
    fn export_obsidian_rejects_symlinked_wiki_dir() {
        let dir = TempDir::new().unwrap();
        let outside = TempDir::new().unwrap();
        std::os::unix::fs::symlink(outside.path(), dir.path().join("wiki")).unwrap();
        let exporter = make_exporter(vec![make_node("n1")]);

        assert!(exporter.export(ExportFormat::Obsidian, dir.path()).is_err());
        assert!(!outside.path().join("INDEX.md").exists());
    }
}
