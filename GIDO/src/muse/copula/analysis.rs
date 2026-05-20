use super::community::CommunityDetector;
use super::gaps::{GapDetector, GapSeverity, KnowledgeGap};
use super::god_nodes::{GodNode, GodNodeDetector};
use super::lint::{LintIssue, LintSeverity};
use super::store::CopulaStore;
use super::surprising::SurprisingConnection;
use super::surprising::SurprisingDetector;
use super::types::CopulaNode;

/// Full analysis report for the knowledge graph.
#[derive(Debug)]
pub struct AnalysisReport {
    pub total_nodes: usize,
    pub total_edges: usize,
    pub communities: usize,
    pub gaps: Vec<KnowledgeGap>,
    pub surprising: Vec<SurprisingConnection>,
    pub god_nodes: Vec<GodNode>,
    pub lint_issues: Vec<LintIssue>,
    pub health_score: f64,
}

/// Analysis orchestrator for the Copula knowledge graph.
pub struct CopulaAnalyzer {
    store: CopulaStore,
}

impl CopulaAnalyzer {
    pub fn new(store: CopulaStore) -> Self {
        Self { store }
    }

    /// Run full analysis and produce a report.
    pub async fn analyze(&self) -> Result<AnalysisReport, String> {
        let nodes: Vec<CopulaNode> = self.store.all_nodes().into_iter().cloned().collect();
        let edges: Vec<_> = self.store.all_edges().into_iter().cloned().collect();

        let communities = CommunityDetector::detect(&nodes, &edges);

        let gaps = GapDetector::detect(&nodes, &edges);
        let surprising = SurprisingDetector::detect(&communities, &edges);
        let god_nodes = GodNodeDetector::detect(&nodes, &edges, 5);
        let lint_issues = super::lint::CopulaLinter::lint(&nodes, &edges);

        let total_nodes = nodes.len();
        let total_edges = edges.len();
        let community_count = communities.len();

        let report = AnalysisReport {
            total_nodes,
            total_edges,
            communities: community_count,
            gaps,
            surprising,
            god_nodes,
            lint_issues: lint_issues.clone(),
            health_score: 0.0,
        };

        let health_score = Self::calculate_health(&report);

        Ok(AnalysisReport {
            health_score,
            ..report
        })
    }

    /// Detect knowledge gaps only.
    pub async fn gaps(&self) -> Result<Vec<KnowledgeGap>, String> {
        let nodes: Vec<CopulaNode> = self.store.all_nodes().into_iter().cloned().collect();
        let edges: Vec<_> = self.store.all_edges().into_iter().cloned().collect();
        Ok(GapDetector::detect(&nodes, &edges))
    }

    /// Detect surprising connections only.
    pub async fn surprising(&self) -> Result<Vec<SurprisingConnection>, String> {
        let nodes: Vec<CopulaNode> = self.store.all_nodes().into_iter().cloned().collect();
        let edges: Vec<_> = self.store.all_edges().into_iter().cloned().collect();
        let communities = CommunityDetector::detect(&nodes, &edges);
        Ok(SurprisingDetector::detect(&communities, &edges))
    }

    /// Detect god nodes only.
    pub async fn god_nodes(&self, threshold: usize) -> Result<Vec<GodNode>, String> {
        let nodes: Vec<CopulaNode> = self.store.all_nodes().into_iter().cloned().collect();
        let edges: Vec<_> = self.store.all_edges().into_iter().cloned().collect();
        Ok(GodNodeDetector::detect(&nodes, &edges, threshold))
    }

    /// Run lint checks only.
    pub async fn lint(&self) -> Result<Vec<LintIssue>, String> {
        let nodes: Vec<CopulaNode> = self.store.all_nodes().into_iter().cloned().collect();
        let edges: Vec<_> = self.store.all_edges().into_iter().cloned().collect();
        Ok(super::lint::CopulaLinter::lint(&nodes, &edges))
    }

    /// Calculate health score for a report.
    ///
    /// = 1.0 - (critical_gaps * 0.1 + errors * 0.05 + warnings * 0.01)
    /// Minimum 0.0
    pub fn calculate_health(report: &AnalysisReport) -> f64 {
        let critical_gaps = report
            .gaps
            .iter()
            .filter(|g| g.severity == GapSeverity::Critical)
            .count() as f64;

        let errors = report
            .lint_issues
            .iter()
            .filter(|i| i.severity == LintSeverity::Error)
            .count() as f64;

        let warnings = report
            .lint_issues
            .iter()
            .filter(|i| i.severity == LintSeverity::Warning)
            .count() as f64;

        let score = 1.0 - (critical_gaps * 0.1 + errors * 0.05 + warnings * 0.01);
        if score < 0.0 {
            0.0
        } else {
            score
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::muse::copula::types::{Confidence, EdgeType, NodeType};
    use std::sync::Arc;
    use tempfile::TempDir;

    fn tmp_store() -> (TempDir, Arc<crate::muse::memvid_store::MuseStore>) {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("analysis.muse");
        let store = crate::muse::memvid_store::MuseStore::create(path).unwrap();
        (dir, Arc::new(store))
    }

    fn make_node(id: &str, nt: NodeType, tier: Option<&str>) -> CopulaNode {
        let is_spec = nt == NodeType::Spec;
        CopulaNode {
            id: id.to_string(),
            label: format!("Node {}", id),
            node_type: nt,
            confidence: Confidence::Extracted,
            confidence_score: 1.0,
            source: if is_spec {
                format!(".gido/specs/{}/requirements.md", id)
            } else {
                "test".to_string()
            },
            domain: "core".to_string(),
            community: None,
            tier: tier.map(|t| t.to_string()),
            summary: "Test summary".to_string(),
            fingerprint: None,
            created_at: "2026-04-12T00:00:00Z".to_string(),
            updated_at: "2026-04-12T00:00:00Z".to_string(),
        }
    }

    fn make_edge(
        id: &str,
        src: &str,
        tgt: &str,
        et: EdgeType,
    ) -> crate::muse::copula::types::CopulaEdge {
        crate::muse::copula::types::CopulaEdge {
            id: id.to_string(),
            source: src.to_string(),
            target: tgt.to_string(),
            edge_type: et,
            confidence: Confidence::Inferred,
            confidence_score: 0.6,
            evidence: None,
            created_at: "2026-04-12T00:00:00Z".to_string(),
        }
    }

    #[tokio::test]
    async fn test_empty_graph_analysis() {
        let (_dir, muse) = tmp_store();
        let store = CopulaStore::from_store(muse).await.unwrap();
        let analyzer = CopulaAnalyzer::new(store);

        let report = analyzer.analyze().await.unwrap();
        assert_eq!(report.total_nodes, 0);
        assert_eq!(report.total_edges, 0);
        assert_eq!(report.communities, 0);
        assert!(report.gaps.is_empty());
        assert!(report.surprising.is_empty());
        assert!(report.god_nodes.is_empty());
        assert!(report.lint_issues.is_empty());
        assert_eq!(report.health_score, 1.0);
    }

    #[tokio::test]
    async fn test_full_analysis() {
        let (_dir, muse) = tmp_store();
        let mut store = CopulaStore::from_store(muse).await.unwrap();

        // Add spec with no mapping (triggers UnmappedSpec + UnvalidatedSpec gaps)
        store
            .add_node(&make_node("spec-1", NodeType::Spec, Some("mvp")))
            .await
            .unwrap();

        let analyzer = CopulaAnalyzer::new(store);
        let report = analyzer.analyze().await.unwrap();

        assert_eq!(report.total_nodes, 1);
        assert!(report.health_score < 1.0);
    }

    #[tokio::test]
    async fn test_gaps_only() {
        let (_dir, muse) = tmp_store();
        let mut store = CopulaStore::from_store(muse).await.unwrap();
        store
            .add_node(&make_node("s1", NodeType::Spec, Some("mvp")))
            .await
            .unwrap();

        let analyzer = CopulaAnalyzer::new(store);
        let gaps = analyzer.gaps().await.unwrap();
        assert!(!gaps.is_empty());
    }

    #[tokio::test]
    async fn test_lint_only() {
        let (_dir, muse) = tmp_store();
        let mut store = CopulaStore::from_store(muse).await.unwrap();

        let mut node = make_node("n1", NodeType::Spec, Some("mvp"));
        node.summary = "".to_string();
        store.add_node(&node).await.unwrap();

        let analyzer = CopulaAnalyzer::new(store);
        let issues = analyzer.lint().await.unwrap();
        let has_missing = issues.iter().any(|i| i.rule == "missing-summary");
        assert!(has_missing);
    }

    #[tokio::test]
    #[ignore = "depends on memvid_core which hangs in parallel test execution"]
    async fn test_god_nodes_only() {
        let (_dir, muse) = tmp_store();
        let mut store = CopulaStore::from_store(muse).await.unwrap();

        // hub with 5 incoming
        let hub = make_node("hub", NodeType::Spec, Some("mvp"));
        store.add_node(&hub).await.unwrap();

        for i in 0..6 {
            let src = make_node(&format!("src{}", i), NodeType::Spec, Some("mvp"));
            store.add_node(&src).await.unwrap();
            store
                .add_edge(&make_edge(
                    &format!("e{}", i),
                    &format!("src{}", i),
                    "hub",
                    EdgeType::RelatedTo,
                ))
                .await
                .unwrap();
        }

        let analyzer = CopulaAnalyzer::new(store);
        let gods = analyzer.god_nodes(5).await.unwrap();
        assert_eq!(gods.len(), 1);
        assert_eq!(gods[0].incoming_edges, 6);
    }

    #[test]
    fn test_health_score_perfect() {
        let report = AnalysisReport {
            total_nodes: 10,
            total_edges: 5,
            communities: 2,
            gaps: vec![],
            surprising: vec![],
            god_nodes: vec![],
            lint_issues: vec![],
            health_score: 0.0,
        };
        assert_eq!(CopulaAnalyzer::calculate_health(&report), 1.0);
    }

    #[test]
    fn test_health_score_with_issues() {
        use crate::muse::copula::gaps::GapType;
        use crate::muse::copula::lint::LintIssue;

        let report = AnalysisReport {
            total_nodes: 10,
            total_edges: 5,
            communities: 2,
            gaps: vec![KnowledgeGap {
                node_id: "n1".to_string(),
                node_type: NodeType::Spec,
                gap_type: GapType::UnmappedSpec,
                severity: GapSeverity::Critical,
                description: "test".to_string(),
                suggestion: "test".to_string(),
            }],
            surprising: vec![],
            god_nodes: vec![],
            lint_issues: vec![
                LintIssue {
                    severity: LintSeverity::Error,
                    rule: "test".to_string(),
                    description: "test".to_string(),
                    location: "test".to_string(),
                    fix_suggestion: None,
                },
                LintIssue {
                    severity: LintSeverity::Warning,
                    rule: "test".to_string(),
                    description: "test".to_string(),
                    location: "test".to_string(),
                    fix_suggestion: None,
                },
            ],
            health_score: 0.0,
        };

        let score = CopulaAnalyzer::calculate_health(&report);
        // 1.0 - (1*0.1 + 1*0.05 + 1*0.01) = 0.84
        assert!((score - 0.84).abs() < 0.001);
    }

    #[test]
    fn test_health_score_floors_at_zero() {
        let report = AnalysisReport {
            total_nodes: 0,
            total_edges: 0,
            communities: 0,
            gaps: (0..20)
                .map(|_| KnowledgeGap {
                    node_id: "n0".to_string(),
                    node_type: NodeType::Spec,
                    gap_type: crate::muse::copula::gaps::GapType::UnmappedSpec,
                    severity: GapSeverity::Critical,
                    description: "test".to_string(),
                    suggestion: "test".to_string(),
                })
                .collect(),
            surprising: vec![],
            god_nodes: vec![],
            lint_issues: vec![],
            health_score: 0.0,
        };

        let score = CopulaAnalyzer::calculate_health(&report);
        assert_eq!(score, 0.0);
    }
}
