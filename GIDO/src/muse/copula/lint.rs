use serde::{Deserialize, Serialize};

use super::types::{Confidence, CopulaEdge, CopulaNode};

/// A lint issue found during consistency checking.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LintIssue {
    pub severity: LintSeverity,
    pub rule: String,
    pub description: String,
    pub location: String,
    pub fix_suggestion: Option<String>,
}

/// Severity of a lint issue.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LintSeverity {
    Error,
    Warning,
    Info,
}

/// Knowledge graph consistency checker.
pub struct CopulaLinter;

impl CopulaLinter {
    /// Run all lint checks on the graph.
    pub fn lint(nodes: &[CopulaNode], edges: &[CopulaEdge]) -> Vec<LintIssue> {
        let mut issues = Vec::new();

        let node_ids: std::collections::HashSet<&str> =
            nodes.iter().map(|n| n.id.as_str()).collect();

        // 1. Dangling edges
        Self::check_dangling_edges(edges, &node_ids, &mut issues);

        // 2. Self-loops
        Self::check_self_loops(edges, &mut issues);

        // 3. Confidence mismatches
        Self::check_confidence_mismatch(nodes, &mut issues);

        // 4. Missing summaries
        Self::check_missing_summary(nodes, &mut issues);

        // 5. Orphan nodes
        Self::check_orphan_nodes(nodes, edges, &mut issues);

        // 6. Duplicate labels
        Self::check_duplicate_labels(nodes, &mut issues);

        // 7. Circular dependencies
        Self::check_circular_dependencies(edges, &mut issues);

        issues
    }

    fn check_dangling_edges(
        edges: &[CopulaEdge],
        node_ids: &std::collections::HashSet<&str>,
        issues: &mut Vec<LintIssue>,
    ) {
        for edge in edges {
            if !node_ids.contains(edge.source.as_str()) {
                issues.push(LintIssue {
                    severity: LintSeverity::Error,
                    rule: "dangling-edge".to_string(),
                    description: format!(
                        "Edge '{}' source '{}' does not exist",
                        edge.id, edge.source
                    ),
                    location: edge.id.clone(),
                    fix_suggestion: Some("Remove the edge or add the missing source node".to_string()),
                });
            }
            if !node_ids.contains(edge.target.as_str()) {
                issues.push(LintIssue {
                    severity: LintSeverity::Error,
                    rule: "dangling-edge".to_string(),
                    description: format!(
                        "Edge '{}' target '{}' does not exist",
                        edge.id, edge.target
                    ),
                    location: edge.id.clone(),
                    fix_suggestion: Some("Remove the edge or add the missing target node".to_string()),
                });
            }
        }
    }

    fn check_self_loops(edges: &[CopulaEdge], issues: &mut Vec<LintIssue>) {
        for edge in edges {
            if edge.source == edge.target {
                issues.push(LintIssue {
                    severity: LintSeverity::Warning,
                    rule: "self-loop".to_string(),
                    description: format!("Node '{}' references itself", edge.source),
                    location: edge.id.clone(),
                    fix_suggestion: Some("Remove the self-referencing edge".to_string()),
                });
            }
        }
    }

    fn check_confidence_mismatch(nodes: &[CopulaNode], issues: &mut Vec<LintIssue>) {
        for node in nodes {
            if !node.confidence.validate_score(node.confidence_score) {
                issues.push(LintIssue {
                    severity: LintSeverity::Error,
                    rule: "confidence-mismatch".to_string(),
                    description: format!(
                        "{:?} node '{}' has score {} outside valid range",
                        node.confidence, node.id, node.confidence_score
                    ),
                    location: node.id.clone(),
                    fix_suggestion: Some(format!(
                        "Adjust confidence_score for {:?} (expected: {})",
                        node.confidence,
                        match node.confidence {
                            Confidence::Extracted => "1.0",
                            Confidence::Inferred => "0.4-0.9",
                            Confidence::Ambiguous => "0.1-0.3",
                        }
                    )),
                });
            }
        }
    }

    fn check_missing_summary(nodes: &[CopulaNode], issues: &mut Vec<LintIssue>) {
        for node in nodes {
            if node.summary.trim().is_empty() {
                issues.push(LintIssue {
                    severity: LintSeverity::Warning,
                    rule: "missing-summary".to_string(),
                    description: format!("Node '{}' has empty summary", node.id),
                    location: node.id.clone(),
                    fix_suggestion: Some("Add a meaningful summary to this node".to_string()),
                });
            }
        }
    }

    fn check_orphan_nodes(
        nodes: &[CopulaNode],
        edges: &[CopulaEdge],
        issues: &mut Vec<LintIssue>,
    ) {
        let connected: std::collections::HashSet<&str> = edges
            .iter()
            .flat_map(|e| [e.source.as_str(), e.target.as_str()])
            .collect();

        for node in nodes {
            if !connected.contains(node.id.as_str()) {
                issues.push(LintIssue {
                    severity: LintSeverity::Info,
                    rule: "orphan-node".to_string(),
                    description: format!("Node '{}' is not connected to any edge", node.id),
                    location: node.id.clone(),
                    fix_suggestion: Some(
                        "Consider adding edges to connect this node to related knowledge"
                            .to_string(),
                    ),
                });
            }
        }
    }

    fn check_duplicate_labels(nodes: &[CopulaNode], issues: &mut Vec<LintIssue>) {
        let mut label_count: std::collections::HashMap<&str, usize> =
            std::collections::HashMap::new();
        for node in nodes {
            *label_count.entry(&node.label).or_insert(0) += 1;
        }

        for (label, count) in &label_count {
            if *count > 1 {
                issues.push(LintIssue {
                    severity: LintSeverity::Info,
                    rule: "duplicate-label".to_string(),
                    description: format!("Label '{}' appears {} times", label, count),
                    location: label.to_string(),
                    fix_suggestion: Some(
                        "Consider making labels unique for better searchability".to_string(),
                    ),
                });
            }
        }
    }

    fn check_circular_dependencies(edges: &[CopulaEdge], issues: &mut Vec<LintIssue>) {
        // Build adjacency list with owned strings
        let mut adj: std::collections::HashMap<String, Vec<String>> =
            std::collections::HashMap::new();
        for edge in edges {
            adj.entry(edge.source.clone())
                .or_default()
                .push(edge.target.clone());
        }

        // DFS cycle detection
        let mut visited: std::collections::HashSet<String> = std::collections::HashSet::new();
        let mut in_stack: std::collections::HashSet<String> = std::collections::HashSet::new();

        for node_id in adj.keys() {
            if !visited.contains(node_id) {
                Self::dfs_cycle(
                    node_id.clone(),
                    &adj,
                    &mut visited,
                    &mut in_stack,
                    issues,
                );
            }
        }
    }

    fn dfs_cycle(
        node: String,
        adj: &std::collections::HashMap<String, Vec<String>>,
        visited: &mut std::collections::HashSet<String>,
        in_stack: &mut std::collections::HashSet<String>,
        issues: &mut Vec<LintIssue>,
    ) {
        visited.insert(node.clone());
        in_stack.insert(node.clone());

        if let Some(neighbors) = adj.get(&node) {
            for neighbor in neighbors {
                if in_stack.contains(neighbor) {
                    issues.push(LintIssue {
                        severity: LintSeverity::Error,
                        rule: "circular-dependency".to_string(),
                        description: format!(
                            "Circular dependency detected: '{}' → '{}'",
                            node, neighbor
                        ),
                        location: node.clone(),
                        fix_suggestion: Some(
                            "Break the cycle by removing or redirecting one of the edges"
                                .to_string(),
                        ),
                    });
                } else if !visited.contains(neighbor) {
                    Self::dfs_cycle(
                        neighbor.clone(),
                        adj,
                        visited,
                        in_stack,
                        issues,
                    );
                }
            }
        }

        in_stack.remove(&node);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::muse::copula::types::{EdgeType, NodeType};

    fn make_node(id: &str, label: &str, summary: &str, confidence_score: f64) -> CopulaNode {
        CopulaNode {
            id: id.to_string(),
            label: label.to_string(),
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
            summary: summary.to_string(),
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
            edge_type: EdgeType::RelatedTo,
            confidence: Confidence::Inferred,
            confidence_score: 0.6,
            evidence: None,
            created_at: "2026-04-12T00:00:00Z".to_string(),
        }
    }

    #[test]
    fn test_empty_graph() {
        assert!(CopulaLinter::lint(&[], &[]).is_empty());
    }

    #[test]
    fn test_clean_graph() {
        let nodes = vec![
            make_node("n1", "Node A", "Summary A", 1.0),
            make_node("n2", "Node B", "Summary B", 1.0),
        ];
        let edges = vec![make_edge("e1", "n1", "n2")];
        let issues = CopulaLinter::lint(&nodes, &edges);
        assert!(issues.is_empty());
    }

    #[test]
    fn test_dangling_edge_source() {
        let nodes = vec![make_node("n2", "Node B", "Summary", 1.0)];
        let edges = vec![make_edge("e1", "missing", "n2")];
        let issues = CopulaLinter::lint(&nodes, &edges);
        let dangling: Vec<_> = issues.iter().filter(|i| i.rule == "dangling-edge").collect();
        assert_eq!(dangling.len(), 1);
        assert_eq!(dangling[0].severity, LintSeverity::Error);
    }

    #[test]
    fn test_dangling_edge_target() {
        let nodes = vec![make_node("n1", "Node A", "Summary", 1.0)];
        let edges = vec![make_edge("e1", "n1", "missing")];
        let issues = CopulaLinter::lint(&nodes, &edges);
        let dangling: Vec<_> = issues.iter().filter(|i| i.rule == "dangling-edge").collect();
        assert_eq!(dangling.len(), 1);
    }

    #[test]
    fn test_self_loop() {
        let nodes = vec![make_node("n1", "Node A", "Summary", 1.0)];
        let edges = vec![make_edge("e1", "n1", "n1")];
        let issues = CopulaLinter::lint(&nodes, &edges);
        let self_loops: Vec<_> = issues.iter().filter(|i| i.rule == "self-loop").collect();
        assert_eq!(self_loops.len(), 1);
        assert_eq!(self_loops[0].severity, LintSeverity::Warning);
    }

    #[test]
    fn test_confidence_mismatch() {
        let mut node = make_node("n1", "Node A", "Summary", 0.5);
        node.confidence = Confidence::Extracted;
        let issues = CopulaLinter::lint(&[node], &[]);
        let mismatches: Vec<_> = issues
            .iter()
            .filter(|i| i.rule == "confidence-mismatch")
            .collect();
        assert_eq!(mismatches.len(), 1);
        assert_eq!(mismatches[0].severity, LintSeverity::Error);
    }

    #[test]
    fn test_missing_summary() {
        let node = make_node("n1", "Node A", "", 1.0);
        let issues = CopulaLinter::lint(&[node], &[]);
        let missing: Vec<_> = issues.iter().filter(|i| i.rule == "missing-summary").collect();
        assert_eq!(missing.len(), 1);
        assert_eq!(missing[0].severity, LintSeverity::Warning);
    }

    #[test]
    fn test_orphan_node() {
        let nodes = vec![
            make_node("n1", "Node A", "Summary", 1.0),
            make_node("n2", "Node B", "Summary", 1.0),
        ];
        let edges = vec![make_edge("e1", "n1", "n2")];

        let issues = CopulaLinter::lint(&nodes, &edges);
        // n1 and n2 are connected, no orphans
        let orphans: Vec<_> = issues.iter().filter(|i| i.rule == "orphan-node").collect();
        assert!(orphans.is_empty());
    }

    #[test]
    fn test_orphan_node_detected() {
        let nodes = vec![
            make_node("n1", "Node A", "Summary", 1.0),
            make_node("n2", "Orphan", "Summary", 1.0),
        ];
        let issues = CopulaLinter::lint(&nodes, &[]);
        let orphans: Vec<_> = issues.iter().filter(|i| i.rule == "orphan-node").collect();
        assert_eq!(orphans.len(), 2);
    }

    #[test]
    fn test_duplicate_labels() {
        let nodes = vec![
            make_node("n1", "Same Label", "Summary", 1.0),
            make_node("n2", "Same Label", "Summary", 1.0),
        ];
        let issues = CopulaLinter::lint(&nodes, &[]);
        let dupes: Vec<_> = issues.iter().filter(|i| i.rule == "duplicate-label").collect();
        assert_eq!(dupes.len(), 1);
        assert_eq!(dupes[0].severity, LintSeverity::Info);
    }

    #[test]
    fn test_circular_dependency() {
        let nodes = vec![
            make_node("a", "A", "Summary", 1.0),
            make_node("b", "B", "Summary", 1.0),
            make_node("c", "C", "Summary", 1.0),
        ];
        let edges = vec![
            make_edge("e1", "a", "b"),
            make_edge("e2", "b", "c"),
            make_edge("e3", "c", "a"),
        ];
        let issues = CopulaLinter::lint(&nodes, &edges);
        let circular: Vec<_> = issues
            .iter()
            .filter(|i| i.rule == "circular-dependency")
            .collect();
        assert!(!circular.is_empty());
        assert_eq!(circular[0].severity, LintSeverity::Error);
    }

    #[test]
    fn test_no_false_positive_cycle() {
        let nodes = vec![
            make_node("a", "A", "Summary", 1.0),
            make_node("b", "B", "Summary", 1.0),
            make_node("c", "C", "Summary", 1.0),
        ];
        let edges = vec![
            make_edge("e1", "a", "b"),
            make_edge("e2", "a", "c"),
            make_edge("e3", "b", "c"),
        ];
        let issues = CopulaLinter::lint(&nodes, &edges);
        let circular: Vec<_> = issues
            .iter()
            .filter(|i| i.rule == "circular-dependency")
            .collect();
        assert!(circular.is_empty());
    }
}
