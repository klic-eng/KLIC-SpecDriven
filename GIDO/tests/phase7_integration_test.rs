//! Phase 7 QMD Hybrid Search 완료 검증

use gido::muse::search::{QmdClient, QmdConfig, HybridSearch, SearchResult, SearchSource};

#[tokio::test]
async fn test_phase7_qmd_client() {
    let client = QmdClient::new(QmdConfig::default());

    // 기본 설정 확인
    assert_eq!(client.config.container_name, "gido-qmd");
    assert_eq!(client.config.workspace_path, "/workspace");
    assert_eq!(client.config.timeout_ms, 30000);
}

#[tokio::test]
async fn test_phase7_hybrid_search_fallback() {
    let client = QmdClient::new(QmdConfig {
        container_name: "unavailable-qmd".to_string(),
        workspace_path: "/workspace".to_string(),
        timeout_ms: 1000,
    });

    let mut search = HybridSearch::new(client);
    let _ = search.client.health_check().await;

    assert!(!search.qmd_available());
}

#[test]
fn test_phase7_search_result_types() {
    let qmd_result = SearchResult {
        id: "test-001".to_string(),
        content: "Test content".to_string(),
        score: 0.9,
        source: SearchSource::Qmd,
    };

    assert_eq!(qmd_result.source, SearchSource::Qmd);
    assert_eq!(qmd_result.score, 0.9);
}

#[test]
fn test_phase7_search_source_equality() {
    // SearchSource equality test
    assert_eq!(SearchSource::Qmd, SearchSource::Qmd);
    assert_eq!(SearchSource::Fallback, SearchSource::Fallback);
    assert_ne!(SearchSource::Qmd, SearchSource::Fallback);
}

#[tokio::test]
async fn test_phase7_hybrid_search_creation() {
    let client = QmdClient::new(QmdConfig::default());
    let search = HybridSearch::new(client);

    // QMD 클라이언트는 초기에 사용 가능 상태로 시작
    assert!(search.qmd_available());
}
