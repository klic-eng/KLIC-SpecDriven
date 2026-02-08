//! MUSE 테스트 공개 유틸리티

use std::path::PathBuf;
use tempfile::TempDir;

pub fn setup_test_muse_dir() -> TempDir {
    let dir = tempfile::tempdir().unwrap();

    // .gido/muse/ 구조 생성
    std::fs::create_dir_all(dir.path().join(".gido/muse")).unwrap();

    dir
}

pub fn create_test_observation(id: &str) -> gido::muse::types::Observation {
    gido::muse::types::Observation {
        id: id.to_string(),
        timestamp: chrono::Utc::now(),
        event_type: "TestEvent".to_string(),
        data: serde_json::json!({"test": true}),
    }
}
