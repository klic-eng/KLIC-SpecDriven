use serde::{Deserialize, Serialize};

use super::types::{CopulaEdge, CopulaNode, NodeType};

/// A detected community of related knowledge nodes.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Community {
    pub id: String,
    pub label: String,
    pub node_ids: Vec<String>,
    pub cohesion: f64,
    pub edge_count: usize,
    pub cross_edges: usize,
}

/// Label Propagation community detector with spec-path seeding.
///
/// Algorithm:
/// 1. Initialize: each node gets a unique label; Spec nodes are seeded by source directory
/// 2. Iterate: random-order sweep, each node adopts the most frequent label among neighbors
/// 3. Converge: stop when no label changes (max 100 iterations)
/// 4. Post-process: merge isolated nodes, split oversized communities
pub struct CommunityDetector;

impl CommunityDetector {
    /// Detect communities from a set of nodes and edges using Label Propagation.
    pub fn detect(nodes: &[CopulaNode], edges: &[CopulaEdge]) -> Vec<Community> {
        if nodes.is_empty() {
            return vec![];
        }

        // Build weighted undirected adjacency: node_id → [(neighbor_id, weight)]
        let adj = Self::build_weighted_adjacency(edges);

        // Map node index ↔ id
        let node_ids: Vec<String> = nodes.iter().map(|n| n.id.clone()).collect();
        let id_to_idx: std::collections::HashMap<String, usize> = node_ids
            .iter()
            .enumerate()
            .map(|(i, id)| (id.clone(), i))
            .collect();

        // Step 1: Initialize labels and mark seed nodes as fixed
        let (mut labels, fixed) = Self::initialize_labels(nodes, &node_ids, &id_to_idx);

        // Step 2-3: Label Propagation iterations (skip fixed/seeded nodes)
        let max_iterations = 100;
        for _ in 0..max_iterations {
            let changed = Self::propagate_round(&adj, &id_to_idx, &mut labels, &node_ids, &fixed);
            if !changed {
                break;
            }
        }

        // Step 4: Merge tiny/isolated communities into nearest neighbor's community
        Self::merge_isolated(&mut labels, &adj, &id_to_idx, &node_ids, nodes, &fixed);

        // Step 5: Split oversized communities (>25% of total nodes, min 10)
        let total_nodes = nodes.len();
        let max_size = std::cmp::max((total_nodes as f64 * 0.25).ceil() as usize, 10);

        // Build community groups
        let mut groups: std::collections::HashMap<String, Vec<String>> =
            std::collections::HashMap::new();
        for (idx, label) in labels.iter().enumerate() {
            groups
                .entry(label.clone())
                .or_default()
                .push(node_ids[idx].clone());
        }

        let communities: Vec<Community> = groups
            .into_iter()
            .map(|(id, node_ids)| {
                let label = Self::community_label(&id);
                let edge_count = Self::count_internal_edges(&node_ids, edges);
                let cross_edges = Self::count_cross_edges(&node_ids, edges);
                let cohesion = Self::compute_cohesion(&node_ids, edge_count);

                Community {
                    id,
                    label,
                    node_ids,
                    cohesion,
                    edge_count,
                    cross_edges,
                }
            })
            .collect();

        // Split oversized
        let mut split_communities = Vec::new();
        let mut keep = Vec::new();

        for comm in communities {
            if comm.node_ids.len() > max_size && max_size > 0 {
                let sub = Self::split_community(&comm, nodes, edges);
                split_communities.extend(sub);
            } else {
                keep.push(comm);
            }
        }

        keep.extend(split_communities);
        keep.sort_by(|a, b| b.node_ids.len().cmp(&a.node_ids.len()));
        keep
    }

    /// Build weighted undirected adjacency list.
    /// Edge weight = confidence_score (bidirectional).
    fn build_weighted_adjacency(
        edges: &[CopulaEdge],
    ) -> std::collections::HashMap<String, Vec<(String, f64)>> {
        let mut adj: std::collections::HashMap<String, Vec<(String, f64)>> =
            std::collections::HashMap::new();
        for edge in edges {
            let w = edge.confidence_score;
            adj.entry(edge.source.clone())
                .or_default()
                .push((edge.target.clone(), w));
            adj.entry(edge.target.clone())
                .or_default()
                .push((edge.source.clone(), w));
        }
        adj
    }

    /// Initialize labels and return (labels, fixed_mask).
    /// Seeded nodes (Spec by source dir, Rule, Decision) are fixed — propagation won't change them.
    fn initialize_labels(
        nodes: &[CopulaNode],
        node_ids: &[String],
        id_to_idx: &std::collections::HashMap<String, usize>,
    ) -> (Vec<String>, Vec<bool>) {
        let mut labels: Vec<String> = node_ids.to_vec();
        let mut fixed = vec![false; node_ids.len()];

        // Seed spec nodes by source directory
        for node in nodes {
            if node.node_type == NodeType::Spec {
                if let Some(comm) = Self::extract_community_from_source(&node.source) {
                    if let Some(&idx) = id_to_idx.get(&node.id) {
                        labels[idx] = comm;
                        fixed[idx] = true;
                    }
                }
            }
        }

        // Seed rule nodes as "governance"
        for node in nodes {
            if node.node_type == NodeType::Rule {
                if let Some(&idx) = id_to_idx.get(&node.id) {
                    labels[idx] = "governance".to_string();
                    fixed[idx] = true;
                }
            }
        }

        // Seed decision nodes as "decisions"
        for node in nodes {
            if node.node_type == NodeType::Decision {
                if let Some(&idx) = id_to_idx.get(&node.id) {
                    labels[idx] = "decisions".to_string();
                    fixed[idx] = true;
                }
            }
        }

        (labels, fixed)
    }

    /// One round of label propagation. Returns true if any label changed.
    /// Skips nodes that are fixed (seeded).
    /// Uses synchronous update (all changes collected then applied), so iteration
    /// order does not affect results — no shuffle needed.
    fn propagate_round(
        adj: &std::collections::HashMap<String, Vec<(String, f64)>>,
        id_to_idx: &std::collections::HashMap<String, usize>,
        labels: &mut [String],
        node_ids: &[String],
        fixed: &[bool],
    ) -> bool {
        let mut changed = false;

        // Collect changes to avoid borrow conflicts (synchronous update)
        let mut updates: Vec<(usize, String)> = Vec::new();

        for idx in 0..node_ids.len() {
            // Skip fixed/seeded nodes
            if fixed[idx] {
                continue;
            }

            let node_id = &node_ids[idx];
            let neighbors = match adj.get(node_id.as_str()) {
                Some(n) => n,
                None => continue,
            };

            // Count weighted label frequencies
            let mut label_weights: std::collections::HashMap<String, f64> =
                std::collections::HashMap::new();

            for (neighbor_id, weight) in neighbors {
                if let Some(&n_idx) = id_to_idx.get(neighbor_id) {
                    let neighbor_label = &labels[n_idx];
                    *label_weights.entry(neighbor_label.clone()).or_insert(0.0) += weight;
                }
            }

            if label_weights.is_empty() {
                continue;
            }

            // Find label with maximum weight (ties: keep current)
            let best = label_weights
                .iter()
                .max_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal));

            if let Some((best_label, best_weight)) = best {
                let current_weight = label_weights.get(&labels[idx]).copied().unwrap_or(0.0);
                if *best_weight > current_weight {
                    updates.push((idx, best_label.clone()));
                    changed = true;
                } else if (best_weight - current_weight).abs() < f64::EPSILON
                    && best_label != &labels[idx]
                    && *best_label < labels[idx]
                {
                    // Equal weight — pick alphabetically smallest for determinism
                    updates.push((idx, best_label.clone()));
                    changed = true;
                }
            }
        }

        // Apply updates
        for (idx, new_label) in updates {
            labels[idx] = new_label;
        }

        changed
    }

    /// Merge tiny communities (1-2 nodes) into their neighbor's community.
    /// Skips fixed/seeded nodes.
    fn merge_isolated(
        labels: &mut [String],
        adj: &std::collections::HashMap<String, Vec<(String, f64)>>,
        id_to_idx: &std::collections::HashMap<String, usize>,
        node_ids: &[String],
        nodes: &[CopulaNode],
        fixed: &[bool],
    ) {
        // Compute community sizes
        let mut comm_sizes: std::collections::HashMap<String, usize> =
            std::collections::HashMap::new();
        for label in labels.iter() {
            *comm_sizes.entry(label.clone()).or_insert(0) += 1;
        }

        // Collect merge decisions first to avoid borrow conflicts
        let mut merges: Vec<(usize, String)> = Vec::new(); // (idx, new_label)

        for (idx, label) in labels.iter().enumerate() {
            // Skip fixed/seeded nodes — they keep their seed community
            if fixed[idx] {
                continue;
            }
            if comm_sizes.get(label).copied().unwrap_or(0) > 1 {
                continue;
            }

            let node_id = &node_ids[idx];
            if let Some(neighbors) = adj.get(node_id.as_str()) {
                let mut best_label: Option<String> = None;
                let mut best_size = 0;

                for (neighbor_id, _weight) in neighbors {
                    if let Some(&n_idx) = id_to_idx.get(neighbor_id) {
                        let n_label = &labels[n_idx];
                        let n_size = comm_sizes.get(n_label).copied().unwrap_or(0);
                        if n_size > best_size {
                            best_size = n_size;
                            best_label = Some(n_label.clone());
                        }
                    }
                }

                if let Some(new_label) = best_label {
                    // Update sizes
                    if let Some(old_size) = comm_sizes.get_mut(label) {
                        *old_size -= 1;
                    }
                    *comm_sizes.entry(new_label.clone()).or_insert(0) += 1;
                    merges.push((idx, new_label));
                }
            }
        }

        // Apply merges
        for (idx, new_label) in merges {
            labels[idx] = new_label;
        }

        // Nodes still unlabeled after merge → assign by node type heuristic
        let mut comm_sizes2: std::collections::HashMap<String, usize> =
            std::collections::HashMap::new();
        for label in labels.iter() {
            *comm_sizes2.entry(label.clone()).or_insert(0) += 1;
        }

        let mut fallbacks: Vec<(usize, String)> = Vec::new();
        for (idx, label) in labels.iter().enumerate() {
            if fixed[idx] {
                continue;
            }
            let node = &nodes[idx];
            if comm_sizes2.get(label).copied().unwrap_or(0) <= 1 {
                let fallback = match node.node_type {
                    NodeType::Experiment => "experiments".to_string(),
                    NodeType::Pattern => "patterns".to_string(),
                    NodeType::Metric => "metrics".to_string(),
                    NodeType::Code => "code".to_string(),
                    NodeType::Concept => "concepts".to_string(),
                    NodeType::Bug => "bugs".to_string(),
                    _ => "misc".to_string(),
                };
                fallbacks.push((idx, fallback));
            }
        }

        for (idx, fallback) in fallbacks {
            labels[idx] = fallback;
        }
    }

    /// Extract community name from a spec source path.
    ///
    /// ".gido/specs/user-auth/requirements.md" → "user-auth"
    fn extract_community_from_source(source: &str) -> Option<String> {
        if let Some(idx) = source.find("/specs/") {
            let rest = &source[idx + 7..];
            let mut parts = rest.splitn(2, '/');
            let segment = parts.next().unwrap_or("");
            if !segment.is_empty() && parts.next().is_some() {
                return Some(segment.to_string());
            }
        }
        None
    }

    fn community_label(id: &str) -> String {
        id.split('-')
            .map(|w| {
                let mut c = w.chars();
                match c.next() {
                    None => String::new(),
                    Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
                }
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn count_internal_edges(node_ids: &[String], edges: &[CopulaEdge]) -> usize {
        let set: std::collections::HashSet<_> = node_ids.iter().collect();
        edges
            .iter()
            .filter(|e| set.contains(&e.source) && set.contains(&e.target))
            .count()
    }

    fn count_cross_edges(node_ids: &[String], edges: &[CopulaEdge]) -> usize {
        let set: std::collections::HashSet<_> = node_ids.iter().collect();
        edges
            .iter()
            .filter(|e| {
                (set.contains(&e.source) && !set.contains(&e.target))
                    || (!set.contains(&e.source) && set.contains(&e.target))
            })
            .count()
    }

    /// Cohesion = internal_edges / max_possible_edges.
    /// Uses directed max (n*(n-1)) since count_internal_edges counts directed CopulaEdge entries.
    fn compute_cohesion(node_ids: &[String], internal_edges: usize) -> f64 {
        let n = node_ids.len();
        if n <= 1 {
            return 1.0;
        }
        let max_edges = n * (n - 1);
        let cohesion = internal_edges as f64 / max_edges as f64;
        if cohesion > 1.0 {
            1.0
        } else {
            cohesion
        }
    }

    /// Split an oversized community by NodeType.
    fn split_community(
        comm: &Community,
        nodes: &[CopulaNode],
        edges: &[CopulaEdge],
    ) -> Vec<Community> {
        let node_map: std::collections::HashMap<_, _> =
            nodes.iter().map(|n| (n.id.as_str(), n)).collect();

        let mut type_groups: std::collections::HashMap<NodeType, Vec<String>> =
            std::collections::HashMap::new();

        for nid in &comm.node_ids {
            if let Some(node) = node_map.get(nid.as_str()) {
                type_groups
                    .entry(node.node_type.clone())
                    .or_default()
                    .push(nid.clone());
            }
        }

        type_groups
            .into_iter()
            .map(|(nt, node_ids)| {
                let sub_id = format!("{}-{:?}", comm.id, nt).to_lowercase();
                let edge_count = Self::count_internal_edges(&node_ids, edges);
                let cross_edges = Self::count_cross_edges(&node_ids, edges);
                let cohesion = Self::compute_cohesion(&node_ids, edge_count);

                Community {
                    id: sub_id,
                    label: format!("{} ({:?})", comm.label, nt),
                    node_ids,
                    cohesion,
                    edge_count,
                    cross_edges,
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::muse::copula::types::{Confidence, EdgeType};

    fn make_node(id: &str, node_type: NodeType, source: &str) -> CopulaNode {
        CopulaNode {
            id: id.to_string(),
            label: format!("Node {}", id),
            node_type,
            confidence: Confidence::Extracted,
            confidence_score: 1.0,
            source: source.to_string(),
            domain: "core".to_string(),
            community: None,
            tier: None,
            summary: "Test".to_string(),
            fingerprint: None,
            created_at: "2026-04-12T00:00:00Z".to_string(),
            updated_at: "2026-04-12T00:00:00Z".to_string(),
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
            created_at: "2026-04-12T00:00:00Z".to_string(),
        }
    }

    #[test]
    fn test_empty_graph() {
        let comms = CommunityDetector::detect(&[], &[]);
        assert!(comms.is_empty());
    }

    #[test]
    fn test_single_spec_node() {
        let nodes = vec![make_node(
            "gido://copula/spec/AUTH-001",
            NodeType::Spec,
            ".gido/specs/auth/requirements.md",
        )];
        let comms = CommunityDetector::detect(&nodes, &[]);
        assert_eq!(comms.len(), 1);
        assert_eq!(comms[0].id, "auth");
        assert_eq!(comms[0].node_ids.len(), 1);
    }

    #[test]
    fn test_two_spec_communities() {
        let nodes = vec![
            make_node("s1", NodeType::Spec, ".gido/specs/auth/requirements.md"),
            make_node("s2", NodeType::Spec, ".gido/specs/auth/requirements.md"),
            make_node("s3", NodeType::Spec, ".gido/specs/payment/requirements.md"),
        ];
        let comms = CommunityDetector::detect(&nodes, &[]);
        assert_eq!(comms.len(), 2);

        let ids: Vec<&str> = comms.iter().map(|c| c.id.as_str()).collect();
        assert!(ids.contains(&"auth"));
        assert!(ids.contains(&"payment"));
    }

    #[test]
    fn test_non_spec_assigned_via_edge() {
        let nodes = vec![
            make_node("spec-1", NodeType::Spec, ".gido/specs/auth/requirements.md"),
            make_node("exp-1", NodeType::Experiment, ".gido/sponte/exp1.md"),
        ];
        let edges = vec![make_edge("e1", "exp-1", "spec-1")];

        let comms = CommunityDetector::detect(&nodes, &edges);
        assert_eq!(comms.len(), 1);
        assert_eq!(comms[0].id, "auth");
        assert_eq!(comms[0].node_ids.len(), 2);
    }

    #[test]
    fn test_rule_nodes_get_governance() {
        let nodes = vec![
            make_node("rule-1", NodeType::Rule, ".gido/config/constitution.toml"),
            make_node("rule-2", NodeType::Rule, ".gido/config/constitution.toml"),
        ];
        let comms = CommunityDetector::detect(&nodes, &[]);
        assert_eq!(comms.len(), 1);
        assert_eq!(comms[0].id, "governance");
    }

    #[test]
    fn test_decision_nodes() {
        let nodes = vec![make_node(
            "dec-1",
            NodeType::Decision,
            "docs/plans/design.md",
        )];
        let comms = CommunityDetector::detect(&nodes, &[]);
        // Single isolated decision node gets "decisions" label
        assert_eq!(comms.len(), 1);
        assert_eq!(comms[0].id, "decisions");
    }

    #[test]
    fn test_unassigned_goes_to_type_community() {
        let nodes = vec![make_node(
            "pat-1",
            NodeType::Pattern,
            ".gido/muse/patterns.md",
        )];
        let comms = CommunityDetector::detect(&nodes, &[]);
        assert_eq!(comms.len(), 1);
        assert_eq!(comms[0].id, "patterns");
    }

    #[test]
    fn test_community_label() {
        assert_eq!(CommunityDetector::community_label("user-auth"), "User Auth");
        assert_eq!(CommunityDetector::community_label("auth"), "Auth");
    }

    #[test]
    fn test_cohesion_calculation() {
        // Directed: 2 nodes, 1 directed edge → cohesion = 1 / (2*1) = 0.5
        let ids = vec!["a".to_string(), "b".to_string()];
        assert_eq!(CommunityDetector::compute_cohesion(&ids, 1), 0.5);

        // 2 nodes, 2 directed edges (reciprocal) → cohesion = 2 / 2 = 1.0
        assert_eq!(CommunityDetector::compute_cohesion(&ids, 2), 1.0);

        // 3 nodes, 1 directed edge → cohesion = 1 / (3*2) ≈ 0.167
        let ids = vec!["a".to_string(), "b".to_string(), "c".to_string()];
        let cohesion = CommunityDetector::compute_cohesion(&ids, 1);
        assert!((cohesion - 0.167).abs() < 0.01);

        // 1 node → cohesion = 1.0
        let ids = vec!["a".to_string()];
        assert_eq!(CommunityDetector::compute_cohesion(&ids, 0), 1.0);
    }

    #[test]
    fn test_extract_community_from_source() {
        assert_eq!(
            CommunityDetector::extract_community_from_source(
                ".gido/specs/user-auth/requirements.md"
            ),
            Some("user-auth".to_string())
        );
        assert_eq!(
            CommunityDetector::extract_community_from_source("no/specs/here"),
            None
        );
    }

    #[test]
    fn test_label_propagation_converges() {
        // Create a chain: spec-1 -- code-1 -- code-2 -- spec-2
        // With equal weights, middle nodes should gravitate toward one community
        let nodes = vec![
            make_node("spec-1", NodeType::Spec, ".gido/specs/auth/requirements.md"),
            make_node("code-1", NodeType::Code, "src/auth.rs"),
            make_node("code-2", NodeType::Code, "src/auth.rs"),
            make_node(
                "spec-2",
                NodeType::Spec,
                ".gido/specs/payment/requirements.md",
            ),
        ];
        let edges = vec![
            make_edge("e1", "spec-1", "code-1"),
            make_edge("e2", "code-1", "code-2"),
            make_edge("e3", "code-2", "spec-2"),
        ];

        let comms = CommunityDetector::detect(&nodes, &edges);
        // Should form at most 2 communities (auth + payment)
        // Or merge into one if propagation converges that way
        assert!(!comms.is_empty());
        assert!(comms.iter().all(|c| !c.node_ids.is_empty()));
    }

    #[test]
    fn test_weighted_propagation() {
        // High-weight edge should dominate community assignment
        let nodes = vec![
            make_node("spec-1", NodeType::Spec, ".gido/specs/auth/requirements.md"),
            make_node(
                "spec-2",
                NodeType::Spec,
                ".gido/specs/payment/requirements.md",
            ),
            make_node("code-1", NodeType::Code, "src/auth.rs"),
        ];
        let edges = vec![
            CopulaEdge {
                id: "e1".to_string(),
                source: "code-1".to_string(),
                target: "spec-1".to_string(),
                edge_type: EdgeType::DependsOn,
                confidence: Confidence::Extracted,
                confidence_score: 0.95, // high weight
                evidence: None,
                created_at: "2026-04-12T00:00:00Z".to_string(),
            },
            CopulaEdge {
                id: "e2".to_string(),
                source: "code-1".to_string(),
                target: "spec-2".to_string(),
                edge_type: EdgeType::RelatedTo,
                confidence: Confidence::Ambiguous,
                confidence_score: 0.1, // low weight
                evidence: None,
                created_at: "2026-04-12T00:00:00Z".to_string(),
            },
        ];

        let comms = CommunityDetector::detect(&nodes, &edges);
        // code-1 should join "auth" (high weight) not "payment" (low weight)
        let auth_comm = comms.iter().find(|c| c.id == "auth");
        assert!(auth_comm.is_some());
        assert!(auth_comm.unwrap().node_ids.contains(&"code-1".to_string()));
    }
}
