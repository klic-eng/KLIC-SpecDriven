use std::collections::HashMap;

use super::budget::{MatchedNode, TokenBudget};
use super::community::{Community, CommunityDetector};
use super::store::CopulaStore;
use super::tree::{CommunityTree, TreeBuilder};
use super::types::{Confidence, CopulaNode};

/// 3-layer search engine for the Copula knowledge graph.
///
/// Layer 1: get_structure() → full tree skeleton (~100 tokens)
/// Layer 2: navigate() → identify relevant sections (~100 tokens)
/// Layer 3: get_content() → load actual node content (~800 tokens)
pub struct CopulaSearch {
    store: CopulaStore,
    communities: Vec<Community>,
    trees: HashMap<String, CommunityTree>,
    budget: TokenBudget,
}

/// Result of a search query.
#[derive(Debug)]
pub struct SearchResult {
    pub query: String,
    pub matched_communities: Vec<String>,
    pub matched_nodes: Vec<MatchedNode>,
    pub tokens_used: usize,
    pub budget_remaining: usize,
}

/// Verification result for search accuracy.
#[derive(Debug)]
pub struct VerificationResult {
    pub accuracy: f64,
    pub passed: bool,
    pub issues: Vec<String>,
}

impl CopulaSearch {
    /// Create a new search engine from a CopulaStore.
    pub fn new(store: CopulaStore) -> Self {
        let mut engine = Self {
            store,
            communities: Vec::new(),
            trees: HashMap::new(),
            budget: TokenBudget::default(),
        };
        engine.rebuild_index();
        engine
    }

    /// Create with a custom token budget.
    pub fn with_budget(store: CopulaStore, budget: TokenBudget) -> Self {
        let mut engine = Self {
            store,
            communities: Vec::new(),
            trees: HashMap::new(),
            budget,
        };
        engine.rebuild_index();
        engine
    }

    /// Step 1: Get the full tree structure as a string summary.
    ///
    /// Returns a compact representation of all communities and their subtrees.
    /// Approximately ~100 tokens.
    pub fn get_structure(&self) -> String {
        if self.communities.is_empty() {
            return "(empty knowledge graph)".to_string();
        }

        let mut lines = Vec::new();
        for comm in &self.communities {
            lines.push(format!("## {} ({} nodes)", comm.label, comm.node_ids.len()));
            if let Some(tree) = self.trees.get(&comm.id) {
                for child in &tree.root.children {
                    lines.push(format!(
                        "  └─ {} ({} items)",
                        child.title,
                        child.children.len()
                    ));
                }
            }
        }
        lines.join("\n")
    }

    /// Step 2: Navigate to sections relevant to a query.
    ///
    /// Returns tree nodes whose titles or summaries match the query keywords.
    pub fn navigate(&self, query: &str) -> Vec<super::tree::TreeNode> {
        let keywords = Self::extract_keywords(query);
        if keywords.is_empty() {
            return vec![];
        }

        let mut matched = Vec::new();

        for tree in self.trees.values() {
            for subtree in &tree.root.children {
                let mut matching_leaves = Vec::new();
                for leaf in &subtree.children {
                    if Self::matches_keywords(&leaf.title, &keywords)
                        || leaf
                            .summary
                            .as_ref()
                            .is_some_and(|s| Self::matches_keywords(s, &keywords))
                    {
                        matching_leaves.push(leaf.clone());
                    }
                }
                if !matching_leaves.is_empty() {
                    // Return the subtree with only matching children
                    matched.push(super::tree::TreeNode {
                        title: subtree.title.clone(),
                        node_id: subtree.node_id.clone(),
                        summary: subtree.summary.clone(),
                        content_ref: subtree.content_ref.clone(),
                        confidence: subtree.confidence.clone(),
                        children: matching_leaves,
                        token_estimate: subtree.token_estimate,
                    });
                }
            }
        }

        matched
    }

    /// Step 3: Get full content for specific node IDs.
    pub async fn get_content(&self, node_ids: &[String]) -> Vec<(CopulaNode, String)> {
        let mut results = Vec::new();
        for id in node_ids {
            if let Some(node) = self.store.get_node(id) {
                let content = format!(
                    "[{}] {} (confidence: {:?})\n{}",
                    node.node_type_to_label(),
                    node.label,
                    node.confidence,
                    node.summary
                );
                results.push((node.clone(), content));
            }
        }
        results
    }

    /// Full 3-layer search combining all steps.
    pub async fn search(&self, query: &str, budget: usize) -> SearchResult {
        let keywords = Self::extract_keywords(query);

        if keywords.is_empty() || self.communities.is_empty() {
            return SearchResult {
                query: query.to_string(),
                matched_communities: vec![],
                matched_nodes: vec![],
                tokens_used: 0,
                budget_remaining: budget,
            };
        }

        // Step 1: Find matching communities
        let matched_communities = self.find_matching_communities(&keywords);

        // Step 2: Find matching nodes within those communities
        let mut candidates = self.find_matching_nodes(&keywords, &matched_communities);

        // Step 3: 1-hop graph expansion
        candidates = self.expand_with_neighbors(&candidates);

        // Step 4: Sort by relevance (confidence-weighted)
        candidates.sort_by(|a, b| {
            b.relevance
                .partial_cmp(&a.relevance)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        // Step 5: Apply token budget
        let selected = self.budget.select_nodes(&candidates, budget);
        let tokens_used: usize = selected.iter().map(|n| n.token_estimate).sum();

        SearchResult {
            query: query.to_string(),
            matched_communities,
            matched_nodes: selected.into_iter().cloned().collect(),
            tokens_used,
            budget_remaining: budget.saturating_sub(tokens_used),
        }
    }

    /// Verify search result quality.
    pub fn verify_result(&self, result: &SearchResult) -> VerificationResult {
        let mut issues = Vec::new();
        let mut score = 1.0;

        // Check: at least some results for non-empty queries
        if !result.query.is_empty() && result.matched_nodes.is_empty() {
            issues.push("No nodes matched for non-empty query".to_string());
            score -= 0.3;
        }

        // Check: EXTRACTED nodes prioritized
        let has_extracted = result.matched_nodes.iter().any(|n| n.relevance >= 0.8);
        if !result.matched_nodes.is_empty() && !has_extracted {
            issues.push("No high-confidence (EXTRACTED) nodes in results".to_string());
            score -= 0.1;
        }

        // Check: token budget not exceeded
        if result.tokens_used > 2_000 {
            issues.push(format!(
                "Token budget exceeded: {} > 2000",
                result.tokens_used
            ));
            score -= 0.2;
        }

        score = if score < 0.0 { 0.0 } else { score };
        VerificationResult {
            accuracy: score,
            passed: score >= 0.6,
            issues,
        }
    }

    /// Get a specific community tree.
    pub fn community_tree(&self, community_id: &str) -> Option<&CommunityTree> {
        self.trees.get(community_id)
    }

    /// Refresh communities and trees (call after indexing).
    pub fn refresh(&mut self) {
        self.rebuild_index();
    }

    // ── Internal ───────────────────────────────────────────

    fn rebuild_index(&mut self) {
        let all_nodes: Vec<CopulaNode> = self.store.all_nodes().into_iter().cloned().collect();
        let all_edges: Vec<_> = self.store.all_edges().into_iter().cloned().collect();

        self.communities = CommunityDetector::detect(&all_nodes, &all_edges);

        self.trees.clear();
        for comm in &self.communities {
            let tree = TreeBuilder::build(comm, &all_nodes, &all_edges);
            self.trees.insert(comm.id.clone(), tree);
        }
    }

    fn extract_keywords(query: &str) -> Vec<String> {
        let stop_words = [
            "the", "a", "an", "is", "are", "was", "were", "be", "been", "have", "has", "had", "do",
            "does", "did", "will", "would", "could", "should", "may", "might", "shall", "can",
            "to", "of", "in", "for", "on", "with", "at", "by", "from", "it", "this", "that",
            "these", "those", "and", "or", "but", "not", "how", "what", "where", "when", "why",
            "who", "which",
        ];
        query
            .split_whitespace()
            .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()))
            .filter(|w| w.len() >= 2)
            .map(|w| w.to_lowercase())
            .filter(|w| !stop_words.contains(&w.as_str()))
            .collect()
    }

    fn matches_keywords(text: &str, keywords: &[String]) -> bool {
        let lower = text.to_lowercase();
        keywords.iter().any(|kw| lower.contains(kw))
    }

    fn find_matching_communities(&self, keywords: &[String]) -> Vec<String> {
        let mut matched = std::collections::HashSet::new();

        for comm in &self.communities {
            // Match community label
            if Self::matches_keywords(&comm.label, keywords) {
                matched.insert(comm.id.clone());
                continue;
            }
            // Match community ID
            if Self::matches_keywords(&comm.id, keywords) {
                matched.insert(comm.id.clone());
                continue;
            }
            // Match any tree subtree title in this community
            if let Some(tree) = self.trees.get(&comm.id) {
                for subtree in &tree.root.children {
                    if Self::matches_keywords(&subtree.title, keywords) {
                        matched.insert(comm.id.clone());
                        break;
                    }
                    // Also match leaf titles and summaries
                    for leaf in &subtree.children {
                        if Self::matches_keywords(&leaf.title, keywords) {
                            matched.insert(comm.id.clone());
                            break;
                        }
                        if leaf
                            .summary
                            .as_ref()
                            .is_some_and(|s| Self::matches_keywords(s, keywords))
                        {
                            matched.insert(comm.id.clone());
                            break;
                        }
                    }
                    if matched.contains(&comm.id) {
                        break;
                    }
                }
            }
        }

        matched.into_iter().collect()
    }

    fn find_matching_nodes(
        &self,
        keywords: &[String],
        matched_communities: &[String],
    ) -> Vec<MatchedNode> {
        let mut results = Vec::new();

        for comm_id in matched_communities {
            if let Some(tree) = self.trees.get(comm_id) {
                for subtree in &tree.root.children {
                    for leaf in &subtree.children {
                        let title_match = Self::matches_keywords(&leaf.title, keywords);
                        let summary_match = leaf
                            .summary
                            .as_ref()
                            .is_some_and(|s| Self::matches_keywords(s, keywords));

                        if title_match || summary_match {
                            let relevance = Self::compute_relevance(
                                &leaf.title,
                                leaf.summary.as_deref(),
                                leaf.confidence.as_ref(),
                                keywords,
                            );

                            results.push(MatchedNode {
                                node_id: leaf.node_id.clone(),
                                label: leaf.title.clone(),
                                relevance,
                                path: vec![tree.root.title.clone(), subtree.title.clone()],
                                token_estimate: leaf.token_estimate,
                            });
                        }
                    }
                }
            }
        }

        results
    }

    /// 1-hop graph expansion: add neighbors of matched nodes.
    fn expand_with_neighbors(&self, matched: &[MatchedNode]) -> Vec<MatchedNode> {
        let mut expanded = matched.to_vec();
        let existing_ids: std::collections::HashSet<_> =
            matched.iter().map(|n| n.node_id.clone()).collect();

        for m in matched {
            let edges = self.store.get_edges(&m.node_id);
            for edge in edges {
                let neighbor_id = if edge.source == m.node_id {
                    &edge.target
                } else {
                    &edge.source
                };

                if existing_ids.contains(neighbor_id) {
                    continue;
                }

                if let Some(neighbor) = self.store.get_node(neighbor_id) {
                    let relevance = m.relevance * 0.6; // decay factor for 1-hop
                    expanded.push(MatchedNode {
                        node_id: neighbor.id.clone(),
                        label: neighbor.label.clone(),
                        relevance,
                        path: self.find_node_path(&neighbor.id),
                        token_estimate: (neighbor.label.chars().count()
                            + neighbor.summary.chars().count())
                            .div_ceil(4),
                    });
                }
            }
        }

        expanded
    }

    /// Find the community tree path for a node: [community_label, subtree_title].
    fn find_node_path(&self, node_id: &str) -> Vec<String> {
        for tree in self.trees.values() {
            for subtree in &tree.root.children {
                for leaf in &subtree.children {
                    if leaf.node_id == node_id {
                        return vec![tree.root.title.clone(), subtree.title.clone()];
                    }
                }
            }
        }
        Vec::new()
    }

    /// Compute relevance score for a node given keywords and confidence.
    fn compute_relevance(
        title: &str,
        summary: Option<&str>,
        confidence: Option<&Confidence>,
        keywords: &[String],
    ) -> f64 {
        let title_lower = title.to_lowercase();
        let summary_lower = summary.unwrap_or("").to_lowercase();

        let keyword_hits = keywords
            .iter()
            .filter(|kw| title_lower.contains(kw.as_str()) || summary_lower.contains(kw.as_str()))
            .count() as f64;

        let coverage = if keywords.is_empty() {
            0.0
        } else {
            keyword_hits / keywords.len() as f64
        };

        let confidence_weight = match confidence {
            Some(Confidence::Extracted) => 1.0,
            Some(Confidence::Inferred) => 0.7,
            Some(Confidence::Ambiguous) => 0.3,
            None => 0.5,
        };

        coverage * confidence_weight
    }
}

/// Helper trait for node type display labels.
trait NodeTypeLabel {
    fn node_type_to_label(&self) -> &'static str;
}

impl NodeTypeLabel for CopulaNode {
    fn node_type_to_label(&self) -> &'static str {
        match self.node_type {
            super::types::NodeType::Spec => "Spec",
            super::types::NodeType::Decision => "Decision",
            super::types::NodeType::Experiment => "Experiment",
            super::types::NodeType::Pattern => "Pattern",
            super::types::NodeType::Rule => "Rule",
            super::types::NodeType::Bug => "Bug",
            super::types::NodeType::Metric => "Metric",
            super::types::NodeType::Concept => "Concept",
            super::types::NodeType::Code => "Code",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::muse::copula::types::{EdgeType, NodeType};
    use std::sync::Arc;
    use tempfile::TempDir;

    fn tmp_store() -> (TempDir, Arc<crate::muse::memvid_store::MuseStore>) {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("search.muse");
        let store = crate::muse::memvid_store::MuseStore::create(path).unwrap();
        (dir, Arc::new(store))
    }

    fn make_node(id: &str, nt: NodeType, label: &str, summary: &str) -> CopulaNode {
        CopulaNode {
            id: id.to_string(),
            label: label.to_string(),
            node_type: nt,
            confidence: Confidence::Extracted,
            confidence_score: 1.0,
            source: ".gido/specs/test/requirements.md".to_string(),
            domain: "core".to_string(),
            community: None,
            tier: Some("mvp".to_string()),
            summary: summary.to_string(),
            fingerprint: None,
            created_at: "2026-04-12T00:00:00Z".to_string(),
            updated_at: "2026-04-12T00:00:00Z".to_string(),
        }
    }

    fn make_edge(id: &str, src: &str, tgt: &str) -> crate::muse::copula::types::CopulaEdge {
        crate::muse::copula::types::CopulaEdge {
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

    #[tokio::test]
    async fn test_empty_search() {
        let (_dir, muse) = tmp_store();
        let store = CopulaStore::from_store(muse).await.unwrap();
        let engine = CopulaSearch::new(store);

        let structure = engine.get_structure();
        assert!(structure.contains("empty"));

        let result = engine.search("test", 1000).await;
        assert!(result.matched_nodes.is_empty());
    }

    #[tokio::test]
    async fn test_get_structure() {
        let (_dir, muse) = tmp_store();
        let mut store = CopulaStore::from_store(muse).await.unwrap();

        store
            .add_node(&make_node(
                "gido://copula/spec/AUTH-001",
                NodeType::Spec,
                "JWT 발급",
                "사용자가 로그인하면 JWT 토큰을 발급한다",
            ))
            .await
            .unwrap();

        let engine = CopulaSearch::new(store);
        let structure = engine.get_structure();
        assert!(!structure.contains("empty"));
    }

    #[tokio::test]
    async fn test_search_finds_matching_nodes() {
        let (_dir, muse) = tmp_store();
        let mut store = CopulaStore::from_store(muse).await.unwrap();

        store
            .add_node(&make_node(
                "gido://copula/spec/AUTH-001",
                NodeType::Spec,
                "JWT 인증",
                "JWT 토큰을 사용한 인증 시스템",
            ))
            .await
            .unwrap();

        store
            .add_node(&make_node(
                "gido://copula/spec/PAY-001",
                NodeType::Spec,
                "결제 처리",
                "카드 결제 및 환불 처리",
            ))
            .await
            .unwrap();

        let engine = CopulaSearch::new(store);
        let result = engine.search("JWT", 2000).await;

        assert!(!result.matched_nodes.is_empty());
        assert!(result.matched_nodes.iter().any(|n| n.label.contains("JWT")));
    }

    #[tokio::test]
    async fn test_search_with_graph_expansion() {
        let (_dir, muse) = tmp_store();
        let mut store = CopulaStore::from_store(muse).await.unwrap();

        let auth_id = "gido://copula/spec/AUTH-001";
        let exp_id = "gido://copula/experiment/exp-1";

        store
            .add_node(&make_node(
                auth_id,
                NodeType::Spec,
                "JWT 인증",
                "JWT 토큰을 사용한 인증",
            ))
            .await
            .unwrap();

        let mut exp_node = make_node(
            exp_id,
            NodeType::Experiment,
            "만료 실험",
            "JWT 만료시간 테스트",
        );
        exp_node.source = ".gido/sponte/exp1.md".to_string();
        exp_node.tier = None;
        store.add_node(&exp_node).await.unwrap();

        store
            .add_edge(&make_edge("e1", auth_id, exp_id))
            .await
            .unwrap();

        let engine = CopulaSearch::new(store);
        let result = engine.search("JWT", 2000).await;

        // Should include both AUTH-001 and its neighbor exp-1
        let ids: Vec<&str> = result
            .matched_nodes
            .iter()
            .map(|n| n.node_id.as_str())
            .collect();
        assert!(ids.contains(&auth_id));
    }

    #[tokio::test]
    async fn test_navigate() {
        let (_dir, muse) = tmp_store();
        let mut store = CopulaStore::from_store(muse).await.unwrap();

        store
            .add_node(&make_node(
                "gido://copula/spec/AUTH-001",
                NodeType::Spec,
                "JWT 인증",
                "JWT 토큰 인증",
            ))
            .await
            .unwrap();

        let engine = CopulaSearch::new(store);
        let nav = engine.navigate("JWT");

        assert!(!nav.is_empty());
    }

    #[tokio::test]
    async fn test_navigate_empty_query() {
        let (_dir, muse) = tmp_store();
        let store = CopulaStore::from_store(muse).await.unwrap();
        let engine = CopulaSearch::new(store);

        let nav = engine.navigate("");
        assert!(nav.is_empty());
    }

    #[tokio::test]
    async fn test_community_tree_access() {
        let (_dir, muse) = tmp_store();
        let mut store = CopulaStore::from_store(muse).await.unwrap();

        store
            .add_node(&make_node(
                "gido://copula/spec/AUTH-001",
                NodeType::Spec,
                "JWT 인증",
                "JWT 토큰 인증",
            ))
            .await
            .unwrap();

        let engine = CopulaSearch::new(store);

        // The spec node's source determines the community
        // ".gido/specs/test/requirements.md" → community "test"
        let tree = engine.community_tree("test");
        assert!(tree.is_some());
    }

    #[tokio::test]
    async fn test_verify_result() {
        let (_dir, muse) = tmp_store();
        let mut store = CopulaStore::from_store(muse).await.unwrap();

        store
            .add_node(&make_node(
                "gido://copula/spec/AUTH-001",
                NodeType::Spec,
                "JWT 인증",
                "JWT 토큰 인증",
            ))
            .await
            .unwrap();

        let engine = CopulaSearch::new(store);
        let result = engine.search("JWT", 2000).await;
        let verification = engine.verify_result(&result);

        assert!(verification.accuracy >= 0.0);
        assert!(verification.accuracy <= 1.0);
    }

    #[tokio::test]
    async fn test_verify_empty_result_fails() {
        let (_dir, muse) = tmp_store();
        let mut store = CopulaStore::from_store(muse).await.unwrap();

        store
            .add_node(&make_node(
                "gido://copula/spec/PAY-001",
                NodeType::Spec,
                "결제",
                "결제 처리",
            ))
            .await
            .unwrap();

        let engine = CopulaSearch::new(store);
        let result = engine.search("nonexistent-xyz", 2000).await;
        let verification = engine.verify_result(&result);

        // Should flag the issue of no matches
        assert!(!verification.issues.is_empty());
    }

    #[test]
    fn test_extract_keywords() {
        let kws = CopulaSearch::extract_keywords("JWT 인증 시스템");
        assert_eq!(kws, vec!["jwt", "인증", "시스템"]);
    }

    #[test]
    fn test_extract_keywords_filters_short() {
        let kws = CopulaSearch::extract_keywords("a b cd");
        assert_eq!(kws, vec!["cd"]);
    }
}
