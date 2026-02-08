//! QMD Client tests

use gido::muse::search::qmd_client::{QmdClient, QmdConfig};

#[tokio::test]
async fn test_qmd_config_default() {
    let config = QmdConfig::default();

    assert_eq!(config.base_url, "http://localhost:3719");
    assert_eq!(config.timeout, 5000);
}

#[tokio::test]
async fn test_qmd_client_creation() {
    let client = QmdClient::new(QmdConfig::default());

    assert_eq!(client.config.base_url, "http://localhost:3719");
    assert!(client.is_available());
}
