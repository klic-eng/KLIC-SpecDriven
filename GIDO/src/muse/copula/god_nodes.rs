use serde::{Deserialize, Serialize};

use super::types::{CopulaEdge, CopulaNode};

/// A node with excessive dependency concentration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GodNode {
    pub node: CopulaNode,
    pub incoming_edges: usize,
    pub outgoing_edges: usize,
    pub risk_score: f64,
    pub dependents: Vec<String>,
}

/// Detects hub nodes with excessive dependency.
pub struct GodNodeDetector;

impl GodNodeDetector {
    /// Find nodes with incoming edges >= threshold.
    ///
    /// risk_score = incoming_edges * node.confidence_score.
    /// Intuition: a highly-trusted hub node that many things depend on represents
    /// a larger blast radius if it needs to change — hence higher risk.
    pub fn detect(
        nodes: &[CopulaNode],
        edges: &[CopulaEdge],
        threshold: usize,
    ) -> Vec<GodNode> {
        if nodes.is_empty() || edges.is_empty() {
            return vec![];
        }

        // Build node index
        let _node_map: std::collections::HashMap<&str, &CopulaNode> = nodes
            .iter()
            .map(|n| (n.id.as_str(), n))
            .collect();

        // Count incoming/outgoing edges per node
        let mut incoming: std::collections::HashMap<&str, Vec<&CopulaEdge>> =
            std::collections::HashMap::new();
        let mut outgoing: std::collections::HashMap<&str, Vec<&CopulaEdge>> =
            std::collections::HashMap::new();

        for edge in edges {
            outgoing
                .entry(&edge.source)
                .or_default()
                .push(edge);
            incoming
                .entry(&edge.target)
                .or_default()
                .push(edge);
        }

        let mut results = Vec::new();

        for node in nodes {
            let inc = incoming.get(node.id.as_str()).map_or(0, |v| v.len());
            let out = outgoing.get(node.id.as_str()).map_or(0, |v| v.len());

            if inc >= threshold {
                let risk_score = inc as f64 * node.confidence_score;
                let dependents: Vec<String> = incoming
                    .get(node.id.as_str())
                    .map(|edges| {
                        edges
                            .iter()
                            .map(|e| e.source.clone())
                            .collect()
                    })
                    .unwrap_or_default();

                results.push(GodNode {
                    node: node.clone(),
                    incoming_edges: inc,
                    outgoing_edges: out,
                    risk_score,
                    dependents,
                });
            }
        }

        // Sort by risk_score descending
        results.sort_by(|a, b| {
            b.risk_score
                .partial_cmp(&a.risk_score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        results
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::muse::copula::types::{Confidence, EdgeType, NodeType};

    fn make_node(id: &str, confidence_score: f64) -> CopulaNode {
        CopulaNode {
            id: id.to_string(),
            label: format!("Node {}", id),
            node_type: NodeType::Spec,
            confidence: if confidence_score >= 0.9 {
                Confidence::Extracted
            } else {
                Confidence::Inferred
            },
            confidence_score,
            source: "test".to_string(),
            domain: "core".to_string(),
            community: None,
            tier: Some("mvp".to_string()),
            summary: "Test".to_string(),
            fingerprint: None,
            created_at: "2026-04-12T00:00:00Z".to_string(),
            updated_at: "2026-04-12T00:00:00Z".to_string(),
        }
    }

    fn make_edge(id: &str, src: &str, tgt: &str) -> CopulaEdge {
        CopulaEdge {
            id: id.to_string(),
            source: src.to_string(),
            target: tgt.to_string(),
            edge_type: EdgeType::DependsOn,
            confidence: Confidence::Inferred,
            confidence_score: 0.6,
            evidence: None,
            created_at: "2026-04-12T00:00:00Z".to_string(),
        }
    }

    #[test]
    fn test_empty() {
        assert!(GodNodeDetector::detect(&[], &[], 5).is_empty());
        let nodes = vec![make_node("n1", 1.0)];
        assert!(GodNodeDetector::detect(&nodes, &[], 5).is_empty());
    }

    #[test]
    fn test_below_threshold() {
        let nodes = vec![make_node("hub", 1.0)];
        let edges: Vec<CopulaEdge> = (0..4)
            .map(|i| make_edge(&format!("e{}", i), &format!("src{}", i), "hub"))
            .collect();
        let results = GodNodeDetector::detect(&nodes, &edges, 5);
        assert!(results.is_empty());
    }

    #[test]
    fn test_at_threshold() {
        let hub = make_node("hub", 1.0);
        let nodes: Vec<CopulaNode> = std::iter::once(hub)
            .chain((0..5).map(|i| make_node(&format!("src{}", i), 0.6)))
            .collect();

        let edges: Vec<CopulaEdge> = (0..5)
            .map(|i| make_edge(&format!("e{}", i), &format!("src{}", i), "hub"))
            .collect();

        let results = GodNodeDetector::detect(&nodes, &edges, 5);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].incoming_edges, 5);
        assert_eq!(results[0].outgoing_edges, 0);
    }

    #[test]
    fn test_risk_score_calculation() {
        let hub = make_node("hub", 0.6);
        let nodes: Vec<CopulaNode> = std::iter::once(hub)
            .chain((0..5).map(|i| make_node(&format!("src{}", i), 1.0)))
            .collect();

        let edges: Vec<CopulaEdge> = (0..5)
            .map(|i| make_edge(&format!("e{}", i), &format!("src{}", i), "hub"))
            .collect();

        let results = GodNodeDetector::detect(&nodes, &edges, 5);
        assert_eq!(results[0].risk_score, 5.0 * 0.6);
    }

    #[test]
    fn test_dependents_listed() {
        let hub = make_node("hub", 1.0);
        let nodes: Vec<CopulaNode> = std::iter::once(hub)
            .chain((0..5).map(|i| make_node(&format!("dep{}", i), 1.0)))
            .collect();

        let edges: Vec<CopulaEdge> = (0..5)
            .map(|i| make_edge(&format!("e{}", i), &format!("dep{}", i), "hub"))
            .collect();

        let results = GodNodeDetector::detect(&nodes, &edges, 5);
        assert_eq!(results[0].dependents.len(), 5);
    }

    #[test]
    fn test_sorted_by_risk() {
        let hub1 = make_node("hub1", 1.0);
        let hub2 = make_node("hub2", 0.5);
        let mut nodes: Vec<CopulaNode> = vec![hub1, hub2];
        for i in 0..6 {
            nodes.push(make_node(&format!("s1-{}", i), 1.0));
            nodes.push(make_node(&format!("s2-{}", i), 1.0));
        }

        let mut edges = Vec::new();
        for i in 0..6 {
            edges.push(make_edge(&format!("e1-{}", i), &format!("s1-{}", i), "hub1"));
            edges.push(make_edge(&format!("e2-{}", i), &format!("s2-{}", i), "hub2"));
        }

        let results = GodNodeDetector::detect(&nodes, &edges, 5);
        assert_eq!(results.len(), 2);
        // hub1 (6 * 1.0 = 6.0) should be before hub2 (6 * 0.5 = 3.0)
        assert!(results[0].risk_score > results[1].risk_score);
    }
}
