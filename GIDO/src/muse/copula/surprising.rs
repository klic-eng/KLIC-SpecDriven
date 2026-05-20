use serde::{Deserialize, Serialize};

use super::community::Community;
use super::types::{Confidence, CopulaEdge, EdgeType};

/// A surprising cross-community connection.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SurprisingConnection {
    pub edge: CopulaEdge,
    pub source_community: String,
    pub target_community: String,
    pub surprising_score: f64,
    pub reason: String,
}

/// Detects surprising connections between communities.
pub struct SurprisingDetector;

impl SurprisingDetector {
    /// Find surprising cross-community edges.
    pub fn detect(communities: &[Community], edges: &[CopulaEdge]) -> Vec<SurprisingConnection> {
        if communities.is_empty() || edges.is_empty() {
            return vec![];
        }

        // Build node_id → community_id mapping
        let node_community: std::collections::HashMap<&str, &str> = communities
            .iter()
            .flat_map(|c| {
                c.node_ids
                    .iter()
                    .map(move |nid| (nid.as_str(), c.id.as_str()))
            })
            .collect();

        let mut results = Vec::new();

        for edge in edges {
            let src_comm = node_community.get(edge.source.as_str());
            let tgt_comm = node_community.get(edge.target.as_str());

            // Both must be assigned to communities
            let (src_id, tgt_id) = match (src_comm, tgt_comm) {
                (Some(s), Some(t)) => (*s, *t),
                _ => continue,
            };

            // Same community → not surprising
            if src_id == tgt_id {
                continue;
            }

            let score = Self::compute_surprising_score(edge);
            let reason = Self::describe_reason(edge, src_id, tgt_id);

            results.push(SurprisingConnection {
                edge: edge.clone(),
                source_community: src_id.to_string(),
                target_community: tgt_id.to_string(),
                surprising_score: score,
                reason,
            });
        }

        // Sort by surprising_score descending
        results.sort_by(|a, b| {
            b.surprising_score
                .partial_cmp(&a.surprising_score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        results
    }

    fn compute_surprising_score(edge: &CopulaEdge) -> f64 {
        let mut score: f64 = 0.5; // base score for cross-community

        // Cross-community depends_on is more surprising than related_to
        score += match edge.edge_type {
            EdgeType::DependsOn => 0.3,
            EdgeType::Contradicts => 0.4,
            EdgeType::InvalidatedBy => 0.3,
            EdgeType::Supersedes => 0.2,
            EdgeType::Implements => 0.1,
            EdgeType::DerivedFrom => 0.1,
            EdgeType::ValidatedBy => 0.1,
            EdgeType::Calls => 0.1,
            EdgeType::RelatedTo => 0.0,
        };

        // Lower confidence → more surprising
        score += match edge.confidence {
            Confidence::Ambiguous => 0.2,
            Confidence::Inferred => 0.1,
            Confidence::Extracted => -0.1,
        };

        // Clamp to [0.0, 1.0]
        score.clamp(0.0, 1.0)
    }

    fn describe_reason(edge: &CopulaEdge, src: &str, tgt: &str) -> String {
        let edge_desc = match edge.edge_type {
            EdgeType::DependsOn => "cross-community dependency",
            EdgeType::Contradicts => "cross-community contradiction",
            EdgeType::InvalidatedBy => "cross-community invalidation",
            EdgeType::Supersedes => "cross-community replacement",
            EdgeType::Implements => "cross-community implementation",
            EdgeType::DerivedFrom => "cross-community derivation",
            EdgeType::ValidatedBy => "cross-community validation",
            EdgeType::Calls => "cross-community call",
            EdgeType::RelatedTo => "cross-community relation",
        };

        format!(
            "{}: '{}' --{}--> '{}' ({:?})",
            edge_desc,
            src,
            format!("{:?}", edge.edge_type).to_lowercase(),
            tgt,
            edge.confidence,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::muse::copula::community::Community;

    fn make_community(id: &str, node_ids: &[&str]) -> Community {
        Community {
            id: id.to_string(),
            label: format!("Community {}", id),
            node_ids: node_ids.iter().map(|s| s.to_string()).collect(),
            cohesion: 0.5,
            edge_count: 1,
            cross_edges: 0,
        }
    }

    fn make_edge(id: &str, src: &str, tgt: &str, et: EdgeType, conf: Confidence) -> CopulaEdge {
        let score = conf.default_score();
        CopulaEdge {
            id: id.to_string(),
            source: src.to_string(),
            target: tgt.to_string(),
            edge_type: et,
            confidence: conf,
            confidence_score: score,
            evidence: None,
            created_at: "2026-04-12T00:00:00Z".to_string(),
        }
    }

    #[test]
    fn test_empty() {
        assert!(SurprisingDetector::detect(&[], &[]).is_empty());
    }

    #[test]
    fn test_same_community_not_surprising() {
        let comms = vec![make_community("auth", &["n1", "n2"])];
        let edges = vec![make_edge(
            "e1",
            "n1",
            "n2",
            EdgeType::RelatedTo,
            Confidence::Inferred,
        )];
        let results = SurprisingDetector::detect(&comms, &edges);
        assert!(results.is_empty());
    }

    #[test]
    fn test_cross_community_surprising() {
        let comms = vec![
            make_community("auth", &["n1"]),
            make_community("pay", &["n2"]),
        ];
        let edges = vec![make_edge(
            "e1",
            "n1",
            "n2",
            EdgeType::DependsOn,
            Confidence::Inferred,
        )];
        let results = SurprisingDetector::detect(&comms, &edges);

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].source_community, "auth");
        assert_eq!(results[0].target_community, "pay");
        assert!(results[0].surprising_score > 0.5);
    }

    #[test]
    fn test_contradicts_highest_score() {
        let comms = vec![make_community("a", &["n1"]), make_community("b", &["n2"])];
        let edges = vec![make_edge(
            "e1",
            "n1",
            "n2",
            EdgeType::Contradicts,
            Confidence::Ambiguous,
        )];
        let results = SurprisingDetector::detect(&comms, &edges);

        assert_eq!(results.len(), 1);
        assert!(results[0].surprising_score > 0.8);
    }

    #[test]
    fn test_extracted_lower_score() {
        let comms = vec![make_community("a", &["n1"]), make_community("b", &["n2"])];
        let e1 = make_edge("e1", "n1", "n2", EdgeType::RelatedTo, Confidence::Extracted);
        let e2 = make_edge("e2", "n1", "n2", EdgeType::RelatedTo, Confidence::Ambiguous);
        let results = SurprisingDetector::detect(&comms, &[e1, e2]);

        assert_eq!(results.len(), 2);
        // Ambiguous should have higher score than Extracted
        assert!(results[0].surprising_score > results[1].surprising_score);
    }

    #[test]
    fn test_unassigned_nodes_ignored() {
        let comms = vec![make_community("auth", &["n1"])];
        let edges = vec![make_edge(
            "e1",
            "n1",
            "n_unassigned",
            EdgeType::DependsOn,
            Confidence::Inferred,
        )];
        let results = SurprisingDetector::detect(&comms, &edges);
        assert!(results.is_empty());
    }
}
