//! MUSE Markdown Storage
//!
//! LocalGPT 영감의 사람이 읽을 수 있는 영구 저장소
//! SOUL.md, MEMORY.md, HEARTBEAT.md 관리

use crate::gido_paths;
use serde::{Deserialize, Serialize};
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

/// Markdown 파일 타입
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MarkdownType {
    /// 어시스턴트 정체성
    Soul,
    /// 영구 기억 (사람 편집 가능)
    Memory,
    /// 활동 로그
    Heartbeat,
}

impl MarkdownType {
    /// 파일 경로 반환
    pub fn path(&self, base_dir: &Path) -> PathBuf {
        match self {
            MarkdownType::Soul => base_dir.join("soul.md"),
            MarkdownType::Memory => base_dir.join("memory.md"),
            MarkdownType::Heartbeat => base_dir.join("heartbeat.md"),
        }
    }

    /// 파일명 반환
    pub fn filename(&self) -> &str {
        match self {
            MarkdownType::Soul => "soul.md",
            MarkdownType::Memory => "memory.md",
            MarkdownType::Heartbeat => "heartbeat.md",
        }
    }

    /// 기본 헤더 반환
    pub fn default_header(&self) -> &str {
        match self {
            MarkdownType::Soul => {
                r#"# SOUL

> GIDO 어시스턴트의 정체성입니다.

## 역할

GIDO는 스펙 주도 개발(Spec-Driven Development) 도우미입니다.

- EARS + RFC 2119 표기법으로 스펙 작성 지원
- 코드 품질 검사 및 헌법 준수 확인
- 테스트 우선 개발(TDD) 가이드

## 철학

> **"명시적인 요구사항이 없는 기능은 구현하지 않는다"** (K-SPEC-001)

모든 코드는 스펙을 기반으로 작성되어야 합니다.
"#
            }
            MarkdownType::Memory => {
                r#"# MEMORY

> GIDO가 학습한 영구적인 기억입니다. 사람이 직접 편집할 수 있습니다.

## 프로젝트 구조 규칙

- **Cargo 실행 위치**: 모든 Cargo 명령은 `GIDO/` 디렉토리에서 실행
- **.gido 위치**: 프로젝트 루트
- **경로 접근**: `crate::gido_paths::*` 모듈 사용

## 학습한 패턴

<!-- 여기에 새로 학습한 패턴을 추가하세요 -->
"#
            }
            MarkdownType::Heartbeat => {
                r#"# HEARTBEAT

> GIDO의 활동 로그입니다. 각 세션의 시작과 끝을 기록합니다.

## 최근 활동

<!-- 활동 로그가 여기에 추가됩니다 -->
"#
            }
        }
    }
}

/// Markdown 엔트리
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarkdownEntry {
    pub title: String,
    pub content: String,
    pub timestamp: String,
    pub tags: Vec<String>,
}

impl MarkdownEntry {
    /// 새 엔트리 생성
    pub fn new(title: String, content: String, tags: Vec<String>) -> Self {
        Self {
            title,
            content,
            timestamp: chrono::Utc::now().format("%Y-%m-%d %H:%M").to_string(),
            tags,
        }
    }

    /// Markdown 형식으로 변환
    pub fn to_markdown(&self) -> String {
        let tags_str = if self.tags.is_empty() {
            String::new()
        } else {
            format!("\nTags: {}", self.tags.join(", "))
        };

        format!(
            "## {}\n\n{}\n{} {}{}\n{}\n",
            self.title, "---", self.timestamp, tags_str, "\n---", self.content
        )
    }
}

/// Markdown 저장소
pub struct MarkdownStorage {
    base_dir: PathBuf,
}

impl MarkdownStorage {
    /// 새 저장소 생성
    pub fn new(base_dir: &Path) -> Self {
        Self {
            base_dir: base_dir.to_path_buf(),
        }
    }

    /// 프로젝트 루트에서 새 저장소 생성 (gido_paths 사용)
    pub fn from_project_root() -> Self {
        Self {
            base_dir: gido_paths::project_root(),
        }
    }

    /// MUSE 디렉토리 경로 반환
    pub fn muse_dir(&self) -> PathBuf {
        self.base_dir.join(".gido").join("muse")
    }

    /// MUSE 디렉토리 경로 반환 (gido_paths 사용 - 프로덕션용)
    pub fn muse_dir_with_gido_paths() -> PathBuf {
        gido_paths::muse_dir()
    }

    fn ensure_muse_dir(&self) -> Result<PathBuf, String> {
        let dir = self.muse_dir();
        ensure_real_dir(&dir)?;
        Ok(dir)
    }

    fn existing_markdown_file_path(&self, md_type: MarkdownType) -> Result<PathBuf, String> {
        let dir = self.muse_dir();
        require_real_dir(&dir)?;
        let path = dir.join(md_type.filename());
        if !path_exists_no_follow(&path) {
            return Err(format!("{} does not exist", md_type.filename()));
        }
        if !is_real_file(&path) {
            return Err(format!(
                "{} is not a real file: {}",
                md_type.filename(),
                path.display()
            ));
        }

        Ok(path)
    }

    fn writable_markdown_file_path(&self, md_type: MarkdownType) -> Result<PathBuf, String> {
        let dir = self.ensure_muse_dir()?;
        let path = dir.join(md_type.filename());
        if path_exists_no_follow(&path) && !is_real_file(&path) {
            return Err(format!(
                "{} is not a real file: {}",
                md_type.filename(),
                path.display()
            ));
        }

        Ok(path)
    }

    /// 초기화 (파일 생성)
    pub async fn initialize(&self) -> Result<(), String> {
        // 디렉토리 생성
        self.ensure_muse_dir()?;

        // 각 파일 초기화
        for md_type in [
            MarkdownType::Soul,
            MarkdownType::Memory,
            MarkdownType::Heartbeat,
        ] {
            self.initialize_file(md_type).await?;
        }

        Ok(())
    }

    /// 개별 파일 초기화 (이미 존재하면 건너뜀)
    async fn initialize_file(&self, md_type: MarkdownType) -> Result<(), String> {
        let path = self.writable_markdown_file_path(md_type)?;

        if path_exists_no_follow(&path) {
            return Ok(());
        }

        let mut file = File::create(&path)
            .map_err(|e| format!("Failed to create {}: {}", md_type.filename(), e))?;

        file.write_all(md_type.default_header().as_bytes())
            .map_err(|e| format!("Failed to write {}: {}", md_type.filename(), e))?;

        Ok(())
    }

    /// Markdown 파일 읽기
    pub async fn read(&self, md_type: MarkdownType) -> Result<String, String> {
        let path = self.existing_markdown_file_path(md_type)?;

        fs::read_to_string(&path)
            .map_err(|e| format!("Failed to read {}: {}", md_type.filename(), e))
    }

    /// Markdown 파일에 엔트리 추가
    pub async fn append(&self, md_type: MarkdownType, entry: &MarkdownEntry) -> Result<(), String> {
        let path = self.writable_markdown_file_path(md_type)?;

        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .map_err(|e| format!("Failed to open {}: {}", md_type.filename(), e))?;

        writeln!(file, "{}", entry.to_markdown())
            .map_err(|e| format!("Failed to write entry: {}", e))?;

        Ok(())
    }

    /// Markdown 파일 전체 덮어쓰기
    pub async fn write(&self, md_type: MarkdownType, content: &str) -> Result<(), String> {
        let path = self.writable_markdown_file_path(md_type)?;

        fs::write(&path, content)
            .map_err(|e| format!("Failed to write {}: {}", md_type.filename(), e))
    }

    /// 파일이 존재하는지 확인
    pub fn exists(&self, md_type: MarkdownType) -> bool {
        self.existing_markdown_file_path(md_type).is_ok()
    }

    /// 파일 수정 시간 확인
    pub fn modified_time(&self, md_type: MarkdownType) -> Result<std::time::SystemTime, String> {
        let path = self.existing_markdown_file_path(md_type)?;

        fs::metadata(&path)
            .and_then(|m| m.modified())
            .map_err(|e| format!("Failed to get metadata: {}", e))
    }
}

fn path_exists_no_follow(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok()
}

fn is_real_file(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_file())
}

fn is_real_dir(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_dir())
}

fn parent_to_check(path: &Path) -> Option<&Path> {
    path.parent()
        .filter(|parent| !parent.as_os_str().is_empty() && *parent != path)
}

fn ensure_real_dir(path: &Path) -> Result<(), String> {
    if let Some(parent) = parent_to_check(path) {
        ensure_real_dir(parent)?;
    }

    if path_exists_no_follow(path) {
        if is_real_dir(path) {
            return Ok(());
        }
        return Err(format!(
            "MUSE path is not a real directory: {}",
            path.display()
        ));
    }

    fs::create_dir(path).map_err(|e| format!("Failed to create muse directory: {}", e))
}

fn require_real_dir(path: &Path) -> Result<(), String> {
    if let Some(parent) = parent_to_check(path) {
        require_real_dir(parent)?;
    }

    if is_real_dir(path) {
        Ok(())
    } else {
        Err(format!(
            "MUSE path is not a real directory: {}",
            path.display()
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_markdown_type_filenames() {
        assert_eq!(MarkdownType::Soul.filename(), "soul.md");
        assert_eq!(MarkdownType::Memory.filename(), "memory.md");
        assert_eq!(MarkdownType::Heartbeat.filename(), "heartbeat.md");
    }

    #[cfg(unix)]
    #[test]
    fn writable_markdown_file_path_rejects_symlinked_files() {
        let root = tempfile::tempdir().expect("root dir");
        let muse_dir = root.path().join(".gido").join("muse");
        std::fs::create_dir_all(&muse_dir).expect("muse dir");
        let outside = tempfile::NamedTempFile::new().expect("outside file");
        std::os::unix::fs::symlink(outside.path(), muse_dir.join("memory.md"))
            .expect("memory symlink");

        let storage = MarkdownStorage::new(root.path());

        assert!(storage
            .writable_markdown_file_path(MarkdownType::Memory)
            .is_err());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn initialize_rejects_symlinked_gido_parent_dir() {
        let root = tempfile::tempdir().expect("root dir");
        let outside = tempfile::tempdir().expect("outside dir");
        std::os::unix::fs::symlink(outside.path(), root.path().join(".gido"))
            .expect("gido symlink");
        let storage = MarkdownStorage::new(root.path());

        assert!(storage.initialize().await.is_err());
        assert!(!outside.path().join("muse").exists());
    }
}
