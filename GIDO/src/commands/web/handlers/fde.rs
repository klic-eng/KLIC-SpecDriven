//! FDE (Forward Deployed Engineer) Prototypes Handler
//!
//! .gido/prototypes/ 디렉토리의 프로토타입 CRUD API

use axum::{extract::Path, http::StatusCode, response::Json};
use serde::{Deserialize, Serialize};

use crate::gido_paths;

/// 단일 variant 정보
#[derive(Debug, Serialize)]
pub struct FdeVariant {
    pub id: String,
    pub has_index: bool,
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

/// 프로토타입 목록 조회
pub async fn fde_list_handler() -> Result<Json<FdeListResponse>, StatusCode> {
    let proto_dir = gido_paths::prototypes_dir();

    if !proto_dir.is_dir() {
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
        if !path.is_dir() {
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
                if sub_name.starts_with("variant-") && sub.path().is_dir() {
                    let has_index = sub.path().join("index.html").exists();
                    variants.push(FdeVariant {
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
                if fname.starts_with("BRIEF") && fname.ends_with(".md") {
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

/// BRIEF 파일 내용 조회
pub async fn fde_brief_handler(
    Path((name, brief)): Path<(String, String)>,
) -> Result<Json<FdeBriefResponse>, StatusCode> {
    let proto_dir = gido_paths::prototypes_dir();
    let brief_path = proto_dir.join(&name).join(&brief);

    if !brief_path.exists() {
        return Err(StatusCode::NOT_FOUND);
    }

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
    if name.is_empty() || name.starts_with('_') || name.starts_with('.') || name.contains('/') {
        return Err(StatusCode::BAD_REQUEST);
    }

    let proto_dir = gido_paths::prototypes_dir();
    let target = proto_dir.join(&name);

    if target.exists() {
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
pub async fn fde_delete_handler(Path(name): Path<String>) -> Result<Json<FdeMessageResponse>, StatusCode> {
    let proto_dir = gido_paths::prototypes_dir();
    let target = proto_dir.join(&name);

    if !target.is_dir() {
        return Err(StatusCode::NOT_FOUND);
    }

    // 안전 검사: prototypes 디렉토리 하위인지 확인
    if let (Ok(canonical), Ok(parent_canonical)) = (target.canonicalize(), proto_dir.canonicalize())
    {
        if !canonical.starts_with(&parent_canonical) || canonical == parent_canonical {
            return Err(StatusCode::FORBIDDEN);
        }
    } else {
        return Err(StatusCode::INTERNAL_SERVER_ERROR);
    }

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
    if new_name.is_empty()
        || new_name.starts_with('_')
        || new_name.starts_with('.')
        || new_name.contains('/')
    {
        return Err(StatusCode::BAD_REQUEST);
    }

    let proto_dir = gido_paths::prototypes_dir();
    let source = proto_dir.join(&name);
    let dest = proto_dir.join(&new_name);

    if !source.is_dir() {
        return Err(StatusCode::NOT_FOUND);
    }
    if dest.exists() {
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
    if !brief.starts_with("BRIEF") || !brief.ends_with(".md") {
        return Err(StatusCode::BAD_REQUEST);
    }

    let proto_dir = gido_paths::prototypes_dir();
    let target_dir = proto_dir.join(&name);

    if !target_dir.is_dir() {
        return Err(StatusCode::NOT_FOUND);
    }

    let brief_path = target_dir.join(&brief);
    std::fs::write(&brief_path, &req.content).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(FdeMessageResponse {
        message: format!("'{}' 저장 완료", brief),
    }))
}

/// BRIEF 파일 삭제
pub async fn fde_brief_delete_handler(
    Path((name, brief)): Path<(String, String)>,
) -> Result<Json<FdeMessageResponse>, StatusCode> {
    let proto_dir = gido_paths::prototypes_dir();
    let brief_path = proto_dir.join(&name).join(&brief);

    if !brief_path.is_file() {
        return Err(StatusCode::NOT_FOUND);
    }

    std::fs::remove_file(&brief_path).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(FdeMessageResponse {
        message: format!("'{}' 삭제 완료", brief),
    }))
}

/// Variant 삭제
pub async fn fde_variant_delete_handler(
    Path((name, variant)): Path<(String, String)>,
) -> Result<Json<FdeMessageResponse>, StatusCode> {
    if !variant.starts_with("variant-") {
        return Err(StatusCode::BAD_REQUEST);
    }

    let proto_dir = gido_paths::prototypes_dir();
    let variant_path = proto_dir.join(&name).join(&variant);

    if !variant_path.is_dir() {
        return Err(StatusCode::NOT_FOUND);
    }

    std::fs::remove_dir_all(&variant_path).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(FdeMessageResponse {
        message: format!("'{}' variant 삭제 완료", variant),
    }))
}
