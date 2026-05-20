use serde::{Deserialize, Serialize};

use super::community::Community;
use super::types::{Confidence, CopulaEdge, CopulaNode, NodeType};

/// A node in the PageIndex tree.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreeNode {
    pub title: String,
    pub node_id: String,
    pub summary: Option<String>,
    pub content_ref: Option<String>,
    pub confidence: Option<Confidence>,
    pub children: Vec<TreeNode>,
    pub token_estimate: usize,
}

/// A community's knowledge organized as a tree.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommunityTree {
    pub community_id: String,
    pub root: TreeNode,
    pub total_nodes: usize,
    pub total_tokens: usize,
    pub last_indexed: String,
}

/// Builds PageIndex trees from communities.
pub struct TreeBuilder;

impl TreeBuilder {
    /// Build a tree for a single community from its nodes and edges.
    pub fn build(
        community: &Community,
        nodes: &[CopulaNode],
        _edges: &[CopulaEdge],
    ) -> CommunityTree {
        let now = chrono::Utc::now().to_rfc3339();

        // Collect nodes belonging to this community
        let community_nodes: Vec<&CopulaNode> = nodes
            .iter()
            .filter(|n| community.node_ids.contains(&n.id))
            .collect();

        // Group by NodeType
        let mut groups: std::collections::HashMap<NodeType, Vec<&CopulaNode>> =
            std::collections::HashMap::new();
        for node in &community_nodes {
            groups.entry(node.node_type.clone()).or_default().push(node);
        }

        // Build subtree for each node type
        let mut children: Vec<TreeNode> = Vec::new();

        // Order: Spec, Decision, Experiment, Pattern, Rule, Bug, Metric, Concept, Code
        let type_order = [
            NodeType::Spec,
            NodeType::Decision,
            NodeType::Experiment,
            NodeType::Pattern,
            NodeType::Rule,
            NodeType::Bug,
            NodeType::Metric,
            NodeType::Concept,
            NodeType::Code,
        ];

        for nt in &type_order {
            if let Some(mut group) = groups.remove(nt) {
                if group.is_empty() {
                    continue;
                }

                // Sort: tier order (mvp→core→product→rfp), then confidence desc
                group.sort_by(|a, b| {
                    let ta = tier_order(a.tier.as_deref());
                    let tb = tier_order(b.tier.as_deref());
                    ta.cmp(&tb).then_with(|| {
                        b.confidence_score
                            .partial_cmp(&a.confidence_score)
                            .unwrap_or(std::cmp::Ordering::Equal)
                    })
                });

                let subtree_title = type_label(nt);
                let mut subtree_children: Vec<TreeNode> = Vec::new();

                for node in &group {
                    let leaf = TreeNode {
                        title: truncate_label(&node.label, 60),
                        node_id: node.id.clone(),
                        summary: if node.summary.is_empty() {
                            None
                        } else {
                            Some(node.summary.clone())
                        },
                        content_ref: None,
                        confidence: Some(node.confidence.clone()),
                        children: vec![],
                        token_estimate: estimate_tokens(&node.label, &node.summary),
                    };
                    subtree_children.push(leaf);
                }

                let subtree = TreeNode {
                    title: subtree_title,
                    node_id: format!("{}-subtree", nt_label(nt)),
                    summary: None,
                    content_ref: None,
                    confidence: None,
                    children: subtree_children,
                    token_estimate: 0, // parent nodes don't count
                };
                children.push(subtree);
            }
        }

        let total_tokens: usize = children
            .iter()
            .map(|c| c.children.iter().map(|lc| lc.token_estimate).sum::<usize>())
            .sum();

        let root = TreeNode {
            title: community.label.clone(),
            node_id: format!("community-{}", community.id),
            summary: None,
            content_ref: None,
            confidence: None,
            children,
            token_estimate: 0,
        };

        CommunityTree {
            community_id: community.id.clone(),
            root,
            total_nodes: community_nodes.len(),
            total_tokens,
            last_indexed: now,
        }
    }
}

/// Tier sort order: MVP=0, Core=1, Product=2, RFP=3, None=4.
fn tier_order(tier: Option<&str>) -> u8 {
    match tier {
        Some("mvp") => 0,
        Some("core") => 1,
        Some("product") => 2,
        Some("rfp") => 3,
        _ => 4,
    }
}

/// Korean labels for subtree categories matching the plan spec.
fn type_label(nt: &NodeType) -> String {
    match nt {
        NodeType::Spec => "스펙 요구사항".to_string(),
        NodeType::Decision => "구현 결정".to_string(),
        NodeType::Experiment => "실험 결과".to_string(),
        NodeType::Pattern => "학습된 패턴".to_string(),
        NodeType::Rule => "거버넌스 규칙".to_string(),
        NodeType::Bug => "알려진 함정".to_string(),
        NodeType::Metric => "품질 지표".to_string(),
        NodeType::Concept => "도메인 개념".to_string(),
        NodeType::Code => "구현 엔티티".to_string(),
    }
}

fn nt_label(nt: &NodeType) -> &'static str {
    match nt {
        NodeType::Spec => "spec",
        NodeType::Decision => "decision",
        NodeType::Experiment => "experiment",
        NodeType::Pattern => "pattern",
        NodeType::Rule => "rule",
        NodeType::Bug => "bug",
        NodeType::Metric => "metric",
        NodeType::Concept => "concept",
        NodeType::Code => "code",
    }
}

fn truncate_label(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let truncated: String = s.chars().take(max - 3).collect();
        format!("{}...", truncated)
    }
}

/// Rough token estimate: ~4 chars per token.
fn estimate_tokens(label: &str, summary: &str) -> usize {
    let char_count = label.chars().count() + summary.chars().count();
    char_count.div_ceil(4)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_node(id: &str, nt: NodeType, tier: Option<&str>) -> CopulaNode {
        CopulaNode {
            id: id.to_string(),
            label: format!("Label for {}", id),
            node_type: nt,
            confidence: Confidence::Extracted,
            confidence_score: 1.0,
            source: "test".to_string(),
            domain: "core".to_string(),
            community: None,
            tier: tier.map(|t| t.to_string()),
            summary: format!("Summary for {}", id),
            fingerprint: None,
            created_at: "2026-04-12T00:00:00Z".to_string(),
            updated_at: "2026-04-12T00:00:00Z".to_string(),
        }
    }

    fn make_community(id: &str, node_ids: &[&str]) -> Community {
        Community {
            id: id.to_string(),
            label: format!("Community {}", id),
            node_ids: node_ids.iter().map(|s| s.to_string()).collect(),
            cohesion: 0.5,
            edge_count: 0,
            cross_edges: 0,
        }
    }

    #[test]
    fn test_build_empty_community() {
        let comm = make_community("test", &[]);
        let tree = TreeBuilder::build(&comm, &[], &[]);
        assert_eq!(tree.total_nodes, 0);
        assert_eq!(tree.community_id, "test");
        assert!(tree.root.children.is_empty());
    }

    #[test]
    fn test_build_single_spec() {
        let node = make_node("n1", NodeType::Spec, Some("mvp"));
        let comm = make_community("auth", &["n1"]);

        let tree = TreeBuilder::build(&comm, &[node], &[]);
        assert_eq!(tree.total_nodes, 1);
        assert_eq!(tree.root.children.len(), 1); // one subtree: 스펙 요구사항
        assert_eq!(tree.root.children[0].title, "스펙 요구사항");
        assert_eq!(tree.root.children[0].children.len(), 1);
        assert_eq!(tree.root.children[0].children[0].node_id, "n1");
    }

    #[test]
    fn test_build_multiple_types() {
        let nodes = vec![
            make_node("s1", NodeType::Spec, Some("mvp")),
            make_node("d1", NodeType::Decision, None),
            make_node("e1", NodeType::Experiment, None),
        ];
        let comm = make_community("mixed", &["s1", "d1", "e1"]);

        let tree = TreeBuilder::build(&comm, &nodes, &[]);
        assert_eq!(tree.total_nodes, 3);
        assert_eq!(tree.root.children.len(), 3);

        // Ordered: Spec, Decision, Experiment
        assert_eq!(tree.root.children[0].title, "스펙 요구사항");
        assert_eq!(tree.root.children[1].title, "구현 결정");
        assert_eq!(tree.root.children[2].title, "실험 결과");
    }

    #[test]
    fn test_tier_sorting() {
        let nodes = vec![
            make_node("rfp1", NodeType::Spec, Some("rfp")),
            make_node("mvp1", NodeType::Spec, Some("mvp")),
            make_node("core1", NodeType::Spec, Some("core")),
            make_node("prod1", NodeType::Spec, Some("product")),
        ];
        let comm = make_community("sorted", &["rfp1", "mvp1", "core1", "prod1"]);

        let tree = TreeBuilder::build(&comm, &nodes, &[]);
        let spec_subtree = &tree.root.children[0];

        // Should be sorted: MVP, Core, Product, RFP
        assert_eq!(spec_subtree.children[0].node_id, "mvp1");
        assert_eq!(spec_subtree.children[1].node_id, "core1");
        assert_eq!(spec_subtree.children[2].node_id, "prod1");
        assert_eq!(spec_subtree.children[3].node_id, "rfp1");
    }

    #[test]
    fn test_confidence_sorting_within_same_tier() {
        let mut n1 = make_node("low", NodeType::Spec, Some("mvp"));
        n1.confidence = Confidence::Inferred;
        n1.confidence_score = 0.4;

        let n2 = make_node("high", NodeType::Spec, Some("mvp"));

        let nodes = vec![n1, n2];
        let comm = make_community("conf", &["low", "high"]);

        let tree = TreeBuilder::build(&comm, &nodes, &[]);
        let spec_subtree = &tree.root.children[0];

        // Higher confidence first
        assert_eq!(spec_subtree.children[0].node_id, "high");
        assert_eq!(spec_subtree.children[1].node_id, "low");
    }

    #[test]
    fn test_all_node_types_have_labels() {
        let types = [
            NodeType::Spec,
            NodeType::Decision,
            NodeType::Experiment,
            NodeType::Pattern,
            NodeType::Rule,
            NodeType::Bug,
            NodeType::Metric,
            NodeType::Concept,
            NodeType::Code,
        ];
        for nt in &types {
            let label = type_label(nt);
            assert!(!label.is_empty(), "Missing label for {:?}", nt);
        }
    }

    #[test]
    fn test_truncate_label() {
        assert_eq!(truncate_label("hello", 10), "hello");
        assert_eq!(
            truncate_label("a very long label that exceeds the max", 15).len(),
            15
        );
        assert!(truncate_label("a very long label that exceeds the max", 15).ends_with("..."));
    }

    #[test]
    fn test_token_estimate() {
        assert!(estimate_tokens("hello", "world") > 0);
        assert_eq!(estimate_tokens("", ""), 0);
    }

    #[test]
    fn test_community_tree_serde() {
        let node = make_node("n1", NodeType::Spec, Some("mvp"));
        let comm = make_community("test", &["n1"]);
        let tree = TreeBuilder::build(&comm, &[node], &[]);

        let json = serde_json::to_string(&tree).unwrap();
        let back: CommunityTree = serde_json::from_str(&json).unwrap();
        assert_eq!(tree.community_id, back.community_id);
        assert_eq!(tree.total_nodes, back.total_nodes);
    }

    #[test]
    fn test_nodes_not_in_community_filtered_out() {
        let nodes = vec![
            make_node("in", NodeType::Spec, Some("mvp")),
            make_node("out", NodeType::Spec, Some("mvp")),
        ];
        let comm = make_community("partial", &["in"]);

        let tree = TreeBuilder::build(&comm, &nodes, &[]);
        assert_eq!(tree.total_nodes, 1);
        assert_eq!(tree.root.children[0].children[0].node_id, "in");
    }
}
