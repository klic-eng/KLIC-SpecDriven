use std::fs;
use std::path::PathBuf;

use crate::gido_paths;

use super::index::{PlanIndex, PlanIndexEntry, SessionEntry};
use super::types::PlanMeta;

/// 인덱스 관리자
pub struct IndexManager {
    index_path: PathBuf,
}

impl IndexManager {
    pub fn new() -> Self {
        Self {
            index_path: gido_paths::plan_index_file(),
        }
    }

    /// 테스트용: 커스텀 경로로 생성 (환경변수 오염 방지)
    #[cfg(test)]
    pub fn with_path(index_path: PathBuf) -> Self {
        Self { index_path }
    }

    /// 인덱스 로드 (없으면 생성)
    pub fn load(&self) -> Result<PlanIndex, String> {
        if !self.index_path.exists() {
            return Ok(PlanIndex::new());
        }

        let content = fs::read_to_string(&self.index_path)
            .map_err(|e| format!("인덱스 읽기 실패: {}", e))?;

        serde_json::from_str(&content).map_err(|e| format!("인덱스 파싱 실패: {}", e))
    }

    /// 인덱스 저장
    pub fn save(&self, index: &PlanIndex) -> Result<(), String> {
        // 부모 디렉토리 생성
        if let Some(parent) = self.index_path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("디렉토리 생성 실패: {}", e))?;
        }

        let content = serde_json::to_string_pretty(index)
            .map_err(|e| format!("인덱스 직렬화 실패: {}", e))?;

        fs::write(&self.index_path, content).map_err(|e| format!("인덱스 저장 실패: {}", e))
    }

    /// 플랜 추가 (중복 ID 방지)
    pub fn add_plan(&self, meta: &PlanMeta) -> Result<(), String> {
        let mut index = self.load()?;
        if index.find_plan(&meta.id).is_some() {
            return Err(format!("플랜 ID '{}' 이미 존재합니다", meta.id));
        }
        let entry = PlanIndexEntry::from_meta(meta);
        index.add_plan(entry);
        self.save(&index)
    }

    /// 플랜 업데이트 (미존재 시 에러)
    pub fn update_plan(&self, meta: &PlanMeta) -> Result<(), String> {
        let mut index = self.load()?;

        let entry = index
            .plans
            .iter_mut()
            .find(|p| p.id == meta.id)
            .ok_or_else(|| format!("플랜 '{}' 을 찾을 수 없습니다", meta.id))?;

        entry.title = meta.title.clone();
        entry.status = meta.status;
        entry.tier = meta.tier;
        entry.progress = meta.progress;
        entry.checksum = meta.checksum.clone();
        entry.session_count = meta.session_count;
        entry.active_task = meta.active_task.clone();
        index.touch();
        self.save(&index)
    }

    /// 플랜 제거
    pub fn remove_plan(&self, id: &str) -> Result<Option<PlanIndexEntry>, String> {
        let mut index = self.load()?;
        let entry = index.remove_plan(id);
        self.save(&index)?;
        Ok(entry)
    }

    /// 플랜 조회
    pub fn find_plan(&self, id: &str) -> Result<Option<PlanIndexEntry>, String> {
        let index = self.load()?;
        Ok(index.find_plan(id).cloned())
    }

    /// 세션 추가
    pub fn add_session(&self, entry: SessionEntry) -> Result<(), String> {
        let mut index = self.load()?;
        index.add_session(entry);
        self.save(&index)
    }

    /// 세션 종료
    pub fn end_session(&self, session_id: &str) -> Result<(), String> {
        let mut index = self.load()?;
        index.end_session(session_id);
        self.save(&index)
    }

    /// 전체 인덱스 조회
    pub fn get_all(&self) -> Result<PlanIndex, String> {
        self.load()
    }
}

impl Default for IndexManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    /// 테스트용 IndexManager 생성 (환경변수 오염 없이 격리된 경로 사용)
    fn test_manager() -> (tempfile::TempDir, IndexManager) {
        let dir = tempdir().unwrap();
        let index_path = dir.path().join("planning").join("index.json");
        let manager = IndexManager::with_path(index_path);
        (dir, manager)
    }

    #[test]
    fn test_index_manager_load_empty() {
        let (_dir, manager) = test_manager();
        let index = manager.load().unwrap();
        assert!(index.plans.is_empty());
    }

    #[test]
    fn test_index_manager_add_plan() {
        let (_dir, manager) = test_manager();
        let meta = PlanMeta::new("plan-test", "test-spec");

        manager.add_plan(&meta).unwrap();

        let index = manager.load().unwrap();
        assert_eq!(index.plans.len(), 1);
        assert_eq!(index.plans[0].id, "plan-test");
    }

    #[test]
    fn test_index_manager_find_plan() {
        let (_dir, manager) = test_manager();
        let meta = PlanMeta::new("plan-test", "test-spec");
        manager.add_plan(&meta).unwrap();

        let found = manager.find_plan("plan-test").unwrap();
        assert!(found.is_some());
        assert_eq!(found.unwrap().spec_ref, "test-spec");
    }

    #[test]
    fn test_index_manager_remove_plan() {
        let (_dir, manager) = test_manager();
        let meta = PlanMeta::new("plan-test", "test-spec");
        manager.add_plan(&meta).unwrap();

        let removed = manager.remove_plan("plan-test").unwrap();
        assert!(removed.is_some());

        let index = manager.load().unwrap();
        assert!(index.plans.is_empty());
    }

    #[test]
    fn test_index_manager_duplicate_id_rejected() {
        let (_dir, manager) = test_manager();
        let meta = PlanMeta::new("plan-dup", "test-spec");
        manager.add_plan(&meta).unwrap();

        let result = manager.add_plan(&meta);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("이미 존재"));
    }

    #[test]
    fn test_index_manager_update_not_found() {
        let (_dir, manager) = test_manager();
        let meta = PlanMeta::new("nonexistent", "test-spec");

        let result = manager.update_plan(&meta);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("찾을 수 없습니다"));
    }
}
