/// Token budget management for search queries.
///
/// Controls how much content is loaded per query to stay within
/// LLM context limits.
pub struct TokenBudget {
    pub max_per_node: usize,
    pub max_nodes_per_query: usize,
    pub query_budget: usize,
    pub summary_threshold: usize,
}

impl Default for TokenBudget {
    fn default() -> Self {
        Self {
            max_per_node: 20_000,
            max_nodes_per_query: 10,
            query_budget: 1_000,
            summary_threshold: 200,
        }
    }
}

impl TokenBudget {
    /// Create a budget with a specific query token limit.
    pub fn with_budget(tokens: usize) -> Self {
        Self {
            query_budget: tokens,
            ..Default::default()
        }
    }

    /// Select nodes within the token budget from a sorted list of candidates.
    ///
    /// Candidates should be pre-sorted by relevance (highest first).
    /// Returns references to the selected candidates.
    pub fn select_nodes<'a>(
        &self,
        candidates: &'a [MatchedNode],
        budget: usize,
    ) -> Vec<&'a MatchedNode> {
        let effective_budget = if budget > 0 {
            budget
        } else {
            self.query_budget
        };
        let mut used = 0;
        let mut selected = Vec::new();

        for candidate in candidates {
            if selected.len() >= self.max_nodes_per_query {
                break;
            }
            let cost = candidate.token_estimate;
            if used + cost > effective_budget {
                continue; // Skip this node, try smaller ones
            }
            used += cost;
            selected.push(candidate);
        }

        selected
    }
}

/// A node matched by search, with relevance scoring.
#[derive(Debug, Clone)]
pub struct MatchedNode {
    pub node_id: String,
    pub label: String,
    pub relevance: f64,
    pub path: Vec<String>,
    pub token_estimate: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_matched(id: &str, tokens: usize, relevance: f64) -> MatchedNode {
        MatchedNode {
            node_id: id.to_string(),
            label: format!("Node {}", id),
            relevance,
            path: vec![],
            token_estimate: tokens,
        }
    }

    #[test]
    fn test_default_budget() {
        let b = TokenBudget::default();
        assert_eq!(b.max_per_node, 20_000);
        assert_eq!(b.max_nodes_per_query, 10);
        assert_eq!(b.query_budget, 1_000);
        assert_eq!(b.summary_threshold, 200);
    }

    #[test]
    fn test_with_budget() {
        let b = TokenBudget::with_budget(2_000);
        assert_eq!(b.query_budget, 2_000);
        assert_eq!(b.max_nodes_per_query, 10); // default preserved
    }

    #[test]
    fn test_select_nodes_within_budget() {
        let budget = TokenBudget::default();
        let candidates = vec![
            make_matched("a", 300, 0.9),
            make_matched("b", 400, 0.8),
            make_matched("c", 500, 0.7),
        ];

        let selected = budget.select_nodes(&candidates, 1_000);
        assert_eq!(selected.len(), 2); // 300 + 400 = 700, can't fit 500
        assert_eq!(selected[0].node_id, "a");
        assert_eq!(selected[1].node_id, "b");
    }

    #[test]
    fn test_select_nodes_respects_max_count() {
        let mut budget = TokenBudget::default();
        budget.max_nodes_per_query = 2;

        let candidates = vec![
            make_matched("a", 100, 0.9),
            make_matched("b", 100, 0.8),
            make_matched("c", 100, 0.7),
        ];

        let selected = budget.select_nodes(&candidates, 10_000);
        assert_eq!(selected.len(), 2);
    }

    #[test]
    fn test_select_nodes_empty() {
        let budget = TokenBudget::default();
        let selected = budget.select_nodes(&[], 1_000);
        assert!(selected.is_empty());
    }

    #[test]
    fn test_select_nodes_uses_default_budget_when_zero() {
        let budget = TokenBudget::with_budget(500);
        let candidates = vec![
            make_matched("a", 200, 0.9),
            make_matched("b", 200, 0.8),
            make_matched("c", 200, 0.7),
        ];

        // budget=0 means use default (500)
        let selected = budget.select_nodes(&candidates, 0);
        assert_eq!(selected.len(), 2); // 200 + 200 = 400 fits, 600 doesn't
    }

    #[test]
    fn test_select_nodes_skips_oversized() {
        let budget = TokenBudget::with_budget(500);
        let candidates = vec![
            make_matched("big", 800, 0.9), // too big
            make_matched("small", 200, 0.8),
            make_matched("tiny", 100, 0.7),
        ];

        let selected = budget.select_nodes(&candidates, 500);
        assert_eq!(selected.len(), 2);
        assert_eq!(selected[0].node_id, "small");
        assert_eq!(selected[1].node_id, "tiny");
    }
}
