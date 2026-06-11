//! Context Builder
//!
//! 스펙 ID 기반으로 관련 파일들을 자동으로 컨텍스트에 포함

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

/// 스펙 컨텍스트
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SpecContext {
    /// 스펙 ID
    pub spec_id: String,
    /// requirements.md 내용
    pub requirements: Option<String>,
    /// design.md 내용
    pub design: Option<String>,
    /// tasks.md 내용
    pub tasks: Option<String>,
    /// acceptance.md 내용
    pub acceptance: Option<String>,
    /// 추가 파일들
    pub additional_files: Vec<AdditionalFile>,
}

/// 추가 파일
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdditionalFile {
    pub name: String,
    pub content: String,
}

impl SpecContext {
    /// 컨텍스트를 프롬프트 형식으로 변환
    pub fn to_prompt(&self) -> String {
        let mut parts = Vec::new();

        parts.push(format!("## Spec: {}\n", self.spec_id));

        if let Some(ref requirements) = self.requirements {
            parts.push(format!("### Requirements\n\n{}\n", requirements));
        }

        if let Some(ref design) = self.design {
            parts.push(format!("### Design\n\n{}\n", design));
        }

        if let Some(ref tasks) = self.tasks {
            parts.push(format!("### Tasks\n\n{}\n", tasks));
        }

        if let Some(ref acceptance) = self.acceptance {
            parts.push(format!("### Acceptance Criteria\n\n{}\n", acceptance));
        }

        for file in &self.additional_files {
            parts.push(format!("### {}\n\n{}\n", file.name, file.content));
        }

        parts.join("\n")
    }

    /// 컨텍스트가 비어있는지 확인
    pub fn is_empty(&self) -> bool {
        self.requirements.is_none()
            && self.design.is_none()
            && self.tasks.is_none()
            && self.acceptance.is_none()
            && self.additional_files.is_empty()
    }

    /// 토큰 수 추정 (대략적인 계산)
    pub fn estimated_tokens(&self) -> usize {
        let total_chars = self.requirements.as_ref().map_or(0, |s| s.len())
            + self.design.as_ref().map_or(0, |s| s.len())
            + self.tasks.as_ref().map_or(0, |s| s.len())
            + self.acceptance.as_ref().map_or(0, |s| s.len())
            + self
                .additional_files
                .iter()
                .map(|f| f.content.len())
                .sum::<usize>();

        // 대략 4자당 1토큰으로 추정
        total_chars / 4
    }
}

/// 컨텍스트 빌더
pub struct ContextBuilder {
    /// 스펙 디렉토리 경로
    specs_dir: PathBuf,
}

impl ContextBuilder {
    /// 새 ContextBuilder 생성
    pub fn new<P: AsRef<Path>>(specs_dir: P) -> Self {
        Self {
            specs_dir: specs_dir.as_ref().to_path_buf(),
        }
    }

    /// 기본 경로로 ContextBuilder 생성 (.gido/specs/)
    pub fn default_path() -> Self {
        Self::new(crate::gido_paths::specs_dir())
    }

    /// 스펙 ID에 해당하는 컨텍스트 빌드
    pub fn build(&self, spec_id: &str) -> Result<SpecContext, String> {
        let spec_dir = safe_spec_context_dir(&self.specs_dir, spec_id)?;

        if !path_exists_no_follow(&spec_dir) {
            return Err(format!("Spec '{}' not found at {:?}", spec_id, spec_dir));
        }
        if !is_real_dir(&spec_dir) {
            return Err(format!(
                "Spec path is not a real directory: {}",
                spec_dir.display()
            ));
        }

        Ok(SpecContext {
            spec_id: spec_id.to_string(),
            requirements: self.load_if_exists(&spec_dir, "requirements.md"),
            design: self.load_if_exists(&spec_dir, "design.md"),
            tasks: self.load_if_exists(&spec_dir, "tasks.md"),
            acceptance: self.load_if_exists(&spec_dir, "acceptance.md"),
            additional_files: Vec::new(),
        })
    }

    /// 파일이 존재하면 내용 로드
    fn load_if_exists(&self, dir: &Path, filename: &str) -> Option<String> {
        let path = dir.join(filename);
        if is_real_file(&path) {
            fs::read_to_string(&path).ok()
        } else {
            None
        }
    }

    /// 사용 가능한 스펙 목록 반환
    pub fn list_specs(&self) -> Vec<String> {
        let mut specs = Vec::new();

        if !is_real_dir(&self.specs_dir) {
            return specs;
        }

        if let Ok(entries) = fs::read_dir(&self.specs_dir) {
            for entry in entries.filter_map(|e| e.ok()) {
                let path = entry.path();
                if entry.file_type().is_ok_and(|file_type| file_type.is_dir()) {
                    if let Some(name) = path.file_name().and_then(|s| s.to_str()) {
                        // templates 등 특수 디렉토리 제외
                        if !name.starts_with('_') && !name.starts_with('.') {
                            specs.push(name.to_string());
                        }
                    }
                }
            }
        }

        specs.sort();
        specs
    }

    /// 스펙 존재 여부 확인
    pub fn exists(&self, spec_id: &str) -> bool {
        safe_spec_context_dir(&self.specs_dir, spec_id)
            .map(|path| is_real_dir(&path))
            .unwrap_or(false)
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

fn safe_spec_context_dir(specs_dir: &Path, spec_id: &str) -> Result<PathBuf, String> {
    let trimmed = spec_id.trim();
    if trimmed.is_empty()
        || trimmed.starts_with('/')
        || trimmed.starts_with('\\')
        || trimmed.contains('\\')
    {
        return Err(format!("Unsafe spec id: {}", spec_id));
    }

    let mut path = specs_dir.to_path_buf();
    for segment in trimmed.split('/') {
        if segment.is_empty() || segment == "." || segment.contains("..") {
            return Err(format!("Unsafe spec id: {}", spec_id));
        }
        path.push(segment);
    }
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_spec_context_to_prompt() {
        let ctx = SpecContext {
            spec_id: "test-feature".to_string(),
            requirements: Some("## Requirements\n\n- Feature A".to_string()),
            design: Some("## Design\n\nArchitecture diagram".to_string()),
            tasks: None,
            acceptance: None,
            additional_files: vec![],
        };

        let prompt = ctx.to_prompt();
        assert!(prompt.contains("Spec: test-feature"));
        assert!(prompt.contains("Requirements"));
        assert!(prompt.contains("Feature A"));
        assert!(prompt.contains("Design"));
    }

    #[test]
    fn test_estimated_tokens() {
        let ctx = SpecContext {
            spec_id: "test".to_string(),
            requirements: Some("a".repeat(400)), // ~100 tokens
            design: None,
            tasks: None,
            acceptance: None,
            additional_files: vec![],
        };

        assert_eq!(ctx.estimated_tokens(), 100);
    }

    #[test]
    fn safe_spec_context_dir_rejects_escape_ids() {
        let base = Path::new("/tmp/specs");

        for spec_id in [
            "",
            "../secret",
            "spec/../../secret",
            "/tmp/secret",
            r"spec\phase",
        ] {
            assert!(safe_spec_context_dir(base, spec_id).is_err());
        }
    }

    #[test]
    fn safe_spec_context_dir_accepts_nested_ids() {
        let base = Path::new("/tmp/specs");

        assert_eq!(
            safe_spec_context_dir(base, "product/auth").expect("safe spec id"),
            base.join("product").join("auth")
        );
    }

    #[test]
    fn build_rejects_traversal_before_filesystem_lookup() {
        let dir = tempfile::tempdir().expect("temp dir");
        let builder = ContextBuilder::new(dir.path());

        let err = builder
            .build("../secret")
            .expect_err("unsafe spec id should be rejected");

        assert!(err.contains("Unsafe spec id"));
    }

    #[cfg(unix)]
    #[test]
    fn build_rejects_symlinked_spec_dir() {
        let dir = tempfile::tempdir().expect("temp dir");
        let outside = tempfile::tempdir().expect("outside dir");
        std::fs::write(
            outside.path().join("requirements.md"),
            "outside requirements",
        )
        .unwrap();
        std::os::unix::fs::symlink(outside.path(), dir.path().join("linked-spec")).unwrap();
        let builder = ContextBuilder::new(dir.path());

        let err = builder
            .build("linked-spec")
            .expect_err("symlinked spec dir should be rejected");

        assert!(err.contains("not a real directory"));
    }

    #[cfg(unix)]
    #[test]
    fn build_skips_symlinked_spec_files() {
        let dir = tempfile::tempdir().expect("temp dir");
        let spec_dir = dir.path().join("auth");
        std::fs::create_dir_all(&spec_dir).unwrap();
        let outside = tempfile::NamedTempFile::new().expect("outside file");
        std::fs::write(outside.path(), "outside requirements").unwrap();
        std::os::unix::fs::symlink(outside.path(), spec_dir.join("requirements.md")).unwrap();
        let builder = ContextBuilder::new(dir.path());

        let ctx = builder.build("auth").expect("real spec dir should build");

        assert!(ctx.requirements.is_none());
    }
}
