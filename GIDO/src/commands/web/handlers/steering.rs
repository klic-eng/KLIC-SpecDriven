//! Steering 문서 API 핸들러
//!
//! GET  /api/specs/{id}/steering        - steering.md 읽기
//! PUT  /api/specs/{id}/steering        - steering.md 저장
//! POST /api/specs/{id}/pre-steering    - pre-steering.md 생성

use axum::{extract::Path, http::StatusCode, response::Json};
use serde::{Deserialize, Serialize};
use std::path::{Path as FsPath, PathBuf};

use super::super::helpers::{find_specs_dir, safe_spec_dir_path};

#[derive(Serialize)]
pub struct SteeringResponse {
    pub spec_id: String,
    pub content: String,
    pub exists: bool,
}

#[derive(Deserialize)]
pub struct UpdateSteeringRequest {
    pub content: String,
}

#[derive(Serialize)]
pub struct SteeringMutationResponse {
    pub success: bool,
    pub spec_id: String,
    pub message: String,
    pub file_path: Option<String>,
}

fn steering_spec_dir(
    specs_dir: &FsPath,
    spec_id: &str,
) -> Result<PathBuf, (StatusCode, Json<SteeringMutationResponse>)> {
    let spec_dir = safe_spec_dir_path(specs_dir, spec_id)
        .map_err(|_| err_response(spec_id, "유효하지 않은 스펙 ID입니다"))?;
    if !path_exists_no_follow(&spec_dir) {
        return Err(err_response(spec_id, "스펙을 찾을 수 없습니다"));
    }
    if !is_real_dir(&spec_dir) {
        return Err(err_response(
            spec_id,
            "스펙 경로가 실제 디렉토리가 아닙니다",
        ));
    }

    Ok(spec_dir)
}

fn existing_steering_file_path(
    spec_dir: &FsPath,
    spec_id: &str,
) -> Result<Option<PathBuf>, (StatusCode, Json<SteeringMutationResponse>)> {
    existing_fixed_markdown_file_path(spec_dir, spec_id, "steering.md")
}

fn required_steering_file_path(
    spec_dir: &FsPath,
    spec_id: &str,
) -> Result<PathBuf, (StatusCode, Json<SteeringMutationResponse>)> {
    existing_steering_file_path(spec_dir, spec_id)?.ok_or_else(|| {
        err_response(
            spec_id,
            "steering.md 파일이 없습니다. 먼저 Steering 문서를 작성하세요.",
        )
    })
}

fn writable_steering_file_path(
    spec_dir: &FsPath,
    spec_id: &str,
) -> Result<PathBuf, (StatusCode, Json<SteeringMutationResponse>)> {
    writable_fixed_markdown_file_path(spec_dir, spec_id, "steering.md")
}

fn writable_pre_steering_file_path(
    spec_dir: &FsPath,
    spec_id: &str,
) -> Result<PathBuf, (StatusCode, Json<SteeringMutationResponse>)> {
    writable_fixed_markdown_file_path(spec_dir, spec_id, "pre-steering.md")
}

fn existing_fixed_markdown_file_path(
    spec_dir: &FsPath,
    spec_id: &str,
    file_name: &str,
) -> Result<Option<PathBuf>, (StatusCode, Json<SteeringMutationResponse>)> {
    if !is_real_dir(spec_dir) {
        return Err(err_response(
            spec_id,
            "스펙 경로가 실제 디렉토리가 아닙니다",
        ));
    }

    let path = spec_dir.join(file_name);
    if !path_exists_no_follow(&path) {
        return Ok(None);
    }
    if !is_real_file(&path) {
        return Err(err_response(
            spec_id,
            &format!("{} 경로가 실제 파일이 아닙니다", file_name),
        ));
    }

    Ok(Some(path))
}

fn writable_fixed_markdown_file_path(
    spec_dir: &FsPath,
    spec_id: &str,
    file_name: &str,
) -> Result<PathBuf, (StatusCode, Json<SteeringMutationResponse>)> {
    if !is_real_dir(spec_dir) {
        return Err(err_response(
            spec_id,
            "스펙 경로가 실제 디렉토리가 아닙니다",
        ));
    }

    let path = spec_dir.join(file_name);
    if path_exists_no_follow(&path) && !is_real_file(&path) {
        return Err(err_response(
            spec_id,
            &format!("{} 경로가 실제 파일이 아닙니다", file_name),
        ));
    }

    Ok(path)
}

fn path_exists_no_follow(path: &FsPath) -> bool {
    std::fs::symlink_metadata(path).is_ok()
}

fn is_real_file(path: &FsPath) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_file())
}

fn is_real_dir(path: &FsPath) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_dir())
}

// ─── GET /api/specs/{id}/steering ─────────────────────────────────────────

pub async fn get_steering_handler(
    Path(spec_id): Path<String>,
) -> Result<Json<SteeringResponse>, (StatusCode, Json<SteeringMutationResponse>)> {
    let specs_dir = find_specs_dir()
        .ok_or_else(|| err_response(&spec_id, "스펙 디렉토리를 찾을 수 없습니다"))?;

    let spec_dir = steering_spec_dir(&specs_dir, &spec_id)?;

    let Some(steering_path) = existing_steering_file_path(&spec_dir, &spec_id)? else {
        return Ok(Json(SteeringResponse {
            spec_id,
            content: String::new(),
            exists: false,
        }));
    };

    let content = std::fs::read_to_string(&steering_path)
        .map_err(|e| err_response(&spec_id, &format!("steering.md 읽기 실패: {}", e)))?;

    Ok(Json(SteeringResponse {
        spec_id,
        content,
        exists: true,
    }))
}

// ─── PUT /api/specs/{id}/steering ─────────────────────────────────────────

pub async fn update_steering_handler(
    Path(spec_id): Path<String>,
    Json(payload): Json<UpdateSteeringRequest>,
) -> Result<Json<SteeringMutationResponse>, (StatusCode, Json<SteeringMutationResponse>)> {
    let specs_dir = find_specs_dir()
        .ok_or_else(|| err_response(&spec_id, "스펙 디렉토리를 찾을 수 없습니다"))?;

    let spec_dir = steering_spec_dir(&specs_dir, &spec_id)?;

    let steering_path = writable_steering_file_path(&spec_dir, &spec_id)?;

    std::fs::write(&steering_path, &payload.content)
        .map_err(|e| err_response(&spec_id, &format!("steering.md 저장 실패: {}", e)))?;

    Ok(Json(SteeringMutationResponse {
        success: true,
        spec_id,
        message: "steering.md 저장 완료".to_string(),
        file_path: Some(steering_path.display().to_string()),
    }))
}

// ─── POST /api/specs/{id}/pre-steering ────────────────────────────────────

pub async fn generate_pre_steering_handler(
    Path(spec_id): Path<String>,
) -> Result<Json<SteeringMutationResponse>, (StatusCode, Json<SteeringMutationResponse>)> {
    let specs_dir = find_specs_dir()
        .ok_or_else(|| err_response(&spec_id, "스펙 디렉토리를 찾을 수 없습니다"))?;

    let spec_dir = steering_spec_dir(&specs_dir, &spec_id)?;

    let steering_path = required_steering_file_path(&spec_dir, &spec_id)?;

    let steering_content = std::fs::read_to_string(&steering_path)
        .map_err(|e| err_response(&spec_id, &format!("steering.md 읽기 실패: {}", e)))?;

    let pre_steering = generate_pre_steering_content(&spec_id, &steering_content);

    let pre_steering_path = writable_pre_steering_file_path(&spec_dir, &spec_id)?;
    std::fs::write(&pre_steering_path, &pre_steering)
        .map_err(|e| err_response(&spec_id, &format!("pre-steering.md 저장 실패: {}", e)))?;

    Ok(Json(SteeringMutationResponse {
        success: true,
        spec_id,
        message: format!("pre-steering.md 생성 완료 ({} bytes)", pre_steering.len()),
        file_path: Some(pre_steering_path.display().to_string()),
    }))
}

// ─── pre-steering 생성 로직 ───────────────────────────────────────────────

/// steering.md에서 빈 항목/플레이스홀더를 제거하고 확정된 내용만 추출합니다.
fn generate_pre_steering_content(spec_id: &str, steering: &str) -> String {
    let now = chrono::Local::now().format("%Y-%m-%d").to_string();

    // frontmatter 분리
    let body = strip_frontmatter(steering);

    // 섹션별로 파싱해서 확정된 내용만 추출
    let cleaned = clean_steering_content(body);

    // 완료 체크박스 항목 통계
    let total_checks = steering.matches("- [ ]").count()
        + steering.matches("- [x]").count()
        + steering.matches("- [X]").count();
    let done_checks = steering.matches("- [x]").count() + steering.matches("- [X]").count();

    format!(
        r#"---
id: {spec_id}-pre-steering
title: "{spec_id} Pre-Steering (확정 사항)"
version: "1.0.0"
type: pre-steering
status: confirmed
generated_at: "{now}"
source: steering.md
completion: {done}/{total}
---

# {spec_id} Pre-Steering Document

> 이 문서는 `steering.md`에서 **확정된 항목**만 추출한 배포용 문서입니다.
> 생성일: {now} | 완성도: {done}/{total} 항목 확인

---

{cleaned}

---

> **참고**: 미완성 항목은 원본 `steering.md`를 참조하세요.
"#,
        spec_id = spec_id,
        now = now,
        done = done_checks,
        total = total_checks,
        cleaned = cleaned.trim(),
    )
}

/// frontmatter(`---...---`) 블록을 제거하고 본문을 반환합니다.
fn strip_frontmatter(content: &str) -> &str {
    let lines: Vec<&str> = content.lines().collect();
    if lines.first().map(|l| l.trim() == "---").unwrap_or(false) {
        for (i, line) in lines.iter().enumerate().skip(1) {
            if line.trim() == "---" {
                let skip_bytes: usize = lines[..=i].iter().map(|l| l.len() + 1).sum();
                return content[skip_bytes..].trim_start_matches('\n');
            }
        }
    }
    content
}

/// 빈 플레이스홀더 패턴을 필터링합니다.
fn clean_steering_content(content: &str) -> String {
    let placeholder_patterns = [
        "[해결하려는 문제 한 줄]",
        "[기대하는 결과 한 줄]",
        "[누구]",
        "[문제]",
        "[어떻게]",
        "[이름]",
        "[항목]",
        "[이유]",
        "[지표명]",
        "[수치]",
        "[방법]",
        "[주기]",
        "[조건]",
        "[처리]",
        "[금지 행위]",
        "[비즈니스 근거]",
        "[도구]",
        "[버전]",
        "[언어]",
        "[프레임워크]",
        "[런타임]",
        "[DB]",
        "[예: ",
    ];

    let mut result = Vec::new();
    let mut skip_empty_section = false;
    let mut prev_was_heading = false;
    let mut heading_content_count = 0;

    for line in content.lines() {
        let trimmed = line.trim();

        // 섹션 헤딩 처리
        if trimmed.starts_with("## ") || trimmed.starts_with("### ") {
            // 이전 섹션이 비어 있으면 해당 헤딩을 제거
            if prev_was_heading && heading_content_count == 0 && !result.is_empty() {
                // 마지막 헤딩 제거
                while result
                    .last()
                    .map(|l: &String| l.trim().starts_with('#') || l.trim().is_empty())
                    .unwrap_or(false)
                {
                    result.pop();
                }
            }
            prev_was_heading = true;
            heading_content_count = 0;
            skip_empty_section = false;
            result.push(line.to_string());
            continue;
        }

        // 플레이스홀더 패턴 포함 행 건너뜀
        if placeholder_patterns.iter().any(|p| trimmed.contains(p)) {
            continue;
        }

        // 비어 있는 테이블 행 건너뜀 (| | | | 패턴)
        if trimmed.starts_with('|') {
            let cells: Vec<&str> = trimmed.split('|').filter(|s| !s.is_empty()).collect();
            let all_empty = cells.iter().all(|c| {
                let c = c.trim();
                c.is_empty() || c == "-" || c.starts_with("---")
            });
            if all_empty && cells.len() > 1 {
                continue;
            }
        }

        // 빈 체크박스 행 건너뜀 `- [ ]` (내용이 채워지지 않은 것)
        // 단, 실제 내용이 있는 체크박스는 유지
        if trimmed == "- [ ]" {
            continue;
        }

        if !trimmed.is_empty() {
            prev_was_heading = false;
            heading_content_count += 1;
        }

        if !skip_empty_section {
            result.push(line.to_string());
        }
    }

    // 마지막 빈 헤딩 처리
    if prev_was_heading && heading_content_count == 0 {
        while result
            .last()
            .map(|l: &String| l.trim().starts_with('#') || l.trim().is_empty())
            .unwrap_or(false)
        {
            result.pop();
        }
    }

    // 연속된 빈 줄 압축
    let mut final_result = Vec::new();
    let mut prev_empty = false;
    for line in result {
        let is_empty = line.trim().is_empty();
        if is_empty && prev_empty {
            continue;
        }
        prev_empty = is_empty;
        final_result.push(line);
    }

    final_result.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steering_spec_dir_rejects_path_traversal() {
        let dir = tempfile::tempdir().expect("temp dir");

        let err = steering_spec_dir(dir.path(), "../outside").expect_err("invalid spec id");

        assert_eq!(err.0, StatusCode::BAD_REQUEST);
        assert_eq!(err.1 .0.message, "유효하지 않은 스펙 ID입니다");
    }

    #[test]
    fn steering_spec_dir_accepts_existing_nested_spec() {
        let dir = tempfile::tempdir().expect("temp dir");
        let spec_dir = dir.path().join("product").join("auth");
        std::fs::create_dir_all(&spec_dir).expect("spec dir");

        let resolved = match steering_spec_dir(dir.path(), "product/auth") {
            Ok(path) => path,
            Err(_) => panic!("nested spec should resolve"),
        };

        assert_eq!(resolved, spec_dir);
    }

    #[cfg(unix)]
    #[test]
    fn steering_spec_dir_rejects_symlinked_spec_dir() {
        let dir = tempfile::tempdir().expect("temp dir");
        let outside = tempfile::tempdir().expect("outside dir");
        std::os::unix::fs::symlink(outside.path(), dir.path().join("auth"))
            .expect("spec dir symlink");

        let err = steering_spec_dir(dir.path(), "auth").expect_err("symlinked spec dir");

        assert_eq!(err.0, StatusCode::BAD_REQUEST);
    }

    #[cfg(unix)]
    #[test]
    fn existing_steering_file_path_rejects_symlinked_files() {
        let spec_dir = tempfile::tempdir().expect("spec dir");
        let outside = tempfile::NamedTempFile::new().expect("outside file");
        std::os::unix::fs::symlink(outside.path(), spec_dir.path().join("steering.md"))
            .expect("steering symlink");

        let err = existing_steering_file_path(spec_dir.path(), "auth")
            .expect_err("symlinked steering file");

        assert_eq!(err.0, StatusCode::BAD_REQUEST);
    }

    #[cfg(unix)]
    #[test]
    fn writable_steering_file_path_rejects_symlinked_files() {
        let spec_dir = tempfile::tempdir().expect("spec dir");
        let outside = tempfile::NamedTempFile::new().expect("outside file");
        std::os::unix::fs::symlink(outside.path(), spec_dir.path().join("steering.md"))
            .expect("steering symlink");

        let err = writable_steering_file_path(spec_dir.path(), "auth")
            .expect_err("symlinked steering file");

        assert_eq!(err.0, StatusCode::BAD_REQUEST);
    }

    #[cfg(unix)]
    #[test]
    fn writable_pre_steering_file_path_rejects_symlinked_files() {
        let spec_dir = tempfile::tempdir().expect("spec dir");
        let outside = tempfile::NamedTempFile::new().expect("outside file");
        std::os::unix::fs::symlink(outside.path(), spec_dir.path().join("pre-steering.md"))
            .expect("pre-steering symlink");

        let err = writable_pre_steering_file_path(spec_dir.path(), "auth")
            .expect_err("symlinked pre-steering file");

        assert_eq!(err.0, StatusCode::BAD_REQUEST);
    }
}

// ─── 에러 헬퍼 ────────────────────────────────────────────────────────────

fn err_response(spec_id: &str, msg: &str) -> (StatusCode, Json<SteeringMutationResponse>) {
    (
        StatusCode::BAD_REQUEST,
        Json(SteeringMutationResponse {
            success: false,
            spec_id: spec_id.to_string(),
            message: msg.to_string(),
            file_path: None,
        }),
    )
}
