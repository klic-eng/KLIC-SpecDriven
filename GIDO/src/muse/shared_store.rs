//! Shared MuseStore singleton for knowledge.muse
//!
//! **중요:** 이 싱글톤은 `knowledge.muse` (MUSE 도메인)에만 해당.
//! `SponteStore`는 트랙별 별도 파일(`.gido/sponte/{track}/beliefs.sponte`)을 사용하므로
//! **이 싱글톤에 포함되지 않음**. SponteStore는 기존 방식 유지.

use std::sync::{Arc, OnceLock};

use crate::gido_paths;
use crate::muse::memvid_store::MuseStore;

/// knowledge.muse 전용 싱글톤. SponteStore는 별도 파일 사용.
///
/// `OnceLock` 사용 — 초기화 실패 시 panic (복구 불가).
/// 초기화 실패는 예외적인 상황이므로 재시도 불필요.
static SHARED_MUSE: OnceLock<Arc<MuseStore>> = OnceLock::new();

/// Get shared MuseStore singleton
///
/// 프로덕션 코드에서 knowledge.muse에 접근할 때 사용.
/// 첫 호출 시 파일을 열고, 이후 호출에서는 캐된 인스턴스 반환.
///
/// **테스트에서는 사용하지 마세요.** 테스트에서는 `MuseStore::create(temp_path)`를
/// 직접 사용하여 격리를 유지해야 합니다.
///
/// # Errors
///
/// - `.gido/muse/` 디렉토리 생성 실패
/// - memvid 파일 열기 실패
pub fn shared_muse_store() -> Result<Arc<MuseStore>, String> {
    let store = SHARED_MUSE.get_or_init(|| {
        let path = gido_paths::muse_memvid();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create muse directory: {}", e))
                .unwrap();
        }
        Arc::new(MuseStore::open_or_create(path).unwrap())
    });
    Ok(Arc::clone(store))
}

/// Reset shared store (테스트 전용)
///
/// **주의:** 이 함수는 테스트에서만 사용해야 합니다.
/// 프로덕션 코드에서 호출하면 모든 참조가 무효화됩니다.
#[cfg(test)]
pub fn reset_shared_store() {
    // OnceLock은 한 번 설정 후 변경 불가능하므로,
    // 테스트에서는 별도의 temp store를 사용하는 것이 권장됩니다.
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_shared_store_returns_same_instance() {
        let store1 = shared_muse_store();
        let store2 = shared_muse_store();
        assert_eq!(Arc::as_ptr(&store1.unwrap()), Arc::as_ptr(&store2.unwrap()));
    }

    #[test]
    fn test_temp_store_isolation() {
        let dir = TempDir::new().unwrap();
        let path1 = dir.path().join("test1.muse");
        let path2 = dir.path().join("test2.muse");
        let store1 = MuseStore::create(path1).unwrap();
        let store2 = MuseStore::create(path2).unwrap();
        assert_ne!(store1.path(), store2.path());
    }
}
