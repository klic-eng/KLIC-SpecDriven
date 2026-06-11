//! Export 헬퍼 함수
//!
//! 파일 읽기, 스펙 수집, 이스케이프 등 공통 함수

use regex::Regex;
use std::fs;
use std::path::{Path, PathBuf};

use super::types::{Requirement, TocEntry};
use crate::commands::spec::helpers::safe_spec_dir_path;

const REQUIREMENT_PATTERN: &str =
    r"\*\*((G-(FUN|OPS|BIZ|DAT)|REQ|NFR|BIZ|DATA)-[A-Z0-9-]+)\*\*[:\s]*(.*)";

fn requirement_regex() -> Result<Regex, String> {
    Regex::new(REQUIREMENT_PATTERN).map_err(|e| format!("요구사항 정규식 컴파일 실패: {e}"))
}

pub(crate) fn is_real_file(path: &Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| metadata.file_type().is_file())
        .unwrap_or(false)
}

pub(crate) fn is_real_dir(path: &Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| metadata.file_type().is_dir())
        .unwrap_or(false)
}

fn read_real_file(path: &Path) -> Result<String, String> {
    if !is_real_file(path) {
        return Err(format!("파일이 실제 파일이 아닙니다: {}", path.display()));
    }

    fs::read_to_string(path).map_err(|e| format!("파일 읽기 실패: {}", e))
}

/// 스펙 디렉토리 찾기 (crate::gido_paths 우선, 개발 환경 폴백)
pub fn find_specs_dir() -> PathBuf {
    let specs = crate::gido_paths::specs_dir();
    if is_real_dir(&specs) {
        return specs;
    }

    // 개발 환경: CWD 상위의 .gido/specs 확인
    let current = std::env::current_dir().unwrap_or_default();
    let dev_specs = current.join("..").join(".gido").join("specs");
    if is_real_dir(&dev_specs) {
        return dev_specs;
    }

    // 기본값: gido_paths::specs_dir()
    crate::gido_paths::specs_dir()
}

/// 스펙 이름 목록 수집
pub fn collect_spec_names(spec_dir: &Path) -> Result<Vec<String>, String> {
    let mut names = Vec::new();
    if !is_real_dir(spec_dir) {
        return Ok(names);
    }

    if let Ok(entries) = fs::read_dir(spec_dir) {
        for entry in entries.filter_map(|e| e.ok()) {
            if entry.file_type().is_ok_and(|file_type| file_type.is_dir()) {
                if let Some(name) = entry.file_name().to_str() {
                    names.push(name.to_string());
                }
            }
        }
    }
    Ok(names)
}

pub fn export_spec_dir_path(spec_dir: &Path, name: &str) -> Result<PathBuf, String> {
    safe_spec_dir_path(spec_dir, name)
        .map_err(|_| format!("유효하지 않은 스펙 이름입니다: {}", name))
}

/// 스펙 파일 읽기
pub fn read_spec_file(spec_path: &Path, filename: &str) -> Result<String, String> {
    if !is_real_dir(spec_path) {
        return Err(format!(
            "스펙 디렉토리가 실제 디렉토리가 아닙니다: {}",
            spec_path.display()
        ));
    }

    let file_path = spec_path.join(filename);
    if !is_real_file(&file_path) {
        return Err(format!("파일이 존재하지 않습니다: {}", filename));
    }
    read_real_file(&file_path)
}

/// 요구사항 추출
pub fn extract_requirements(spec_dir: &Path, name: &str) -> Result<Vec<Requirement>, String> {
    if !is_real_dir(spec_dir) {
        return Ok(Vec::new());
    }

    let spec_path = export_spec_dir_path(spec_dir, name)?;
    if !is_real_dir(&spec_path) {
        return Ok(Vec::new());
    }

    let req_path = spec_path.join("requirements.md");
    if !is_real_file(&req_path) {
        return Ok(Vec::new());
    }

    let content = read_real_file(&req_path)?;

    let re = requirement_regex()?;
    let mut reqs = Vec::new();

    for cap in re.captures_iter(&content) {
        let id = cap[1].to_string();
        let req_type = if id.starts_with("G-") {
            id[2..5].to_string()
        } else {
            id.split('-').next().unwrap_or("REQ").to_string()
        };
        let description = cap.get(4).map_or("", |m| m.as_str()).to_string();

        let priority = if description.contains("MUST") || description.contains("SHALL") {
            "P0".to_string()
        } else if description.contains("SHOULD") {
            "P1".to_string()
        } else if description.contains("MAY") {
            "P2".to_string()
        } else {
            "P1".to_string()
        };

        reqs.push(Requirement {
            id,
            req_type,
            description,
            priority,
            spec_name: name.to_string(),
        });
    }

    Ok(reqs)
}

/// TOC 항목 추출
pub fn extract_toc_entries(req: &str, design: Option<&str>, tasks: Option<&str>) -> Vec<TocEntry> {
    let mut entries = Vec::new();

    entries.push(TocEntry {
        level: 1,
        text: "📋 Requirements".to_string(),
        anchor: "requirements".to_string(),
    });

    // Requirements 섹션의 헤딩 추출
    extract_headings_from_content(req, &mut entries);

    if design.is_some() {
        entries.push(TocEntry {
            level: 1,
            text: "🏗️ Design".to_string(),
            anchor: "design".to_string(),
        });
    }

    if tasks.is_some() {
        entries.push(TocEntry {
            level: 1,
            text: "✅ Tasks".to_string(),
            anchor: "tasks".to_string(),
        });
    }

    entries
}

/// 컨텐츠에서 헤딩 추출
pub fn extract_headings_from_content(content: &str, entries: &mut Vec<TocEntry>) {
    for line in content.lines() {
        if let Some(text) = line.strip_prefix("### ") {
            let text = text.trim().to_string();
            let anchor = slugify(&text);
            entries.push(TocEntry {
                level: 3,
                text,
                anchor,
            });
        } else if let Some(text) = line.strip_prefix("## ") {
            let text = text.trim().to_string();
            let anchor = slugify(&text);
            entries.push(TocEntry {
                level: 2,
                text,
                anchor,
            });
        }
    }
}

/// 텍스트를 URL 친화적인 형태로 변환
pub fn slugify(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

/// HTML 이스케이프
pub fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// JSON 이스케이프
pub fn escape_json(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}

/// 첫 번째 헤딩 제거
pub fn remove_first_heading(content: &str) -> String {
    let lines: Vec<&str> = content.lines().collect();
    let mut result = Vec::new();
    let mut found_first = false;

    for line in lines {
        if !found_first && line.starts_with('#') && !line.starts_with("##") {
            found_first = true;
            continue;
        }
        result.push(line);
    }

    result.join("\n")
}

/// 문자열 자르기
pub fn truncate(s: &str, max_len: usize) -> String {
    if s.len() > max_len {
        format!("{}...", &s[..max_len])
    } else {
        s.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_slugify_basic() {
        assert_eq!(slugify("Hello World"), "hello-world");
        assert_eq!(slugify("Test 123"), "test-123");
    }

    #[test]
    fn test_slugify_special_chars() {
        assert_eq!(slugify("Hello! @World#"), "hello-world");
        assert_eq!(slugify("Test...123"), "test-123");
    }

    #[test]
    fn test_slugify_multiple_dashes() {
        assert_eq!(slugify("hello   world"), "hello-world");
        assert_eq!(slugify("--test--"), "test");
    }

    #[test]
    fn test_escape_html_basic() {
        assert_eq!(escape_html("<script>"), "&lt;script&gt;");
        assert_eq!(escape_html("\"quote\""), "&quot;quote&quot;");
        assert_eq!(escape_html("a & b"), "a &amp; b");
    }

    #[test]
    fn test_escape_html_mixed() {
        assert_eq!(
            escape_html("<a href=\"test\">link</a>"),
            "&lt;a href=&quot;test&quot;&gt;link&lt;/a&gt;"
        );
    }

    #[test]
    fn test_escape_json_basic() {
        assert_eq!(escape_json("line1\nline2"), "line1\\nline2");
        assert_eq!(escape_json("tab\there"), "tab\\there");
        assert_eq!(escape_json("quote\"here"), "quote\\\"here");
    }

    #[test]
    fn test_escape_json_backslash() {
        assert_eq!(escape_json("path\\to\\file"), "path\\\\to\\\\file");
    }

    #[test]
    fn requirement_regex_matches_requirement_line() -> Result<(), String> {
        let re = requirement_regex()?;

        assert!(re.is_match("**G-FUN-AUTH-001**: 시스템은 토큰을 **MUST** 발급한다"));

        Ok(())
    }

    #[test]
    fn test_truncate_short_string() {
        assert_eq!(truncate("hello", 10), "hello");
    }

    #[test]
    fn test_truncate_long_string() {
        assert_eq!(truncate("hello world", 5), "hello...");
    }

    #[test]
    fn test_remove_first_heading() {
        let content = "# Title\n## Section\nContent";
        let result = remove_first_heading(content);
        assert!(!result.contains("# Title"));
        assert!(result.contains("## Section"));
        assert!(result.contains("Content"));
    }

    #[test]
    fn test_remove_first_heading_no_heading() {
        let content = "Just text\nMore text";
        let result = remove_first_heading(content);
        assert_eq!(result, content);
    }

    #[test]
    fn export_spec_dir_path_rejects_traversal_names() {
        let dir = tempfile::tempdir().unwrap();

        for spec_name in ["", "../outside", "spec/../../outside", "/tmp/outside"] {
            assert!(export_spec_dir_path(dir.path(), spec_name).is_err());
        }
    }

    #[cfg(unix)]
    #[test]
    fn collect_spec_names_ignores_symlinked_spec_dirs() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("safe")).unwrap();
        let outside = tempfile::tempdir().unwrap();
        std::os::unix::fs::symlink(outside.path(), dir.path().join("linked")).unwrap();

        let names = collect_spec_names(dir.path()).unwrap();

        assert!(names.contains(&"safe".to_string()));
        assert!(!names.contains(&"linked".to_string()));
    }

    #[cfg(unix)]
    #[test]
    fn read_spec_file_rejects_symlinked_file() {
        let dir = tempfile::tempdir().unwrap();
        let spec_dir = dir.path().join("demo");
        fs::create_dir_all(&spec_dir).unwrap();
        let outside = dir.path().join("outside.md");
        fs::write(&outside, "leaked").unwrap();
        std::os::unix::fs::symlink(&outside, spec_dir.join("requirements.md")).unwrap();

        assert!(read_spec_file(&spec_dir, "requirements.md").is_err());
    }

    #[cfg(unix)]
    #[test]
    fn extract_requirements_ignores_symlinked_requirements() {
        let dir = tempfile::tempdir().unwrap();
        let spec_dir = dir.path().join("demo");
        fs::create_dir_all(&spec_dir).unwrap();
        let outside = dir.path().join("outside-requirements.md");
        fs::write(&outside, "**REQ-001**: THE SYSTEM MUST keep this outside").unwrap();
        std::os::unix::fs::symlink(&outside, spec_dir.join("requirements.md")).unwrap();

        let requirements = extract_requirements(dir.path(), "demo").unwrap();

        assert!(requirements.is_empty());
    }
}
