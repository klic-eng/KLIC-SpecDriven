//! MUSE Test Harness Utilities
//!
//! 공통 테스트 유틸리티 함수 모음

use gido::muse::types::Observation;
use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;

/// 테스트용 MUSE 디렉토리 구조 생성
///
/// 다음 구조로 임시 디렉토리를 생성합니다:
/// ```text
/// .gido/
/// ├── muse/
/// │   ├── soul.md
/// │   ├── memory.md
/// │   ├── heartbeat.md
/// │   ├── observations.jsonl
/// │   ├── patterns.jsonl
/// │   ├── instincts.jsonl
/// │   └── suggestions.jsonl
/// ```
pub fn setup_test_muse_dir() -> TempDir {
    let temp_dir = tempfile::tempdir().unwrap();
    let muse_dir = temp_dir.path().join(".gido").join("muse");

    fs::create_dir_all(&muse_dir).unwrap();

    // 빈 JSONL 파일들 생성
    for file in &["observations.jsonl", "patterns.jsonl", "instincts.jsonl", "suggestions.jsonl"] {
        fs::write(muse_dir.join(file), "").unwrap();
    }

    // Markdown 파일들 생성
    for file in &["soul.md", "memory.md", "heartbeat.md"] {
        fs::write(muse_dir.join(file), format!("# {}\n\nTest content\n", file)).unwrap();
    }

    temp_dir
}

/// 테스트용 관찰(Observation) 생성
pub fn create_test_observation(id: &str) -> Observation {
    Observation {
        id: id.to_string(),
        timestamp: chrono::Utc::now(),
        event_type: "TestEvent".to_string(),
        data: serde_json::json!({
            "test": true,
            "source": "test_harness"
        }),
    }
}

/// 테스트용 관찰 생성 (이벤트 타입 지정)
pub fn create_observation_with_type(id: &str, event_type: &str) -> Observation {
    Observation {
        id: id.to_string(),
        timestamp: chrono::Utc::now(),
        event_type: event_type.to_string(),
        data: serde_json::json!({
            "test": true
        }),
    }
}

/// 테스트용 관찰 생성 (커스텀 데이터)
pub fn create_observation_with_data(id: &str, data: serde_json::Value) -> Observation {
    Observation {
        id: id.to_string(),
        timestamp: chrono::Utc::now(),
        event_type: "TestEvent".to_string(),
        data,
    }
}

/// 테스트용 관찰 생성 (모든 매개변수)
pub fn create_full_observation(
    id: &str,
    event_type: &str,
    data: serde_json::Value,
) -> Observation {
    Observation {
        id: id.to_string(),
        timestamp: chrono::Utc::now(),
        event_type: event_type.to_string(),
        data,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_setup_test_muse_dir() {
        let temp_dir = setup_test_muse_dir();
        let muse_dir = temp_dir.path().join(".gido").join("muse");

        assert!(muse_dir.is_dir());
        assert!(muse_dir.join("observations.jsonl").is_file());
        assert!(muse_dir.join("patterns.jsonl").is_file());
        assert!(muse_dir.join("instincts.jsonl").is_file());
        assert!(muse_dir.join("suggestions.jsonl").is_file());
        assert!(muse_dir.join("soul.md").is_file());
        assert!(muse_dir.join("memory.md").is_file());
        assert!(muse_dir.join("heartbeat.md").is_file());
    }

    #[test]
    fn test_create_test_observation() {
        let obs = create_test_observation("test-001");
        assert_eq!(obs.id, "test-001");
        assert_eq!(obs.event_type, "TestEvent");
        assert!(obs.data["test"].as_bool().unwrap());
    }

    #[test]
    fn test_create_observation_with_type() {
        let obs = create_observation_with_type("test-002", "CustomEvent");
        assert_eq!(obs.id, "test-002");
        assert_eq!(obs.event_type, "CustomEvent");
    }

    #[test]
    fn test_create_observation_with_data() {
        let data = serde_json::json!({"key": "value", "number": 42});
        let obs = create_observation_with_data("test-003", data);
        assert_eq!(obs.id, "test-003");
        assert_eq!(obs.data["key"], "value");
        assert_eq!(obs.data["number"], 42);
    }
}
