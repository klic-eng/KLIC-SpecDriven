//! Instinct Management (Homunculus 영감)
//!
//! 학습된 패턴을 영구 본능으로 저장 및 관리

use serde::{Deserialize, Serialize};
use std::path::Path;

/// 본능 소스
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum InstinctSource {
    /// 자동 발견
    AutoDiscovered,
    /// 사용자 수동 추가
    Manual,
    /// 팀원 것 (import)
    Inherited,
}

/// 본능 (학습된 패턴)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Instinct {
    pub id: String,
    #[serde(alias = "domain")]
    pub category: String,
    #[serde(default = "default_memory_domain")]
    pub memory_domain: String,
    pub trigger: String,
    pub action: String,
    pub confidence: f64,
    /// 패턴 발생 횟수 (진화 임계값 확인용)
    #[serde(default)]
    pub occurrences: usize,
    pub evidence: String,
    pub source: InstinctSource,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub last_used: Option<chrono::DateTime<chrono::Utc>>,
}

fn default_memory_domain() -> String {
    "skills".to_string()
}

/// JSONL 파일에서 로드한 본능 (레거시 호환)
/// 기존 instincts.jsonl 포맷: pattern, trigger, action, confidence, occurrences, domain, created_at
#[derive(Debug, Clone, Deserialize)]
struct JsonlInstinct {
    id: String,
    #[serde(default)]
    pattern: String,
    trigger: String,
    action: String,
    confidence: f64,
    #[serde(default)]
    occurrences: usize,
    #[serde(alias = "category")]
    domain: String,
    created_at: chrono::DateTime<chrono::Utc>,
}

impl From<JsonlInstinct> for Instinct {
    fn from(j: JsonlInstinct) -> Self {
        Self {
            id: j.id,
            category: j.domain,
            memory_domain: "skills".to_string(),
            trigger: j.trigger,
            action: if j.action.is_empty() {
                j.pattern
            } else {
                j.action
            },
            confidence: j.confidence,
            occurrences: j.occurrences,
            evidence: String::new(),
            source: InstinctSource::AutoDiscovered,
            created_at: j.created_at,
            last_used: None,
        }
    }
}

impl Instinct {
    /// 새 본능 생성
    pub fn new(id: String, category: String, action: String, confidence: f64) -> Self {
        Self {
            id,
            category,
            memory_domain: "skills".to_string(),
            trigger: String::new(), // 나중에 설정
            action,
            confidence,
            occurrences: 1,
            evidence: String::new(),
            source: InstinctSource::AutoDiscovered,
            created_at: chrono::Utc::now(),
            last_used: None,
        }
    }

    /// 발생 횟수와 함께 생성
    pub fn with_occurrences(mut self, count: usize) -> Self {
        self.occurrences = count;
        self
    }

    /// 승격 가능 여부 확인
    pub fn can_promote(&self, threshold: f64) -> bool {
        self.confidence >= threshold && self.source == InstinctSource::AutoDiscovered
    }

    /// JSON 직렬화
    pub fn to_json(&self) -> Result<String, String> {
        serde_json::to_string_pretty(self)
            .map_err(|e| format!("Failed to serialize instinct: {}", e))
    }

    /// JSON에서 역직렬화
    pub fn from_json(json: &str) -> Result<Self, String> {
        serde_json::from_str(json).map_err(|e| format!("Failed to deserialize instinct: {}", e))
    }

    /// 마지막 사용 시간 업데이트
    pub fn mark_used(&mut self) {
        self.last_used = Some(chrono::Utc::now());
    }
}

/// 본능 저장소
pub struct InstinctStore {
    base_dir: std::path::PathBuf,
}

pub(crate) fn safe_instinct_file_name(id: &str) -> Result<String, String> {
    if !is_safe_instinct_file_stem(id) {
        return Err(format!("Unsafe instinct id: {}", id));
    }

    Ok(format!("{}.json", id))
}

fn is_safe_instinct_file_stem(id: &str) -> bool {
    !id.is_empty()
        && id != "."
        && id != ".."
        && !id.contains('/')
        && !id.contains('\\')
        && !id.contains("..")
        && !id.chars().any(char::is_control)
}

fn path_exists_no_follow(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok()
}

fn is_real_file(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_file())
}

fn is_real_dir(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_dir())
}

fn ensure_real_dir(path: &Path, label: &str) -> Result<(), String> {
    if path_exists_no_follow(path) {
        if is_real_dir(path) {
            return Ok(());
        }
        return Err(format!(
            "{} path is not a real directory: {}",
            label,
            path.display()
        ));
    }
    std::fs::create_dir_all(path).map_err(|e| format!("Failed to create instincts dir: {}", e))?;
    if is_real_dir(path) {
        Ok(())
    } else {
        Err(format!(
            "{} path is not a real directory: {}",
            label,
            path.display()
        ))
    }
}

fn require_real_dir(path: &Path, label: &str) -> Result<(), String> {
    if is_real_dir(path) {
        Ok(())
    } else {
        Err(format!(
            "{} path is not a real directory: {}",
            label,
            path.display()
        ))
    }
}

impl InstinctStore {
    /// 새 저장소 생성
    pub fn new(base_dir: &Path) -> Self {
        Self {
            base_dir: base_dir.to_path_buf(),
        }
    }

    /// 프로젝트 루트에서 생성
    pub fn from_project() -> Self {
        Self::new(&crate::gido_paths::muse_dir().join("instincts"))
    }

    /// 본능 저장
    pub fn save(&self, instinct: &Instinct) -> Result<(), String> {
        // personal 디렉토리
        self.ensure_personal_dir()?;

        // 파일 경로
        let file_path = self.writable_instinct_file_path(&instinct.id)?;

        // JSON 파일 저장
        let json = instinct.to_json()?;
        std::fs::write(&file_path, json)
            .map_err(|e| format!("Failed to write instinct file: {}", e))
    }

    /// 본능 로드
    pub fn load(&self, id: &str) -> Result<Instinct, String> {
        let file_path = self.existing_instinct_file_path(id)?;

        let json = std::fs::read_to_string(&file_path)
            .map_err(|e| format!("Failed to read instinct file: {}", e))?;

        Instinct::from_json(&json)
    }

    fn ensure_personal_dir(&self) -> Result<std::path::PathBuf, String> {
        ensure_real_dir(&self.base_dir, "Instincts base")?;
        let personal_dir = self.base_dir.join("personal");
        ensure_real_dir(&personal_dir, "Instincts personal")?;

        Ok(personal_dir)
    }

    fn require_personal_dir(&self) -> Result<std::path::PathBuf, String> {
        require_real_dir(&self.base_dir, "Instincts base")?;
        let personal_dir = self.base_dir.join("personal");
        require_real_dir(&personal_dir, "Instincts personal")?;
        Ok(personal_dir)
    }

    fn existing_instinct_file_path(&self, id: &str) -> Result<std::path::PathBuf, String> {
        let file_path = self
            .require_personal_dir()?
            .join(safe_instinct_file_name(id)?);
        if !path_exists_no_follow(&file_path) {
            return Err(format!(
                "Instinct file does not exist: {}",
                file_path.display()
            ));
        }
        if !is_real_file(&file_path) {
            return Err(format!(
                "Instinct path is not a real file: {}",
                file_path.display()
            ));
        }

        Ok(file_path)
    }

    fn writable_instinct_file_path(&self, id: &str) -> Result<std::path::PathBuf, String> {
        let file_path = self
            .ensure_personal_dir()?
            .join(safe_instinct_file_name(id)?);
        if path_exists_no_follow(&file_path) && !is_real_file(&file_path) {
            return Err(format!(
                "Instinct path is not a real file: {}",
                file_path.display()
            ));
        }

        Ok(file_path)
    }

    /// 전체 본능 목록 (personal/*.json + instincts.jsonl + domains/*/instincts.jsonl)
    pub fn list_all(&self) -> Result<Vec<Instinct>, String> {
        let mut instincts = Vec::new();

        // 1. personal/*.json 파일에서 로드
        let personal_dir = self.base_dir.join("personal");
        if is_real_dir(&personal_dir) {
            for entry in std::fs::read_dir(&personal_dir)
                .map_err(|e| format!("Failed to read instincts dir: {}", e))?
            {
                let entry = entry.map_err(|e| format!("Failed to read dir entry: {}", e))?;
                if !entry.file_type().is_ok_and(|file_type| file_type.is_file()) {
                    continue;
                }

                let path = entry.path();

                if path.extension().and_then(|s| s.to_str()) == Some("json") {
                    if let Ok(json) = std::fs::read_to_string(&path) {
                        if let Ok(instinct) = Instinct::from_json(&json) {
                            instincts.push(instinct);
                        }
                    }
                }
            }
        }

        let parent = self.base_dir.parent().unwrap_or(&self.base_dir);

        // 2. Legacy root instincts.jsonl 파일에서 로드
        let legacy_jsonl = parent.join("instincts.jsonl");
        if is_real_file(&legacy_jsonl) {
            self.load_jsonl_file(&legacy_jsonl, &mut instincts)?;
        }

        // 3. Scan domain directories: domains/*/instincts.jsonl
        let domains_dir = parent.join("domains");
        if is_real_dir(&domains_dir) {
            if let Ok(entries) = std::fs::read_dir(&domains_dir) {
                for entry in entries.flatten() {
                    if entry.file_type().is_ok_and(|t| t.is_dir()) {
                        let domain_jsonl = entry.path().join("instincts.jsonl");
                        if is_real_file(&domain_jsonl) {
                            self.load_jsonl_file(&domain_jsonl, &mut instincts)?;
                        }
                    }
                }
            }
        }

        instincts.sort_by_key(|instinct| std::cmp::Reverse(instinct.created_at));
        Ok(instincts)
    }

    /// Helper: load instincts from a JSONL file
    fn load_jsonl_file(
        &self,
        path: &std::path::Path,
        results: &mut Vec<Instinct>,
    ) -> Result<(), String> {
        if !is_real_file(path) {
            return Err(format!(
                "Instincts JSONL is not a real file: {}",
                path.display()
            ));
        }

        let content = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            if let Ok(instinct) = serde_json::from_str::<Instinct>(line) {
                results.push(instinct);
            } else if let Ok(jsonl) = serde_json::from_str::<JsonlInstinct>(line) {
                results.push(Instinct::from(jsonl));
            }
        }
        Ok(())
    }

    /// 카테고리별 본능 목록
    pub fn list_by_domain(&self, domain: &str) -> Result<Vec<Instinct>, String> {
        let all = self.list_all()?;
        Ok(all.into_iter().filter(|i| i.category == domain).collect())
    }

    /// 메모리 도메인 전체 본능 목록
    pub fn list_all_for_domain(&self, memory_domain: &str) -> Result<Vec<Instinct>, String> {
        crate::muse::memory_domain::validate_memory_path_segment(memory_domain, "memory domain")?;
        let instincts_file = crate::gido_paths::muse_instincts_file(memory_domain);
        let mut results = Vec::new();
        if is_real_file(&instincts_file) {
            let content = std::fs::read_to_string(&instincts_file)
                .map_err(|e| format!("Failed to read {}: {}", instincts_file.display(), e))?;
            for line in content.lines() {
                let line = line.trim();
                if line.is_empty() {
                    continue;
                }
                if let Ok(instinct) = serde_json::from_str::<Instinct>(line) {
                    results.push(instinct);
                } else if let Ok(jsonl) = serde_json::from_str::<JsonlInstinct>(line) {
                    results.push(Instinct::from(jsonl));
                }
            }
        }
        Ok(results)
    }

    /// 본능 삭제
    pub fn delete(&self, id: &str) -> Result<(), String> {
        let file_path = self.existing_instinct_file_path(id)?;

        std::fs::remove_file(&file_path)
            .map_err(|e| format!("Failed to delete instinct file: {}", e))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_instinct_store_roundtrip() {
        let temp_dir = TempDir::new().unwrap();
        let store = InstinctStore::new(temp_dir.path());

        let instinct = Instinct::new(
            "test-001".to_string(),
            "testing".to_string(),
            "Write tests first".to_string(),
            0.8,
        );

        store.save(&instinct).unwrap();

        let loaded = store.load("test-001").unwrap();
        assert_eq!(loaded.id, "test-001");
        assert_eq!(loaded.action, "Write tests first");
    }

    #[test]
    fn test_instinct_store_rejects_path_like_ids() {
        let temp_dir = TempDir::new().unwrap();
        let base_dir = temp_dir.path().join("store");
        let store = InstinctStore::new(&base_dir);

        for id in [
            "",
            ".",
            "..",
            "../outside",
            "nested/id",
            r"nested\id",
            "a..b",
        ] {
            let instinct = Instinct::new(
                id.to_string(),
                "testing".to_string(),
                "Write tests first".to_string(),
                0.8,
            );

            assert!(store.save(&instinct).is_err());
            assert!(store.load(id).is_err());
            assert!(store.delete(id).is_err());
        }

        assert!(!base_dir.join("outside.json").exists());
    }

    #[cfg(unix)]
    #[test]
    fn test_instinct_store_rejects_symlinked_personal_files() {
        let temp_dir = TempDir::new().unwrap();
        let base_dir = temp_dir.path().join("store");
        let personal_dir = base_dir.join("personal");
        std::fs::create_dir_all(&personal_dir).unwrap();
        let outside = tempfile::NamedTempFile::new().unwrap();
        std::os::unix::fs::symlink(outside.path(), personal_dir.join("lesson.json")).unwrap();

        let store = InstinctStore::new(&base_dir);
        let instinct = Instinct::new(
            "lesson".to_string(),
            "testing".to_string(),
            "Write tests first".to_string(),
            0.8,
        );

        assert!(store.save(&instinct).is_err());
        assert!(store.load("lesson").is_err());
        assert!(store.delete("lesson").is_err());
    }

    #[cfg(unix)]
    #[test]
    fn test_instinct_store_rejects_symlinked_base_dir() {
        let temp_dir = TempDir::new().unwrap();
        let outside = TempDir::new().unwrap();
        let base_dir = temp_dir.path().join("store");
        std::os::unix::fs::symlink(outside.path(), &base_dir).unwrap();
        let store = InstinctStore::new(&base_dir);
        let instinct = Instinct::new(
            "lesson".to_string(),
            "testing".to_string(),
            "Write tests first".to_string(),
            0.8,
        );

        assert!(store.save(&instinct).is_err());
        assert!(!outside.path().join("personal").exists());
    }

    #[test]
    fn test_instinct_store_rejects_path_like_memory_domains() {
        let temp_dir = TempDir::new().unwrap();
        let store = InstinctStore::new(temp_dir.path());

        for domain in [
            "",
            ".",
            "..",
            "../outside",
            "nested/domain",
            r"nested\domain",
            "a..b",
        ] {
            assert!(store.list_all_for_domain(domain).is_err());
        }
    }

    #[test]
    fn test_instinct_store_list() {
        let temp_dir = TempDir::new().unwrap();
        let store = InstinctStore::new(temp_dir.path());

        let instinct1 = Instinct::new(
            "test-001".to_string(),
            "testing".to_string(),
            "TDD".to_string(),
            0.7,
        );

        let instinct2 = Instinct::new(
            "test-002".to_string(),
            "debugging".to_string(),
            "Debug".to_string(),
            0.6,
        );

        store.save(&instinct1).unwrap();
        store.save(&instinct2).unwrap();

        let all = store.list_all().unwrap();
        assert_eq!(all.len(), 2);
    }

    #[test]
    fn test_instinct_deserialize_old_format() {
        let old_json = r#"{"id":"i1","domain":"error_handling","trigger":"t","action":"a","confidence":0.95,"occurrences":100,"evidence":"","source":"AutoDiscovered","created_at":"2026-01-01T00:00:00Z"}"#;
        let instinct: Instinct = serde_json::from_str(old_json).unwrap();
        assert_eq!(instinct.category, "error_handling");
        assert_eq!(instinct.memory_domain, "skills");
    }

    #[test]
    fn test_instinct_deserialize_new_format() {
        let new_json = r#"{"id":"i2","category":"testing","memory_domain":"decisions","trigger":"t","action":"a","confidence":0.8,"occurrences":5,"evidence":"","source":"Manual","created_at":"2026-01-01T00:00:00Z"}"#;
        let instinct: Instinct = serde_json::from_str(new_json).unwrap();
        assert_eq!(instinct.category, "testing");
        assert_eq!(instinct.memory_domain, "decisions");
    }
}
