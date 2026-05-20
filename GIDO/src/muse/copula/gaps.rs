use serde::{Deserialize, Serialize};

use super::types::{Confidence, CopulaEdge, CopulaNode, EdgeType, NodeType};

/// A detected knowledge gap in the graph.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgeGap {
    pub node_id: String,
    pub node_type: NodeType,
    pub gap_type: GapType,
    pub severity: GapSeverity,
    pub description: String,
    pub suggestion: String,
}

/// Type of knowledge gap.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GapType {
    /// Spec with no code mapping.
    UnmappedSpec,
    /// Spec with no test coverage.
    UntestedSpec,
    /// Spec with no experiment validation.
    UnvalidatedSpec,
    /// Decision without supporting evidence.
    UndocumentedDecision,
    /// High-confidence pattern not yet converted to a skill.
    UnconvertedPattern,
    /// Knowledge not updated in 90+ days.
    StaleKnowledge,
}

/// Severity of a knowledge gap.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum GapSeverity {
    Critical,
    High,
    Medium,
    Low,
}

/// Detects knowledge gaps in the graph.
pub struct GapDetector;

impl GapDetector {
    /// Detect all knowledge gaps in the graph.
    pub fn detect(nodes: &[CopulaNode], edges: &[CopulaEdge]) -> Vec<KnowledgeGap> {
        let mut gaps = Vec::new();

        // Build edge indexes for fast lookup
        let incoming: std::collections::HashMap<&str, Vec<&CopulaEdge>> =
            Self::build_incoming_index(edges);
        let outgoing: std::collections::HashMap<&str, Vec<&CopulaEdge>> =
            Self::build_outgoing_index(edges);

        for node in nodes {
            match node.node_type {
                NodeType::Spec => {
                    Self::check_spec_gaps(node, incoming.get(node.id.as_str()), &mut gaps);
                }
                NodeType::Decision => {
                    // Decision derives FROM evidence → check outgoing DerivedFrom
                    Self::check_decision_gaps(node, outgoing.get(node.id.as_str()), &mut gaps);
                }
                NodeType::Pattern => {
                    Self::check_pattern_gaps(node, incoming.get(node.id.as_str()), &mut gaps);
                }
                _ => {}
            }

            // Stale knowledge check applies to all types
            Self::check_stale(node, &mut gaps);
        }

        gaps
    }

    fn build_incoming_index(
        edges: &[CopulaEdge],
    ) -> std::collections::HashMap<&str, Vec<&CopulaEdge>> {
        let mut idx: std::collections::HashMap<&str, Vec<&CopulaEdge>> =
            std::collections::HashMap::new();
        for edge in edges {
            idx.entry(&edge.target).or_default().push(edge);
        }
        idx
    }

    fn build_outgoing_index(
        edges: &[CopulaEdge],
    ) -> std::collections::HashMap<&str, Vec<&CopulaEdge>> {
        let mut idx: std::collections::HashMap<&str, Vec<&CopulaEdge>> =
            std::collections::HashMap::new();
        for edge in edges {
            idx.entry(&edge.source).or_default().push(edge);
        }
        idx
    }

    fn check_spec_gaps(
        node: &CopulaNode,
        incoming_edges: Option<&Vec<&CopulaEdge>>,
        gaps: &mut Vec<KnowledgeGap>,
    ) {
        let edges = incoming_edges.map_or(&[][..], |v| v.as_slice());

        let has_implements = edges.iter().any(|e| e.edge_type == EdgeType::Implements);
        let has_validated = edges.iter().any(|e| e.edge_type == EdgeType::ValidatedBy);

        // UnmappedSpec: no code implements this spec
        if !has_implements {
            let is_mvp = node.tier.as_deref() == Some("mvp");
            gaps.push(KnowledgeGap {
                node_id: node.id.clone(),
                node_type: NodeType::Spec,
                gap_type: GapType::UnmappedSpec,
                severity: if is_mvp {
                    GapSeverity::Critical
                } else {
                    GapSeverity::Medium
                },
                description: format!("Spec '{}' has no code mapping", node.label),
                suggestion: "Add mapping in requirements.toml or implement the feature".to_string(),
            });
        }

        // UnvalidatedSpec: no experiment validation
        if !has_validated {
            gaps.push(KnowledgeGap {
                node_id: node.id.clone(),
                node_type: NodeType::Spec,
                gap_type: GapType::UnvalidatedSpec,
                severity: GapSeverity::High,
                description: format!("Spec '{}' has no experiment validation", node.label),
                suggestion: "Run Sponte experiment to validate this requirement".to_string(),
            });
        }

        // UntestedSpec: has code implementation but no test validation
        if has_implements && !has_validated {
            gaps.push(KnowledgeGap {
                node_id: node.id.clone(),
                node_type: NodeType::Spec,
                gap_type: GapType::UntestedSpec,
                severity: GapSeverity::High,
                description: format!(
                    "Spec '{}' has code implementation but no test validation",
                    node.label
                ),
                suggestion: "Run Sponte experiment to validate the implementation".to_string(),
            });
        }
    }

    fn check_decision_gaps(
        node: &CopulaNode,
        incoming_edges: Option<&Vec<&CopulaEdge>>,
        gaps: &mut Vec<KnowledgeGap>,
    ) {
        let edges = incoming_edges.map_or(&[][..], |v| v.as_slice());

        let has_derived = edges.iter().any(|e| e.edge_type == EdgeType::DerivedFrom);

        if !has_derived {
            gaps.push(KnowledgeGap {
                node_id: node.id.clone(),
                node_type: NodeType::Decision,
                gap_type: GapType::UndocumentedDecision,
                severity: GapSeverity::Low,
                description: format!(
                    "Decision '{}' has no derived_from link to supporting evidence",
                    node.label
                ),
                suggestion: "Add a link to the analysis or rationale document".to_string(),
            });
        }
    }

    fn check_pattern_gaps(
        node: &CopulaNode,
        incoming_edges: Option<&Vec<&CopulaEdge>>,
        gaps: &mut Vec<KnowledgeGap>,
    ) {
        if node.confidence == Confidence::Extracted && node.confidence_score >= 0.8 {
            // Skip if this pattern already has a Decision node linked via DerivedFrom
            let edges = incoming_edges.map_or(&[][..], |v| v.as_slice());
            let has_decision_link = edges.iter().any(|e| e.edge_type == EdgeType::DerivedFrom);
            if has_decision_link {
                return;
            }

            gaps.push(KnowledgeGap {
                node_id: node.id.clone(),
                node_type: NodeType::Pattern,
                gap_type: GapType::UnconvertedPattern,
                severity: GapSeverity::Medium,
                description: format!(
                    "High-confidence pattern '{}' not yet converted to a skill",
                    node.label
                ),
                suggestion: "Run 'gido muse suggest' to generate a skill from this pattern"
                    .to_string(),
            });
        }
    }

    fn check_stale(node: &CopulaNode, gaps: &mut Vec<KnowledgeGap>) {
        // Parse updated_at and check if older than 90 days
        if let Ok(updated) = chrono::DateTime::parse_from_rfc3339(&node.updated_at) {
            let now = chrono::Utc::now();
            let age = now.signed_duration_since(updated.with_timezone(&chrono::Utc));
            if age.num_days() > 90 {
                gaps.push(KnowledgeGap {
                    node_id: node.id.clone(),
                    node_type: node.node_type.clone(),
                    gap_type: GapType::StaleKnowledge,
                    severity: GapSeverity::Low,
                    description: format!(
                        "Node '{}' not updated in {} days",
                        node.label,
                        age.num_days()
                    ),
                    suggestion: "Review and update or archive this knowledge".to_string(),
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_node(id: &str, nt: NodeType, tier: Option<&str>) -> CopulaNode {
        CopulaNode {
            id: id.to_string(),
            label: format!("Node {}", id),
            node_type: nt,
            confidence: Confidence::Extracted,
            confidence_score: 1.0,
            source: "test".to_string(),
            domain: "core".to_string(),
            community: None,
            tier: tier.map(|t| t.to_string()),
            summary: "Test summary".to_string(),
            fingerprint: None,
            created_at: "2026-04-12T00:00:00Z".to_string(),
            updated_at: "2026-04-12T00:00:00Z".to_string(),
        }
    }

    fn make_edge(id: &str, target: &str, et: EdgeType) -> CopulaEdge {
        CopulaEdge {
            id: id.to_string(),
            source: format!("src-{}", id),
            target: target.to_string(),
            edge_type: et,
            confidence: Confidence::Extracted,
            confidence_score: 1.0,
            evidence: None,
            created_at: "2026-04-12T00:00:00Z".to_string(),
        }
    }

    #[test]
    fn test_empty_graph() {
        let gaps = GapDetector::detect(&[], &[]);
        assert!(gaps.is_empty());
    }

    #[test]
    fn test_unmapped_spec_mvp_critical() {
        let node = make_node("spec-1", NodeType::Spec, Some("mvp"));
        let gaps = GapDetector::detect(&[node], &[]);
        assert_eq!(gaps.len(), 2); // UnmappedSpec + UnvalidatedSpec

        let unmapped = gaps
            .iter()
            .find(|g| matches!(g.gap_type, GapType::UnmappedSpec))
            .unwrap();
        assert_eq!(unmapped.severity, GapSeverity::Critical);
    }

    #[test]
    fn test_unmapped_spec_core_medium() {
        let node = make_node("spec-1", NodeType::Spec, Some("core"));
        let gaps = GapDetector::detect(&[node], &[]);
        let unmapped = gaps
            .iter()
            .find(|g| matches!(g.gap_type, GapType::UnmappedSpec))
            .unwrap();
        assert_eq!(unmapped.severity, GapSeverity::Medium);
    }

    #[test]
    fn test_mapped_spec_no_unmapped_gap() {
        let node = make_node("spec-1", NodeType::Spec, Some("mvp"));
        let edge = make_edge("e1", "spec-1", EdgeType::Implements);
        let gaps = GapDetector::detect(&[node], &[edge]);

        let has_unmapped = gaps
            .iter()
            .any(|g| matches!(g.gap_type, GapType::UnmappedSpec));
        assert!(!has_unmapped);
    }

    #[test]
    fn test_unvalidated_spec() {
        let node = make_node("spec-1", NodeType::Spec, Some("mvp"));
        let gaps = GapDetector::detect(&[node], &[]);
        let has_unvalidated = gaps
            .iter()
            .any(|g| matches!(g.gap_type, GapType::UnvalidatedSpec));
        assert!(has_unvalidated);
    }

    #[test]
    fn test_validated_spec_no_gap() {
        let node = make_node("spec-1", NodeType::Spec, Some("mvp"));
        let edge = make_edge("e1", "spec-1", EdgeType::ValidatedBy);
        let gaps = GapDetector::detect(&[node], &[edge]);
        let has_unvalidated = gaps
            .iter()
            .any(|g| matches!(g.gap_type, GapType::UnvalidatedSpec));
        assert!(!has_unvalidated);
    }

    #[test]
    fn test_undocumented_decision() {
        let node = make_node("dec-1", NodeType::Decision, None);
        let gaps = GapDetector::detect(&[node], &[]);
        let has_undoc = gaps
            .iter()
            .any(|g| matches!(g.gap_type, GapType::UndocumentedDecision));
        assert!(has_undoc);
    }

    #[test]
    fn test_documented_decision_no_gap() {
        let node = make_node("dec-1", NodeType::Decision, None);
        // Decision has outgoing DerivedFrom edge to its supporting evidence
        let mut edge = make_edge("e1", "evidence-1", EdgeType::DerivedFrom);
        edge.source = "dec-1".to_string();
        let gaps = GapDetector::detect(&[node], &[edge]);
        let has_undoc = gaps
            .iter()
            .any(|g| matches!(g.gap_type, GapType::UndocumentedDecision));
        assert!(!has_undoc);
    }

    #[test]
    fn test_unconverted_pattern() {
        let mut node = make_node("pat-1", NodeType::Pattern, None);
        node.confidence = Confidence::Extracted;
        node.confidence_score = 1.0;
        let gaps = GapDetector::detect(&[node], &[]);
        let has_unconv = gaps
            .iter()
            .any(|g| matches!(g.gap_type, GapType::UnconvertedPattern));
        assert!(has_unconv);
    }

    #[test]
    fn test_stale_knowledge() {
        let mut node = make_node("old-1", NodeType::Spec, Some("mvp"));
        node.updated_at = "2025-01-01T00:00:00Z".to_string();
        let gaps = GapDetector::detect(&[node], &[]);
        let has_stale = gaps
            .iter()
            .any(|g| matches!(g.gap_type, GapType::StaleKnowledge));
        assert!(has_stale);
    }

    #[test]
    fn test_recent_knowledge_not_stale() {
        let mut node = make_node("new-1", NodeType::Spec, Some("mvp"));
        // Use tomorrow's date to guarantee freshness regardless of test execution date
        let tomorrow = chrono::Utc::now() + chrono::Duration::days(1);
        node.updated_at = tomorrow.to_rfc3339();
        let gaps = GapDetector::detect(&[node], &[]);
        let has_stale = gaps
            .iter()
            .any(|g| matches!(g.gap_type, GapType::StaleKnowledge));
        assert!(!has_stale);
    }
}
