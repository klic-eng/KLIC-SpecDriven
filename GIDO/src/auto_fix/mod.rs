//! # Auto-Fix Module
//!
//! 스펙 자동 수정 모듈
//! - EARS 형식 위반 자동 수정
//! - RFC 2119 키워드 오류 수정
//! - 누락된 섹션 자동 추가
//! - LLM 기반 수정 제안 생성

pub mod engine;
pub mod generator;
pub mod types;

pub use engine::FixEngine;
pub use generator::FixGenerator;
pub use types::*;

use std::fs;
use std::path::{Path, PathBuf};

/// Auto-Fix 설정
#[derive(Debug, Clone)]
pub struct AutoFixConfig {
    /// API 키 (Claude)
    pub api_key: Option<String>,
    /// API 엔드포인트
    pub api_endpoint: String,
    /// 최대 수정 제안 수
    pub max_suggestions: usize,
    /// 자동 적용 여부 (confirm 없이)
    pub auto_apply: bool,
    /// 백업 생성 여부
    pub create_backup: bool,
}

impl Default for AutoFixConfig {
    fn default() -> Self {
        Self {
            api_key: std::env::var("ANTHROPIC_API_KEY").ok(),
            api_endpoint: "https://api.anthropic.com/v1/messages".to_string(),
            max_suggestions: 10,
            auto_apply: false,
            create_backup: true,
        }
    }
}

/// Auto-Fix 오류 결과
#[derive(Debug)]
pub enum AutoFixError {
    /// 스펙 파일을 찾을 수 없음
    SpecNotFound(PathBuf),
    /// 파일 읽기 실패
    ReadError(String),
    /// 파일 쓰기 실패
    WriteError(String),
    /// API 호출 실패
    ApiError(String),
    /// 파싱 오류
    ParseError(String),
    /// 백업 실패
    BackupError(String),
}

impl std::fmt::Display for AutoFixError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SpecNotFound(p) => write!(f, "스펙 파일을 찾을 수 없습니다: {:?}", p),
            Self::ReadError(e) => write!(f, "파일 읽기 실패: {}", e),
            Self::WriteError(e) => write!(f, "파일 쓰기 실패: {}", e),
            Self::ApiError(e) => write!(f, "API 호출 실패: {}", e),
            Self::ParseError(e) => write!(f, "파싱 오류: {}", e),
            Self::BackupError(e) => write!(f, "백업 실패: {}", e),
        }
    }
}

impl std::error::Error for AutoFixError {}

/// 스펙 파일 백업 생성
pub fn backup_spec_file(spec_path: &Path) -> Result<PathBuf, AutoFixError> {
    let timestamp = chrono::Local::now().format("%Y%m%d_%H%M%S");
    let backup_name = format!(
        "{}.backup.{}",
        spec_path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("spec"),
        timestamp
    );

    let backup_path = spec_path.parent()
        .unwrap_or(Path::new("."))
        .join(".gido")
        .join("backups")
        .join(backup_name);

    // 백업 디렉토리 생성
    if let Some(parent) = backup_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| AutoFixError::BackupError(format!("디렉토리 생성 실패: {}", e)))?;
    }

    // 파일 복사
    fs::copy(spec_path, &backup_path)
        .map_err(|e| AutoFixError::BackupError(format!("복사 실패: {}", e)))?;

    Ok(backup_path)
}

/// 스펙 내용 로드
pub fn load_spec_content(spec_path: &Path) -> Result<String, AutoFixError> {
    if !spec_path.exists() {
        return Err(AutoFixError::SpecNotFound(spec_path.to_path_buf()));
    }

    fs::read_to_string(spec_path)
        .map_err(|e| AutoFixError::ReadError(format!("{}: {}", spec_path.display(), e)))
}

/// 스펙 내용 저장
pub fn save_spec_content(spec_path: &Path, content: &str) -> Result<(), AutoFixError> {
    fs::write(spec_path, content)
        .map_err(|e| AutoFixError::WriteError(format!("{}: {}", spec_path.display(), e)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_default() {
        let config = AutoFixConfig::default();
        assert_eq!(config.max_suggestions, 10);
        assert!(!config.auto_apply);
        assert!(config.create_backup);
    }
}
