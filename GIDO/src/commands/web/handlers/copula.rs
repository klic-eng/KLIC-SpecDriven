//! Copula Knowledge Graph API Handlers
//!
//! REST API endpoints for the Copula knowledge accumulation engine.

use axum::{
    extract::{Extension, Query},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use gido::muse::copula::community::CommunityDetector;
use gido::muse::copula::gaps::GapDetector;
use gido::muse::copula::god_nodes::GodNodeDetector;
use gido::muse::copula::indexer::CopulaIndexer;
use gido::muse::copula::lint::CopulaLinter;
use gido::muse::copula::search::CopulaSearch;
use gido::muse::copula::store::CopulaStore;
use gido::muse::copula::surprising::SurprisingDetector;
use gido::muse::copula::types::CopulaEdge;
use gido::muse::copula::types::CopulaNode;
use gido::muse::memvid_store::MuseStore;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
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
pub struct GraphStats {
    pub total_nodes: usize,
    pub total_edges: usize,
    pub total_communities: usize,
    pub nodes_by_type: HashMap<String, usize>,
    pub edges_by_type: HashMap<String, usize>,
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

#[derive(Serialize)]
pub struct HealthResponse {
    pub score: f64,
    pub total_nodes: usize,
    pub total_edges: usize,
    pub coverage: f64,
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

// -- Handlers ---------------------------------------------------------------

pub async fn get_graph(
    Extension(store): Extension<Arc<MuseStore>>,
) -> Result<impl IntoResponse, StatusCode> {
    let copula = open_copula(store).await?;
    let (nodes, edges) = snapshot(&copula);

    let mut nbt: HashMap<String, usize> = HashMap::new();
    let mut ebt: HashMap<String, usize> = HashMap::new();
    for n in &nodes { *nbt.entry(format!("{:?}", n.node_type)).or_insert(0) += 1; }
    for e in &edges { *ebt.entry(format!("{:?}", e.edge_type)).or_insert(0) += 1; }

    let communities = CommunityDetector::detect(&nodes, &edges);
    let hs = health(&nodes, &edges);

    Ok(Json(GraphResponse {
        nodes: nodes.iter().map(node_resp).collect(),
        edges: edges.iter().map(edge_resp).collect(),
        communities: communities.iter().map(|c| CommunityResponse {
            id: c.id.clone(), label: c.label.clone(),
            node_count: c.node_ids.len(), cohesion: c.cohesion,
            node_ids: c.node_ids.clone(),
        }).collect(),
        health_score: hs,
        stats: GraphStats {
            total_nodes: nodes.len(), total_edges: edges.len(),
            total_communities: communities.len(), nodes_by_type: nbt, edges_by_type: ebt,
        },
    }))
}

pub async fn get_structure(
    Extension(store): Extension<Arc<MuseStore>>,
) -> Result<impl IntoResponse, StatusCode> {
    let copula = open_copula(store).await?;
    let (nodes, _) = snapshot(&copula);

    let mut groups: HashMap<String, Vec<&CopulaNode>> = HashMap::new();
    for n in &nodes { groups.entry(format!("{:?}", n.node_type)).or_default().push(n); }

    let mut children: Vec<TreeNode> = groups.into_iter()
        .map(|(t, ns)| TreeNode {
            id: format!("type:{}", t), label: t.clone(),
            children: ns.iter().map(|n| TreeNode {
                id: n.id.clone(), label: n.label.clone(), children: vec![],
            }).collect(),
        }).collect();
    children.sort_by(|a, b| a.label.cmp(&b.label));
    let leaves: usize = children.iter().map(|c| c.children.len()).sum();

    Ok(Json(StructureResponse {
        tree: TreeNode { id: "copula://root".into(), label: "Copula Knowledge Graph".into(), children },
        depth: 2, total_leaves: leaves,
    }))
}

pub async fn get_communities(
    Extension(store): Extension<Arc<MuseStore>>,
) -> Result<impl IntoResponse, StatusCode> {
    let copula = open_copula(store).await?;
    let (nodes, edges) = snapshot(&copula);
    let communities = CommunityDetector::detect(&nodes, &edges);
    Ok(Json(communities.iter().map(|c| CommunityResponse {
        id: c.id.clone(), label: c.label.clone(),
        node_count: c.node_ids.len(), cohesion: c.cohesion,
        node_ids: c.node_ids.clone(),
    }).collect::<Vec<_>>()))
}

pub async fn search(
    Extension(store): Extension<Arc<MuseStore>>,
    Query(q): Query<SearchQuery>,
) -> Result<impl IntoResponse, StatusCode> {
    let query = q.q.unwrap_or_default();
    if query.is_empty() {
        return Ok(Json(SearchResponse {
            results: vec![], total: 0, query,
            communities: vec![], tokens_used: None,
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
                path: if m.path.is_empty() { None } else { Some(m.path.clone()) },
                ..node_resp(&node)
            });
        }
    }

    let total = results.len();
    Ok(Json(SearchResponse {
        results, total, query,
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
    let items: Vec<GapItem> = gaps.iter().map(|g| GapItem {
        node_id: g.node_id.clone(), node_type: format!("{:?}", g.node_type),
        gap_type: format!("{:?}", g.gap_type), severity: format!("{:?}", g.severity),
        description: g.description.clone(), suggestion: g.suggestion.clone(),
    }).collect();
    Ok(Json(GapsResponse { total: items.len(), gaps: items }))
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
        god_nodes: gods.iter().map(|g| GodNodeItem {
            node_id: g.node.id.clone(), label: g.node.label.clone(),
            connection_count: g.incoming_edges + g.outgoing_edges, risk_score: g.risk_score,
        }).collect(),
        surprising_connections: surprising.iter().map(|s| SurprisingItem {
            source_id: s.edge.source.clone(), target_id: s.edge.target.clone(),
            surprising_score: s.surprising_score, reason: s.reason.clone(),
        }).collect(),
        lint_issues: lints.iter().map(|l| LintItem {
            severity: format!("{:?}", l.severity), rule: l.rule.clone(),
            description: l.description.clone(), location: l.location.clone(),
            fix_suggestion: l.fix_suggestion.clone(),
        }).collect(),
        health_score: health(&nodes, &edges),
    }))
}

pub async fn trigger_index(
    Extension(_store): Extension<Arc<MuseStore>>,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    let mut indexer = CopulaIndexer::new().await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Copula indexer: {}", e)))?;
    let result = indexer.index_full().await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Copula indexing: {}", e)))?;
    Ok(Json(IndexResponse {
        success: true, message: "Indexing completed".into(),
        stats: Some(IndexStats {
            nodes_added: result.nodes_added, edges_added: result.edges_added,
            duration_ms: result.duration_ms,
        }),
    }))
}

pub async fn get_health(
    Extension(store): Extension<Arc<MuseStore>>,
) -> Result<impl IntoResponse, StatusCode> {
    let copula = open_copula(store).await?;
    let (nodes, edges) = snapshot(&copula);
    let coverage = if nodes.is_empty() { 0.0 } else {
        let srcs: std::collections::HashSet<&str> = edges.iter().map(|e| e.source.as_str()).collect();
        let tgts: std::collections::HashSet<&str> = edges.iter().map(|e| e.target.as_str()).collect();
        nodes.iter().filter(|n| srcs.contains(n.id.as_str()) || tgts.contains(n.id.as_str())).count() as f64 / nodes.len() as f64
    };
    Ok(Json(HealthResponse {
        score: health(&nodes, &edges), total_nodes: nodes.len(),
        total_edges: edges.len(), coverage,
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

    let sections: Vec<NavigateSection> = tree_nodes.iter().map(|tn| {
        let children: Vec<NavigateLeaf> = tn.children.iter().map(|leaf| NavigateLeaf {
            title: leaf.title.clone(),
            node_id: leaf.node_id.clone(),
            summary: leaf.summary.clone(),
            confidence: leaf.confidence.as_ref().map(|c| format!("{:?}", c)),
        }).collect();
        NavigateSection {
            title: tn.title.clone(),
            node_id: if tn.node_id.is_empty() { None } else { Some(tn.node_id.clone()) },
            summary: tn.summary.clone(),
            children,
        }
    }).collect();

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
        return Ok(Json(ContentResponse { nodes: vec![], total: 0 }));
    }
    let ids: Vec<String> = ids_str.split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    if ids.is_empty() {
        return Ok(Json(ContentResponse { nodes: vec![], total: 0 }));
    }

    let copula = open_copula(store).await?;
    let engine = CopulaSearch::new(copula);
    let content = engine.get_content(&ids).await;

    let nodes: Vec<ContentNode> = content.iter().map(|(node, text)| ContentNode {
        id: node.id.clone(),
        label: node.label.clone(),
        node_type: format!("{:?}", node.node_type),
        confidence: format!("{:?}", node.confidence),
        summary: node.summary.clone(),
        content: text.clone(),
    }).collect();
    let total = nodes.len();
    Ok(Json(ContentResponse { nodes, total }))
}
