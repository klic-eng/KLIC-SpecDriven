use serde::{Deserialize, Serialize};

/// Node types in the Copula knowledge graph.
///
/// Each type maps to a specific knowledge source within the GIDO ecosystem.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum NodeType {
    Spec,       // .gido/specs/*/requirements.md
    Decision,   // docs/plans/, design.md
    Experiment, // .gido/sponte/ results
    Pattern,    // .gido/muse/ learned patterns
    Rule,       // .gido/config/constitution.toml
    Concept,    // external documents, domain knowledge
    Bug,        // known issues
    Metric,     // quality metrics (TRUST, coverage)
    Code,       // source code entities (functions, classes, modules)
}

/// Edge types representing relationships between knowledge nodes.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum EdgeType {
    DependsOn,     // explicit dependency (stated in spec / use declaration)
    Implements,    // implementation relation (code has spec ID)
    DerivedFrom,   // derivation (functional association)
    Contradicts,   // contradiction (review needed)
    Supersedes,    // replacement (stated in document)
    ValidatedBy,   // validated by experiment (Sponte Keep)
    InvalidatedBy, // invalidated by experiment (Sponte Discard)
    Calls,         // function/method call (AST call-graph)
    RelatedTo,     // general association (INFERRED similarity)
}

/// Confidence level for knowledge provenance.
///
/// | Level      | Condition                          | Default Score | Range    |
/// |------------|------------------------------------|---------------|----------|
/// | EXTRACTED  | Explicitly stated in code/doc       | 1.0           | fixed    |
/// | INFERRED   | Functional association (no direct ref) | 0.6       | 0.4-0.9  |
/// | AMBIGUOUS  | Insufficient evidence, manual review needed | 0.2 | 0.1-0.3  |
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "UPPERCASE")]
pub enum Confidence {
    Extracted,
    Inferred,
    Ambiguous,
}

impl Confidence {
    pub fn default_score(&self) -> f64 {
        match self {
            Self::Extracted => 1.0,
            Self::Inferred => 0.6,
            Self::Ambiguous => 0.2,
        }
    }

    /// Validate that a score falls within the allowed range for this confidence level.
    pub fn validate_score(&self, score: f64) -> bool {
        match self {
            Self::Extracted => (score - 1.0).abs() < f64::EPSILON,
            Self::Inferred => (0.4..=0.9).contains(&score),
            Self::Ambiguous => (0.1..=0.3).contains(&score),
        }
    }
}

/// A node in the Copula knowledge graph.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CopulaNode {
    pub id: String,    // "gido://copula/spec/G-SFR-AUTH-001"
    pub label: String, // "JWT token issuance"
    pub node_type: NodeType,
    pub confidence: Confidence,
    pub confidence_score: f64,       // 0.0 ~ 1.0
    pub source: String,              // original file path
    pub domain: String, // functional domain: muse, sponte, copula, hada, fde, constitution, core
    pub community: Option<String>, // assigned after community detection (S2)
    pub tier: Option<String>, // MVP/Core/Product/RFP (spec only)
    pub summary: String, // one-line summary
    pub fingerprint: Option<String>, // SHA256 for incremental updates (S1)
    pub created_at: String,
    pub updated_at: String,
}

/// An edge connecting two nodes in the Copula knowledge graph.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CopulaEdge {
    pub id: String,     // "edge-{uuid}"
    pub source: String, // source node ID
    pub target: String, // target node ID
    pub edge_type: EdgeType,
    pub confidence: Confidence,
    pub confidence_score: f64,
    pub evidence: Option<String>, // supporting evidence description
    pub created_at: String,
}

/// Filter for querying nodes from the store.
#[derive(Debug, Clone, Default)]
pub struct NodeFilter {
    pub node_type: Option<NodeType>,
    pub community: Option<String>,
    pub tier: Option<String>,
    pub min_confidence: Option<f64>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_node_type_serde_roundtrip() {
        let types = vec![
            NodeType::Spec,
            NodeType::Decision,
            NodeType::Experiment,
            NodeType::Pattern,
            NodeType::Rule,
            NodeType::Concept,
            NodeType::Bug,
            NodeType::Metric,
            NodeType::Code,
        ];
        for nt in types {
            let json = serde_json::to_string(&nt).unwrap();
            let back: NodeType = serde_json::from_str(&json).unwrap();
            assert_eq!(nt, back);
        }
    }

    #[test]
    fn test_edge_type_serde_roundtrip() {
        let types = vec![
            EdgeType::DependsOn,
            EdgeType::Implements,
            EdgeType::DerivedFrom,
            EdgeType::Contradicts,
            EdgeType::Supersedes,
            EdgeType::ValidatedBy,
            EdgeType::InvalidatedBy,
            EdgeType::Calls,
            EdgeType::RelatedTo,
        ];
        for et in types {
            let json = serde_json::to_string(&et).unwrap();
            let back: EdgeType = serde_json::from_str(&json).unwrap();
            assert_eq!(et, back);
        }
    }

    #[test]
    fn test_confidence_serde_roundtrip() {
        for c in [
            Confidence::Extracted,
            Confidence::Inferred,
            Confidence::Ambiguous,
        ] {
            let json = serde_json::to_string(&c).unwrap();
            let back: Confidence = serde_json::from_str(&json).unwrap();
            assert_eq!(c, back);
        }
    }

    #[test]
    fn test_confidence_serde_format() {
        // snake_case for NodeType/EdgeType, UPPERCASE for Confidence
        assert_eq!(
            "\"EXTRACTED\"",
            serde_json::to_string(&Confidence::Extracted).unwrap()
        );
        assert_eq!("\"spec\"", serde_json::to_string(&NodeType::Spec).unwrap());
        assert_eq!(
            "\"depends_on\"",
            serde_json::to_string(&EdgeType::DependsOn).unwrap()
        );
    }

    #[test]
    fn test_confidence_default_scores() {
        assert_eq!(Confidence::Extracted.default_score(), 1.0);
        assert_eq!(Confidence::Inferred.default_score(), 0.6);
        assert_eq!(Confidence::Ambiguous.default_score(), 0.2);
    }

    #[test]
    fn test_validate_score_extracted() {
        assert!(Confidence::Extracted.validate_score(1.0));
        assert!(!Confidence::Extracted.validate_score(0.9));
        assert!(!Confidence::Extracted.validate_score(1.1));
    }

    #[test]
    fn test_validate_score_inferred() {
        // Boundary values
        assert!(Confidence::Inferred.validate_score(0.4));
        assert!(Confidence::Inferred.validate_score(0.6));
        assert!(Confidence::Inferred.validate_score(0.9));

        // Out of range
        assert!(!Confidence::Inferred.validate_score(0.3));
        assert!(!Confidence::Inferred.validate_score(1.0));
    }

    #[test]
    fn test_validate_score_ambiguous() {
        // Boundary values
        assert!(Confidence::Ambiguous.validate_score(0.1));
        assert!(Confidence::Ambiguous.validate_score(0.2));
        assert!(Confidence::Ambiguous.validate_score(0.3));

        // Out of range
        assert!(!Confidence::Ambiguous.validate_score(0.0));
        assert!(!Confidence::Ambiguous.validate_score(0.4));
    }

    #[test]
    fn test_copula_node_serde_roundtrip() {
        let node = CopulaNode {
            id: "gido://copula/spec/G-SFR-AUTH-001".to_string(),
            label: "JWT token issuance".to_string(),
            node_type: NodeType::Spec,
            confidence: Confidence::Extracted,
            confidence_score: 1.0,
            source: ".gido/specs/user-auth/requirements.md".to_string(),
            domain: "core".to_string(),
            community: None,
            tier: Some("mvp".to_string()),
            summary: "WHEN user submits valid credentials, issue JWT".to_string(),
            fingerprint: None,
            created_at: "2026-04-12T00:00:00Z".to_string(),
            updated_at: "2026-04-12T00:00:00Z".to_string(),
        };

        let json = serde_json::to_string(&node).unwrap();
        let back: CopulaNode = serde_json::from_str(&json).unwrap();
        assert_eq!(node, back);
    }

    #[test]
    fn test_copula_edge_serde_roundtrip() {
        let edge = CopulaEdge {
            id: "edge-550e8400-e29b-41d4-a716-446655440000".to_string(),
            source: "gido://copula/spec/G-SFR-PAY-001".to_string(),
            target: "gido://copula/spec/G-SFR-AUTH-001".to_string(),
            edge_type: EdgeType::DependsOn,
            confidence: Confidence::Inferred,
            confidence_score: 0.6,
            evidence: Some("Payment requires authentication".to_string()),
            created_at: "2026-04-12T00:00:00Z".to_string(),
        };

        let json = serde_json::to_string(&edge).unwrap();
        let back: CopulaEdge = serde_json::from_str(&json).unwrap();
        assert_eq!(edge, back);
    }

    #[test]
    fn test_copula_node_code_type() {
        let node = CopulaNode {
            id: "gido://copula/code/src/auth.rs::login".to_string(),
            label: "login()".to_string(),
            node_type: NodeType::Code,
            confidence: Confidence::Extracted,
            confidence_score: 1.0,
            source: "src/auth.rs".to_string(),
            domain: "core".to_string(),
            community: None,
            tier: None,
            summary: "User login handler".to_string(),
            fingerprint: Some("sha256:abc123".to_string()),
            created_at: "2026-04-12T00:00:00Z".to_string(),
            updated_at: "2026-04-12T00:00:00Z".to_string(),
        };

        let json = serde_json::to_string(&node).unwrap();
        assert!(json.contains("\"code\""));
        let back: CopulaNode = serde_json::from_str(&json).unwrap();
        assert_eq!(NodeType::Code, back.node_type);
    }

    #[test]
    fn test_node_filter_default() {
        let filter = NodeFilter::default();
        assert!(filter.node_type.is_none());
        assert!(filter.community.is_none());
        assert!(filter.tier.is_none());
        assert!(filter.min_confidence.is_none());
    }
}
