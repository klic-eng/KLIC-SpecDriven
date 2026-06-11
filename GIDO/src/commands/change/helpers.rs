//! Change 모듈 헬퍼 함수
//!
//! 파일 I/O, ID 생성 등 유틸리티 함수

use super::types::ChangeProposal;
use std::path::{Component, Path, PathBuf};

/// .gido 디렉토리 경로
pub fn gido_dir() -> PathBuf {
    crate::gido_paths::gido_dir()
}

/// changes 디렉토리 경로
pub fn changes_dir() -> PathBuf {
    crate::gido_paths::changes_dir()
}

/// 특정 변경 디렉토리 경로
pub fn change_dir(id: &str) -> PathBuf {
    changes_dir().join(id)
}

fn change_dir_for_write(id: &str) -> Result<PathBuf, String> {
    change_dir_for_write_in_base(&changes_dir(), id)
}

pub fn existing_change_dir(id: &str) -> Result<PathBuf, String> {
    existing_change_dir_in_base(&changes_dir(), id)
}

fn change_dir_for_write_in_base(base: &Path, id: &str) -> Result<PathBuf, String> {
    validate_change_id(id)?;

    if path_exists_no_follow(base) && !is_real_dir(base) {
        return Err(unsafe_change_dir_message(id));
    }

    let dir = base.join(id);
    if path_exists_no_follow(&dir) && !is_real_dir(&dir) {
        return Err(unsafe_change_dir_message(id));
    }

    Ok(dir)
}

fn existing_change_dir_in_base(base: &Path, id: &str) -> Result<PathBuf, String> {
    validate_change_id(id)?;

    if !path_exists_no_follow(base) {
        return Err(format!("변경 제안을 찾을 수 없습니다: {}", id));
    }
    if !is_real_dir(base) {
        return Err(unsafe_change_dir_message(id));
    }

    let dir = base.join(id);
    if !path_exists_no_follow(&dir) {
        return Err(format!("변경 제안을 찾을 수 없습니다: {}", id));
    }
    if !is_real_dir(&dir) {
        return Err(unsafe_change_dir_message(id));
    }

    Ok(dir)
}

fn change_file_for_write(dir: &Path, file_name: &str) -> Result<PathBuf, String> {
    let path = dir.join(file_name);
    if path_exists_no_follow(&path) && !is_real_file(&path) {
        return Err(unsafe_change_file_message(file_name));
    }

    Ok(path)
}

fn change_file_for_read(dir: &Path, file_name: &str) -> Result<PathBuf, String> {
    let path = dir.join(file_name);
    if !path_exists_no_follow(&path) {
        return Err(format!("변경 파일을 찾을 수 없습니다: {}", file_name));
    }
    if !is_real_file(&path) {
        return Err(unsafe_change_file_message(file_name));
    }

    Ok(path)
}

fn unsafe_change_dir_message(id: &str) -> String {
    format!("안전하지 않은 변경 디렉토리: {}", id)
}

fn unsafe_change_file_message(file_name: &str) -> String {
    format!("안전하지 않은 변경 파일: {}", file_name)
}

/// proposal.md 파일 경로
pub fn proposal_path(id: &str) -> PathBuf {
    change_dir(id).join("proposal.md")
}

/// delta.md 파일 경로
pub fn delta_path(id: &str) -> PathBuf {
    change_dir(id).join("delta.md")
}

/// archive 디렉토리 경로
pub fn archive_dir() -> PathBuf {
    crate::gido_paths::archive_dir()
}

/// 월별 아카이브 디렉토리 경로
pub fn monthly_archive_dir() -> PathBuf {
    let now = chrono::Utc::now();
    archive_dir().join(now.format("%Y-%m").to_string())
}

/// 스펙 디렉토리 경로
pub fn specs_dir() -> PathBuf {
    crate::gido_paths::specs_dir()
}

pub fn is_safe_change_spec_id(spec_id: &str) -> bool {
    if spec_id.is_empty()
        || spec_id.starts_with('/')
        || spec_id.starts_with('\\')
        || spec_id.contains('\\')
    {
        return false;
    }

    spec_id
        .split('/')
        .all(|segment| !segment.is_empty() && segment != "." && !segment.contains(".."))
}

pub fn safe_spec_dir(spec_id: &str) -> Result<PathBuf, String> {
    if !is_safe_change_spec_id(spec_id) {
        return Err(format!("안전하지 않은 스펙 ID: {}", spec_id));
    }

    let mut path = specs_dir();
    for segment in spec_id.split('/') {
        path.push(segment);
    }
    Ok(path)
}

pub fn safe_delta_file_path(file_path: &str) -> Result<PathBuf, String> {
    let trimmed = file_path.trim();
    if trimmed.is_empty() || trimmed.contains('\\') {
        return Err(format!("안전하지 않은 델타 파일 경로: {}", file_path));
    }

    let relative = PathBuf::from(trimmed);
    let safe = relative
        .components()
        .all(|component| matches!(component, Component::Normal(_)));

    if safe {
        Ok(relative)
    } else {
        Err(format!("안전하지 않은 델타 파일 경로: {}", file_path))
    }
}

pub fn delta_file_path(spec_id: &str, file_path: &str) -> Result<PathBuf, String> {
    Ok(safe_spec_dir(spec_id)?.join(safe_delta_file_path(file_path)?))
}

pub fn safe_delta_apply_path(spec_id: &str, file_path: &str) -> Result<PathBuf, String> {
    let spec_dir = safe_spec_dir(spec_id)?;
    safe_delta_apply_path_in_spec_dir(&spec_dir, file_path)
}

fn safe_delta_apply_path_in_spec_dir(spec_dir: &Path, file_path: &str) -> Result<PathBuf, String> {
    let relative = safe_delta_file_path(file_path)?;
    let unsafe_path = || format!("안전하지 않은 델타 파일 경로: {}", file_path);

    if !is_real_dir(spec_dir) {
        return Err(unsafe_path());
    }

    let mut current = spec_dir.to_path_buf();
    let mut components = relative.components().peekable();
    while let Some(component) = components.next() {
        let Component::Normal(segment) = component else {
            return Err(unsafe_path());
        };

        current.push(segment);
        let is_leaf = components.peek().is_none();

        if is_leaf {
            if path_exists_no_follow(&current) && !is_real_file(&current) {
                return Err(unsafe_path());
            }
        } else if path_exists_no_follow(&current) && !is_real_dir(&current) {
            return Err(unsafe_path());
        }
    }

    Ok(spec_dir.join(relative))
}

fn path_exists_no_follow(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok()
}

fn is_real_dir(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_dir())
}

fn is_real_file(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_file())
}

/// 다음 변경 ID 생성
pub fn next_change_id() -> Result<String, String> {
    let dir = changes_dir();
    if !dir.exists() {
        return Ok("CHG-001".to_string());
    }

    let entries =
        std::fs::read_dir(&dir).map_err(|e| format!("changes 디렉토리 읽기 실패: {}", e))?;

    let mut max_num = 0;
    for entry in entries.flatten() {
        if let Some(name) = entry.file_name().to_str() {
            if let Some(num_str) = name.strip_prefix("CHG-") {
                if let Ok(num) = num_str.parse::<u32>() {
                    max_num = max_num.max(num);
                }
            }
        }
    }

    Ok(format!("CHG-{:03}", max_num + 1))
}

/// 변경 제안 저장
pub fn save_change(proposal: &ChangeProposal) -> Result<(), String> {
    validate_change_id(&proposal.id)?;
    let dir = change_dir_for_write(&proposal.id)?;
    std::fs::create_dir_all(&dir).map_err(|e| format!("디렉토리 생성 실패: {}", e))?;

    // proposal.md 저장
    let proposal_content = generate_proposal_md(proposal);
    let proposal_md = change_file_for_write(&dir, "proposal.md")?;
    std::fs::write(proposal_md, proposal_content)
        .map_err(|e| format!("proposal.md 저장 실패: {}", e))?;

    // delta.md 저장
    let delta_content = generate_delta_md(proposal);
    let delta_md = change_file_for_write(&dir, "delta.md")?;
    std::fs::write(delta_md, delta_content).map_err(|e| format!("delta.md 저장 실패: {}", e))?;

    // JSON 저장 (머신 리더블)
    let json_path = change_file_for_write(&dir, "proposal.json")?;
    let json_content =
        serde_json::to_string_pretty(proposal).map_err(|e| format!("JSON 변환 실패: {}", e))?;
    std::fs::write(json_path, json_content).map_err(|e| format!("JSON 저장 실패: {}", e))?;

    Ok(())
}

/// 변경 제안 로드
pub fn load_change(id: &str) -> Result<ChangeProposal, String> {
    let dir = existing_change_dir(id)?;
    let json_path = change_file_for_read(&dir, "proposal.json")?;

    let content =
        std::fs::read_to_string(&json_path).map_err(|e| format!("파일 읽기 실패: {}", e))?;

    serde_json::from_str(&content).map_err(|e| format!("JSON 파싱 실패: {}", e))
}

/// 모든 변경 제안 목록
pub fn list_changes() -> Result<Vec<ChangeProposal>, String> {
    let dir = changes_dir();
    if !path_exists_no_follow(&dir) {
        return Ok(Vec::new());
    }
    if !is_real_dir(&dir) {
        return Err("안전하지 않은 변경 디렉토리: changes".to_string());
    }

    let entries =
        std::fs::read_dir(&dir).map_err(|e| format!("changes 디렉토리 읽기 실패: {}", e))?;

    let mut proposals = Vec::new();
    for entry in entries.flatten() {
        if entry.file_type().is_ok_and(|file_type| file_type.is_dir()) {
            if let Some(name) = entry.file_name().to_str() {
                if name.starts_with("CHG-") {
                    if let Ok(proposal) = load_change(name) {
                        proposals.push(proposal);
                    }
                }
            }
        }
    }

    // ID 기준 정렬
    proposals.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(proposals)
}

/// 변경 제안 삭제
pub fn delete_change(id: &str) -> Result<(), String> {
    validate_change_id(id)?;
    let dir = change_dir(id);
    if path_exists_no_follow(&dir) {
        let dir = existing_change_dir(id)?;
        std::fs::remove_dir_all(&dir).map_err(|e| format!("삭제 실패: {}", e))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_change_id_rejects_path_traversal() {
        assert!(validate_change_id("../outside").is_err());
        assert!(validate_change_id("CHG/001").is_err());
        assert!(validate_change_id(r"CHG\001").is_err());
        assert!(validate_change_id("CHG..001").is_err());
    }

    #[test]
    fn validate_change_id_accepts_generated_ids() {
        assert!(validate_change_id("CHG-001").is_ok());
        assert!(validate_change_id("CHG-123").is_ok());
    }

    #[test]
    fn safe_spec_dir_rejects_path_traversal_specs() {
        assert!(safe_spec_dir("../outside").is_err());
        assert!(safe_spec_dir("spec/../../outside").is_err());
        assert!(safe_spec_dir("/absolute").is_err());
        assert!(safe_spec_dir(r"spec\phase").is_err());
        assert!(safe_spec_dir("spec//phase").is_err());
    }

    #[test]
    fn safe_spec_dir_accepts_nested_spec_ids() {
        let path = safe_spec_dir("product/auth").expect("nested spec id");

        assert_eq!(path, specs_dir().join("product").join("auth"));
    }

    #[test]
    fn delta_file_path_rejects_escape_paths() {
        assert!(delta_file_path("../outside", "requirements.md").is_err());
        assert!(delta_file_path("spec", "../requirements.md").is_err());
        assert!(delta_file_path("spec", "nested/../requirements.md").is_err());
        assert!(delta_file_path("spec", "/tmp/requirements.md").is_err());
        assert!(delta_file_path("spec", r"nested\requirements.md").is_err());
    }

    #[test]
    fn delta_file_path_accepts_spec_local_files() {
        let path = delta_file_path("product/auth", "docs/requirements.md").expect("safe delta");

        assert_eq!(
            path,
            specs_dir()
                .join("product")
                .join("auth")
                .join("docs")
                .join("requirements.md")
        );
    }

    #[cfg(unix)]
    #[test]
    fn safe_delta_apply_path_rejects_symlinked_leaf_files() {
        let spec_dir = tempfile::tempdir().expect("spec dir");
        let outside = tempfile::NamedTempFile::new().expect("outside file");
        std::os::unix::fs::symlink(outside.path(), spec_dir.path().join("requirements.md"))
            .expect("leaf symlink");

        let err = safe_delta_apply_path_in_spec_dir(spec_dir.path(), "requirements.md")
            .expect_err("symlinked leaf must be rejected");

        assert!(err.contains("안전하지 않은 델타 파일 경로"));
    }

    #[cfg(unix)]
    #[test]
    fn safe_delta_apply_path_rejects_symlinked_parent_dirs() {
        let spec_dir = tempfile::tempdir().expect("spec dir");
        let outside = tempfile::tempdir().expect("outside dir");
        std::os::unix::fs::symlink(outside.path(), spec_dir.path().join("docs"))
            .expect("parent symlink");

        let err = safe_delta_apply_path_in_spec_dir(spec_dir.path(), "docs/requirements.md")
            .expect_err("symlinked parent must be rejected");

        assert!(err.contains("안전하지 않은 델타 파일 경로"));
    }

    #[cfg(unix)]
    #[test]
    fn safe_delta_apply_path_rejects_symlinked_spec_dirs() {
        let root = tempfile::tempdir().expect("root dir");
        let outside = tempfile::tempdir().expect("outside dir");
        std::os::unix::fs::symlink(outside.path(), root.path().join("spec")).expect("spec symlink");

        let err = safe_delta_apply_path_in_spec_dir(&root.path().join("spec"), "requirements.md")
            .expect_err("symlinked spec dir must be rejected");

        assert!(err.contains("안전하지 않은 델타 파일 경로"));
    }

    #[test]
    fn safe_delta_apply_path_accepts_new_files_under_real_dirs() {
        let spec_dir = tempfile::tempdir().expect("spec dir");
        std::fs::create_dir_all(spec_dir.path().join("docs")).expect("docs dir");

        let path = safe_delta_apply_path_in_spec_dir(spec_dir.path(), "docs/requirements.md")
            .expect("safe new file");

        assert_eq!(path, spec_dir.path().join("docs").join("requirements.md"));
    }

    #[cfg(unix)]
    #[test]
    fn change_dir_for_write_rejects_symlinked_change_dirs() {
        let changes = tempfile::tempdir().expect("changes dir");
        let outside = tempfile::tempdir().expect("outside dir");
        std::os::unix::fs::symlink(outside.path(), changes.path().join("CHG-001"))
            .expect("change dir symlink");

        let err = change_dir_for_write_in_base(changes.path(), "CHG-001")
            .expect_err("symlinked change dir must be rejected");

        assert!(err.contains("안전하지 않은 변경 디렉토리"));
    }

    #[cfg(unix)]
    #[test]
    fn change_file_for_write_rejects_symlinked_files() {
        let change = tempfile::tempdir().expect("change dir");
        let outside = tempfile::NamedTempFile::new().expect("outside file");
        std::os::unix::fs::symlink(outside.path(), change.path().join("proposal.json"))
            .expect("proposal symlink");

        let err = change_file_for_write(change.path(), "proposal.json")
            .expect_err("symlinked change file must be rejected");

        assert!(err.contains("안전하지 않은 변경 파일"));
    }

    #[test]
    fn load_change_rejects_invalid_ids_before_path_lookup() {
        let err = load_change("../outside").expect_err("invalid id should be rejected");

        assert!(err.contains("변경 ID"));
    }
}

/// proposal.md 내용 생성
fn generate_proposal_md(proposal: &ChangeProposal) -> String {
    let specs_list = if proposal.affected_specs.is_empty() {
        "_영향받는 스펙 없음_".to_string()
    } else {
        proposal
            .affected_specs
            .iter()
            .map(|s| format!("- {}", s))
            .collect::<Vec<_>>()
            .join("\n")
    };

    let domains_list = if proposal.affected_domains.is_empty() {
        "_영향받는 도메인 없음_".to_string()
    } else {
        proposal
            .affected_domains
            .iter()
            .map(|d| format!("- {}", d))
            .collect::<Vec<_>>()
            .join("\n")
    };

    let status_history = if proposal.status_history.is_empty() {
        "_이력 없음_".to_string()
    } else {
        proposal
            .status_history
            .iter()
            .map(|h| {
                let msg = h
                    .message
                    .as_ref()
                    .map(|m| format!(" - {}", m))
                    .unwrap_or_default();
                format!(
                    "- {} → {} ({}){}",
                    h.from.as_str(),
                    h.to.as_str(),
                    h.timestamp,
                    msg
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    };

    format!(
        r#"---
id: "{}"
title: "{}"
status: "{}"
author: "{}"
created_at: "{}"
updated_at: "{}"
---

# {} - {}

## 변경 이유

{}

## 영향도

{}

## 영향받는 스펙

{}

## 영향받는 도메인

{}

## 상태 이력

{}

## 설명

{}
"#,
        proposal.id,
        proposal.title,
        proposal.status.as_str(),
        proposal.author,
        proposal.created_at,
        proposal.updated_at,
        proposal.id,
        proposal.title,
        proposal.reason,
        proposal.impact,
        specs_list,
        domains_list,
        status_history,
        proposal.description
    )
}

/// delta.md 내용 생성
fn generate_delta_md(proposal: &ChangeProposal) -> String {
    let deltas_content = if proposal.deltas.is_empty() {
        "_델타 없음_".to_string()
    } else {
        proposal
            .deltas
            .iter()
            .map(|d| {
                let before = d
                    .before
                    .as_ref()
                    .map(|b| format!("\n### Before\n```\n{}\n```", b))
                    .unwrap_or_default();
                let after = d
                    .after
                    .as_ref()
                    .map(|a| format!("\n### After\n```\n{}\n```", a))
                    .unwrap_or_default();
                let req_id = d
                    .requirement_id
                    .as_ref()
                    .map(|r| format!(" ({})", r))
                    .unwrap_or_default();

                format!(
                    "## {} `{}`{}\n\n**Spec:** {}\n**File:** {}{}{}",
                    match d.delta_type {
                        super::types::DeltaType::Added => "[+] Added",
                        super::types::DeltaType::Modified => "[~] Modified",
                        super::types::DeltaType::Removed => "[-] Removed",
                    },
                    d.spec_id,
                    req_id,
                    d.spec_id,
                    d.file_path,
                    before,
                    after
                )
            })
            .collect::<Vec<_>>()
            .join("\n\n---\n\n")
    };

    format!(
        r#"# {} - Delta

**Total Changes:** {}

---

{}
"#,
        proposal.id,
        proposal.deltas.len(),
        deltas_content
    )
}

/// 스펙 존재 여부 확인
pub fn spec_exists(spec_id: &str) -> bool {
    safe_spec_dir(spec_id)
        .map(|spec_dir| spec_dir.exists())
        .unwrap_or(false)
}

/// ID 유효성 검사
pub fn validate_change_id(id: &str) -> Result<(), String> {
    if !id.starts_with("CHG-") {
        return Err("변경 ID는 'CHG-'로 시작해야 합니다".to_string());
    }

    let num_part = &id[4..];
    if num_part.parse::<u32>().is_err() {
        return Err("변경 ID 형식이 올바르지 않습니다 (예: CHG-001)".to_string());
    }

    Ok(())
}
