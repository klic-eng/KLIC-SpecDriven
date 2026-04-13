use super::types::{CopulaEdge, CopulaNode};
use super::uri::CopulaUriBuilder;

/// Validation result for a node or edge.
#[derive(Debug)]
pub struct ValidationError {
    pub field: String,
    pub message: String,
}

/// Validate a CopulaNode before storing.
pub fn validate_node(node: &CopulaNode) -> Result<(), Vec<ValidationError>> {
    let mut errors = Vec::new();

    // URI format
    if !CopulaUriBuilder::is_copula_uri(&node.id) {
        errors.push(ValidationError {
            field: "id".to_string(),
            message: format!("Invalid Copula URI: {}", node.id),
        });
    }

    // Label non-empty
    if node.label.trim().is_empty() {
        errors.push(ValidationError {
            field: "label".to_string(),
            message: "Label must not be empty".to_string(),
        });
    }

    // Summary non-empty
    if node.summary.trim().is_empty() {
        errors.push(ValidationError {
            field: "summary".to_string(),
            message: "Summary must not be empty".to_string(),
        });
    }

    // Confidence score in valid range
    if !node.confidence.validate_score(node.confidence_score) {
        errors.push(ValidationError {
            field: "confidence_score".to_string(),
            message: format!(
                "Score {} out of range for {:?}",
                node.confidence_score, node.confidence
            ),
        });
    }

    // Source non-empty
    if node.source.trim().is_empty() {
        errors.push(ValidationError {
            field: "source".to_string(),
            message: "Source must not be empty".to_string(),
        });
    }

    // Timestamps non-empty
    if node.created_at.trim().is_empty() {
        errors.push(ValidationError {
            field: "created_at".to_string(),
            message: "created_at must not be empty".to_string(),
        });
    }
    if node.updated_at.trim().is_empty() {
        errors.push(ValidationError {
            field: "updated_at".to_string(),
            message: "updated_at must not be empty".to_string(),
        });
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

/// Validate a CopulaEdge before storing.
pub fn validate_edge(edge: &CopulaEdge) -> Result<(), Vec<ValidationError>> {
    let mut errors = Vec::new();

    // ID non-empty
    if edge.id.trim().is_empty() {
        errors.push(ValidationError {
            field: "id".to_string(),
            message: "Edge ID must not be empty".to_string(),
        });
    }

    // Source and target must be Copula URIs
    if !CopulaUriBuilder::is_copula_uri(&edge.source) {
        errors.push(ValidationError {
            field: "source".to_string(),
            message: format!("Invalid Copula URI for source: {}", edge.source),
        });
    }
    if !CopulaUriBuilder::is_copula_uri(&edge.target) {
        errors.push(ValidationError {
            field: "target".to_string(),
            message: format!("Invalid Copula URI for target: {}", edge.target),
        });
    }

    // No self-loop
    if edge.source == edge.target {
        errors.push(ValidationError {
            field: "source/target".to_string(),
            message: "Self-loop detected: source and target must differ".to_string(),
        });
    }

    // Confidence score
    if !edge.confidence.validate_score(edge.confidence_score) {
        errors.push(ValidationError {
            field: "confidence_score".to_string(),
            message: format!(
                "Score {} out of range for {:?}",
                edge.confidence_score, edge.confidence
            ),
        });
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::muse::copula::types::{Confidence, EdgeType, NodeType};

    fn valid_node() -> CopulaNode {
        CopulaNode {
            id: "gido://copula/spec/G-SFR-AUTH-001".to_string(),
            label: "JWT token issuance".to_string(),
            node_type: NodeType::Spec,
            confidence: Confidence::Extracted,
            confidence_score: 1.0,
            source: ".gido/specs/user-auth/requirements.md".to_string(),
            domain: "core".to_string(),
            community: None,
            tier: Some("mvp".to_string()),
            summary: "Issue JWT on valid credentials".to_string(),
            fingerprint: None,
            created_at: "2026-04-12T00:00:00Z".to_string(),
            updated_at: "2026-04-12T00:00:00Z".to_string(),
        }
    }

    fn valid_edge() -> CopulaEdge {
        CopulaEdge {
            id: "edge-001".to_string(),
            source: "gido://copula/spec/A".to_string(),
            target: "gido://copula/spec/B".to_string(),
            edge_type: EdgeType::DependsOn,
            confidence: Confidence::Inferred,
            confidence_score: 0.6,
            evidence: None,
            created_at: "2026-04-12T00:00:00Z".to_string(),
        }
    }

    #[test]
    fn test_valid_node() {
        assert!(validate_node(&valid_node()).is_ok());
    }

    #[test]
    fn test_valid_edge() {
        assert!(validate_edge(&valid_edge()).is_ok());
    }

    #[test]
    fn test_invalid_node_uri() {
        let mut node = valid_node();
        node.id = "https://example.com".to_string();
        let errors = validate_node(&node).unwrap_err();
        assert!(errors.iter().any(|e| e.field == "id"));
    }

    #[test]
    fn test_empty_label() {
        let mut node = valid_node();
        node.label = "  ".to_string();
        let errors = validate_node(&node).unwrap_err();
        assert!(errors.iter().any(|e| e.field == "label"));
    }

    #[test]
    fn test_empty_summary() {
        let mut node = valid_node();
        node.summary = "".to_string();
        let errors = validate_node(&node).unwrap_err();
        assert!(errors.iter().any(|e| e.field == "summary"));
    }

    #[test]
    fn test_confidence_mismatch() {
        let mut node = valid_node();
        node.confidence = Confidence::Extracted;
        node.confidence_score = 0.5; // EXTRACTED must be 1.0
        let errors = validate_node(&node).unwrap_err();
        assert!(errors.iter().any(|e| e.field == "confidence_score"));
    }

    #[test]
    fn test_empty_source() {
        let mut node = valid_node();
        node.source = "".to_string();
        let errors = validate_node(&node).unwrap_err();
        assert!(errors.iter().any(|e| e.field == "source"));
    }

    #[test]
    fn test_self_loop_edge() {
        let mut edge = valid_edge();
        edge.source = "gido://copula/spec/A".to_string();
        edge.target = "gido://copula/spec/A".to_string();
        let errors = validate_edge(&edge).unwrap_err();
        assert!(errors.iter().any(|e| e.field == "source/target"));
    }

    #[test]
    fn test_invalid_edge_source_uri() {
        let mut edge = valid_edge();
        edge.source = "invalid-uri".to_string();
        let errors = validate_edge(&edge).unwrap_err();
        assert!(errors.iter().any(|e| e.field == "source"));
    }

    #[test]
    fn test_empty_edge_id() {
        let mut edge = valid_edge();
        edge.id = "".to_string();
        let errors = validate_edge(&edge).unwrap_err();
        assert!(errors.iter().any(|e| e.field == "id"));
    }

    #[test]
    fn test_multiple_errors() {
        let mut node = valid_node();
        node.label = "".to_string();
        node.summary = "".to_string();
        node.source = "".to_string();
        let errors = validate_node(&node).unwrap_err();
        assert!(errors.len() >= 3);
    }
}
