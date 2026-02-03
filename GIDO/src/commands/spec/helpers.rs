//! 스펙 관련 헬퍼 함수 및 공통 구조체

use std::fs;
use std::path::{Path, PathBuf};

/// 요구사항 구조체
pub struct Requirement {
    pub id: String,
    pub title: String,
    pub priority: String,
    pub description: String,
}

/// 사용 가능한 템플릿 목록 조회
pub fn list_available_templates() -> Vec<String> {
    let templates_dir = PathBuf::from(".gido/templates");
    if !templates_dir.exists() {
        return Vec::new();
    }

    fs::read_dir(&templates_dir)
        .ok()
        .map(|entries| {
            entries
                .filter_map(|e| e.ok())
                .filter(|e| e.path().is_dir())
                .filter_map(|e| e.file_name().to_str().map(|s| s.to_string()))
                .collect()
        })
        .unwrap_or_default()
}

/// 템플릿 디렉토리 복사
pub fn copy_template_dir(src: &Path, dst: &Path) -> Result<(), String> {
    fs::create_dir_all(dst)
        .map_err(|e| format!("디렉토리 생성 실패: {}", e))?;

    for entry in fs::read_dir(src).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());

        if src_path.is_dir() {
            copy_template_dir(&src_path, &dst_path)?;
        } else {
            fs::copy(&src_path, &dst_path)
                .map_err(|e| format!("파일 복사 실패 {}: {}", src_path.display(), e))?;
        }
    }

    Ok(())
}

/// 스펙 기본 디렉토리 경로 반환
pub fn get_specs_base_dir() -> PathBuf {
    if PathBuf::from(".gido/specs").exists() {
        PathBuf::from(".gido/specs")
    } else if PathBuf::from(".gido/specs").exists() {
        PathBuf::from(".gido/specs")
    } else {
        PathBuf::from(".gido/specs")
    }
}
