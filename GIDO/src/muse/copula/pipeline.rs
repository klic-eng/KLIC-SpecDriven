use std::sync::atomic::{AtomicU64, Ordering};

use super::store::CopulaStore;
use super::types::{Confidence, CopulaEdge, CopulaNode, EdgeType, NodeType};
use super::uri::CopulaUriBuilder;

/// Global counter for unique edge IDs within pipeline.
static EDGE_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Events from MUSE/Sponte that Copula subscribes to.
pub enum CopulaEvent {
    /// Pattern detected by MUSE → create pattern node.
    PatternDetected {
        id: String,
        description: String,
        confidence: f64,
    },
    /// Belief updated by Sponte → update/create experiment node.
    BeliefUpdated {
        fact: String,
        source: String,
    },
    /// Error observed → create bug node.
    ErrorObserved {
        error_type: String,
        file_path: Option<String>,
    },
    /// Skill evolved → create decision node.
    SkillEvolved {
        name: String,
        domain: String,
        confidence: f64,
    },
}

/// Processes MUSE/Sponte events into Copula nodes and edges.
pub struct CopulaPipeline {
    store: CopulaStore,
}

impl CopulaPipeline {
    /// Create a new pipeline with the given store.
    pub fn new(store: CopulaStore) -> Self {
        Self { store }
    }

    /// Process a single MUSE/Sponte event.
    pub async fn process(&mut self, event: CopulaEvent) -> Result<(), String> {
        let (node, edge_target, edge_type) = match event {
            CopulaEvent::PatternDetected {
                id,
                description,
                confidence,
            } => {
                let node = self.make_pattern_node(&id, &description, confidence);
                (node, None, EdgeType::RelatedTo)
            }
            CopulaEvent::BeliefUpdated { fact, source } => {
                let node = self.make_experiment_node(&fact, &source);
                // Try to link to a related pattern node (experiment validates pattern)
                let target = self.find_related_node(&fact, &NodeType::Pattern);
                (node, target, EdgeType::ValidatedBy)
            }
            CopulaEvent::ErrorObserved {
                error_type,
                file_path,
            } => {
                let node = self.make_bug_node(&error_type, file_path.as_deref());
                // Try to link to related code node
                let target = file_path
                    .as_deref()
                    .and_then(|fp| self.find_code_node(fp));
                (node, target, EdgeType::RelatedTo)
            }
            CopulaEvent::SkillEvolved {
                name,
                domain,
                confidence,
            } => {
                let node = self.make_decision_node(&name, &domain, confidence);
                // Try to link to the pattern this skill evolved from
                let target = self.find_related_node(&name, &NodeType::Pattern);
                (node, target, EdgeType::DerivedFrom)
            }
        };

        self.store.add_node(&node).await?;

        // Create edge if a related node was found
        if let Some(target_id) = edge_target {
            // ValidatedBy: target is validated by the new node, so direction is target→node
            let edge = match edge_type {
                EdgeType::ValidatedBy => Self::make_link_edge(&target_id, &node.id, edge_type),
                _ => Self::make_link_edge(&node.id, &target_id, edge_type),
            };
            self.store.add_edge(&edge).await?;
        }

        Ok(())
    }

    /// Find a node of the given type whose label/summary contains the keyword.
    fn find_related_node(&self, keyword: &str, node_type: &NodeType) -> Option<String> {
        let stop_words = [
            "the", "a", "an", "is", "are", "was", "were", "be", "been",
            "have", "has", "had", "do", "does", "did", "will", "would",
            "could", "should", "may", "might", "shall", "can", "to",
            "of", "in", "for", "on", "with", "at", "by", "from",
        ];
        let lower = keyword.to_lowercase();
        let words: Vec<&str> = lower
            .split_whitespace()
            .filter(|w| w.len() >= 2 && !stop_words.contains(&(*w)))
            .take(5)
            .collect();
        for node in self.store.all_nodes() {
            if &node.node_type != node_type {
                continue;
            }
            let node_lower = node.label.to_lowercase();
            if words.iter().any(|w| node_lower.contains(w)) {
                return Some(node.id.clone());
            }
        }
        None
    }

    /// Find a code node whose source path matches the given file path.
    fn find_code_node(&self, file_path: &str) -> Option<String> {
        for node in self.store.all_nodes() {
            if node.node_type == NodeType::Code && node.source.contains(file_path) {
                return Some(node.id.clone());
            }
        }
        None
    }

    /// Create an edge between two nodes with the given edge type.
    /// Uses CopulaUriBuilder for proper URI-scoped IDs and an atomic counter for uniqueness.
    fn make_link_edge(source_id: &str, target_id: &str, edge_type: EdgeType) -> CopulaEdge {
        let counter = EDGE_COUNTER.fetch_add(1, Ordering::Relaxed);
        let edge_id = CopulaUriBuilder::edge_uri(&format!("auto-{}", counter));
        let now = chrono::Utc::now().to_rfc3339();
        CopulaEdge {
            id: edge_id,
            source: source_id.to_string(),
            target: target_id.to_string(),
            edge_type,
            confidence: Confidence::Inferred,
            confidence_score: 0.5,
            evidence: Some("auto-linked by Copula pipeline".to_string()),
            created_at: now,
        }
    }

    fn make_pattern_node(
        &self,
        id: &str,
        description: &str,
        confidence: f64,
    ) -> CopulaNode {
        let now = chrono::Utc::now().to_rfc3339();
        // Only assign Extracted for score == 1.0; otherwise Inferred with clamped score
        let (conf_level, score) = if (confidence - 1.0).abs() < f64::EPSILON {
            (Confidence::Extracted, 1.0)
        } else {
            (Confidence::Inferred, confidence.clamp(0.4, 0.9))
        };
        CopulaNode {
            id: CopulaUriBuilder::node_uri(&NodeType::Pattern, id),
            label: description.chars().take(80).collect(),
            node_type: NodeType::Pattern,
            confidence: conf_level,
            confidence_score: score,
            source: "muse-pipeline".to_string(),
            domain: "core".to_string(),
            community: None,
            tier: None,
            summary: description.to_string(),
            fingerprint: None,
            created_at: now.clone(),
            updated_at: now,
        }
    }

    fn make_experiment_node(&self, fact: &str, source: &str) -> CopulaNode {
        let now = chrono::Utc::now();
        let ts = now.timestamp_millis();
        let slug = format!("belief-{}-{}", ts, fact.chars().take(20).collect::<String>().replace(' ', "-"));
        let now_rfc3339 = now.to_rfc3339();
        CopulaNode {
            id: CopulaUriBuilder::node_uri(&NodeType::Experiment, &slug),
            label: fact.chars().take(80).collect(),
            node_type: NodeType::Experiment,
            confidence: Confidence::Inferred,
            confidence_score: 0.6,
            source: source.to_string(),
            domain: "core".to_string(),
            community: None,
            tier: None,
            summary: fact.to_string(),
            fingerprint: None,
            created_at: now_rfc3339.clone(),
            updated_at: now_rfc3339,
        }
    }

    fn make_bug_node(&self, error_type: &str, file_path: Option<&str>) -> CopulaNode {
        let now = chrono::Utc::now();
        let ts = now.timestamp_millis();
        let slug = format!("bug-{}-{}", error_type.replace(' ', "-"), ts);
        let now_rfc3339 = now.to_rfc3339();
        CopulaNode {
            id: CopulaUriBuilder::node_uri(&NodeType::Bug, &slug),
            label: error_type.to_string(),
            node_type: NodeType::Bug,
            confidence: Confidence::Inferred,
            confidence_score: 0.6,
            source: file_path.unwrap_or("unknown").to_string(),
            domain: "core".to_string(),
            community: None,
            tier: None,
            summary: format!("Observed error: {}", error_type),
            fingerprint: None,
            created_at: now_rfc3339.clone(),
            updated_at: now_rfc3339,
        }
    }

    fn make_decision_node(
        &self,
        name: &str,
        domain: &str,
        confidence: f64,
    ) -> CopulaNode {
        let ts = chrono::Utc::now().timestamp_millis();
        let slug = format!("skill-{}-{}", name.replace(' ', "-"), ts);
        let now = chrono::Utc::now().to_rfc3339();
        let (conf_level, score) = if (confidence - 1.0).abs() < f64::EPSILON {
            (Confidence::Extracted, 1.0)
        } else {
            (Confidence::Inferred, confidence.clamp(0.4, 0.9))
        };
        CopulaNode {
            id: CopulaUriBuilder::node_uri(&NodeType::Decision, &slug),
            label: format!("Skill evolution: {}", name),
            node_type: NodeType::Decision,
            confidence: conf_level,
            confidence_score: score,
            source: format!("muse-skill-{}", domain),
            domain: "core".to_string(),
            community: None,
            tier: None,
            summary: format!("Skill '{}' evolved in domain '{}'", name, domain),
            fingerprint: None,
            created_at: now.clone(),
            updated_at: now,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use tempfile::TempDir;

    async fn make_pipeline() -> (TempDir, CopulaPipeline) {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("pipeline.muse");
        let muse = Arc::new(crate::muse::memvid_store::MuseStore::create(path).unwrap());
        let store = CopulaStore::from_store(muse).await.unwrap();
        (dir, CopulaPipeline::new(store))
    }

    #[tokio::test]
    async fn test_pattern_detected() {
        let (_dir, mut pipeline) = make_pipeline().await;
        pipeline
            .process(CopulaEvent::PatternDetected {
                id: "test-pattern".to_string(),
                description: "Users prefer dark mode".to_string(),
                confidence: 1.0,
            })
            .await
            .unwrap();

        let node = pipeline.store.get_node("gido://copula/pattern/test-pattern");
        assert!(node.is_some());
        let node = node.unwrap();
        assert_eq!(node.node_type, NodeType::Pattern);
        assert_eq!(node.confidence, Confidence::Extracted);
        assert_eq!(node.confidence_score, 1.0);
    }

    #[tokio::test]
    async fn test_pattern_inferred_confidence() {
        let (_dir, mut pipeline) = make_pipeline().await;
        pipeline
            .process(CopulaEvent::PatternDetected {
                id: "inferred-pattern".to_string(),
                description: "Partial pattern".to_string(),
                confidence: 0.8,
            })
            .await
            .unwrap();

        let node = pipeline.store.get_node("gido://copula/pattern/inferred-pattern");
        assert!(node.is_some());
        let node = node.unwrap();
        assert_eq!(node.confidence, Confidence::Inferred);
        assert!((node.confidence_score - 0.8).abs() < f64::EPSILON);
    }

    #[tokio::test]
    async fn test_belief_updated() {
        let (_dir, mut pipeline) = make_pipeline().await;
        pipeline
            .process(CopulaEvent::BeliefUpdated {
                fact: "JWT expiry should be 15 minutes".to_string(),
                source: "sponte-r1".to_string(),
            })
            .await
            .unwrap();

        // Check node was created
        assert!(pipeline.store.node_count() >= 1);
    }

    #[tokio::test]
    async fn test_error_observed() {
        let (_dir, mut pipeline) = make_pipeline().await;
        pipeline
            .process(CopulaEvent::ErrorObserved {
                error_type: "null pointer dereference".to_string(),
                file_path: Some("src/auth.rs".to_string()),
            })
            .await
            .unwrap();

        assert!(pipeline.store.node_count() >= 1);
        let nodes = pipeline.store.all_nodes();
        let bug = nodes.iter().find(|n| n.node_type == NodeType::Bug);
        assert!(bug.is_some());
    }

    #[tokio::test]
    async fn test_skill_evolved() {
        let (_dir, mut pipeline) = make_pipeline().await;
        pipeline
            .process(CopulaEvent::SkillEvolved {
                name: "tdd-workflow".to_string(),
                domain: "testing".to_string(),
                confidence: 0.7,
            })
            .await
            .unwrap();

        let nodes = pipeline.store.all_nodes();
        let decision = nodes.iter().find(|n| n.node_type == NodeType::Decision);
        assert!(decision.is_some());
        assert!(decision.unwrap().label.contains("tdd-workflow"));
    }

    #[tokio::test]
    async fn test_multiple_events() {
        let (_dir, mut pipeline) = make_pipeline().await;
        pipeline
            .process(CopulaEvent::PatternDetected {
                id: "p1".to_string(),
                description: "Pattern 1".to_string(),
                confidence: 0.5,
            })
            .await
            .unwrap();
        pipeline
            .process(CopulaEvent::ErrorObserved {
                error_type: "err1".to_string(),
                file_path: None,
            })
            .await
            .unwrap();

        assert_eq!(pipeline.store.node_count(), 2);
    }
}
