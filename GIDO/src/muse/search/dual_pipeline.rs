//! Dual Pipeline for Korean Search
//!
//! 원문과 형태소 토큰을 이중 저장하는 파이프라인

use crate::gido_paths;
use crate::muse::search::korean_tokenizer::KoreanTokenizer;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// 듀얼 파이프라인 에러
#[derive(Debug, Clone)]
pub enum DualPipelineError {
    DirectoryError(String),
    WriteError(String),
    ReadError(String),
    TokenizerError(String),
}

impl std::fmt::Display for DualPipelineError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DualPipelineError::DirectoryError(msg) => write!(f, "Directory error: {}", msg),
            DualPipelineError::WriteError(msg) => write!(f, "Write error: {}", msg),
            DualPipelineError::ReadError(msg) => write!(f, "Read error: {}", msg),
            DualPipelineError::TokenizerError(msg) => write!(f, "Tokenizer error: {}", msg),
        }
    }
}

impl std::error::Error for DualPipelineError {}

fn safe_document_path(base_dir: &Path, name: &str) -> Result<PathBuf, DualPipelineError> {
    if name.is_empty()
        || name == "."
        || name == ".."
        || name.contains('/')
        || name.contains('\\')
        || name.contains("..")
        || name.chars().any(char::is_control)
    {
        return Err(DualPipelineError::DirectoryError(format!(
            "Invalid document name: {}",
            name
        )));
    }

    Ok(base_dir.join(name))
}

/// 듀얼 파이프라인
///
/// QMD 검색을 위한 이중 저장소:
/// - original: 원문 (Vector 임베딩용)
/// - tokenized: 형태소 토큰 (BM25용)
pub struct DualPipeline {
    tokenizer: KoreanTokenizer,
    original_dir: PathBuf,
    tokenized_dir: PathBuf,
}

impl DualPipeline {
    /// 새 듀얼 파이프라인 생성
    pub fn new() -> Result<Self, DualPipelineError> {
        let muse_dir = gido_paths::muse_dir();
        let documents_dir = muse_dir.join("documents");
        let original_dir = documents_dir.join("original");
        let tokenized_dir = documents_dir.join("tokenized");

        // 디렉토리 생성
        ensure_real_dir(&original_dir)?;
        ensure_real_dir(&tokenized_dir)?;

        Ok(Self {
            tokenizer: KoreanTokenizer::new()
                .map_err(|e| DualPipelineError::TokenizerError(format!("{:?}", e)))?,
            original_dir,
            tokenized_dir,
        })
    }

    /// 문서 추가 (이중 저장)
    pub fn add_document(&self, name: &str, content: &str) -> Result<(), DualPipelineError> {
        // 1. 원문 저장
        let original_path = safe_document_path(&self.original_dir, name)?;
        write_document_file_no_follow(&original_path, content)?;

        // 2. 형태소 토큰 저장
        let tokenized = self.tokenizer.tokenize_for_fts(content);
        let tokenized_path = safe_document_path(&self.tokenized_dir, name)?;
        write_document_file_no_follow(&tokenized_path, &tokenized)?;

        Ok(())
    }

    /// 문서 삭제 (이중 삭제)
    pub fn remove_document(&self, name: &str) -> Result<(), DualPipelineError> {
        let original_path = safe_document_path(&self.original_dir, name)?;
        let tokenized_path = safe_document_path(&self.tokenized_dir, name)?;

        // 원문/토큰 삭제
        remove_document_file_no_follow(&original_path)?;
        remove_document_file_no_follow(&tokenized_path)?;

        Ok(())
    }

    /// 원문 읽기
    pub fn read_original(&self, name: &str) -> Result<String, DualPipelineError> {
        let path = safe_document_path(&self.original_dir, name)?;
        read_document_file_no_follow(&path)
    }

    /// 형태소 토큰 읽기
    pub fn read_tokenized(&self, name: &str) -> Result<String, DualPipelineError> {
        let path = safe_document_path(&self.tokenized_dir, name)?;
        read_document_file_no_follow(&path)
    }

    /// QMD 컬렉션 경로 반환
    pub fn collection_paths(&self) -> (&Path, &Path) {
        (&self.original_dir, &self.tokenized_dir)
    }

    /// 원문 디렉토리 경로 반환
    pub fn original_dir(&self) -> &Path {
        &self.original_dir
    }

    /// 토큰 디렉토리 경로 반환
    pub fn tokenized_dir(&self) -> &Path {
        &self.tokenized_dir
    }

    /// 모든 문서 목록
    pub fn list_documents(&self) -> Result<Vec<String>, DualPipelineError> {
        let mut docs = Vec::new();

        if !is_real_dir(&self.original_dir) {
            return Err(DualPipelineError::DirectoryError(format!(
                "Original directory is not a real directory: {}",
                self.original_dir.display()
            )));
        }

        let entries = fs::read_dir(&self.original_dir).map_err(|e| {
            DualPipelineError::DirectoryError(format!("Failed to read directory: {}", e))
        })?;

        for entry in entries {
            let entry = entry.map_err(|e| {
                DualPipelineError::DirectoryError(format!("Failed to read entry: {}", e))
            })?;

            if !entry.file_type().map(|t| t.is_file()).unwrap_or(false) {
                continue;
            }
            if let Some(name) = entry.file_name().to_str() {
                docs.push(name.to_string());
            }
        }

        docs.sort();
        Ok(docs)
    }

    /// 문서 존재 확인
    pub fn exists(&self, name: &str) -> bool {
        safe_document_path(&self.original_dir, name).is_ok_and(|path| is_real_file(&path))
    }

    /// 디스크 사용량 확인
    pub fn disk_usage(&self) -> Result<(u64, u64), DualPipelineError> {
        fn dir_size(path: &Path) -> io::Result<u64> {
            let mut size = 0u64;
            if is_real_dir(path) {
                for entry in fs::read_dir(path)? {
                    let entry = entry?;
                    let file_type = entry.file_type()?;
                    if file_type.is_dir() {
                        size += dir_size(&entry.path())?;
                    } else if file_type.is_file() {
                        size += entry.metadata()?.len();
                    }
                }
            }
            Ok(size)
        }

        let original_size = dir_size(&self.original_dir)
            .map_err(|e| DualPipelineError::DirectoryError(format!("{}", e)))?;
        let tokenized_size = dir_size(&self.tokenized_dir)
            .map_err(|e| DualPipelineError::DirectoryError(format!("{}", e)))?;

        Ok((original_size, tokenized_size))
    }
}

fn path_exists_no_follow(path: &Path) -> bool {
    path.symlink_metadata().is_ok()
}

fn is_real_file(path: &Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| metadata.file_type().is_file())
        .unwrap_or(false)
}

fn is_real_dir(path: &Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| metadata.file_type().is_dir())
        .unwrap_or(false)
}

fn ensure_real_dir(path: &Path) -> Result<(), DualPipelineError> {
    if path_exists_no_follow(path) {
        if is_real_dir(path) {
            return Ok(());
        }
        return Err(DualPipelineError::DirectoryError(format!(
            "Path is not a real directory: {}",
            path.display()
        )));
    }

    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        ensure_real_dir(parent)?;
    }
    fs::create_dir(path).map_err(|e| {
        DualPipelineError::DirectoryError(format!("Failed to create directory: {}", e))
    })
}

fn write_document_file_no_follow(path: &Path, content: &str) -> Result<(), DualPipelineError> {
    if path_exists_no_follow(path) && !is_real_file(path) {
        return Err(DualPipelineError::WriteError(format!(
            "Document path is not a real file: {}",
            path.display()
        )));
    }
    if let Some(parent) = path.parent() {
        ensure_real_dir(parent)?;
    }
    fs::write(path, content)
        .map_err(|e| DualPipelineError::WriteError(format!("Failed to write document: {}", e)))
}

fn read_document_file_no_follow(path: &Path) -> Result<String, DualPipelineError> {
    if !is_real_file(path) {
        return Err(DualPipelineError::ReadError(format!(
            "Document path is not a real file: {}",
            path.display()
        )));
    }
    fs::read_to_string(path)
        .map_err(|e| DualPipelineError::ReadError(format!("Failed to read document: {}", e)))
}

fn remove_document_file_no_follow(path: &Path) -> Result<(), DualPipelineError> {
    if !path_exists_no_follow(path) {
        return Ok(());
    }
    if !is_real_file(path) {
        return Err(DualPipelineError::DirectoryError(format!(
            "Document path is not a real file: {}",
            path.display()
        )));
    }
    fs::remove_file(path)
        .map_err(|e| DualPipelineError::DirectoryError(format!("Failed to remove document: {}", e)))
}

impl Default for DualPipeline {
    fn default() -> Self {
        Self::new().unwrap_or_else(|_| {
            // Fallback: 임시 디렉토리 사용
            Self {
                tokenizer: KoreanTokenizer::default(),
                original_dir: PathBuf::from("/tmp/gido/original"),
                tokenized_dir: PathBuf::from("/tmp/gido/tokenized"),
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn test_pipeline(dir: &TempDir) -> DualPipeline {
        let original_dir = dir.path().join("original");
        let tokenized_dir = dir.path().join("tokenized");
        fs::create_dir_all(&original_dir).unwrap();
        fs::create_dir_all(&tokenized_dir).unwrap();

        DualPipeline {
            tokenizer: KoreanTokenizer::default(),
            original_dir,
            tokenized_dir,
        }
    }

    #[test]
    fn test_dual_pipeline_creation() {
        let _temp = TempDir::new().unwrap();
        let pipeline = DualPipeline::new().unwrap();

        // 디렉토리 확인
        assert!(pipeline.original_dir().exists());
        assert!(pipeline.tokenized_dir().exists());
    }

    #[test]
    fn test_add_document() {
        let pipeline = DualPipeline::new().unwrap();

        let content = "서울에서 회의를 했습니다";
        let result = pipeline.add_document("test.md", content);

        assert!(result.is_ok());
        assert!(pipeline.exists("test.md"));

        // 원문 확인
        let original = pipeline.read_original("test.md").unwrap();
        assert_eq!(original, content);

        // 토큰 확인
        let tokenized = pipeline.read_tokenized("test.md").unwrap();
        assert!(tokenized.contains("서울"));
        assert!(tokenized.contains("회의"));
    }

    #[test]
    fn test_document_names_reject_path_syntax() {
        let dir = TempDir::new().unwrap();
        let pipeline = test_pipeline(&dir);

        for name in [
            "",
            ".",
            "..",
            "../outside.md",
            "nested/doc.md",
            r"nested\doc.md",
            "a..b.md",
        ] {
            assert!(pipeline.add_document(name, "content").is_err());
            assert!(pipeline.remove_document(name).is_err());
            assert!(pipeline.read_original(name).is_err());
            assert!(pipeline.read_tokenized(name).is_err());
            assert!(!pipeline.exists(name));
        }

        assert!(!dir.path().join("outside.md").exists());
    }

    #[cfg(unix)]
    #[test]
    fn add_document_rejects_symlinked_original_file() {
        let dir = TempDir::new().unwrap();
        let pipeline = test_pipeline(&dir);
        let outside = tempfile::NamedTempFile::new().unwrap();
        fs::write(outside.path(), "outside").unwrap();
        std::os::unix::fs::symlink(outside.path(), pipeline.original_dir().join("test.md"))
            .unwrap();

        assert!(pipeline.add_document("test.md", "new content").is_err());
        assert_eq!(fs::read_to_string(outside.path()).unwrap(), "outside");
        assert!(!pipeline.exists("test.md"));
    }

    #[cfg(unix)]
    #[test]
    fn read_original_rejects_symlinked_original_file() {
        let dir = TempDir::new().unwrap();
        let pipeline = test_pipeline(&dir);
        let outside = tempfile::NamedTempFile::new().unwrap();
        fs::write(outside.path(), "outside").unwrap();
        std::os::unix::fs::symlink(outside.path(), pipeline.original_dir().join("test.md"))
            .unwrap();

        assert!(pipeline.read_original("test.md").is_err());
    }

    #[test]
    fn test_list_documents() {
        let pipeline = DualPipeline::new().unwrap();

        // 기존 문서 수 확인
        let initial_count = pipeline.list_documents().unwrap().len();

        pipeline.add_document("test_a.md", "content a").unwrap();
        pipeline.add_document("test_b.md", "content b").unwrap();

        let docs = pipeline.list_documents().unwrap();
        assert!(docs.len() >= initial_count + 2);
        assert!(docs.contains(&"test_a.md".to_string()));
        assert!(docs.contains(&"test_b.md".to_string()));

        // 정리
        let _ = pipeline.remove_document("test_a.md");
        let _ = pipeline.remove_document("test_b.md");
    }
}
