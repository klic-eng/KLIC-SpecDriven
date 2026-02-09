//! Hybrid Search tests

use gido::muse::search::hybrid::HybridSearch;
use gido::muse::search::qmd_client::{QmdClient, QmdConfig};

#[tokio::test]
async fn test_hybrid_search_with_qmd() {
    // QMD 사용 가능한 경우 (실제 통신 없이 테스트만)
    let client = QmdClient::new(QmdConfig {
        container_name: "mock-qmd".to_string(),
        workspace_path: "/workspace".to_string(),
        timeout_ms: 1000,
    });

    let search = HybridSearch::new(client);
    // 실제 검색은 integration test에서
    assert!(search.qmd_available());
}

#[tokio::test]
async fn test_hybrid_search_fallback() {
    let client = QmdClient::new(QmdConfig {
        container_name: "unavailable-qmd".to_string(),
        workspace_path: "/workspace".to_string(),
        timeout_ms: 1000,
    });

    let mut search = HybridSearch::new(client);

    // 헬스체크 (사용 불능)
    let _ = search.client.health_check().await;

    assert!(!search.qmd_available());
}
