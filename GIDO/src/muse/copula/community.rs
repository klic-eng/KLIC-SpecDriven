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

/// Heuristic-based community detector.
///
/// Phase 1 strategy:
/// 1. Spec nodes cluster by source directory
/// 2. Other nodes cluster via edge connections to specs
/// 3. Unassigned nodes go to "misc"
/// 4. Oversized (>25% of total) clusters are split by node type
pub struct CommunityDetector;

impl CommunityDetector {
    /// Detect communities from a set of nodes and edges.
    pub fn detect(nodes: &[CopulaNode], edges: &[CopulaEdge]) -> Vec<Community> {
        if nodes.is_empty() {
            return vec![];
        }

        // Build adjacency: node_id -> connected node_ids
        let adj = Self::build_adjacency(edges);

        // Step 1: Assign spec nodes by source directory
        let mut assignment: std::collections::HashMap<String, String> =
            std::collections::HashMap::new();

        for node in nodes {
            if node.node_type == NodeType::Spec {
                if let Some(comm) = Self::extract_community_from_source(&node.source) {
                    assignment.insert(node.id.clone(), comm);
                }
            }
        }

        // Step 2: Assign non-spec nodes via edge connections
        for node in nodes {
            if assignment.contains_key(&node.id) {
                continue;
            }

            if let Some(connected) = adj.get(&node.id) {
                // Find first connected node that has a community
                for neighbor in connected {
                    if let Some(comm) = assignment.get(neighbor) {
                        assignment.insert(node.id.clone(), comm.clone());
                        break;
                    }
                }
            }
        }

        // Step 3: Rule nodes get their own "governance" community
        for node in nodes {
            if node.node_type == NodeType::Rule && !assignment.contains_key(&node.id) {
                assignment.insert(node.id.clone(), "governance".to_string());
            }
        }

        // Step 4: Decision nodes from docs/plans get "decisions" community
        for node in nodes {
            if node.node_type == NodeType::Decision && !assignment.contains_key(&node.id) {
                assignment.insert(node.id.clone(), "decisions".to_string());
            }
        }

        // Step 5: Remaining unassigned → "misc"
        for node in nodes {
            if !assignment.contains_key(&node.id) {
                assignment.insert(node.id.clone(), "misc".to_string());
            }
        }

        // Build community groups
        let mut groups: std::collections::HashMap<String, Vec<String>> =
            std::collections::HashMap::new();
        for (node_id, comm) in &assignment {
            groups.entry(comm.clone()).or_default().push(node_id.clone());
        }

        let total_nodes = nodes.len();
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

        // Step 6: Split oversized communities (>25% of total nodes, min 10)
        let max_size = std::cmp::max(
            (total_nodes as f64 * 0.25).ceil() as usize,
            10,
        );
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

    fn build_adjacency(
        edges: &[CopulaEdge],
    ) -> std::collections::HashMap<String, Vec<String>> {
        let mut adj: std::collections::HashMap<String, Vec<String>> =
            std::collections::HashMap::new();
        for edge in edges {
            adj.entry(edge.source.clone())
                .or_default()
                .push(edge.target.clone());
            adj.entry(edge.target.clone())
                .or_default()
                .push(edge.source.clone());
        }
        adj
    }

    /// Extract community name from a spec source path.
    ///
    /// ".gido/specs/user-auth/requirements.md" → "user-auth"
    fn extract_community_from_source(source: &str) -> Option<String> {
        // Look for /specs/<name>/ pattern — the segment after /specs/ must be followed by /
        if let Some(idx) = source.find("/specs/") {
            let rest = &source[idx + 7..];
            let mut parts = rest.splitn(2, '/');
            let segment = parts.next().unwrap_or("");
            // Must have a trailing slash (i.e., there's more path after the segment)
            if !segment.is_empty() && parts.next().is_some() {
                return Some(segment.to_string());
            }
        }
        None
    }

    fn community_label(id: &str) -> String {
        // Convert kebab-case to title case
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

    /// Cohesion = internal_edges / max_possible_internal_edges.
    /// Uses directed max (n*(n-1)) since CopulaEdge is directed.
    fn compute_cohesion(node_ids: &[String], internal_edges: usize) -> f64 {
        let n = node_ids.len();
        if n <= 1 {
            return 1.0;
        }
        // Directed graph: max possible directed edges = n * (n - 1)
        let max_edges = n * (n - 1);
        let cohesion = internal_edges as f64 / max_edges as f64;
        // Clamp to [0.0, 1.0] for safety
        if cohesion > 1.0 { 1.0 } else { cohesion }
    }

    /// Split an oversized community by NodeType.
    fn split_community(
        comm: &Community,
        nodes: &[CopulaNode],
        edges: &[CopulaEdge],
    ) -> Vec<Community> {
        let node_map: std::collections::HashMap<_, _> = nodes
            .iter()
            .map(|n| (n.id.as_str(), n))
            .collect();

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
        assert_eq!(comms.len(), 1);
        assert_eq!(comms[0].id, "decisions");
    }

    #[test]
    fn test_unassigned_goes_to_misc() {
        let nodes = vec![make_node("pat-1", NodeType::Pattern, ".gido/muse/patterns.md")];
        let comms = CommunityDetector::detect(&nodes, &[]);
        assert_eq!(comms.len(), 1);
        assert_eq!(comms[0].id, "misc");
    }

    #[test]
    fn test_community_label() {
        assert_eq!(CommunityDetector::community_label("user-auth"), "User Auth");
        assert_eq!(CommunityDetector::community_label("auth"), "Auth");
    }

    #[test]
    fn test_cohesion_calculation() {
        // 2 nodes, 1 directed edge → cohesion = 1/2 = 0.5
        let ids = vec!["a".to_string(), "b".to_string()];
        assert_eq!(CommunityDetector::compute_cohesion(&ids, 1), 0.5);

        // 2 nodes, 2 directed edges (reciprocal) → cohesion = 2/2 = 1.0
        assert_eq!(CommunityDetector::compute_cohesion(&ids, 2), 1.0);

        // 3 nodes, 1 directed edge → cohesion = 1/6 ≈ 0.167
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
}
