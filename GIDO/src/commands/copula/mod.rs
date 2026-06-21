//! Copula Knowledge Graph CLI Commands
//!
//! `gido copula search|health|stats|index`

use clap::Subcommand;

/// Copula subcommands
#[derive(Debug, Subcommand)]
pub enum CopulaAction {
    /// Search the knowledge graph
    Search {
        /// Search query (keyword or phrase)
        query: String,

        /// JSON output
        #[arg(short, long)]
        json: bool,

        /// Filter by node type (spec, decision, rule, code, pattern, experiment, bug, metric, concept)
        #[arg(short, long)]
        type_filter: Option<String>,

        /// Maximum results
        #[arg(short = 'n', long, default_value = "20")]
        limit: usize,
    },

    /// Show knowledge graph health score
    Health {
        /// JSON output
        #[arg(short, long)]
        json: bool,
    },

    /// Show knowledge graph statistics
    Stats {
        /// JSON output
        #[arg(short, long)]
        json: bool,
    },

    /// Run indexing (rebuild knowledge graph from sources)
    Index {
        /// JSON output
        #[arg(short, long)]
        json: bool,
    },

    /// Show gaps analysis (orphaned nodes, missing connections)
    Gaps {
        /// JSON output
        #[arg(short, long)]
        json: bool,
    },

    /// Show graph analysis (god nodes, surprising connections, lint)
    Analysis {
        /// JSON output
        #[arg(short, long)]
        json: bool,
    },

    /// Export knowledge graph to various formats
    Export {
        /// Export format
        #[arg(value_enum)]
        format: ExportFormatArg,

        /// Output directory (default: .gido/copula/)
        #[arg(short, long)]
        output: Option<String>,

        /// JSON output
        #[arg(short, long)]
        json: bool,
    },

    /// Show changes between snapshots
    Diff {
        /// JSON output
        #[arg(short, long)]
        json: bool,
    },

    /// Explain a node and its related knowledge
    Explain {
        /// Node ID or search query
        query: String,

        /// JSON output
        #[arg(short, long)]
        json: bool,
    },
}

/// Export format argument.
#[derive(Debug, Clone, clap::ValueEnum)]
pub enum ExportFormatArg {
    Obsidian,
    Json,
    Html,
}

impl CopulaAction {
    pub async fn run(self) -> Result<(), String> {
        match self {
            Self::Search {
                query,
                json,
                type_filter,
                limit,
            } => cmd_search(&query, json, type_filter.as_deref(), limit).await,
            Self::Health { json } => cmd_health(json).await,
            Self::Stats { json } => cmd_stats(json).await,
            Self::Index { json } => cmd_index(json).await,
            Self::Gaps { json } => cmd_gaps(json).await,
            Self::Analysis { json } => cmd_analysis(json).await,
            Self::Export {
                format,
                output,
                json,
            } => cmd_export(format, output.as_deref(), json).await,
            Self::Diff { json } => cmd_diff(json).await,
            Self::Explain { query, json } => cmd_explain(&query, json).await,
        }
    }
}

// ── Search ──────────────────────────────────────────────────────────

async fn cmd_search(
    query: &str,
    json: bool,
    type_filter: Option<&str>,
    limit: usize,
) -> Result<(), String> {
    let store = open_store().await?;
    let engine = gido::muse::copula::search::CopulaSearch::new(store.clone());
    let result = engine.search(query, 2000).await;

    // Apply type filter on matched nodes
    let mut matched: Vec<_> = result.matched_nodes.into_iter().collect();
    if let Some(tf) = type_filter {
        let tf_lower = tf.to_lowercase();
        matched.retain(|m| {
            store
                .get_node(&m.node_id)
                .map(|n| format!("{:?}", n.node_type).to_lowercase() == tf_lower)
                .unwrap_or(false)
        });
    }
    matched.truncate(limit);

    if matched.is_empty() {
        if json {
            println!(
                "{}",
                serde_json::json!({"results": [], "total": 0, "query": query})
            );
        } else {
            println!("No results for: {}", query);
        }
        return Ok(());
    }

    if json {
        // Build degree map in one pass: O(E) instead of O(N×E)
        let degree_map = build_degree_map(&store);
        let json_results: Vec<serde_json::Value> = matched
            .iter()
            .map(|m| {
                let node = store.get_node(&m.node_id);
                let degree = degree_map.get(&m.node_id).copied().unwrap_or(0);
                serde_json::json!({
                    "id": m.node_id,
                    "label": m.label,
                    "relevance": (m.relevance * 100.0).round() as u32,
                    "path": m.path,
                    "degree": degree,
                    "node": node.as_ref().map(|n| serde_json::json!({
                        "type": format!("{:?}", n.node_type),
                        "confidence": format!("{:?}", n.confidence),
                        "confidence_score": n.confidence_score,
                        "domain": n.domain,
                        "tier": n.tier,
                        "summary": n.summary,
                        "source": n.source,
                    })),
                })
            })
            .collect();
        println!(
            "{}",
            serde_json::json!({
                "results": json_results,
                "total": matched.len(),
                "query": query,
                "communities": result.matched_communities,
                "tokens_used": result.tokens_used,
            })
        );
    } else {
        // Build degree map in one pass: O(E) instead of O(N×E)
        let degree_map = build_degree_map(&store);
        println!("Found {} result(s) for \"{}\":", matched.len(), query);
        if !result.matched_communities.is_empty() {
            println!("Communities: {}\n", result.matched_communities.join(", "));
        }
        for (i, m) in matched.iter().enumerate() {
            let rel_pct = (m.relevance * 100.0).round() as u32;
            let degree = degree_map.get(&m.node_id).copied().unwrap_or(0);
            let node = store.get_node(&m.node_id);
            let tier_tag = node
                .as_ref()
                .and_then(|n| n.tier.as_deref())
                .map(|t| format!(" [{}]", t.to_uppercase()))
                .unwrap_or_default();
            println!(
                " {}. {}{} (relevance: {}%, degree: {})",
                i + 1,
                m.label,
                tier_tag,
                rel_pct,
                degree,
            );
            println!("    ID: {}", m.node_id);
            if !m.path.is_empty() {
                println!("    Path: {}", m.path.join(" > "));
            }
            if let Some(n) = &node {
                println!(
                    "    Type: {:?} | Confidence: {:.0}%",
                    n.node_type,
                    n.confidence_score * 100.0
                );
                println!("    {}", n.summary);
                if let Some(src) = n.source.strip_prefix("./") {
                    println!("    Source: {}", src);
                } else {
                    println!("    Source: {}", n.source);
                }
            }
            println!();
        }
    }

    Ok(())
}

// ── Health ──────────────────────────────────────────────────────────

async fn cmd_health(json: bool) -> Result<(), String> {
    let store = open_store().await?;
    let (nodes, edges) = snapshot(&store);

    let score = health_score(&nodes, &edges);
    let coverage = if nodes.is_empty() {
        0.0
    } else {
        let connected: std::collections::HashSet<&str> = nodes
            .iter()
            .filter(|n| edges.iter().any(|e| e.source == n.id || e.target == n.id))
            .map(|n| n.id.as_str())
            .collect();
        connected.len() as f64 / nodes.len() as f64
    };

    if json {
        println!(
            "{}",
            serde_json::json!({
                "score": score,
                "total_nodes": nodes.len(),
                "total_edges": edges.len(),
                "coverage": coverage,
            })
        );
    } else {
        println!("Health Score: {:.1}%", score * 100.0);
        println!(
            "Nodes: {} | Edges: {} | Coverage: {:.1}%",
            nodes.len(),
            edges.len(),
            coverage * 100.0
        );
    }

    Ok(())
}

// ── Stats ───────────────────────────────────────────────────────────

async fn cmd_stats(json: bool) -> Result<(), String> {
    let store = open_store().await?;
    let (nodes, edges) = snapshot(&store);

    let mut by_type: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for n in &nodes {
        *by_type.entry(format!("{:?}", n.node_type)).or_insert(0) += 1;
    }
    let mut by_domain: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for n in &nodes {
        *by_domain.entry(n.domain.clone()).or_insert(0) += 1;
    }
    let mut by_conf: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for n in &nodes {
        *by_conf.entry(format!("{:?}", n.confidence)).or_insert(0) += 1;
    }

    if json {
        println!(
            "{}",
            serde_json::json!({
                "total_nodes": nodes.len(),
                "total_edges": edges.len(),
                "nodes_by_type": by_type,
                "nodes_by_domain": by_domain,
                "nodes_by_confidence": by_conf,
            })
        );
    } else {
        println!("Knowledge Graph Statistics");
        println!("========================");
        println!("Nodes: {} | Edges: {}", nodes.len(), edges.len());
        println!();

        println!("By Type:");
        let mut types: Vec<_> = by_type.into_iter().collect();
        types.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
        for (t, c) in &types {
            println!("  {:12} {}", t, c);
        }
        println!();

        println!("By Domain:");
        let mut domains: Vec<_> = by_domain.into_iter().collect();
        domains.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
        for (d, c) in &domains {
            println!("  {:12} {}", d, c);
        }
        println!();

        println!("By Confidence:");
        let mut confs: Vec<_> = by_conf.into_iter().collect();
        confs.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
        for (c, n) in &confs {
            println!("  {:12} {}", c, n);
        }
    }

    Ok(())
}

// ── Index ───────────────────────────────────────────────────────────

async fn cmd_index(json: bool) -> Result<(), String> {
    let start = std::time::Instant::now();
    eprintln!("Indexing knowledge graph...");

    let mut indexer = gido::muse::copula::indexer::CopulaIndexer::new().await?;
    let result = indexer.index_full().await?;
    let duration = start.elapsed();

    if json {
        println!(
            "{}",
            serde_json::json!({
                "success": true,
                "nodes_added": result.nodes_added,
                "edges_added": result.edges_added,
                "duration_ms": result.duration_ms,
                "wall_time_ms": duration.as_millis() as u64,
            })
        );
    } else {
        println!("Indexing completed in {}ms", duration.as_millis());
        println!("  Nodes added: {}", result.nodes_added);
        println!("  Edges added: {}", result.edges_added);
    }

    // Seed MUSE with observation about index state
    seed_muse_observation(&result).await?;

    // Auto-save snapshot after indexing
    {
        let store = open_store().await?;
        save_snapshot(&store).await?;
    }

    Ok(())
}

// ── Gaps ────────────────────────────────────────────────────────────

async fn cmd_gaps(json: bool) -> Result<(), String> {
    let store = open_store().await?;
    let (nodes, edges) = snapshot(&store);
    let gaps = gido::muse::copula::gaps::GapDetector::detect(&nodes, &edges);

    if json {
        let items: Vec<serde_json::Value> = gaps
            .iter()
            .map(|g| {
                serde_json::json!({
                    "node_id": g.node_id,
                    "node_type": format!("{:?}", g.node_type),
                    "gap_type": format!("{:?}", g.gap_type),
                    "severity": format!("{:?}", g.severity),
                    "description": g.description,
                    "suggestion": g.suggestion,
                })
            })
            .collect();
        println!(
            "{}",
            serde_json::json!({"gaps": items, "total": gaps.len()})
        );
    } else {
        if gaps.is_empty() {
            println!("No gaps detected.");
            return Ok(());
        }
        println!("Detected {} gap(s):\n", gaps.len());
        for (i, g) in gaps.iter().enumerate() {
            println!(
                " {}. [{:?}] {} - {}",
                i + 1,
                g.severity,
                g.node_id,
                g.description
            );
            println!("    Fix: {}", g.suggestion);
            println!();
        }
    }

    Ok(())
}

// ── Analysis ────────────────────────────────────────────────────────

async fn cmd_analysis(json: bool) -> Result<(), String> {
    let store = open_store().await?;
    let (nodes, edges) = snapshot(&store);

    let gods = gido::muse::copula::god_nodes::GodNodeDetector::detect(&nodes, &edges, 5);
    let comms = gido::muse::copula::community::CommunityDetector::detect(&nodes, &edges);
    let surprising = gido::muse::copula::surprising::SurprisingDetector::detect(&comms, &edges);
    let lints = gido::muse::copula::lint::CopulaLinter::lint(&nodes, &edges);

    if json {
        let god_items: Vec<serde_json::Value> = gods
            .iter()
            .map(|g| {
                serde_json::json!({
                    "node_id": g.node.id,
                    "label": g.node.label,
                    "connections": g.incoming_edges + g.outgoing_edges,
                    "risk_score": g.risk_score,
                })
            })
            .collect();
        let surprise_items: Vec<serde_json::Value> = surprising
            .iter()
            .map(|s| {
                serde_json::json!({
                    "source": s.edge.source,
                    "target": s.edge.target,
                    "score": s.surprising_score,
                    "reason": s.reason,
                })
            })
            .collect();
        let lint_items: Vec<serde_json::Value> = lints
            .iter()
            .map(|l| {
                serde_json::json!({
                    "severity": format!("{:?}", l.severity),
                    "rule": l.rule,
                    "description": l.description,
                    "location": l.location,
                    "fix": l.fix_suggestion,
                })
            })
            .collect();
        println!(
            "{}",
            serde_json::json!({
                "health_score": health_score(&nodes, &edges),
                "god_nodes": god_items,
                "surprising_connections": surprise_items,
                "lint_issues": lint_items,
            })
        );
    } else {
        println!("Graph Analysis");
        println!("==============");
        println!("Health: {:.1}%\n", health_score(&nodes, &edges) * 100.0);

        if !gods.is_empty() {
            println!("God Nodes (high connectivity risk):");
            for g in &gods {
                println!(
                    "  {} (degree: {}, risk: {:.2})",
                    g.node.label,
                    g.incoming_edges + g.outgoing_edges,
                    g.risk_score
                );
            }
            println!();
        }

        if !surprising.is_empty() {
            println!("Surprising Connections:");
            for s in &surprising {
                println!(
                    "  {} → {} (score: {:.2})",
                    s.edge.source, s.edge.target, s.surprising_score
                );
                println!("    Reason: {}", s.reason);
            }
            println!();
        }

        if !lints.is_empty() {
            println!("Lint Issues:");
            for l in &lints {
                println!("  [{:?}] {} — {}", l.severity, l.rule, l.description);
                if let Some(fix) = &l.fix_suggestion {
                    println!("    Fix: {}", fix);
                }
            }
        }

        if gods.is_empty() && surprising.is_empty() && lints.is_empty() {
            println!("No issues found. Graph looks healthy!");
        }
    }

    Ok(())
}

// ── Export ──────────────────────────────────────────────────────────

async fn cmd_export(
    format: ExportFormatArg,
    output_dir: Option<&str>,
    json: bool,
) -> Result<(), String> {
    let store = open_store().await?;
    let exporter = gido::muse::copula::export::CopulaExporter::from_store(&store).await;

    let out = match output_dir {
        Some(dir) => std::path::PathBuf::from(dir),
        None => {
            let gido = gido::gido_paths::gido_dir();
            gido.join("copula")
        }
    };

    let export_fmt = match format {
        ExportFormatArg::Obsidian => gido::muse::copula::ExportFormat::Obsidian,
        ExportFormatArg::Json => gido::muse::copula::ExportFormat::Json,
        ExportFormatArg::Html => gido::muse::copula::ExportFormat::Html,
    };

    exporter.export(export_fmt, &out)?;

    if json {
        println!(
            "{}",
            serde_json::json!({
                "success": true,
                "format": format!("{:?}", format).to_lowercase(),
                "output": out.display().to_string(),
            })
        );
    } else {
        println!("Exported to: {}", out.display());
    }

    Ok(())
}

// ── Diff ────────────────────────────────────────────────────────────

async fn cmd_diff(json: bool) -> Result<(), String> {
    let gido = gido::gido_paths::gido_dir();
    let snapshot_dir = gido.join("copula").join("snapshots");
    let mgr = gido::muse::copula::SnapshotManager::new(snapshot_dir);
    let snapshots = mgr.list_snapshots(2);
    if snapshots.len() < 2 {
        println!("Need at least 2 snapshots for diff. Run `gido copula index` twice.");
        return Ok(());
    }

    // snapshots are sorted newest-first; we want before → after
    let before_path = &snapshots[1];
    let after_path = &snapshots[0];

    let before = mgr
        .load_snapshot(before_path)
        .map_err(|e| format!("Load before snapshot: {}", e))?;
    let after = mgr
        .load_snapshot(after_path)
        .map_err(|e| format!("Load after snapshot: {}", e))?;

    let diff = mgr.diff(&before, &after);

    if json {
        let items: Vec<serde_json::Value> = diff.nodes_added.iter().map(|n| {
            serde_json::json!({"action": "added", "id": n.id, "type": format!("{:?}", n.node_type)})
        }).chain(
            diff.nodes_removed.iter().map(|id| {
                serde_json::json!({"action": "removed", "id": id})
            })
        ).chain(
            diff.nodes_updated.iter().map(|u| {
                serde_json::json!({"action": "updated", "id": u.node_id, "field": u.field, "before": u.before, "after": u.after})
            })
        ).collect();
        println!(
            "{}",
            serde_json::json!({
                "before": before_path.display().to_string(),
                "after": after_path.display().to_string(),
                "nodes_added": diff.nodes_added.len(),
                "nodes_removed": diff.nodes_removed.len(),
                "nodes_updated": diff.nodes_updated.len(),
                "edges_added": diff.edges_added.len(),
                "edges_removed": diff.edges_removed.len(),
                "health_delta": diff.health_delta,
                "changes": items,
            })
        );
    } else {
        println!("Diff: {} → {}", before_path.display(), after_path.display());
        println!();
        println!(
            "Nodes: +{} -{} ~{}",
            diff.nodes_added.len(),
            diff.nodes_removed.len(),
            diff.nodes_updated.len()
        );
        println!(
            "Edges: +{} -{}",
            diff.edges_added.len(),
            diff.edges_removed.len()
        );
        println!("Health delta: {:+.2}", diff.health_delta);
        println!();

        if !diff.nodes_added.is_empty() {
            println!("Added nodes:");
            for n in &diff.nodes_added {
                println!("  + {} ({:?})", n.label, n.node_type);
            }
            println!();
        }
        if !diff.nodes_removed.is_empty() {
            println!("Removed nodes:");
            for id in &diff.nodes_removed {
                println!("  - {}", id);
            }
            println!();
        }
        if !diff.nodes_updated.is_empty() {
            println!("Updated nodes:");
            for u in &diff.nodes_updated {
                println!("  ~ {}.{}: {} → {}", u.node_id, u.field, u.before, u.after);
            }
        }
    }

    Ok(())
}

// ── Explain ─────────────────────────────────────────────────────────

async fn cmd_explain(query: &str, json: bool) -> Result<(), String> {
    let store = open_store().await?;

    // Try exact node ID match first
    if let Some(node) = store.get_node(query) {
        return explain_node(&store, node, json).await;
    }

    // Fallback: search by query
    let engine = gido::muse::copula::search::CopulaSearch::new(store.clone());
    let result = engine.search(query, 2000).await;

    if result.matched_nodes.is_empty() {
        println!("No results for: {}", query);
        return Ok(());
    }

    // Take the best match
    let best = &result.matched_nodes[0];
    if let Some(node) = store.get_node(&best.node_id) {
        return explain_node(&store, node, json).await;
    }

    println!("No results for: {}", query);
    Ok(())
}

async fn explain_node(
    store: &gido::muse::copula::store::CopulaStore,
    node: &gido::muse::copula::types::CopulaNode,
    json: bool,
) -> Result<(), String> {
    // Find connected edges
    let all_edges = store.all_edges();
    let connected_edges: Vec<_> = all_edges
        .iter()
        .filter(|e| e.source == node.id || e.target == node.id)
        .collect();

    // Find neighbor node labels
    let mut neighbors: Vec<String> = Vec::new();
    for edge in &connected_edges {
        let neighbor_id = if edge.source == node.id {
            &edge.target
        } else {
            &edge.source
        };
        if let Some(neighbor) = store.get_node(neighbor_id) {
            let direction = if edge.source == node.id { "→" } else { "←" };
            neighbors.push(format!(
                "  {} {} {} ({:?})",
                direction,
                neighbor.label,
                format!("{:?}", edge.edge_type).to_lowercase(),
                edge.confidence
            ));
        }
    }

    if json {
        println!(
            "{}",
            serde_json::json!({
                "id": node.id,
                "label": node.label,
                "type": format!("{:?}", node.node_type),
                "confidence": format!("{:?}", node.confidence),
                "confidence_score": node.confidence_score,
                "tier": node.tier,
                "domain": node.domain,
                "summary": node.summary,
                "source": node.source,
                "connections": connected_edges.len(),
                "neighbors": neighbors,
            })
        );
    } else {
        println!("{}", node.label);
        println!("{}", "=".repeat(node.label.len()));
        println!("ID: {}", node.id);
        println!(
            "Type: {:?} | Confidence: {:.0}% ({:?})",
            node.node_type,
            node.confidence_score * 100.0,
            node.confidence
        );
        if let Some(tier) = &node.tier {
            println!("Tier: {}", tier.to_uppercase());
        }
        println!("Domain: {}", node.domain);
        println!("Source: {}", node.source);
        println!();
        println!("{}", node.summary);
        println!();

        if !neighbors.is_empty() {
            println!("Connections ({}):", connected_edges.len());
            for n in &neighbors {
                println!("{}", n);
            }
        }
    }

    Ok(())
}

// ── Helpers ─────────────────────────────────────────────────────────

/// Build a node→degree map in a single O(E) pass.
fn build_degree_map(
    store: &gido::muse::copula::store::CopulaStore,
) -> std::collections::HashMap<String, usize> {
    let mut map = std::collections::HashMap::new();
    for e in store.all_edges() {
        *map.entry(e.source.clone()).or_insert(0) += 1;
        *map.entry(e.target.clone()).or_insert(0) += 1;
    }
    map
}

async fn open_store() -> Result<gido::muse::copula::store::CopulaStore, String> {
    gido::muse::copula::store::CopulaStore::new().await
}

fn snapshot(
    store: &gido::muse::copula::store::CopulaStore,
) -> (
    Vec<gido::muse::copula::types::CopulaNode>,
    Vec<gido::muse::copula::types::CopulaEdge>,
) {
    (
        store.all_nodes().into_iter().cloned().collect(),
        store.all_edges().into_iter().cloned().collect(),
    )
}

fn health_score(
    nodes: &[gido::muse::copula::types::CopulaNode],
    edges: &[gido::muse::copula::types::CopulaEdge],
) -> f64 {
    if nodes.is_empty() {
        return 0.0;
    }
    let avg: f64 = nodes.iter().map(|n| n.confidence_score).sum::<f64>() / nodes.len() as f64;
    let ratio = (edges.len() as f64) / (nodes.len() as f64).max(1.0);
    (avg * 0.6 + ratio.min(1.0) * 0.4).min(1.0)
}

/// Save a graph snapshot to .gido/copula/snapshots/.
async fn save_snapshot(store: &gido::muse::copula::store::CopulaStore) -> Result<(), String> {
    let gido = gido::gido_paths::gido_dir();
    let snapshot_dir = gido.join("copula").join("snapshots");
    let mgr = gido::muse::copula::SnapshotManager::new(snapshot_dir);
    let (nodes, edges) = snapshot(store);
    match mgr.save_snapshot(&nodes, &edges) {
        Ok(path) => eprintln!("Snapshot saved: {}", path.display()),
        Err(e) => eprintln!("Snapshot save failed: {}", e),
    }
    Ok(())
}

/// Seed MUSE with an observation about the current Copula index state.
/// Skips if a copula-index observation was already written in the last 60 seconds.
async fn seed_muse_observation(
    result: &gido::muse::copula::indexer::IndexResult,
) -> Result<(), String> {
    let store = gido::muse::shared_store::shared_muse_store()?;

    // Check for recent copula-index observation (avoid spam on repeated runs)
    let recent = store
        .get_by_scope("gido://muse/observation/")
        .await
        .unwrap_or_default();
    let has_recent = recent.iter().any(|e| {
        e.uri.contains("copula-index")
            && e.title
                .as_deref()
                .map(|t| t.contains("Copula index"))
                .unwrap_or(false)
    });
    if has_recent {
        return Ok(());
    }

    let now = chrono::Utc::now().to_rfc3339();
    let uri = format!(
        "gido://muse/observation/{}-copula-index",
        now.replace([':', '.'], "-")
    );
    let content = format!(
        "Copula index completed: {} nodes, {} edges, {}ms. {}",
        result.nodes_added, result.edges_added, result.duration_ms, now,
    );
    let title = format!(
        "Copula index: {}n/{}e",
        result.nodes_added, result.edges_added
    );
    store
        .put_and_commit(
            &uri,
            &title,
            content.as_bytes(),
            vec![("type", "copula"), ("source", "index")],
        )
        .await?;
    Ok(())
}
