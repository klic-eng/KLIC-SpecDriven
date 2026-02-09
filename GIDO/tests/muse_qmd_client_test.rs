//! QMD Client tests

use gido::muse::search::qmd_client::{QmdClient, QmdConfig};

#[tokio::test]
async fn test_qmd_config_default() {
    let config = QmdConfig::default();

    assert_eq!(config.container_name, "gido-qmd");
    assert_eq!(config.workspace_path, "/workspace");
    assert_eq!(config.timeout_ms, 30000);
}

#[tokio::test]
async fn test_qmd_client_creation() {
    let client = QmdClient::new(QmdConfig::default());

    assert_eq!(client.config.container_name, "gido-qmd");
    assert!(client.is_available());
}

#[tokio::test]
async fn test_qmd_client_from_project() {
    let client = QmdClient::from_project();

    assert_eq!(client.config.container_name, "gido-qmd");
    assert!(client.is_available());
}
