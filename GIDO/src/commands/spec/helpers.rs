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

pub fn is_safe_spec_id(id: &str) -> bool {
    if id.is_empty() || id.starts_with('/') || id.starts_with('\\') || id.contains('\\') {
        return false;
    }

    id.split('/')
        .all(|segment| !segment.is_empty() && segment != "." && !segment.contains(".."))
}

pub fn safe_spec_dir_path(base_dir: &Path, id: &str) -> Result<PathBuf, String> {
    if !is_safe_spec_id(id) {
        return Err(format!("안전하지 않은 스펙 ID: {}", id));
    }

    let mut path = base_dir.to_path_buf();
    for segment in id.split('/') {
        path.push(segment);
    }
    Ok(path)
}

pub fn safe_spec_dir(id: &str) -> Result<PathBuf, String> {
    safe_spec_dir_path(&get_specs_base_dir(), id)
}

pub fn safe_spec_markdown_file_name(file: &str) -> Result<String, String> {
    let trimmed = file.trim();
    if trimmed.is_empty()
        || trimmed == "."
        || trimmed == ".."
        || trimmed.contains('/')
        || trimmed.contains('\\')
    {
        return Err(format!("안전하지 않은 스펙 파일명: {}", file));
    }

    let file_name = if trimmed.ends_with(".md") {
        trimmed.to_string()
    } else {
        format!("{}.md", trimmed)
    };

    let stem = file_name.trim_end_matches(".md");
    if stem.is_empty() || stem == "." || stem == ".." || stem.contains("..") {
        return Err(format!("안전하지 않은 스펙 파일명: {}", file));
    }

    Ok(file_name)
}

/// 사용 가능한 템플릿 목록 조회
pub fn list_available_templates() -> Vec<String> {
    let templates_dir = crate::gido_paths::templates_dir();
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
    fs::create_dir_all(dst).map_err(|e| format!("디렉토리 생성 실패: {}", e))?;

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
    crate::gido_paths::specs_dir()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_spec_dir_path_rejects_escape_ids() {
        let base = Path::new("/tmp/specs");

        assert!(safe_spec_dir_path(base, "../outside").is_err());
        assert!(safe_spec_dir_path(base, "spec/../../outside").is_err());
        assert!(safe_spec_dir_path(base, "/absolute").is_err());
        assert!(safe_spec_dir_path(base, r"spec\phase").is_err());
        assert!(safe_spec_dir_path(base, "spec//phase").is_err());
    }

    #[test]
    fn safe_spec_dir_path_accepts_nested_ids() {
        let base = Path::new("/tmp/specs");

        assert_eq!(
            safe_spec_dir_path(base, "product/auth").expect("safe spec id"),
            base.join("product").join("auth")
        );
    }

    #[test]
    fn safe_spec_markdown_file_name_rejects_path_like_names() {
        for file in [
            "",
            ".",
            "..",
            "../tasks",
            "nested/tasks",
            r"nested\tasks",
            "a..b",
        ] {
            assert!(safe_spec_markdown_file_name(file).is_err());
        }
    }

    #[test]
    fn safe_spec_markdown_file_name_adds_markdown_extension() {
        assert_eq!(
            safe_spec_markdown_file_name("requirements").expect("safe file"),
            "requirements.md"
        );
        assert_eq!(
            safe_spec_markdown_file_name("design.md").expect("safe file"),
            "design.md"
        );
    }
}
