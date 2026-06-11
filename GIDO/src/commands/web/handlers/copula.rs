//! Copula Knowledge Graph API Handlers
//!
//! REST API endpoints for the Copula knowledge accumulation engine.

use axum::{
    extract::{Extension, Query},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use chrono::Utc;
use gido::muse::copula::community::CommunityDetector;
use gido::muse::copula::export::{CopulaExporter, ExportFormat};
use gido::muse::copula::gaps::GapDetector;
use gido::muse::copula::god_nodes::GodNodeDetector;
use gido::muse::copula::indexer::CopulaIndexer;
use gido::muse::copula::lint::CopulaLinter;
use gido::muse::copula::search::CopulaSearch;
use gido::muse::copula::snapshot::SnapshotManager;
use gido::muse::copula::store::CopulaStore;
use gido::muse::copula::surprising::SurprisingDetector;
use gido::muse::copula::types::{Confidence, CopulaEdge, CopulaNode, EdgeType, NodeType};
use gido::muse::memvid_store::MuseStore;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

// -- Response types ---------------------------------------------------------

#[derive(Serialize)]
pub struct GraphResponse {
    pub nodes: Vec<NodeResponse>,
    pub edges: Vec<EdgeResponse>,
    pub communities: Vec<CommunityResponse>,
    pub health_score: f64,
    pub stats: GraphStats,
}

#[derive(Serialize)]
pub struct NodeResponse {
    pub id: String,
    pub label: String,
    pub node_type: String,
    pub confidence: String,
    pub confidence_score: f64,
    pub tier: Option<String>,
    pub domain: String,
    pub community: Option<String>,
    pub summary: String,
    pub source: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relevance: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<Vec<String>>,
}

#[derive(Serialize)]
pub struct EdgeResponse {
    pub id: String,
    pub source: String,
    pub target: String,
    pub edge_type: String,
    pub confidence: String,
    pub confidence_score: f64,
    pub evidence: Option<String>,
}

#[derive(Serialize)]
pub struct CommunityResponse {
    pub id: String,
    pub label: String,
    pub node_count: usize,
    pub cohesion: f64,
    pub node_ids: Vec<String>,
}

#[derive(Serialize)]
pub struct ClusterListResponse {
    pub clusters: Vec<ClusterResponse>,
    pub total_nodes: usize,
    pub total_edges: usize,
    pub total_clusters: usize,
    pub average_nodes_per_cluster: f64,
    pub overclustered: bool,
    pub quality: GraphQualityStats,
}

#[derive(Serialize)]
pub struct ClusterResponse {
    pub id: String,
    pub name: String,
    pub node_count: usize,
    pub edge_count: usize,
    pub density: f64,
    pub layout: ClusterLayout,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClusterLayout {
    pub x: f64,
    pub y: f64,
    pub radius: f64,
    pub ring: usize,
    pub angle: f64,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct RelationshipResponse {
    #[serde(rename = "type")]
    pub relationship_type: String,
    pub count: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct RelationshipListResponse {
    pub relationships: Vec<RelationshipResponse>,
    pub total_edges: usize,
}

#[derive(Serialize)]
pub struct GraphStats {
    pub total_nodes: usize,
    pub total_edges: usize,
    pub total_communities: usize,
    pub nodes_by_type: HashMap<String, usize>,
    pub edges_by_type: HashMap<String, usize>,
    pub quality: GraphQualityStats,
}

#[derive(Debug, Clone, Serialize)]
pub struct GraphQualityStats {
    pub raw_nodes: usize,
    pub raw_edges: usize,
    pub visible_nodes: usize,
    pub visible_edges: usize,
    pub orphan_nodes_filtered: usize,
    pub duplicate_nodes_merged: usize,
    pub low_value_nodes_filtered: usize,
    pub dangling_edges_filtered: usize,
}

#[derive(Serialize)]
pub struct StructureResponse {
    pub tree: TreeNode,
    pub depth: usize,
    pub total_leaves: usize,
}

#[derive(Serialize)]
pub struct TreeNode {
    pub id: String,
    pub label: String,
    pub children: Vec<TreeNode>,
}

#[derive(Serialize)]
pub struct SearchResponse {
    pub results: Vec<NodeResponse>,
    pub total: usize,
    pub query: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub communities: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tokens_used: Option<usize>,
}

#[derive(Serialize)]
pub struct GapsResponse {
    pub gaps: Vec<GapItem>,
    pub total: usize,
}

#[derive(Serialize)]
pub struct GapItem {
    pub node_id: String,
    pub node_type: String,
    pub gap_type: String,
    pub severity: String,
    pub description: String,
    pub suggestion: String,
}

#[derive(Serialize)]
pub struct AnalysisResponse {
    pub god_nodes: Vec<GodNodeItem>,
    pub surprising_connections: Vec<SurprisingItem>,
    pub lint_issues: Vec<LintItem>,
    pub health_score: f64,
}

#[derive(Serialize)]
pub struct GodNodeItem {
    pub node_id: String,
    pub label: String,
    pub connection_count: usize,
    pub risk_score: f64,
}

#[derive(Serialize)]
pub struct SurprisingItem {
    pub source_id: String,
    pub target_id: String,
    pub surprising_score: f64,
    pub reason: String,
}

#[derive(Serialize)]
pub struct LintItem {
    pub severity: String,
    pub rule: String,
    pub description: String,
    pub location: String,
    pub fix_suggestion: Option<String>,
}

#[derive(Serialize)]
pub struct IndexResponse {
    pub success: bool,
    pub message: String,
    pub stats: Option<IndexStats>,
}

#[derive(Serialize)]
pub struct IndexStats {
    pub nodes_added: usize,
    pub edges_added: usize,
    pub duration_ms: u64,
}

#[derive(Deserialize)]
pub struct AiGenerateRequest {
    pub prompt: String,
    pub anchor_node_id: Option<String>,
}

#[derive(Serialize)]
pub struct AiGenerateResponse {
    pub success: bool,
    pub message: String,
    pub nodes: Vec<NodeResponse>,
    pub edges: Vec<EdgeResponse>,
}

#[derive(Deserialize)]
pub struct AssetCreateRequest {
    pub id: Option<String>,
    pub label: String,
    pub node_type: Option<NodeType>,
    pub domain: Option<String>,
    pub summary: Option<String>,
    pub source: Option<String>,
    pub tier: Option<String>,
    pub confidence: Option<Confidence>,
    pub confidence_score: Option<f64>,
}

#[derive(Serialize)]
pub struct AssetCreateResponse {
    pub success: bool,
    pub message: String,
    pub node: NodeResponse,
}

#[derive(Serialize)]
pub struct HealthResponse {
    pub score: f64,
    pub total_nodes: usize,
    pub total_edges: usize,
    pub coverage: f64,
}

#[derive(Serialize)]
pub struct ExportResponse {
    pub success: bool,
    pub message: String,
    pub format: String,
    pub output_dir: String,
    pub files: Vec<String>,
}

#[derive(Serialize)]
pub struct GraphShareResponse {
    pub success: bool,
    pub message: String,
    pub share_id: String,
    pub output_dir: String,
    pub files: Vec<String>,
}

#[derive(Serialize)]
pub struct EmbeddingAssetExport {
    pub id: String,
    pub label: String,
    pub node_type: String,
    pub domain: String,
    pub source: String,
    pub summary: String,
    pub text: String,
}

#[derive(Serialize)]
pub struct EmbeddingsExportDocument {
    pub exported_at: String,
    pub asset_count: usize,
    pub node_count: usize,
    pub edge_count: usize,
    pub relationships: Vec<RelationshipResponse>,
    pub assets: Vec<EmbeddingAssetExport>,
}

#[derive(Serialize)]
pub struct EmbeddingsExportResponse {
    pub success: bool,
    pub format: String,
    pub asset_count: usize,
    pub node_count: usize,
    pub edge_count: usize,
    pub output_file: String,
    pub message: String,
}

#[derive(Serialize)]
pub struct SnapshotSummary {
    pub path: String,
    pub filename: String,
}

#[derive(Serialize)]
pub struct SnapshotListResponse {
    pub snapshots: Vec<SnapshotSummary>,
    pub total: usize,
}

#[derive(Serialize)]
pub struct SnapshotSaveResponse {
    pub success: bool,
    pub message: String,
    pub path: String,
}

#[derive(Serialize)]
pub struct SnapshotDiffResponse {
    pub before: String,
    pub after: String,
    pub nodes_added: usize,
    pub nodes_removed: usize,
    pub nodes_updated: usize,
    pub edges_added: usize,
    pub edges_removed: usize,
    pub health_delta: f64,
}

#[derive(Deserialize)]
pub struct SearchQuery {
    pub q: Option<String>,
}

#[derive(Deserialize)]
pub struct NavigateQuery {
    pub q: Option<String>,
}

#[derive(Deserialize)]
pub struct ContentQuery {
    pub ids: Option<String>,
}

#[derive(Deserialize)]
pub struct ExportRequest {
    pub format: String,
}

#[derive(Serialize)]
pub struct SearchStructureResponse {
    pub tree: String,
}

#[derive(Serialize)]
pub struct NavigateResponse {
    pub sections: Vec<NavigateSection>,
    pub query: String,
}

#[derive(Serialize)]
pub struct NavigateSection {
    pub title: String,
    pub node_id: Option<String>,
    pub summary: Option<String>,
    pub children: Vec<NavigateLeaf>,
}

#[derive(Serialize)]
pub struct NavigateLeaf {
    pub title: String,
    pub node_id: String,
    pub summary: Option<String>,
    pub confidence: Option<String>,
}

#[derive(Serialize)]
pub struct ContentResponse {
    pub nodes: Vec<ContentNode>,
    pub total: usize,
}

#[derive(Serialize)]
pub struct ContentNode {
    pub id: String,
    pub label: String,
    pub node_type: String,
    pub confidence: String,
    pub summary: String,
    pub content: String,
}

// -- Helpers ----------------------------------------------------------------

const LOW_VALUE_CONFIDENCE_CUTOFF: f64 = 0.3;
const CLUSTER_LAYOUT_RING_STEP: f64 = 190.0;
const CLUSTER_LAYOUT_BASE_RADIUS: f64 = 18.0;

#[derive(Debug, Clone)]
struct GraphProjection {
    nodes: Vec<CopulaNode>,
    edges: Vec<CopulaEdge>,
    quality: GraphQualityStats,
}

async fn open_copula(muse: Arc<MuseStore>) -> Result<CopulaStore, StatusCode> {
    CopulaStore::from_store(muse)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

fn snapshot(copula: &CopulaStore) -> (Vec<CopulaNode>, Vec<CopulaEdge>) {
    (
        copula.all_nodes().into_iter().cloned().collect(),
        copula.all_edges().into_iter().cloned().collect(),
    )
}

fn project_graph(nodes: &[CopulaNode], edges: &[CopulaEdge]) -> GraphProjection {
    let raw_nodes = nodes.len();
    let raw_edges = edges.len();
    if nodes.is_empty() {
        return GraphProjection {
            nodes: vec![],
            edges: vec![],
            quality: GraphQualityStats {
                raw_nodes,
                raw_edges,
                visible_nodes: 0,
                visible_edges: 0,
                orphan_nodes_filtered: 0,
                duplicate_nodes_merged: 0,
                low_value_nodes_filtered: 0,
                dangling_edges_filtered: raw_edges,
            },
        };
    }

    let raw_ids: HashSet<&str> = nodes.iter().map(|node| node.id.as_str()).collect();
    let raw_degree = degree_map(edges, &raw_ids);

    let mut canonical_for_key: HashMap<String, &CopulaNode> = HashMap::new();
    for node in nodes {
        let key = canonical_node_key(node);
        let replace = canonical_for_key
            .get(&key)
            .map(|current| better_canonical_node(node, current, &raw_degree))
            .unwrap_or(true);
        if replace {
            canonical_for_key.insert(key, node);
        }
    }

    let mut id_to_canonical: HashMap<&str, &str> = HashMap::new();
    for node in nodes {
        if let Some(canonical) = canonical_for_key.get(&canonical_node_key(node)) {
            id_to_canonical.insert(node.id.as_str(), canonical.id.as_str());
        }
    }

    let mut dedup_nodes: Vec<CopulaNode> = canonical_for_key
        .values()
        .map(|node| (*node).clone())
        .collect();
    dedup_nodes.sort_by(|a, b| a.id.cmp(&b.id));

    let mut edge_by_key: HashMap<String, CopulaEdge> = HashMap::new();
    let mut dangling_edges_filtered = 0usize;
    for edge in edges {
        let Some(&source) = id_to_canonical.get(edge.source.as_str()) else {
            dangling_edges_filtered += 1;
            continue;
        };
        let Some(&target) = id_to_canonical.get(edge.target.as_str()) else {
            dangling_edges_filtered += 1;
            continue;
        };
        if source == target {
            dangling_edges_filtered += 1;
            continue;
        }

        let key = format!("{}\u{0}{}\u{0}{:?}", source, target, edge.edge_type);
        let mut remapped = edge.clone();
        remapped.source = source.to_string();
        remapped.target = target.to_string();
        remapped.id = format!("edge:{}:{}:{:?}", source, target, remapped.edge_type);

        let replace = edge_by_key
            .get(&key)
            .map(|current| remapped.confidence_score > current.confidence_score)
            .unwrap_or(true);
        if replace {
            edge_by_key.insert(key, remapped);
        }
    }

    let mut dedup_edges: Vec<CopulaEdge> = edge_by_key.into_values().collect();
    dedup_edges.sort_by(|a, b| a.id.cmp(&b.id));

    let duplicate_nodes_merged = raw_nodes.saturating_sub(dedup_nodes.len());
    let dedup_ids: HashSet<&str> = dedup_nodes.iter().map(|node| node.id.as_str()).collect();
    let dedup_degree = degree_map(&dedup_edges, &dedup_ids);

    let mut visible_ids: HashSet<String> = HashSet::new();
    let mut visible_nodes = Vec::new();
    let mut orphan_nodes_filtered = 0usize;
    let mut low_value_nodes_filtered = 0usize;
    for node in dedup_nodes {
        let degree = dedup_degree.get(node.id.as_str()).copied().unwrap_or(0);
        if degree == 0 {
            orphan_nodes_filtered += 1;
            continue;
        }
        if is_low_value_node(&node, degree) {
            low_value_nodes_filtered += 1;
            continue;
        }
        visible_ids.insert(node.id.clone());
        visible_nodes.push(node);
    }

    let mut visible_edges = Vec::new();
    for edge in dedup_edges {
        if visible_ids.contains(&edge.source) && visible_ids.contains(&edge.target) {
            visible_edges.push(edge);
        } else {
            dangling_edges_filtered += 1;
        }
    }

    let final_ids: HashSet<&str> = visible_edges
        .iter()
        .flat_map(|edge| [edge.source.as_str(), edge.target.as_str()])
        .collect();
    let visible_nodes_before_final_prune = visible_nodes.len();
    visible_nodes.retain(|node| final_ids.contains(node.id.as_str()));
    orphan_nodes_filtered += visible_nodes_before_final_prune.saturating_sub(visible_nodes.len());

    GraphProjection {
        quality: GraphQualityStats {
            raw_nodes,
            raw_edges,
            visible_nodes: visible_nodes.len(),
            visible_edges: visible_edges.len(),
            orphan_nodes_filtered,
            duplicate_nodes_merged,
            low_value_nodes_filtered,
            dangling_edges_filtered,
        },
        nodes: visible_nodes,
        edges: visible_edges,
    }
}

fn degree_map<'edge>(
    edges: &'edge [CopulaEdge],
    node_ids: &HashSet<&str>,
) -> HashMap<&'edge str, usize> {
    let mut degree: HashMap<&str, usize> = HashMap::new();
    for edge in edges {
        if node_ids.contains(edge.source.as_str()) && node_ids.contains(edge.target.as_str()) {
            *degree.entry(edge.source.as_str()).or_insert(0) += 1;
            *degree.entry(edge.target.as_str()).or_insert(0) += 1;
        }
    }
    degree
}

fn canonical_node_key(node: &CopulaNode) -> String {
    let node_type = format!("{:?}", node.node_type);
    let label = normalize_entity_token(&node.label);
    let source = normalize_entity_token(&node.source);
    let domain = normalize_entity_token(&node.domain);

    if matches!(node.node_type, NodeType::Code) && !source.is_empty() {
        format!("{node_type}|{source}|{label}")
    } else if !label.is_empty() {
        format!("{node_type}|{domain}|{label}")
    } else {
        format!("{node_type}|{domain}|{source}")
    }
}

fn normalize_entity_token(value: &str) -> String {
    let mut normalized = String::new();
    let mut pending_space = false;
    for ch in value.chars().flat_map(char::to_lowercase) {
        if ch.is_ascii_alphanumeric() {
            if pending_space && !normalized.is_empty() {
                normalized.push(' ');
            }
            normalized.push(ch);
            pending_space = false;
        } else {
            pending_space = true;
        }
    }

    let collapsed = normalized.trim().to_string();
    match collapsed.as_str() {
        "127 0 0 1" | "0 0 0 0" | "localhost" => "localhost".to_string(),
        _ => collapsed,
    }
}

fn better_canonical_node(
    candidate: &CopulaNode,
    current: &CopulaNode,
    degree: &HashMap<&str, usize>,
) -> bool {
    let candidate_degree = degree.get(candidate.id.as_str()).copied().unwrap_or(0);
    let current_degree = degree.get(current.id.as_str()).copied().unwrap_or(0);
    candidate_degree > current_degree
        || (candidate_degree == current_degree
            && (candidate.confidence_score > current.confidence_score
                || ((candidate.confidence_score - current.confidence_score).abs() < f64::EPSILON
                    && candidate.id < current.id)))
}

fn is_low_value_node(node: &CopulaNode, degree: usize) -> bool {
    if degree > 1 {
        return false;
    }
    node.confidence_score <= LOW_VALUE_CONFIDENCE_CUTOFF || !has_entity_signal(node)
}

fn has_entity_signal(node: &CopulaNode) -> bool {
    let label = normalize_entity_token(&node.label);
    label.len() >= 3
        && (label.chars().any(|ch| ch.is_ascii_alphabetic()) || looks_like_numeric_asset(&label))
}

fn looks_like_numeric_asset(label: &str) -> bool {
    let parts = label.split_whitespace().collect::<Vec<_>>();
    parts.len() >= 4
        && parts
            .iter()
            .all(|part| part.chars().all(|ch| ch.is_ascii_digit()))
}

fn cluster_layout(
    communities: &[gido::muse::copula::community::Community],
) -> HashMap<String, ClusterLayout> {
    let mut ordered = communities.iter().collect::<Vec<_>>();
    ordered.sort_by(|a, b| {
        b.node_ids
            .len()
            .cmp(&a.node_ids.len())
            .then_with(|| a.id.cmp(&b.id))
    });

    let mut layouts = HashMap::new();
    for (idx, community) in ordered.iter().enumerate() {
        let (ring, slot, capacity) = cluster_ring_slot(idx);
        let angle = if capacity == 0 {
            0.0
        } else {
            std::f64::consts::TAU * slot as f64 / capacity as f64
        };
        let distance = ring as f64 * CLUSTER_LAYOUT_RING_STEP;
        layouts.insert(
            community.id.clone(),
            ClusterLayout {
                x: (distance * angle.cos()).round(),
                y: (distance * angle.sin()).round(),
                radius: (CLUSTER_LAYOUT_BASE_RADIUS
                    + (community.node_ids.len() as f64).sqrt() * 3.8)
                    .round(),
                ring,
                angle,
            },
        );
    }
    layouts
}

fn relationship_counts(edges: &[CopulaEdge]) -> Vec<RelationshipResponse> {
    let mut counts = HashMap::<String, usize>::new();
    for edge in edges {
        *counts.entry(format!("{:?}", edge.edge_type)).or_insert(0) += 1;
    }

    let mut relationships: Vec<_> = counts
        .into_iter()
        .map(|(relationship_type, count)| RelationshipResponse {
            relationship_type,
            count,
        })
        .collect();
    relationships.sort_by(|a, b| {
        b.count
            .cmp(&a.count)
            .then_with(|| a.relationship_type.cmp(&b.relationship_type))
    });
    relationships
}

fn safe_asset_slug(label: &str) -> String {
    let mut slug = String::new();
    let mut last_was_dash = false;
    for ch in label.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            last_was_dash = false;
        } else if !last_was_dash && !slug.is_empty() {
            slug.push('-');
            last_was_dash = true;
        }
    }
    while slug.ends_with('-') {
        slug.pop();
    }
    if slug.is_empty() {
        "asset".to_string()
    } else {
        slug
    }
}

fn asset_node_from_request(
    body: AssetCreateRequest,
    now: chrono::DateTime<Utc>,
) -> Result<CopulaNode, (StatusCode, String)> {
    let label = body.label.trim().to_string();
    if label.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            "asset label is required".to_string(),
        ));
    }

    let id = match body.id {
        Some(id) => {
            let trimmed = id.trim().to_string();
            if trimmed.is_empty() {
                return Err((StatusCode::BAD_REQUEST, "asset id is empty".to_string()));
            }
            if !trimmed.starts_with("gido://copula/asset/") {
                return Err((
                    StatusCode::BAD_REQUEST,
                    "asset id must start with gido://copula/asset/".to_string(),
                ));
            }
            trimmed
        }
        None => format!(
            "gido://copula/asset/{}-{}",
            safe_asset_slug(&label),
            now.timestamp_micros()
        ),
    };

    let confidence = body.confidence.unwrap_or(Confidence::Inferred);
    let confidence_score = body
        .confidence_score
        .unwrap_or_else(|| confidence.default_score());
    if !confidence.validate_score(confidence_score) {
        return Err((
            StatusCode::BAD_REQUEST,
            format!(
                "confidence score {} is invalid for {:?}",
                confidence_score, confidence
            ),
        ));
    }

    let timestamp = now.to_rfc3339();
    Ok(CopulaNode {
        id,
        label,
        node_type: body.node_type.unwrap_or(NodeType::Concept),
        confidence,
        confidence_score,
        source: body
            .source
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| "copula-assets-api".to_string()),
        domain: body
            .domain
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| "manual".to_string()),
        community: None,
        tier: body
            .tier
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty()),
        summary: body
            .summary
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| "Manual Copula asset".to_string()),
        fingerprint: None,
        created_at: timestamp.clone(),
        updated_at: timestamp,
    })
}

fn embedding_text(node: &CopulaNode) -> String {
    format!(
        "{}\nType: {:?}\nDomain: {}\nSource: {}\nSummary: {}",
        node.label, node.node_type, node.domain, node.source, node.summary
    )
}

fn build_embeddings_export_document(
    nodes: &[CopulaNode],
    edges: &[CopulaEdge],
) -> EmbeddingsExportDocument {
    let assets = nodes
        .iter()
        .map(|node| EmbeddingAssetExport {
            id: node.id.clone(),
            label: node.label.clone(),
            node_type: format!("{:?}", node.node_type),
            domain: node.domain.clone(),
            source: node.source.clone(),
            summary: node.summary.clone(),
            text: embedding_text(node),
        })
        .collect::<Vec<_>>();

    EmbeddingsExportDocument {
        exported_at: Utc::now().to_rfc3339(),
        asset_count: assets.len(),
        node_count: nodes.len(),
        edge_count: edges.len(),
        relationships: relationship_counts(edges),
        assets,
    }
}

fn cluster_ring_slot(index: usize) -> (usize, usize, usize) {
    if index == 0 {
        return (0, 0, 0);
    }

    let mut remaining = index - 1;
    let mut ring = 1usize;
    loop {
        let capacity = ring * 8;
        if remaining < capacity {
            return (ring, remaining, capacity);
        }
        remaining -= capacity;
        ring += 1;
    }
}

fn node_resp(n: &CopulaNode) -> NodeResponse {
    NodeResponse {
        id: n.id.clone(),
        label: n.label.clone(),
        node_type: format!("{:?}", n.node_type),
        confidence: format!("{:?}", n.confidence),
        confidence_score: n.confidence_score,
        tier: n.tier.clone(),
        domain: n.domain.clone(),
        community: n.community.clone(),
        summary: n.summary.clone(),
        source: n.source.clone(),
        relevance: None,
        path: None,
    }
}

fn edge_resp(e: &CopulaEdge) -> EdgeResponse {
    EdgeResponse {
        id: e.id.clone(),
        source: e.source.clone(),
        target: e.target.clone(),
        edge_type: format!("{:?}", e.edge_type),
        confidence: format!("{:?}", e.confidence),
        confidence_score: e.confidence_score,
        evidence: e.evidence.clone(),
    }
}

fn health(nodes: &[CopulaNode], edges: &[CopulaEdge]) -> f64 {
    if nodes.is_empty() {
        return 0.0;
    }
    let avg: f64 = nodes.iter().map(|n| n.confidence_score).sum::<f64>() / nodes.len() as f64;
    let ratio = (edges.len() as f64) / (nodes.len() as f64).max(1.0);
    (avg * 0.6 + ratio.min(1.0) * 0.4).min(1.0)
}

fn copula_export_dir() -> std::path::PathBuf {
    gido::gido_paths::gido_dir().join("copula")
}

fn copula_snapshot_dir() -> std::path::PathBuf {
    copula_export_dir().join("snapshots")
}

fn export_files(format: &ExportFormat, output_dir: &std::path::Path) -> Vec<String> {
    match format {
        ExportFormat::Json => vec![output_dir.join("graph.json").display().to_string()],
        ExportFormat::Html => vec![output_dir.join("graph.html").display().to_string()],
        ExportFormat::Obsidian => vec![
            output_dir
                .join("wiki")
                .join("INDEX.md")
                .display()
                .to_string(),
            output_dir.join("wiki").display().to_string(),
        ],
    }
}

fn parse_export_format(s: &str) -> Option<ExportFormat> {
    match s.to_lowercase().as_str() {
        "json" => Some(ExportFormat::Json),
        "html" => Some(ExportFormat::Html),
        "obsidian" => Some(ExportFormat::Obsidian),
        _ => None,
    }
}

fn build_copula_ai_generation(
    prompt: &str,
    anchor_node_id: Option<&str>,
    fallback_anchor_id: Option<&str>,
) -> (Vec<CopulaNode>, Vec<CopulaEdge>) {
    let trimmed = prompt.trim();
    let slug = prompt_slug(trimmed);
    let now = Utc::now().to_rfc3339();
    let millis = Utc::now().timestamp_millis();
    let base = format!("gido://copula/ai/{slug}-{millis}");
    let domain = infer_prompt_domain(trimmed);

    let spec_id = format!("{base}/spec");
    let code_id = format!("{base}/code");
    let metric_id = format!("{base}/metric");

    let nodes = vec![
        CopulaNode {
            id: spec_id.clone(),
            label: format!("{} Spec", prompt_title(trimmed)),
            node_type: NodeType::Spec,
            confidence: Confidence::Inferred,
            confidence_score: 0.88,
            source: "copula-ai".to_string(),
            domain: domain.clone(),
            community: None,
            tier: Some("core".to_string()),
            summary: format!("Copula AI가 생성한 스펙 후보: {trimmed}"),
            fingerprint: None,
            created_at: now.clone(),
            updated_at: now.clone(),
        },
        CopulaNode {
            id: code_id.clone(),
            label: format!("{}Service", pascal_slug(&slug)),
            node_type: NodeType::Code,
            confidence: Confidence::Inferred,
            confidence_score: 0.82,
            source: "copula-ai".to_string(),
            domain: domain.clone(),
            community: None,
            tier: None,
            summary: "Copula AI가 제안한 구현 연결 후보".to_string(),
            fingerprint: None,
            created_at: now.clone(),
            updated_at: now.clone(),
        },
        CopulaNode {
            id: metric_id.clone(),
            label: format!("{} Verification", prompt_title(trimmed)),
            node_type: NodeType::Metric,
            confidence: Confidence::Inferred,
            confidence_score: 0.8,
            source: "copula-ai".to_string(),
            domain,
            community: None,
            tier: None,
            summary: "Copula AI가 제안한 검증/품질 기준 후보".to_string(),
            fingerprint: None,
            created_at: now.clone(),
            updated_at: now.clone(),
        },
    ];

    let mut edges = vec![
        CopulaEdge {
            id: format!("{base}/edge/code-implements-spec"),
            source: code_id,
            target: spec_id.clone(),
            edge_type: EdgeType::Implements,
            confidence: Confidence::Inferred,
            confidence_score: 0.85,
            evidence: Some("Copula AI generated implementation link".to_string()),
            created_at: now.clone(),
        },
        CopulaEdge {
            id: format!("{base}/edge/metric-validates-spec"),
            source: metric_id,
            target: spec_id.clone(),
            edge_type: EdgeType::ValidatedBy,
            confidence: Confidence::Inferred,
            confidence_score: 0.8,
            evidence: Some("Copula AI generated verification link".to_string()),
            created_at: now.clone(),
        },
    ];

    let anchor = anchor_node_id
        .filter(|id| !id.trim().is_empty())
        .or(fallback_anchor_id);
    if let Some(anchor_id) = anchor {
        if anchor_id != spec_id {
            edges.push(CopulaEdge {
                id: format!("{base}/edge/anchor-related-spec"),
                source: anchor_id.to_string(),
                target: spec_id,
                edge_type: EdgeType::RelatedTo,
                confidence: Confidence::Inferred,
                confidence_score: 0.74,
                evidence: Some("Copula AI selected graph anchor".to_string()),
                created_at: now,
            });
        }
    }

    (nodes, edges)
}

fn prompt_slug(prompt: &str) -> String {
    let mut slug = String::new();
    let mut pending_dash = false;
    for ch in prompt.chars().flat_map(char::to_lowercase) {
        if ch.is_ascii_alphanumeric() {
            if pending_dash && !slug.is_empty() {
                slug.push('-');
            }
            slug.push(ch);
            pending_dash = false;
        } else if !ch.is_whitespace() && !ch.is_ascii_punctuation() {
            if pending_dash && !slug.is_empty() {
                slug.push('-');
            }
            slug.push_str(&format!("{:x}", ch as u32));
            pending_dash = true;
        } else {
            pending_dash = true;
        }
        if slug.len() >= 48 {
            break;
        }
    }
    slug.trim_matches('-').to_string().if_empty("copula-ai")
}

fn prompt_title(prompt: &str) -> String {
    let title = prompt
        .split_whitespace()
        .take(6)
        .collect::<Vec<_>>()
        .join(" ");
    if title.is_empty() {
        "Copula AI".to_string()
    } else if title.chars().count() > 36 {
        title.chars().take(36).collect()
    } else {
        title
    }
}

fn pascal_slug(slug: &str) -> String {
    let value = slug
        .split('-')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<String>();
    if value.is_empty() {
        "CopulaAi".to_string()
    } else {
        value
    }
}

fn infer_prompt_domain(prompt: &str) -> String {
    let lower = prompt.to_lowercase();
    if lower.contains("sponte") || lower.contains("스폰테") {
        "Sponte".to_string()
    } else if lower.contains("gido") || lower.contains("platform") || lower.contains("시스템") {
        "GIDO System".to_string()
    } else if lower.contains("copula") || lower.contains("코풀라") || lower.contains("지식") {
        "Copula Knowledge".to_string()
    } else {
        "Copula AI".to_string()
    }
}

trait IfEmpty {
    fn if_empty(self, fallback: &str) -> String;
}

impl IfEmpty for String {
    fn if_empty(self, fallback: &str) -> String {
        if self.is_empty() {
            fallback.to_string()
        } else {
            self
        }
    }
}

// -- Handlers ---------------------------------------------------------------

pub async fn get_graph(
    Extension(store): Extension<Arc<MuseStore>>,
) -> Result<impl IntoResponse, StatusCode> {
    let copula = open_copula(store).await?;
    let (raw_nodes, raw_edges) = snapshot(&copula);
    let projection = project_graph(&raw_nodes, &raw_edges);
    let nodes = projection.nodes;
    let edges = projection.edges;
    let quality = projection.quality;

    let mut nbt: HashMap<String, usize> = HashMap::new();
    let mut ebt: HashMap<String, usize> = HashMap::new();
    for n in &nodes {
        *nbt.entry(format!("{:?}", n.node_type)).or_insert(0) += 1;
    }
    for e in &edges {
        *ebt.entry(format!("{:?}", e.edge_type)).or_insert(0) += 1;
    }

    let communities = CommunityDetector::detect(&nodes, &edges);
    let hs = health(&nodes, &edges);

    Ok(Json(GraphResponse {
        nodes: nodes.iter().map(node_resp).collect(),
        edges: edges.iter().map(edge_resp).collect(),
        communities: communities
            .iter()
            .map(|c| CommunityResponse {
                id: c.id.clone(),
                label: c.label.clone(),
                node_count: c.node_ids.len(),
                cohesion: c.cohesion,
                node_ids: c.node_ids.clone(),
            })
            .collect(),
        health_score: hs,
        stats: GraphStats {
            total_nodes: nodes.len(),
            total_edges: edges.len(),
            total_communities: communities.len(),
            nodes_by_type: nbt,
            edges_by_type: ebt,
            quality,
        },
    }))
}

pub async fn get_structure(
    Extension(store): Extension<Arc<MuseStore>>,
) -> Result<impl IntoResponse, StatusCode> {
    let copula = open_copula(store).await?;
    let (nodes, _) = snapshot(&copula);

    let mut groups: HashMap<String, Vec<&CopulaNode>> = HashMap::new();
    for n in &nodes {
        groups
            .entry(format!("{:?}", n.node_type))
            .or_default()
            .push(n);
    }

    let mut children: Vec<TreeNode> = groups
        .into_iter()
        .map(|(t, ns)| TreeNode {
            id: format!("type:{}", t),
            label: t.clone(),
            children: ns
                .iter()
                .map(|n| TreeNode {
                    id: n.id.clone(),
                    label: n.label.clone(),
                    children: vec![],
                })
                .collect(),
        })
        .collect();
    children.sort_by(|a, b| a.label.cmp(&b.label));
    let leaves: usize = children.iter().map(|c| c.children.len()).sum();

    Ok(Json(StructureResponse {
        tree: TreeNode {
            id: "copula://root".into(),
            label: "Copula Knowledge Graph".into(),
            children,
        },
        depth: 2,
        total_leaves: leaves,
    }))
}

pub async fn get_communities(
    Extension(store): Extension<Arc<MuseStore>>,
) -> Result<impl IntoResponse, StatusCode> {
    let copula = open_copula(store).await?;
    let (raw_nodes, raw_edges) = snapshot(&copula);
    let projection = project_graph(&raw_nodes, &raw_edges);
    let nodes = projection.nodes;
    let edges = projection.edges;
    let communities = CommunityDetector::detect(&nodes, &edges);
    Ok(Json(
        communities
            .iter()
            .map(|c| CommunityResponse {
                id: c.id.clone(),
                label: c.label.clone(),
                node_count: c.node_ids.len(),
                cohesion: c.cohesion,
                node_ids: c.node_ids.clone(),
            })
            .collect::<Vec<_>>(),
    ))
}

pub async fn get_clusters(
    Extension(store): Extension<Arc<MuseStore>>,
) -> Result<impl IntoResponse, StatusCode> {
    let copula = open_copula(store).await?;
    let (raw_nodes, raw_edges) = snapshot(&copula);
    let projection = project_graph(&raw_nodes, &raw_edges);
    let nodes = projection.nodes;
    let edges = projection.edges;
    let quality = projection.quality;
    let communities = CommunityDetector::detect(&nodes, &edges);
    let layouts = cluster_layout(&communities);
    let average_nodes_per_cluster = if communities.is_empty() {
        0.0
    } else {
        nodes.len() as f64 / communities.len() as f64
    };
    let overclustered = !communities.is_empty() && average_nodes_per_cluster < 10.0;

    Ok(Json(ClusterListResponse {
        clusters: communities
            .iter()
            .map(|community| ClusterResponse {
                id: community.id.clone(),
                name: community.label.clone(),
                node_count: community.node_ids.len(),
                edge_count: community.edge_count,
                density: community.cohesion,
                layout: layouts
                    .get(&community.id)
                    .cloned()
                    .unwrap_or(ClusterLayout {
                        x: 0.0,
                        y: 0.0,
                        radius: CLUSTER_LAYOUT_BASE_RADIUS,
                        ring: 0,
                        angle: 0.0,
                    }),
            })
            .collect(),
        total_nodes: nodes.len(),
        total_edges: edges.len(),
        total_clusters: communities.len(),
        average_nodes_per_cluster,
        overclustered,
        quality,
    }))
}

pub async fn get_relationships(
    Extension(store): Extension<Arc<MuseStore>>,
) -> Result<impl IntoResponse, StatusCode> {
    let copula = open_copula(store).await?;
    let (raw_nodes, raw_edges) = snapshot(&copula);
    let projection = project_graph(&raw_nodes, &raw_edges);
    Ok(Json(RelationshipListResponse {
        relationships: relationship_counts(&projection.edges),
        total_edges: projection.edges.len(),
    }))
}

pub async fn search(
    Extension(store): Extension<Arc<MuseStore>>,
    Query(q): Query<SearchQuery>,
) -> Result<impl IntoResponse, StatusCode> {
    let query = q.q.unwrap_or_default();
    if query.is_empty() {
        return Ok(Json(SearchResponse {
            results: vec![],
            total: 0,
            query,
            communities: vec![],
            tokens_used: None,
        }));
    }
    let copula = open_copula(store).await?;
    let engine = CopulaSearch::new(copula.clone());
    let result = engine.search(&query, 2000).await;

    // Build enriched NodeResponse from matched nodes
    let mut results: Vec<NodeResponse> = Vec::new();
    for m in &result.matched_nodes {
        if let Some(node) = copula.get_node(&m.node_id) {
            results.push(NodeResponse {
                relevance: Some(m.relevance),
                path: if m.path.is_empty() {
                    None
                } else {
                    Some(m.path.clone())
                },
                ..node_resp(node)
            });
        }
    }

    let total = results.len();
    Ok(Json(SearchResponse {
        results,
        total,
        query,
        communities: result.matched_communities,
        tokens_used: Some(result.tokens_used),
    }))
}

pub async fn get_gaps(
    Extension(store): Extension<Arc<MuseStore>>,
) -> Result<impl IntoResponse, StatusCode> {
    let copula = open_copula(store).await?;
    let (nodes, edges) = snapshot(&copula);
    let gaps = GapDetector::detect(&nodes, &edges);
    let items: Vec<GapItem> = gaps
        .iter()
        .map(|g| GapItem {
            node_id: g.node_id.clone(),
            node_type: format!("{:?}", g.node_type),
            gap_type: format!("{:?}", g.gap_type),
            severity: format!("{:?}", g.severity),
            description: g.description.clone(),
            suggestion: g.suggestion.clone(),
        })
        .collect();
    Ok(Json(GapsResponse {
        total: items.len(),
        gaps: items,
    }))
}

pub async fn get_analysis(
    Extension(store): Extension<Arc<MuseStore>>,
) -> Result<impl IntoResponse, StatusCode> {
    let copula = open_copula(store).await?;
    let (nodes, edges) = snapshot(&copula);
    let gods = GodNodeDetector::detect(&nodes, &edges, 5);
    let comms = CommunityDetector::detect(&nodes, &edges);
    let surprising = SurprisingDetector::detect(&comms, &edges);
    let lints = CopulaLinter::lint(&nodes, &edges);
    Ok(Json(AnalysisResponse {
        god_nodes: gods
            .iter()
            .map(|g| GodNodeItem {
                node_id: g.node.id.clone(),
                label: g.node.label.clone(),
                connection_count: g.incoming_edges + g.outgoing_edges,
                risk_score: g.risk_score,
            })
            .collect(),
        surprising_connections: surprising
            .iter()
            .map(|s| SurprisingItem {
                source_id: s.edge.source.clone(),
                target_id: s.edge.target.clone(),
                surprising_score: s.surprising_score,
                reason: s.reason.clone(),
            })
            .collect(),
        lint_issues: lints
            .iter()
            .map(|l| LintItem {
                severity: format!("{:?}", l.severity),
                rule: l.rule.clone(),
                description: l.description.clone(),
                location: l.location.clone(),
                fix_suggestion: l.fix_suggestion.clone(),
            })
            .collect(),
        health_score: health(&nodes, &edges),
    }))
}

pub async fn trigger_index(
    Extension(_store): Extension<Arc<MuseStore>>,
    Extension(indexing_flag): Extension<Arc<std::sync::atomic::AtomicBool>>,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    // Check if another indexing is already running
    if indexing_flag.load(std::sync::atomic::Ordering::Relaxed) {
        return Ok(Json(IndexResponse {
            success: false,
            message: "Indexing already in progress".into(),
            stats: None,
        }));
    }

    indexing_flag.store(true, std::sync::atomic::Ordering::Relaxed);
    let mut indexer = CopulaIndexer::new().await.map_err(|e| {
        indexing_flag.store(false, std::sync::atomic::Ordering::Relaxed);
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Copula indexer: {}", e),
        )
    })?;
    let result = indexer.index_smart().await.map_err(|e| {
        indexing_flag.store(false, std::sync::atomic::Ordering::Relaxed);
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Copula indexing: {}", e),
        )
    })?;
    indexing_flag.store(false, std::sync::atomic::Ordering::Relaxed);
    Ok(Json(IndexResponse {
        success: true,
        message: "Indexing completed".into(),
        stats: Some(IndexStats {
            nodes_added: result.nodes_added,
            edges_added: result.edges_added,
            duration_ms: result.duration_ms,
        }),
    }))
}

pub async fn generate_with_ai(
    Extension(store): Extension<Arc<MuseStore>>,
    Json(body): Json<AiGenerateRequest>,
) -> Result<Json<AiGenerateResponse>, (StatusCode, String)> {
    let prompt = body.prompt.trim();
    if prompt.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "prompt is required".to_string()));
    }

    let mut copula = open_copula(store).await.map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to open Copula store".to_string(),
        )
    })?;
    let fallback_anchor = copula
        .all_nodes()
        .into_iter()
        .find(|node| {
            matches!(
                node.node_type,
                NodeType::Spec | NodeType::Rule | NodeType::Concept
            )
        })
        .map(|node| node.id.clone())
        .or_else(|| copula.all_nodes().first().map(|node| node.id.clone()));
    let (nodes, edges) = build_copula_ai_generation(
        prompt,
        body.anchor_node_id.as_deref(),
        fallback_anchor.as_deref(),
    );

    copula.add_nodes_bulk(&nodes).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Copula AI node persist failed: {e}"),
        )
    })?;
    copula.add_edges_bulk(&edges).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Copula AI edge persist failed: {e}"),
        )
    })?;

    Ok(Json(AiGenerateResponse {
        success: true,
        message: format!(
            "Copula AI generated {} nodes and {} edges",
            nodes.len(),
            edges.len()
        ),
        nodes: nodes.iter().map(node_resp).collect(),
        edges: edges.iter().map(edge_resp).collect(),
    }))
}

pub async fn create_asset(
    Extension(store): Extension<Arc<MuseStore>>,
    Json(body): Json<AssetCreateRequest>,
) -> Result<(StatusCode, Json<AssetCreateResponse>), (StatusCode, String)> {
    let mut copula = open_copula(store).await.map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to open Copula store".to_string(),
        )
    })?;
    let node = asset_node_from_request(body, Utc::now())?;
    if copula.get_node(&node.id).is_some() {
        return Err((
            StatusCode::CONFLICT,
            format!("Copula asset already exists: {}", node.id),
        ));
    }

    copula.add_node(&node).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Copula asset persist failed: {e}"),
        )
    })?;

    Ok((
        StatusCode::CREATED,
        Json(AssetCreateResponse {
            success: true,
            message: format!("Copula asset created: {}", node.id),
            node: node_resp(&node),
        }),
    ))
}

pub async fn export_graph(
    Extension(store): Extension<Arc<MuseStore>>,
    Json(body): Json<ExportRequest>,
) -> Result<Json<ExportResponse>, (StatusCode, String)> {
    let format_name = body.format;
    let format = parse_export_format(&format_name).ok_or_else(|| {
        (
            StatusCode::BAD_REQUEST,
            format!("Unknown export format: {}", format_name),
        )
    })?;
    let copula = open_copula(store).await.map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to open Copula store".to_string(),
        )
    })?;
    let exporter = CopulaExporter::from_store(&copula).await;
    let output_dir = copula_export_dir().join(format_name.to_lowercase());
    exporter
        .export(format.clone(), &output_dir)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    Ok(Json(ExportResponse {
        success: true,
        message: format!(
            "{} export completed: {}",
            format_name.to_uppercase(),
            output_dir.display()
        ),
        format: format_name,
        output_dir: output_dir.display().to_string(),
        files: export_files(&format, &output_dir),
    }))
}

pub async fn share_graph(
    Extension(store): Extension<Arc<MuseStore>>,
) -> Result<Json<GraphShareResponse>, (StatusCode, String)> {
    let copula = open_copula(store).await.map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to open Copula store".to_string(),
        )
    })?;
    let exporter = CopulaExporter::from_store(&copula).await;
    let share_id = format!("share-{}", Utc::now().timestamp_micros());
    let output_dir = copula_export_dir().join("shares").join(&share_id);
    let format = ExportFormat::Html;
    exporter
        .export(format.clone(), &output_dir)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    Ok(Json(GraphShareResponse {
        success: true,
        message: format!(
            "Copula graph share artifact created: {}",
            output_dir.display()
        ),
        share_id,
        output_dir: output_dir.display().to_string(),
        files: export_files(&format, &output_dir),
    }))
}

pub async fn export_embeddings_manifest(
    Extension(store): Extension<Arc<MuseStore>>,
) -> Result<Json<EmbeddingsExportResponse>, (StatusCode, String)> {
    let copula = open_copula(store).await.map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to open Copula store".to_string(),
        )
    })?;
    let (nodes, edges) = snapshot(&copula);
    let document = build_embeddings_export_document(&nodes, &edges);
    let output_dir = copula_export_dir().join("embeddings");
    fs::create_dir_all(&output_dir).map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Create embeddings export dir: {e}"),
        )
    })?;
    let output_file = output_dir.join("assets.json");
    let json = serde_json::to_string_pretty(&document).map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Serialize embeddings export: {e}"),
        )
    })?;
    fs::write(&output_file, json).map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Write embeddings export: {e}"),
        )
    })?;

    Ok(Json(EmbeddingsExportResponse {
        success: true,
        format: "json".to_string(),
        asset_count: document.asset_count,
        node_count: document.node_count,
        edge_count: document.edge_count,
        output_file: output_file.display().to_string(),
        message: format!(
            "Copula embedding corpus exported: {}",
            output_file.display()
        ),
    }))
}

pub async fn save_snapshot(
    Extension(store): Extension<Arc<MuseStore>>,
) -> Result<Json<SnapshotSaveResponse>, (StatusCode, String)> {
    let copula = open_copula(store).await.map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to open Copula store".to_string(),
        )
    })?;
    let (nodes, edges) = snapshot(&copula);
    let manager = SnapshotManager::new(copula_snapshot_dir());
    let path = manager
        .save_snapshot(&nodes, &edges)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    Ok(Json(SnapshotSaveResponse {
        success: true,
        message: format!("Snapshot saved: {}", path.display()),
        path: path.display().to_string(),
    }))
}

pub async fn list_snapshots() -> Result<Json<SnapshotListResponse>, (StatusCode, String)> {
    let manager = SnapshotManager::new(copula_snapshot_dir());
    let snapshots = manager
        .list_snapshots(20)
        .into_iter()
        .map(|path| SnapshotSummary {
            filename: path
                .file_name()
                .map(|name| name.to_string_lossy().to_string())
                .unwrap_or_else(|| path.display().to_string()),
            path: path.display().to_string(),
        })
        .collect::<Vec<_>>();
    let total = snapshots.len();

    Ok(Json(SnapshotListResponse { snapshots, total }))
}

pub async fn diff_snapshots() -> Result<Json<SnapshotDiffResponse>, (StatusCode, String)> {
    let manager = SnapshotManager::new(copula_snapshot_dir());
    let snapshots = manager.list_snapshots(2);
    if snapshots.len() < 2 {
        return Err((
            StatusCode::NOT_FOUND,
            "Need at least two snapshots to diff".to_string(),
        ));
    }

    let after_path = &snapshots[0];
    let before_path = &snapshots[1];
    let after = manager
        .load_snapshot(after_path)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    let before = manager
        .load_snapshot(before_path)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    let diff = manager.diff(&before, &after);

    Ok(Json(SnapshotDiffResponse {
        before: before_path.display().to_string(),
        after: after_path.display().to_string(),
        nodes_added: diff.nodes_added.len(),
        nodes_removed: diff.nodes_removed.len(),
        nodes_updated: diff.nodes_updated.len(),
        edges_added: diff.edges_added.len(),
        edges_removed: diff.edges_removed.len(),
        health_delta: diff.health_delta,
    }))
}

pub async fn get_health(
    Extension(store): Extension<Arc<MuseStore>>,
) -> Result<impl IntoResponse, StatusCode> {
    let copula = open_copula(store).await?;
    let (nodes, edges) = snapshot(&copula);
    let coverage = if nodes.is_empty() {
        0.0
    } else {
        let srcs: std::collections::HashSet<&str> =
            edges.iter().map(|e| e.source.as_str()).collect();
        let tgts: std::collections::HashSet<&str> =
            edges.iter().map(|e| e.target.as_str()).collect();
        nodes
            .iter()
            .filter(|n| srcs.contains(n.id.as_str()) || tgts.contains(n.id.as_str()))
            .count() as f64
            / nodes.len() as f64
    };
    Ok(Json(HealthResponse {
        score: health(&nodes, &edges),
        total_nodes: nodes.len(),
        total_edges: edges.len(),
        coverage,
    }))
}

// -- 3-Layer Search Endpoints -----------------------------------------

/// Layer 1: Get full tree structure (~100 tokens).
/// Use this first to understand what communities exist.
pub async fn search_structure(
    Extension(store): Extension<Arc<MuseStore>>,
) -> Result<impl IntoResponse, StatusCode> {
    let copula = open_copula(store).await?;
    let engine = CopulaSearch::new(copula);
    Ok(Json(SearchStructureResponse {
        tree: engine.get_structure(),
    }))
}

/// Layer 2: Navigate to sections matching a query (~100 tokens).
/// Returns subtree sections with matching leaf nodes.
pub async fn search_navigate(
    Extension(store): Extension<Arc<MuseStore>>,
    Query(q): Query<NavigateQuery>,
) -> Result<impl IntoResponse, StatusCode> {
    let query = q.q.unwrap_or_default();
    let copula = open_copula(store).await?;
    let engine = CopulaSearch::new(copula);
    let tree_nodes = engine.navigate(&query);

    let sections: Vec<NavigateSection> = tree_nodes
        .iter()
        .map(|tn| {
            let children: Vec<NavigateLeaf> = tn
                .children
                .iter()
                .map(|leaf| NavigateLeaf {
                    title: leaf.title.clone(),
                    node_id: leaf.node_id.clone(),
                    summary: leaf.summary.clone(),
                    confidence: leaf.confidence.as_ref().map(|c| format!("{:?}", c)),
                })
                .collect();
            NavigateSection {
                title: tn.title.clone(),
                node_id: if tn.node_id.is_empty() {
                    None
                } else {
                    Some(tn.node_id.clone())
                },
                summary: tn.summary.clone(),
                children,
            }
        })
        .collect();

    Ok(Json(NavigateResponse { sections, query }))
}

/// Layer 3: Get full content for specific node IDs (~800 tokens).
/// Pass comma-separated node IDs: ?ids=gido://copula/spec/AUTH-001,gido://copula/spec/AUTH-002
pub async fn search_content(
    Extension(store): Extension<Arc<MuseStore>>,
    Query(q): Query<ContentQuery>,
) -> Result<impl IntoResponse, StatusCode> {
    let ids_str = q.ids.unwrap_or_default();
    if ids_str.is_empty() {
        return Ok(Json(ContentResponse {
            nodes: vec![],
            total: 0,
        }));
    }
    let ids: Vec<String> = ids_str
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    if ids.is_empty() {
        return Ok(Json(ContentResponse {
            nodes: vec![],
            total: 0,
        }));
    }

    let copula = open_copula(store).await?;
    let engine = CopulaSearch::new(copula);
    let content = engine.get_content(&ids).await;

    let nodes: Vec<ContentNode> = content
        .iter()
        .map(|(node, text)| ContentNode {
            id: node.id.clone(),
            label: node.label.clone(),
            node_type: format!("{:?}", node.node_type),
            confidence: format!("{:?}", node.confidence),
            summary: node.summary.clone(),
            content: text.clone(),
        })
        .collect();
    let total = nodes.len();
    Ok(Json(ContentResponse { nodes, total }))
}

// -- Config Endpoints -------------------------------------------------------

#[derive(Serialize)]
pub struct ConfigResponse {
    pub auto_index_on_start: bool,
    pub sources: Vec<SourceConfigResponse>,
}

#[derive(Serialize)]
pub struct SourceConfigResponse {
    pub name: String,
    pub path: String,
    pub language: String,
    pub enabled: bool,
}

pub async fn get_config() -> Result<Json<ConfigResponse>, (StatusCode, String)> {
    let config = gido::muse::copula::config::CopulaConfig::load_or_create();
    Ok(Json(ConfigResponse {
        auto_index_on_start: config.auto_index_on_start,
        sources: config
            .sources
            .iter()
            .map(|s| SourceConfigResponse {
                name: s.name.clone(),
                path: s.path.clone(),
                language: s.language.to_string(),
                enabled: s.enabled,
            })
            .collect(),
    }))
}

#[derive(Deserialize)]
pub struct UpdateConfigRequest {
    pub auto_index_on_start: Option<bool>,
}

pub async fn update_config(
    Json(body): Json<UpdateConfigRequest>,
) -> Result<Json<ConfigResponse>, (StatusCode, String)> {
    let mut config = gido::muse::copula::config::CopulaConfig::load_or_create();
    if let Some(auto) = body.auto_index_on_start {
        config.auto_index_on_start = auto;
    }
    config
        .save()
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(ConfigResponse {
        auto_index_on_start: config.auto_index_on_start,
        sources: config
            .sources
            .iter()
            .map(|s| SourceConfigResponse {
                name: s.name.clone(),
                path: s.path.clone(),
                language: s.language.to_string(),
                enabled: s.enabled,
            })
            .collect(),
    }))
}

#[derive(Deserialize)]
pub struct AddSourceRequest {
    pub name: String,
    pub path: String,
    pub language: String,
    pub enabled: Option<bool>,
}

pub async fn add_source(
    Json(body): Json<AddSourceRequest>,
) -> Result<Json<ConfigResponse>, (StatusCode, String)> {
    let language = parse_language(&body.language).ok_or_else(|| {
        (
            StatusCode::BAD_REQUEST,
            format!("Unknown language: {}", body.language),
        )
    })?;

    let mut config = gido::muse::copula::config::CopulaConfig::load_or_create();
    config
        .add_source(gido::muse::copula::config::SourceEntry {
            name: body.name,
            path: body.path,
            language,
            enabled: body.enabled.unwrap_or(true),
        })
        .map_err(|e| (StatusCode::CONFLICT, e))?;
    config
        .save()
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(ConfigResponse {
        auto_index_on_start: config.auto_index_on_start,
        sources: config
            .sources
            .iter()
            .map(|s| SourceConfigResponse {
                name: s.name.clone(),
                path: s.path.clone(),
                language: s.language.to_string(),
                enabled: s.enabled,
            })
            .collect(),
    }))
}

#[derive(Deserialize)]
pub struct RemoveSourceQuery {
    pub name: String,
}

pub async fn remove_source(
    Query(q): Query<RemoveSourceQuery>,
) -> Result<Json<ConfigResponse>, (StatusCode, String)> {
    let mut config = gido::muse::copula::config::CopulaConfig::load_or_create();
    if !config.remove_source(&q.name) {
        return Err((
            StatusCode::NOT_FOUND,
            format!("Source '{}' not found", q.name),
        ));
    }
    config
        .save()
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(ConfigResponse {
        auto_index_on_start: config.auto_index_on_start,
        sources: config
            .sources
            .iter()
            .map(|s| SourceConfigResponse {
                name: s.name.clone(),
                path: s.path.clone(),
                language: s.language.to_string(),
                enabled: s.enabled,
            })
            .collect(),
    }))
}

#[derive(Deserialize)]
pub struct BrowseQuery {
    pub path: Option<String>,
    pub depth: Option<usize>,
}

pub async fn browse_directory(
    Query(q): Query<BrowseQuery>,
) -> Result<Json<Vec<gido::muse::copula::config::DirEntry>>, (StatusCode, String)> {
    use gido::gido_paths;
    use gido::muse::copula::config::browse_dir;

    let project_root = gido_paths::project_root();
    let base = safe_browse_base(&project_root, q.path.as_deref())?;
    let depth = q.depth.unwrap_or(2).min(4);
    Ok(Json(browse_dir(&base, depth)))
}

fn safe_browse_base(
    project_root: &Path,
    requested: Option<&str>,
) -> Result<PathBuf, (StatusCode, String)> {
    let root = project_root.canonicalize().map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Project root is not readable: {e}"),
        )
    })?;

    let candidate = match requested.map(str::trim).filter(|path| !path.is_empty()) {
        Some(path) => {
            if path.contains('\\') {
                return Err((
                    StatusCode::BAD_REQUEST,
                    "Browse path must use forward slashes".to_string(),
                ));
            }
            let path = PathBuf::from(path);
            if path.is_absolute() {
                path
            } else {
                project_root.join(path)
            }
        }
        None => project_root.to_path_buf(),
    };

    let canonical = candidate
        .canonicalize()
        .map_err(|_| (StatusCode::NOT_FOUND, "Browse path not found".to_string()))?;

    if canonical.starts_with(&root) {
        Ok(canonical)
    } else {
        Err((
            StatusCode::BAD_REQUEST,
            "Browse path must stay inside the project root".to_string(),
        ))
    }
}

fn parse_language(s: &str) -> Option<gido::muse::copula::config::SourceLanguage> {
    use gido::muse::copula::config::SourceLanguage;
    match s.to_lowercase().as_str() {
        "rust" => Some(SourceLanguage::Rust),
        "typescript" => Some(SourceLanguage::Typescript),
        "javascript" | "js" => Some(SourceLanguage::Javascript),
        "markdown" | "md" => Some(SourceLanguage::Markdown),
        "python" | "py" => Some(SourceLanguage::Python),
        "generic" | "auto" => Some(SourceLanguage::Generic),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;
    use gido::muse::copula::community::Community;

    fn make_node(id: &str, label: &str, confidence_score: f64) -> CopulaNode {
        CopulaNode {
            id: id.to_string(),
            label: label.to_string(),
            node_type: NodeType::Concept,
            confidence: Confidence::Inferred,
            confidence_score,
            source: "test".to_string(),
            domain: "network".to_string(),
            community: None,
            tier: None,
            summary: format!("{label} summary"),
            fingerprint: None,
            created_at: "2026-05-25T00:00:00Z".to_string(),
            updated_at: "2026-05-25T00:00:00Z".to_string(),
        }
    }

    fn make_edge(id: &str, source: &str, target: &str) -> CopulaEdge {
        CopulaEdge {
            id: id.to_string(),
            source: source.to_string(),
            target: target.to_string(),
            edge_type: EdgeType::RelatedTo,
            confidence: Confidence::Inferred,
            confidence_score: 0.6,
            evidence: None,
            created_at: "2026-05-25T00:00:00Z".to_string(),
        }
    }

    fn make_typed_edge(id: &str, edge_type: EdgeType) -> CopulaEdge {
        CopulaEdge {
            edge_type,
            ..make_edge(id, "a", "b")
        }
    }

    #[test]
    fn test_safe_browse_base_accepts_project_relative_paths() {
        let root = tempfile::tempdir().expect("root tempdir");
        let src = root.path().join("src");
        std::fs::create_dir_all(&src).expect("src dir");

        assert_eq!(
            safe_browse_base(root.path(), Some("src")).expect("safe browse path"),
            src.canonicalize().expect("canonical src")
        );
    }

    #[test]
    fn test_safe_browse_base_rejects_paths_outside_project() {
        let root = tempfile::tempdir().expect("root tempdir");
        let outside = tempfile::tempdir().expect("outside tempdir");

        let outside_err =
            safe_browse_base(root.path(), Some(outside.path().to_string_lossy().as_ref()))
                .expect_err("outside absolute path should fail");
        assert_eq!(outside_err.0, StatusCode::BAD_REQUEST);

        let parent_err =
            safe_browse_base(root.path(), Some("..")).expect_err("parent path should fail");
        assert_eq!(parent_err.0, StatusCode::BAD_REQUEST);
    }

    #[test]
    fn test_safe_browse_base_rejects_backslash_paths() {
        let root = tempfile::tempdir().expect("root tempdir");

        let err =
            safe_browse_base(root.path(), Some(r"src\main.rs")).expect_err("backslash path fails");
        assert_eq!(err.0, StatusCode::BAD_REQUEST);
    }

    #[test]
    fn test_project_graph_filters_orphan_nodes() {
        let nodes = vec![
            make_node("a", "Auth Service", 0.8),
            make_node("b", "Token Store", 0.8),
            make_node("orphan", "Unused Temp", 0.8),
        ];
        let edges = vec![make_edge("e1", "a", "b")];

        let projected = project_graph(&nodes, &edges);

        assert_eq!(projected.nodes.len(), 2);
        assert_eq!(projected.edges.len(), 1);
        assert_eq!(projected.quality.orphan_nodes_filtered, 1);
        assert!(projected.nodes.iter().all(|node| node.id != "orphan"));
    }

    #[test]
    fn test_project_graph_merges_normalized_duplicate_entities() {
        let nodes = vec![
            make_node("ip-dot", "192.168.0.1", 0.5),
            make_node("ip-dash", "192-168-0-1", 0.7),
            make_node("gateway", "Gateway Service", 0.8),
        ];
        let edges = vec![make_edge("e1", "ip-dash", "gateway")];

        let projected = project_graph(&nodes, &edges);

        assert_eq!(projected.quality.duplicate_nodes_merged, 1);
        assert_eq!(projected.nodes.len(), 2);
        assert!(projected.nodes.iter().any(|node| node.id == "ip-dash"));
        assert!(!projected.nodes.iter().any(|node| node.id == "ip-dot"));
        assert_eq!(projected.edges[0].source, "ip-dash");
        assert_eq!(projected.edges[0].target, "gateway");
    }

    #[test]
    fn test_project_graph_filters_low_value_degree_one_nodes() {
        let nodes = vec![
            make_node("signal", "Feature Hub", 0.8),
            make_node("noise", "42", 0.2),
        ];
        let edges = vec![make_edge("e1", "noise", "signal")];

        let projected = project_graph(&nodes, &edges);

        assert_eq!(projected.nodes.len(), 0);
        assert_eq!(projected.edges.len(), 0);
        assert_eq!(projected.quality.low_value_nodes_filtered, 1);
        assert_eq!(projected.quality.dangling_edges_filtered, 1);
    }

    #[test]
    fn test_cluster_layout_is_deterministic_and_size_aware() {
        let communities = vec![
            Community {
                id: "small".to_string(),
                label: "Small".to_string(),
                node_ids: vec!["a".to_string()],
                cohesion: 1.0,
                edge_count: 0,
                cross_edges: 0,
            },
            Community {
                id: "large".to_string(),
                label: "Large".to_string(),
                node_ids: vec![
                    "a".to_string(),
                    "b".to_string(),
                    "c".to_string(),
                    "d".to_string(),
                ],
                cohesion: 1.0,
                edge_count: 3,
                cross_edges: 0,
            },
        ];

        let layouts = cluster_layout(&communities);

        let large = layouts.get("large").expect("large layout");
        let small = layouts.get("small").expect("small layout");
        assert_eq!(large.ring, 0);
        assert_eq!(large.x, 0.0);
        assert_eq!(large.y, 0.0);
        assert!(large.radius > small.radius);
        assert_eq!(small.ring, 1);
    }

    #[test]
    fn test_relationship_counts_groups_edges_by_type() {
        let relationships = relationship_counts(&[
            make_typed_edge("e1", EdgeType::Implements),
            make_typed_edge("e2", EdgeType::RelatedTo),
            make_typed_edge("e3", EdgeType::Implements),
        ]);

        assert_eq!(
            relationships,
            vec![
                RelationshipResponse {
                    relationship_type: "Implements".to_string(),
                    count: 2,
                },
                RelationshipResponse {
                    relationship_type: "RelatedTo".to_string(),
                    count: 1,
                },
            ]
        );
    }

    #[test]
    fn test_asset_node_from_request_generates_scoped_id_and_defaults() {
        let now = Utc.with_ymd_and_hms(2026, 1, 2, 3, 4, 5).unwrap();
        let node = asset_node_from_request(
            AssetCreateRequest {
                id: None,
                label: " Auth Flow! ".to_string(),
                node_type: None,
                domain: None,
                summary: None,
                source: None,
                tier: None,
                confidence: None,
                confidence_score: None,
            },
            now,
        )
        .expect("asset request should produce a node");

        assert!(node.id.starts_with("gido://copula/asset/auth-flow-"));
        assert_eq!(node.label, "Auth Flow!");
        assert_eq!(node.node_type, NodeType::Concept);
        assert_eq!(node.confidence, Confidence::Inferred);
        assert_eq!(node.confidence_score, Confidence::Inferred.default_score());
        assert_eq!(node.domain, "manual");
        assert_eq!(node.source, "copula-assets-api");
        assert_eq!(node.summary, "Manual Copula asset");
        assert_eq!(node.created_at, node.updated_at);
    }

    #[test]
    fn test_asset_node_from_request_rejects_invalid_scope_and_confidence() {
        let now = Utc.with_ymd_and_hms(2026, 1, 2, 3, 4, 5).unwrap();
        let invalid_scope = asset_node_from_request(
            AssetCreateRequest {
                id: Some("gido://copula/spec/AUTH".to_string()),
                label: "Auth".to_string(),
                node_type: None,
                domain: None,
                summary: None,
                source: None,
                tier: None,
                confidence: None,
                confidence_score: None,
            },
            now,
        )
        .unwrap_err();
        assert_eq!(invalid_scope.0, StatusCode::BAD_REQUEST);

        let invalid_confidence = asset_node_from_request(
            AssetCreateRequest {
                id: None,
                label: "Auth".to_string(),
                node_type: None,
                domain: None,
                summary: None,
                source: None,
                tier: None,
                confidence: Some(Confidence::Extracted),
                confidence_score: Some(0.9),
            },
            now,
        )
        .unwrap_err();
        assert_eq!(invalid_confidence.0, StatusCode::BAD_REQUEST);
    }

    #[test]
    fn test_embeddings_export_document_uses_graph_assets() {
        let nodes = vec![make_node("auth", "Auth Flow", 0.8)];
        let edges = vec![make_typed_edge("e1", EdgeType::Implements)];

        let document = build_embeddings_export_document(&nodes, &edges);

        assert_eq!(document.asset_count, 1);
        assert_eq!(document.node_count, 1);
        assert_eq!(document.edge_count, 1);
        assert_eq!(document.assets[0].id, "auth");
        assert!(document.assets[0].text.contains("Auth Flow"));
        assert_eq!(
            document.relationships,
            vec![RelationshipResponse {
                relationship_type: "Implements".to_string(),
                count: 1,
            }]
        );
    }

    #[test]
    fn test_copula_ai_generation_persists_connected_graph_shape() {
        let (nodes, edges) = build_copula_ai_generation(
            "GIDO Copula 지식그래프 검색 연동",
            Some("gido://copula/spec/ANCHOR"),
            None,
        );

        assert_eq!(nodes.len(), 3);
        assert_eq!(edges.len(), 3);
        assert!(nodes.iter().any(|node| node.node_type == NodeType::Spec));
        assert!(nodes.iter().any(|node| node.node_type == NodeType::Code));
        assert!(nodes.iter().any(|node| node.node_type == NodeType::Metric));
        assert!(nodes.iter().all(|node| node.source == "copula-ai"));
        assert!(edges
            .iter()
            .any(|edge| edge.edge_type == EdgeType::Implements));
        assert!(edges
            .iter()
            .any(|edge| edge.edge_type == EdgeType::ValidatedBy));
        assert!(edges
            .iter()
            .any(|edge| edge.source == "gido://copula/spec/ANCHOR"));
    }

    #[test]
    fn test_copula_ai_generation_uses_fallback_anchor() {
        let (nodes, edges) = build_copula_ai_generation(
            "스폰테 연계정보",
            None,
            Some("gido://copula/concept/SPONTE"),
        );

        assert_eq!(nodes[0].domain, "Sponte");
        assert!(edges
            .iter()
            .any(|edge| edge.source == "gido://copula/concept/SPONTE"));
    }
}
