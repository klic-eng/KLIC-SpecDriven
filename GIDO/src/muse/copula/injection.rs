use super::search::CopulaSearch;

/// Result of context injection for a user message.
#[derive(Debug)]
pub struct InjectionResult {
    pub query: String,
    pub context: String,
    pub tokens: usize,
    pub matched_nodes: usize,
}

/// Auto-context injector that augments user messages with relevant knowledge.
pub struct ContextInjector {
    search: CopulaSearch,
}

/// Skip conditions:
/// - Message < 10 chars
/// - Message starts with / (command)
const MIN_MESSAGE_LEN: usize = 10;

impl ContextInjector {
    pub fn new(search: CopulaSearch) -> Self {
        Self { search }
    }

    /// Extract relevant knowledge from the graph based on a user message.
    ///
    /// Returns None if skip conditions are met or no relevant knowledge found.
    pub async fn inject(&self, user_message: &str) -> Result<Option<InjectionResult>, String> {
        // Skip conditions
        if Self::should_skip(user_message) {
            return Ok(None);
        }

        let keywords = Self::extract_keywords(user_message);
        if keywords.is_empty() {
            return Ok(None);
        }

        let query = keywords.join(" ");
        let result = self.search.search(&query, 1000).await;

        if result.matched_nodes.is_empty() {
            return Ok(None);
        }

        let context = Self::format_context(&result.matched_nodes, &query);
        let tokens = context.chars().count() / 4; // rough estimate (char-based for CJK)

        Ok(Some(InjectionResult {
            query,
            context,
            tokens,
            matched_nodes: result.matched_nodes.len(),
        }))
    }

    /// Check if injection should be skipped for this message.
    fn should_skip(message: &str) -> bool {
        let trimmed = message.trim();
        trimmed.chars().count() < MIN_MESSAGE_LEN || trimmed.starts_with('/')
    }

    /// Extract meaningful keywords from a user message.
    fn extract_keywords(message: &str) -> Vec<String> {
        // Remove common stop words and extract key terms
        let stop_words = [
            "the", "a", "an", "is", "are", "was", "were", "be", "been", "have", "has", "had", "do",
            "does", "did", "will", "would", "could", "should", "may", "might", "shall", "can",
            "to", "of", "in", "for", "on", "with", "at", "by", "from", "it", "this", "that",
            "these", "those", "and", "or", "but", "not", "how", "what", "where", "when", "why",
            "who", "which",
        ];

        message
            .split_whitespace()
            .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()))
            .filter(|w| w.len() >= 2)
            .map(|w| w.to_lowercase())
            .filter(|w| !stop_words.contains(&w.as_str()))
            .collect()
    }

    /// Format matched nodes into copula-context XML.
    fn format_context(matched_nodes: &[super::budget::MatchedNode], query: &str) -> String {
        let mut lines = Vec::new();
        lines.push("<copula-context>".to_string());
        lines.push("## Related Knowledge (auto-search)".to_string());
        lines.push(String::new());

        for node in matched_nodes.iter().take(5) {
            lines.push(format!(
                "- {} (relevance: {:.0}%)",
                node.label,
                node.relevance * 100.0
            ));
        }

        lines.push(String::new());
        lines.push(format!(
            "Source: Copula knowledge graph (query: \"{}\")",
            query
        ));
        lines.push("</copula-context>".to_string());

        lines.join("\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_should_skip_short_message() {
        assert!(ContextInjector::should_skip("hi"));
        assert!(ContextInjector::should_skip("  ab  "));
    }

    #[test]
    fn test_should_skip_command() {
        assert!(ContextInjector::should_skip("/gido:fde:brainstorm"));
        assert!(ContextInjector::should_skip("/commit"));
    }

    #[test]
    fn test_should_not_skip_normal() {
        assert!(!ContextInjector::should_skip(
            "How does the authentication system work?"
        ));
        assert!(!ContextInjector::should_skip("JWT 토큰 발급 방법"));
    }

    #[test]
    fn test_extract_keywords() {
        let kws = ContextInjector::extract_keywords("How does the JWT authentication system work?");
        assert!(kws.contains(&"jwt".to_string()));
        assert!(kws.contains(&"authentication".to_string()));
        assert!(kws.contains(&"system".to_string()));
        assert!(kws.contains(&"work".to_string()));
        // stop words should be filtered
        assert!(!kws.contains(&"how".to_string()));
        assert!(!kws.contains(&"does".to_string()));
        assert!(!kws.contains(&"the".to_string()));
    }

    #[test]
    fn test_extract_keywords_korean() {
        let kws = ContextInjector::extract_keywords("JWT 토큰 발급 방법을 알려주세요");
        assert!(kws.contains(&"jwt".to_string()));
        assert!(kws.contains(&"토큰".to_string()));
        assert!(kws.contains(&"발급".to_string()));
    }

    #[test]
    fn test_format_context() {
        let nodes = vec![super::super::budget::MatchedNode {
            node_id: "n1".to_string(),
            label: "JWT Authentication".to_string(),
            relevance: 0.9,
            path: vec![],
            token_estimate: 50,
        }];
        let ctx = ContextInjector::format_context(&nodes, "JWT auth");
        assert!(ctx.contains("<copula-context>"));
        assert!(ctx.contains("</copula-context>"));
        assert!(ctx.contains("JWT Authentication"));
        assert!(ctx.contains("90%"));
    }
}
