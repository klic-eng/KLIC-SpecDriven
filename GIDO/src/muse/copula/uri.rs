use super::types::NodeType;

/// URI builder for Copula knowledge graph entities.
///
/// All URIs follow the scheme: `gido://copula/{type}/{id}`
pub struct CopulaUriBuilder;

impl CopulaUriBuilder {
    const BASE: &'static str = "gido://copula";

    pub fn node_uri(node_type: &NodeType, id: &str) -> String {
        let prefix = Self::type_prefix(node_type);
        format!("{}/{}/{}", Self::BASE, prefix, id)
    }

    pub fn edge_uri(edge_id: &str) -> String {
        format!("{}/edge/{}", Self::BASE, edge_id)
    }

    pub fn tree_uri(community_id: &str) -> String {
        format!("{}/tree/{}", Self::BASE, community_id)
    }

    /// Check if a URI belongs to the Copula scope.
    pub fn is_copula_uri(uri: &str) -> bool {
        uri.starts_with(Self::BASE)
    }

    /// Extract the type prefix from a Copula URI.
    /// Returns None if the URI is not a valid Copula node URI.
    pub fn extract_type(uri: &str) -> Option<&str> {
        if !Self::is_copula_uri(uri) {
            return None;
        }
        let rest = &uri[Self::BASE.len()..];
        // Skip leading '/'
        let rest = rest.strip_prefix('/')?;
        // Extract first segment
        rest.split('/').next()
    }

    fn type_prefix(node_type: &NodeType) -> &'static str {
        match node_type {
            NodeType::Spec => "spec",
            NodeType::Decision => "decision",
            NodeType::Experiment => "experiment",
            NodeType::Pattern => "pattern",
            NodeType::Rule => "rule",
            NodeType::Concept => "concept",
            NodeType::Bug => "bug",
            NodeType::Metric => "metric",
            NodeType::Code => "code",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_node_uri_all_types() {
        let cases = vec![
            (
                NodeType::Spec,
                "G-SFR-AUTH-001",
                "gido://copula/spec/G-SFR-AUTH-001",
            ),
            (
                NodeType::Decision,
                "oauth2-choice",
                "gido://copula/decision/oauth2-choice",
            ),
            (
                NodeType::Experiment,
                "R1-code",
                "gido://copula/experiment/R1-code",
            ),
            (
                NodeType::Pattern,
                "tdd-first",
                "gido://copula/pattern/tdd-first",
            ),
            (NodeType::Rule, "K-TDD-001", "gido://copula/rule/K-TDD-001"),
            (
                NodeType::Concept,
                "PKCE-flow",
                "gido://copula/concept/PKCE-flow",
            ),
            (
                NodeType::Bug,
                "refresh-race",
                "gido://copula/bug/refresh-race",
            ),
            (
                NodeType::Metric,
                "trust-0.82",
                "gido://copula/metric/trust-0.82",
            ),
            (
                NodeType::Code,
                "src/auth.rs::login",
                "gido://copula/code/src/auth.rs::login",
            ),
        ];

        for (node_type, id, expected) in cases {
            assert_eq!(CopulaUriBuilder::node_uri(&node_type, id), expected);
        }
    }

    #[test]
    fn test_edge_uri() {
        assert_eq!(
            CopulaUriBuilder::edge_uri("uuid-123"),
            "gido://copula/edge/uuid-123"
        );
    }

    #[test]
    fn test_tree_uri() {
        assert_eq!(
            CopulaUriBuilder::tree_uri("auth"),
            "gido://copula/tree/auth"
        );
    }

    #[test]
    fn test_is_copula_uri() {
        assert!(CopulaUriBuilder::is_copula_uri("gido://copula/spec/ABC"));
        assert!(CopulaUriBuilder::is_copula_uri("gido://copula/edge/123"));
        assert!(!CopulaUriBuilder::is_copula_uri(
            "gido://muse/observation/123"
        ));
        assert!(!CopulaUriBuilder::is_copula_uri("gido://kg/uuid"));
        assert!(!CopulaUriBuilder::is_copula_uri("https://example.com"));
    }

    #[test]
    fn test_extract_type() {
        assert_eq!(
            Some("spec"),
            CopulaUriBuilder::extract_type("gido://copula/spec/G-SFR-AUTH-001")
        );
        assert_eq!(
            Some("code"),
            CopulaUriBuilder::extract_type("gido://copula/code/src/auth.rs::login")
        );
        assert_eq!(
            Some("edge"),
            CopulaUriBuilder::extract_type("gido://copula/edge/uuid-123")
        );
        assert_eq!(
            None,
            CopulaUriBuilder::extract_type("gido://muse/observation/123")
        );
    }
}
