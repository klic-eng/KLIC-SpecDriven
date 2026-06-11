//! FDE (Forward Deployed Engineer) Prototypes Handler
//!
//! .gido/prototypes/ 디렉토리의 프로토타입 CRUD API

use axum::{extract::Path, http::StatusCode, response::Json};
use serde::{Deserialize, Serialize};
use std::path::{Component, Path as FsPath, PathBuf};

use crate::gido_paths;

/// 단일 variant 정보
#[derive(Debug, Serialize)]
pub struct FdeVariant {
    pub id: String,
    pub has_index: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview_url: Option<String>,
}

/// 프로토타입 요약 정보
#[derive(Debug, Serialize)]
pub struct FdePrototype {
    pub name: String,
    pub variants: Vec<FdeVariant>,
    pub briefs: Vec<String>,
    pub variant_count: usize,
    pub brief_count: usize,
}

/// 프로토타입 목록 응답
#[derive(Debug, Serialize)]
pub struct FdeListResponse {
    pub prototypes: Vec<FdePrototype>,
    pub total: usize,
    pub prototypes_dir: String,
}

/// BRIEF 파일 내용 응답
#[derive(Debug, Serialize)]
pub struct FdeBriefResponse {
    pub name: String,
    pub brief: String,
    pub content: String,
}

/// 프로토타입 생성 요청
#[derive(Debug, Deserialize)]
pub struct FdeCreateRequest {
    pub name: String,
    pub brief_content: Option<String>,
}

/// 프로토타입 이름 변경 요청
#[derive(Debug, Deserialize)]
pub struct FdeRenameRequest {
    pub new_name: String,
}

/// BRIEF 저장 요청
#[derive(Debug, Deserialize)]
pub struct FdeBriefSaveRequest {
    pub content: String,
}

/// 성공 응답
#[derive(Debug, Serialize)]
pub struct FdeMessageResponse {
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct FdeExportResponse {
    pub name: String,
    pub ready: bool,
    pub briefs: Vec<String>,
    pub variants: Vec<FdeVariant>,
    pub files: Vec<String>,
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct FdeDesignTokensResponse {
    pub name: String,
    pub source: String,
    pub tokens: serde_json::Value,
}

#[derive(Debug, Serialize)]
pub struct FdeShareResponse {
    pub name: String,
    pub ready: bool,
    pub url: Option<String>,
    pub message: String,
}

fn is_safe_path_segment(value: &str) -> bool {
    !value.is_empty()
        && !value.starts_with('/')
        && !value.starts_with('\\')
        && !value.contains('/')
        && !value.contains('\\')
        && FsPath::new(value)
            .components()
            .all(|component| matches!(component, Component::Normal(_)))
}

fn is_fde_prototype_name(name: &str) -> bool {
    is_safe_path_segment(name) && !name.starts_with('_') && !name.starts_with('.')
}

fn is_fde_variant_name(variant: &str) -> bool {
    is_safe_path_segment(variant) && variant.starts_with("variant-")
}

fn fde_prototype_path(proto_dir: &FsPath, name: &str) -> Result<PathBuf, StatusCode> {
    if !is_fde_prototype_name(name) {
        return Err(StatusCode::BAD_REQUEST);
    }

    Ok(proto_dir.join(name))
}

fn existing_fde_prototype_path(proto_dir: &FsPath, name: &str) -> Result<PathBuf, StatusCode> {
    if !is_real_dir(proto_dir) {
        return Err(StatusCode::NOT_FOUND);
    }

    let target = fde_prototype_path(proto_dir, name)?;
    if !is_real_dir(&target) {
        return Err(StatusCode::NOT_FOUND);
    }
    ensure_child_path(proto_dir, &target)?;

    Ok(target)
}

fn fde_variant_path(proto_dir: &FsPath, name: &str, variant: &str) -> Result<PathBuf, StatusCode> {
    let prototype_path = fde_prototype_path(proto_dir, name)?;
    if !is_fde_variant_name(variant) {
        return Err(StatusCode::BAD_REQUEST);
    }

    Ok(prototype_path.join(variant))
}

fn existing_fde_variant_path(
    proto_dir: &FsPath,
    name: &str,
    variant: &str,
) -> Result<PathBuf, StatusCode> {
    let prototype_path = existing_fde_prototype_path(proto_dir, name)?;
    let variant_path = fde_variant_path(proto_dir, name, variant)?;
    if !is_real_dir(&variant_path) {
        return Err(StatusCode::NOT_FOUND);
    }
    ensure_child_path(&prototype_path, &variant_path)?;

    Ok(variant_path)
}

fn existing_fde_brief_path(target_dir: &FsPath, brief: &str) -> Result<PathBuf, StatusCode> {
    if !is_fde_brief_file_name(brief) {
        return Err(StatusCode::BAD_REQUEST);
    }

    let brief_path = target_dir.join(brief);
    if !is_real_file(&brief_path) {
        return Err(StatusCode::NOT_FOUND);
    }
    ensure_child_path(target_dir, &brief_path)?;

    Ok(brief_path)
}

fn writable_fde_brief_path(target_dir: &FsPath, brief: &str) -> Result<PathBuf, StatusCode> {
    if !is_fde_brief_file_name(brief) {
        return Err(StatusCode::BAD_REQUEST);
    }

    let brief_path = target_dir.join(brief);
    if path_exists_no_follow(&brief_path) {
        if !is_real_file(&brief_path) {
            return Err(StatusCode::FORBIDDEN);
        }
        ensure_child_path(target_dir, &brief_path)?;
    }

    Ok(brief_path)
}

fn ensure_child_path(parent: &FsPath, child: &FsPath) -> Result<(), StatusCode> {
    let parent = parent
        .canonicalize()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let child = child
        .canonicalize()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if !child.starts_with(&parent) || child == parent {
        return Err(StatusCode::FORBIDDEN);
    }

    Ok(())
}

fn path_exists_no_follow(path: &FsPath) -> bool {
    std::fs::symlink_metadata(path).is_ok()
}

fn is_real_dir(path: &FsPath) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_dir())
}

fn is_real_file(path: &FsPath) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_file())
}

fn entry_is_real_dir(entry: &std::fs::DirEntry) -> bool {
    entry.file_type().is_ok_and(|file_type| file_type.is_dir())
}

fn entry_is_real_file(entry: &std::fs::DirEntry) -> bool {
    entry.file_type().is_ok_and(|file_type| file_type.is_file())
}

/// 프로토타입 목록 조회
pub async fn fde_list_handler() -> Result<Json<FdeListResponse>, StatusCode> {
    let proto_dir = gido_paths::prototypes_dir();

    if !is_real_dir(&proto_dir) {
        return Ok(Json(FdeListResponse {
            prototypes: vec![],
            total: 0,
            prototypes_dir: proto_dir.display().to_string(),
        }));
    }

    let mut prototypes = Vec::new();

    let entries = std::fs::read_dir(&proto_dir).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    for entry in entries.flatten() {
        let path = entry.path();
        if !entry_is_real_dir(&entry) {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('_') || name.starts_with('.') {
            continue;
        }

        let mut variants = Vec::new();
        if let Ok(sub_entries) = std::fs::read_dir(&path) {
            for sub in sub_entries.flatten() {
                let sub_name = sub.file_name().to_string_lossy().to_string();
                if is_fde_variant_name(&sub_name) && entry_is_real_dir(&sub) {
                    let has_index = is_real_file(&sub.path().join("index.html"));
                    variants.push(FdeVariant {
                        preview_url: preview_url(&name, &sub_name, has_index),
                        id: sub_name,
                        has_index,
                    });
                }
            }
        }
        variants.sort_by(|a, b| a.id.cmp(&b.id));

        let mut briefs = Vec::new();
        if let Ok(files) = std::fs::read_dir(&path) {
            for f in files.flatten() {
                let fname = f.file_name().to_string_lossy().to_string();
                if is_fde_brief_file_name(&fname) {
                    briefs.push(fname);
                }
            }
        }
        briefs.sort();

        let variant_count = variants.len();
        let brief_count = briefs.len();

        prototypes.push(FdePrototype {
            name,
            variants,
            briefs,
            variant_count,
            brief_count,
        });
    }

    prototypes.sort_by(|a, b| a.name.cmp(&b.name));
    let total = prototypes.len();

    Ok(Json(FdeListResponse {
        prototypes,
        total,
        prototypes_dir: proto_dir.display().to_string(),
    }))
}

/// 프로토타입 내보내기 메타데이터 조회
pub async fn fde_export_handler(
    Path(name): Path<String>,
) -> Result<Json<FdeExportResponse>, StatusCode> {
    let proto_dir = gido_paths::prototypes_dir();
    let target = existing_fde_prototype_path(&proto_dir, &name)?;

    let variants = collect_variants(&name, &target);
    let briefs = collect_briefs(&target);
    let files = collect_export_files(&target);
    let ready = variants.iter().any(|variant| variant.has_index);

    Ok(Json(FdeExportResponse {
        name: name.clone(),
        ready,
        briefs,
        variants,
        files,
        message: if ready {
            format!("'{}' export 준비 완료", name)
        } else {
            format!(
                "'{}' export 준비 전: index.html 포함 variant가 없습니다",
                name
            )
        },
    }))
}

/// 프로토타입 디자인 토큰 조회
pub async fn fde_design_tokens_handler(
    Path(name): Path<String>,
) -> Result<Json<FdeDesignTokensResponse>, StatusCode> {
    let proto_dir = gido_paths::prototypes_dir();
    let target = existing_fde_prototype_path(&proto_dir, &name)?;

    let candidates = [
        target.join("design-tokens.json"),
        target.join("tokens.json"),
        target.join("style-tokens.json"),
    ];

    for candidate in candidates {
        if is_real_file(&candidate) {
            let content = std::fs::read_to_string(&candidate)
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
            let tokens: serde_json::Value =
                serde_json::from_str(&content).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
            return Ok(Json(FdeDesignTokensResponse {
                name,
                source: candidate
                    .file_name()
                    .map(|file| file.to_string_lossy().to_string())
                    .unwrap_or_else(|| "design-tokens.json".to_string()),
                tokens,
            }));
        }
    }

    Ok(Json(FdeDesignTokensResponse {
        name,
        source: "generated-default".to_string(),
        tokens: serde_json::json!({
            "colors": {
                "primary": "#6366F1",
                "success": "#10B981",
                "warning": "#F59E0B",
                "danger": "#EF4444",
                "surface": "#111827",
                "canvas": "#060A13"
            },
            "radius": {
                "sm": "6px",
                "md": "8px",
                "lg": "12px"
            },
            "spacing": ["4px", "8px", "12px", "16px", "24px", "32px", "48px", "64px"]
        }),
    }))
}

/// 프로토타입 공유 링크 조회
pub async fn fde_share_handler(
    Path(name): Path<String>,
) -> Result<Json<FdeShareResponse>, StatusCode> {
    let proto_dir = gido_paths::prototypes_dir();
    let target = existing_fde_prototype_path(&proto_dir, &name)?;

    let url = collect_variants(&name, &target)
        .into_iter()
        .find_map(|variant| variant.preview_url);

    Ok(Json(FdeShareResponse {
        name: name.clone(),
        ready: url.is_some(),
        message: if url.is_some() {
            format!("'{}' 공유 링크 생성 완료", name)
        } else {
            format!(
                "'{}' 공유 링크 없음: index.html 포함 variant가 없습니다",
                name
            )
        },
        url,
    }))
}

/// BRIEF 파일 내용 조회
pub async fn fde_brief_handler(
    Path((name, brief)): Path<(String, String)>,
) -> Result<Json<FdeBriefResponse>, StatusCode> {
    if !is_fde_brief_file_name(&brief) {
        return Err(StatusCode::BAD_REQUEST);
    }

    let proto_dir = gido_paths::prototypes_dir();
    let target_dir = existing_fde_prototype_path(&proto_dir, &name)?;
    let brief_path = existing_fde_brief_path(&target_dir, &brief)?;

    let content =
        std::fs::read_to_string(&brief_path).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(FdeBriefResponse {
        name,
        brief,
        content,
    }))
}

/// 프로토타입 생성 (디렉토리 + 선택적 BRIEF.md)
pub async fn fde_create_handler(
    Json(req): Json<FdeCreateRequest>,
) -> Result<Json<FdeMessageResponse>, StatusCode> {
    let name = req.name.trim().to_string();
    if !is_fde_prototype_name(&name) {
        return Err(StatusCode::BAD_REQUEST);
    }

    let proto_dir = gido_paths::prototypes_dir();
    let target = fde_prototype_path(&proto_dir, &name)?;

    if path_exists_no_follow(&proto_dir) && !is_real_dir(&proto_dir) {
        return Err(StatusCode::FORBIDDEN);
    }

    if path_exists_no_follow(&target) {
        return Err(StatusCode::CONFLICT);
    }

    std::fs::create_dir_all(&target).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if let Some(content) = req.brief_content {
        let brief_path = target.join("BRIEF.md");
        std::fs::write(&brief_path, content).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    }

    Ok(Json(FdeMessageResponse {
        message: format!("프로토타입 '{}' 생성 완료", name),
    }))
}

/// 프로토타입 삭제 (디렉토리 전체)
pub async fn fde_delete_handler(
    Path(name): Path<String>,
) -> Result<Json<FdeMessageResponse>, StatusCode> {
    let proto_dir = gido_paths::prototypes_dir();
    let target = existing_fde_prototype_path(&proto_dir, &name)?;

    std::fs::remove_dir_all(&target).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(FdeMessageResponse {
        message: format!("프로토타입 '{}' 삭제 완료", name),
    }))
}

/// 프로토타입 이름 변경
pub async fn fde_rename_handler(
    Path(name): Path<String>,
    Json(req): Json<FdeRenameRequest>,
) -> Result<Json<FdeMessageResponse>, StatusCode> {
    let new_name = req.new_name.trim().to_string();
    if !is_fde_prototype_name(&new_name) {
        return Err(StatusCode::BAD_REQUEST);
    }

    let proto_dir = gido_paths::prototypes_dir();
    let source = existing_fde_prototype_path(&proto_dir, &name)?;
    let dest = fde_prototype_path(&proto_dir, &new_name)?;

    if path_exists_no_follow(&dest) {
        return Err(StatusCode::CONFLICT);
    }

    std::fs::rename(&source, &dest).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(FdeMessageResponse {
        message: format!("'{}' → '{}' 이름 변경 완료", name, new_name),
    }))
}

/// BRIEF 파일 저장 (생성 또는 수정)
pub async fn fde_brief_save_handler(
    Path((name, brief)): Path<(String, String)>,
    Json(req): Json<FdeBriefSaveRequest>,
) -> Result<Json<FdeMessageResponse>, StatusCode> {
    if !is_fde_brief_file_name(&brief) {
        return Err(StatusCode::BAD_REQUEST);
    }

    let proto_dir = gido_paths::prototypes_dir();
    let target_dir = existing_fde_prototype_path(&proto_dir, &name)?;

    let brief_path = writable_fde_brief_path(&target_dir, &brief)?;
    std::fs::write(&brief_path, &req.content).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(FdeMessageResponse {
        message: format!("'{}' 저장 완료", brief),
    }))
}

/// BRIEF 파일 삭제
pub async fn fde_brief_delete_handler(
    Path((name, brief)): Path<(String, String)>,
) -> Result<Json<FdeMessageResponse>, StatusCode> {
    if !is_fde_brief_file_name(&brief) {
        return Err(StatusCode::BAD_REQUEST);
    }

    let proto_dir = gido_paths::prototypes_dir();
    let target_dir = existing_fde_prototype_path(&proto_dir, &name)?;
    let brief_path = existing_fde_brief_path(&target_dir, &brief)?;

    std::fs::remove_file(&brief_path).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(FdeMessageResponse {
        message: format!("'{}' 삭제 완료", brief),
    }))
}

/// Variant 삭제
pub async fn fde_variant_delete_handler(
    Path((name, variant)): Path<(String, String)>,
) -> Result<Json<FdeMessageResponse>, StatusCode> {
    if !is_fde_variant_name(&variant) {
        return Err(StatusCode::BAD_REQUEST);
    }

    let proto_dir = gido_paths::prototypes_dir();
    let variant_path = existing_fde_variant_path(&proto_dir, &name, &variant)?;

    std::fs::remove_dir_all(&variant_path).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(FdeMessageResponse {
        message: format!("'{}' variant 삭제 완료", variant),
    }))
}

fn is_fde_brief_file_name(file_name: &str) -> bool {
    if !file_name.ends_with(".md") || file_name.contains('/') || file_name.contains('\\') {
        return false;
    }

    let stem = file_name.trim_end_matches(".md");
    stem.split('-').any(|part| part == "BRIEF")
}

fn collect_variants(name: &str, path: &std::path::Path) -> Vec<FdeVariant> {
    let mut variants = Vec::new();
    if let Ok(sub_entries) = std::fs::read_dir(path) {
        for sub in sub_entries.flatten() {
            let sub_name = sub.file_name().to_string_lossy().to_string();
            if is_fde_variant_name(&sub_name) && entry_is_real_dir(&sub) {
                let has_index = is_real_file(&sub.path().join("index.html"));
                variants.push(FdeVariant {
                    preview_url: preview_url(name, &sub_name, has_index),
                    id: sub_name,
                    has_index,
                });
            }
        }
    }
    variants.sort_by(|a, b| a.id.cmp(&b.id));
    variants
}

fn collect_briefs(path: &std::path::Path) -> Vec<String> {
    let mut briefs = Vec::new();
    if let Ok(files) = std::fs::read_dir(path) {
        for f in files.flatten() {
            let fname = f.file_name().to_string_lossy().to_string();
            if is_fde_brief_file_name(&fname) && entry_is_real_file(&f) {
                briefs.push(fname);
            }
        }
    }
    briefs.sort();
    briefs
}

fn collect_export_files(path: &std::path::Path) -> Vec<String> {
    let mut files = Vec::new();
    let Ok(entries) = std::fs::read_dir(path) else {
        return files;
    };

    for entry in entries.flatten() {
        let child = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if entry_is_real_file(&entry) && (name.ends_with(".md") || name.ends_with(".json")) {
            files.push(name);
        } else if entry_is_real_dir(&entry) && is_fde_variant_name(&name) {
            let index = child.join("index.html");
            if is_real_file(&index) {
                files.push(format!("{}/index.html", name));
            }
        }
    }
    files.sort();
    files
}

fn preview_url(name: &str, variant: &str, has_index: bool) -> Option<String> {
    has_index.then(|| {
        format!(
            "/.gido/prototypes/{}/{}/index.html",
            urlencoding::encode(name),
            urlencoding::encode(variant)
        )
    })
}

#[cfg(test)]
mod tests {
    use super::{
        collect_briefs, collect_export_files, collect_variants, existing_fde_prototype_path,
        fde_prototype_path, fde_variant_path, is_fde_brief_file_name, is_fde_prototype_name,
        is_fde_variant_name, preview_url, writable_fde_brief_path,
    };
    use axum::http::StatusCode;

    #[test]
    fn accepts_root_and_generated_brief_names() {
        assert!(is_fde_brief_file_name("BRIEF.md"));
        assert!(is_fde_brief_file_name("BRIEF-A.md"));
        assert!(is_fde_brief_file_name("2026-03-07-BRIEF.md"));
        assert!(is_fde_brief_file_name("2026-03-07-BRIEF-A.md"));
    }

    #[test]
    fn rejects_non_brief_or_path_like_names() {
        assert!(!is_fde_brief_file_name("OPERATING-IDEAS.md"));
        assert!(!is_fde_brief_file_name("2026-03-BRIEFING.md"));
        assert!(!is_fde_brief_file_name("BRIEF.txt"));
        assert!(!is_fde_brief_file_name("../BRIEF.md"));
        assert!(!is_fde_brief_file_name("nested/BRIEF.md"));
    }

    #[test]
    fn rejects_unsafe_prototype_names() {
        assert!(is_fde_prototype_name("sales-dashboard"));
        assert!(is_fde_prototype_name("시니어 일자리 플랫폼"));

        for unsafe_name in [
            "",
            "_vendor",
            ".hidden",
            "../outside",
            "nested/name",
            r"nested\name",
        ] {
            assert!(!is_fde_prototype_name(unsafe_name));
        }
    }

    #[test]
    fn prototype_path_rejects_traversal_names() {
        let base = std::path::Path::new("/tmp/prototypes");

        assert_eq!(
            fde_prototype_path(base, "../outside").expect_err("invalid prototype name"),
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            fde_prototype_path(base, r"nested\name").expect_err("invalid prototype name"),
            StatusCode::BAD_REQUEST
        );
    }

    #[test]
    fn variant_path_rejects_unsafe_variant_names() {
        let base = std::path::Path::new("/tmp/prototypes");

        assert!(is_fde_variant_name("variant-a"));
        for unsafe_variant in ["variant-../x", "variant-a/b", r"variant-a\b", "draft-a"] {
            assert!(!is_fde_variant_name(unsafe_variant));
            assert_eq!(
                fde_variant_path(base, "prototype", unsafe_variant)
                    .expect_err("invalid variant name"),
                StatusCode::BAD_REQUEST
            );
        }
    }

    #[test]
    fn builds_encoded_preview_urls_only_for_ready_variants() {
        assert_eq!(
            preview_url("시니어 일자리 플랫폼", "variant-a", true).as_deref(),
            Some("/.gido/prototypes/%EC%8B%9C%EB%8B%88%EC%96%B4%20%EC%9D%BC%EC%9E%90%EB%A6%AC%20%ED%94%8C%EB%9E%AB%ED%8F%BC/variant-a/index.html")
        );
        assert!(preview_url("sample", "variant-a", false).is_none());
    }

    #[cfg(unix)]
    #[test]
    fn collect_briefs_and_export_files_ignore_symlinked_files() {
        let dir = tempfile::tempdir().expect("temp dir");
        let outside = tempfile::NamedTempFile::new().expect("outside file");
        std::os::unix::fs::symlink(outside.path(), dir.path().join("BRIEF.md"))
            .expect("brief symlink");

        assert!(collect_briefs(dir.path()).is_empty());
        assert!(collect_export_files(dir.path()).is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn collect_variants_and_export_files_ignore_symlinked_dirs() {
        let dir = tempfile::tempdir().expect("temp dir");
        let outside = tempfile::tempdir().expect("outside dir");
        std::fs::write(outside.path().join("index.html"), "<h1>outside</h1>")
            .expect("outside index");
        std::os::unix::fs::symlink(outside.path(), dir.path().join("variant-a"))
            .expect("variant symlink");

        assert!(collect_variants("proto", dir.path()).is_empty());
        assert!(collect_export_files(dir.path()).is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn existing_prototype_path_rejects_symlinked_prototype_dirs() {
        let dir = tempfile::tempdir().expect("temp dir");
        let outside = tempfile::tempdir().expect("outside dir");
        std::os::unix::fs::symlink(outside.path(), dir.path().join("proto"))
            .expect("prototype symlink");

        assert_eq!(
            existing_fde_prototype_path(dir.path(), "proto").expect_err("symlink rejected"),
            StatusCode::NOT_FOUND
        );
    }

    #[cfg(unix)]
    #[test]
    fn writable_brief_path_rejects_symlinked_existing_files() {
        let dir = tempfile::tempdir().expect("temp dir");
        let outside = tempfile::NamedTempFile::new().expect("outside file");
        std::os::unix::fs::symlink(outside.path(), dir.path().join("BRIEF.md"))
            .expect("brief symlink");

        assert_eq!(
            writable_fde_brief_path(dir.path(), "BRIEF.md").expect_err("symlink rejected"),
            StatusCode::FORBIDDEN
        );
    }
}
