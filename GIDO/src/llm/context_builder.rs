//! Context Builder
//!
//! 스펙 ID 기반으로 관련 파일들을 자동으로 컨텍스트에 포함

use std::fs;
use std::path::{Path, PathBuf};
use serde::{Deserialize, Serialize};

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
            + self.additional_files.iter().map(|f| f.content.len()).sum::<usize>();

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
        let base = std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."));
        Self::new(base.join(".gido/specs"))
    }

    /// 스펙 ID에 해당하는 컨텍스트 빌드
    pub fn build(&self, spec_id: &str) -> Result<SpecContext, String> {
        let spec_dir = self.specs_dir.join(spec_id);

        if !spec_dir.exists() {
            return Err(format!("Spec '{}' not found at {:?}", spec_id, spec_dir));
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
        if path.exists() {
            fs::read_to_string(&path).ok()
        } else {
            None
        }
    }

    /// 사용 가능한 스펙 목록 반환
    pub fn list_specs(&self) -> Vec<String> {
        let mut specs = Vec::new();

        if let Ok(entries) = fs::read_dir(&self.specs_dir) {
            for entry in entries.filter_map(|e| e.ok()) {
                let path = entry.path();
                if path.is_dir() {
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
        self.specs_dir.join(spec_id).exists()
    }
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
}
