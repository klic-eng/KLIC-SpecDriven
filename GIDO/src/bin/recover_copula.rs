use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use gido::muse::copula::indexers::{ConfigIndexer, DocsIndexer, MappingIndexer, SpecIndexer};
use gido::muse::copula::store::CopulaStore;
use gido::muse::copula::types::{CopulaEdge, CopulaNode};
use gido::muse::memvid_store::MuseStore;

#[tokio::main]
async fn main() -> Result<(), String> {
    let source = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .ok_or_else(|| "usage: recover_copula <corrupt-knowledge.muse>".to_string())?;
    let bytes = std::fs::read(&source).map_err(|e| format!("read {}: {}", source.display(), e))?;

    let (mut nodes, mut edges) = extract_copula_records(&bytes);
    let (indexed_nodes, indexed_edges) = index_fast_sources()?;
    for node in indexed_nodes {
        nodes.insert(node.id.clone(), node);
    }
    for edge in indexed_edges {
        edges.insert(edge.id.clone(), edge);
    }
    if nodes.is_empty() {
        return Err(format!("no Copula nodes found in {}", source.display()));
    }

    let path = gido::gido_paths::muse_memvid();
    if path.exists() {
        std::fs::remove_file(&path).map_err(|e| format!("remove {}: {}", path.display(), e))?;
    }

    let muse = Arc::new(MuseStore::create(path.clone())?);
    let mut store = CopulaStore::from_store(muse).await?;

    let node_values: Vec<CopulaNode> = nodes.into_values().collect();
    let edge_values: Vec<CopulaEdge> = edges.into_values().collect();
    let nodes_added = store.add_nodes_bulk(&node_values).await?;
    let edges_added = store.add_edges_bulk(&edge_values).await?;

    println!(
        "{}",
        serde_json::json!({
            "source": source,
            "target": path,
            "nodes_added": nodes_added,
            "edges_added": edges_added
        })
    );

    Ok(())
}

fn extract_copula_records(
    bytes: &[u8],
) -> (HashMap<String, CopulaNode>, HashMap<String, CopulaEdge>) {
    let mut nodes = HashMap::new();
    let mut edges = HashMap::new();
    let mut cursor = 0;

    while let Some(offset) = bytes[cursor..].iter().position(|byte| *byte == b'{') {
        let start = cursor + offset;
        let Some(end) = json_object_end(bytes, start) else {
            break;
        };

        if let Ok(value) = serde_json::from_slice::<serde_json::Value>(&bytes[start..=end]) {
            let is_copula = value
                .get("id")
                .and_then(|id| id.as_str())
                .map(|id| id.starts_with("gido://copula/"))
                .unwrap_or(false);

            if is_copula && value.get("node_type").is_some() {
                if let Ok(node) = serde_json::from_value::<CopulaNode>(value.clone()) {
                    nodes.insert(node.id.clone(), node);
                }
            } else if is_copula && value.get("edge_type").is_some() {
                if let Ok(edge) = serde_json::from_value::<CopulaEdge>(value) {
                    edges.insert(edge.id.clone(), edge);
                }
            }
        }

        cursor = end + 1;
    }

    (nodes, edges)
}

fn index_fast_sources() -> Result<(Vec<CopulaNode>, Vec<CopulaEdge>), String> {
    let gido_dir = gido::gido_paths::gido_dir();
    let project_root = gido::gido_paths::project_root();

    let (spec_nodes, spec_edges) = SpecIndexer::index(&gido_dir)?;
    let (config_nodes, config_edges) = ConfigIndexer::index(&gido_dir)?;
    let (docs_nodes, docs_edges) = DocsIndexer::index(&project_root)?;
    let (mapping_edges, _) = MappingIndexer::index(&gido_dir)?;

    let mut nodes = Vec::new();
    nodes.extend(spec_nodes.clone());
    nodes.extend(config_nodes.clone());
    nodes.extend(docs_nodes);

    let mut edges = Vec::new();
    edges.extend(spec_edges);
    edges.extend(config_edges);
    edges.extend(docs_edges);
    edges.extend(mapping_edges);
    ConfigIndexer::link_to_specs(&config_nodes, &spec_nodes, &mut edges);

    Ok((nodes, edges))
}

fn json_object_end(bytes: &[u8], start: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut in_string = false;
    let mut escaped = false;

    for (index, byte) in bytes.iter().enumerate().skip(start) {
        if in_string {
            if escaped {
                escaped = false;
            } else if *byte == b'\\' {
                escaped = true;
            } else if *byte == b'"' {
                in_string = false;
            }
            continue;
        }

        match *byte {
            b'"' => in_string = true,
            b'{' => depth += 1,
            b'}' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return Some(index);
                }
            }
            _ => {}
        }
    }

    None
}
