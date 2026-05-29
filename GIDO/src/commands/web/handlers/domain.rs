//! Domain Web API 핸들러
//!
//! REST API for domain management

use axum::{extract::Path, http::StatusCode, Json};
use serde::{Deserialize, Serialize};

use crate::commands::domain::{
    graph::{detect_cycles, topological_sort},
    helpers::{
        create_domain_dir, create_domain_metadata, load_registry, remove_domain_dir, save_registry,
        validate_id,
    },
    types::{DependencyType, Domain},
};

/// API 응답 타입
#[derive(Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<String>,
}

impl<T> ApiResponse<T> {
    pub fn ok(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
        }
    }

    pub fn err(message: &str) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(message.to_string()),
        }
    }
}

/// 도메인 목록 응답
#[derive(Serialize)]
pub struct DomainListResponse {
    pub domains: Vec<DomainSummary>,
    pub total: usize,
}

/// 도메인 요약
#[derive(Serialize)]
pub struct DomainSummary {
    pub id: String,
    pub description: String,
    pub specs_count: usize,
    pub deps_count: usize,
    pub tags: Vec<String>,
    pub updated_at: String,
}

impl From<&Domain> for DomainSummary {
    fn from(d: &Domain) -> Self {
        Self {
            id: d.id.clone(),
            description: d.description.clone(),
            specs_count: d.specs.len(),
            deps_count: d.dependencies.len(),
            tags: d.tags.clone(),
            updated_at: d.updated_at.clone(),
        }
    }
}

/// 도메인 생성 요청
#[derive(Deserialize)]
pub struct CreateDomainRequest {
    pub id: String,
    pub description: String,
    #[serde(default)]
    pub tags: Vec<String>,
}

/// 도메인 수정 요청
#[derive(Deserialize)]
pub struct UpdateDomainRequest {
    pub description: Option<String>,
    pub tags: Option<Vec<String>>,
}

/// 스펙 연결 요청
#[derive(Deserialize)]
pub struct LinkSpecsRequest {
    pub specs: Vec<String>,
}

/// 의존성 추가 요청
#[derive(Deserialize)]
pub struct AddDependencyRequest {
    pub target: String,
    #[serde(default = "default_dep_type")]
    pub dep_type: String,
    pub description: Option<String>,
}

fn default_dep_type() -> String {
    "uses".to_string()
}

/// 그래프 응답
#[derive(Serialize)]
pub struct GraphResponse {
    pub format: String,
    pub content: String,
    pub has_cycles: bool,
    pub cycles: Vec<Vec<String>>,
    pub build_order: Vec<String>,
}

/// GET /api/domains - 도메인 목록
pub async fn domains_list_handler() -> Result<Json<ApiResponse<DomainListResponse>>, StatusCode> {
    match load_registry() {
        Ok(registry) => {
            let domains: Vec<DomainSummary> = registry
                .list()
                .iter()
                .map(|d| DomainSummary::from(*d))
                .collect();
            let total = domains.len();

            Ok(Json(ApiResponse::ok(DomainListResponse { domains, total })))
        }
        Err(e) => Ok(Json(ApiResponse::err(&e))),
    }
}

/// POST /api/domains - 도메인 생성
pub async fn create_domain_handler(
    Json(req): Json<CreateDomainRequest>,
) -> Result<Json<ApiResponse<Domain>>, StatusCode> {
    // ID 검증
    if let Err(e) = validate_id(&req.id) {
        return Ok(Json(ApiResponse::err(&e)));
    }

    // 레지스트리 로드
    let mut registry = match load_registry() {
        Ok(r) => r,
        Err(e) => return Ok(Json(ApiResponse::err(&e))),
    };

    // 중복 확인
    if registry.contains(&req.id) {
        return Ok(Json(ApiResponse::err(&format!(
            "도메인이 이미 존재합니다: {}",
            req.id
        ))));
    }

    // 도메인 생성
    let mut domain = Domain::new(&req.id, &req.description);
    domain.tags = req.tags;

    // 디렉토리 생성
    if let Err(e) = create_domain_dir(&req.id) {
        return Ok(Json(ApiResponse::err(&e)));
    }

    // 메타데이터 생성
    if let Err(e) = create_domain_metadata(&domain) {
        return Ok(Json(ApiResponse::err(&e)));
    }

    // 레지스트리에 추가
    registry.add(domain.clone());
    if let Err(e) = save_registry(&registry) {
        return Ok(Json(ApiResponse::err(&e)));
    }

    Ok(Json(ApiResponse::ok(domain)))
}

/// GET /api/domains/{id} - 도메인 상세
pub async fn domain_detail_handler(
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<Domain>>, StatusCode> {
    let registry = match load_registry() {
        Ok(r) => r,
        Err(e) => return Ok(Json(ApiResponse::err(&e))),
    };

    match registry.get(&id) {
        Some(domain) => Ok(Json(ApiResponse::ok(domain.clone()))),
        None => Ok(Json(ApiResponse::err(&format!(
            "도메인을 찾을 수 없습니다: {}",
            id
        )))),
    }
}

/// PUT /api/domains/{id} - 도메인 수정
pub async fn update_domain_handler(
    Path(id): Path<String>,
    Json(req): Json<UpdateDomainRequest>,
) -> Result<Json<ApiResponse<Domain>>, StatusCode> {
    let mut registry = match load_registry() {
        Ok(r) => r,
        Err(e) => return Ok(Json(ApiResponse::err(&e))),
    };

    let domain = match registry.get_mut(&id) {
        Some(d) => d,
        None => {
            return Ok(Json(ApiResponse::err(&format!(
                "도메인을 찾을 수 없습니다: {}",
                id
            ))));
        }
    };

    // 업데이트
    if let Some(desc) = req.description {
        domain.description = desc;
    }
    if let Some(tags) = req.tags {
        domain.tags = tags;
    }
    domain.updated_at = chrono::Utc::now().to_rfc3339();

    let domain_clone = domain.clone();

    // 메타데이터 업데이트
    if let Err(e) = create_domain_metadata(&domain_clone) {
        return Ok(Json(ApiResponse::err(&e)));
    }

    // 저장
    if let Err(e) = save_registry(&registry) {
        return Ok(Json(ApiResponse::err(&e)));
    }

    Ok(Json(ApiResponse::ok(domain_clone)))
}

/// DELETE /api/domains/{id} - 도메인 삭제
pub async fn delete_domain_handler(
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<()>>, StatusCode> {
    let mut registry = match load_registry() {
        Ok(r) => r,
        Err(e) => return Ok(Json(ApiResponse::err(&e))),
    };

    if !registry.contains(&id) {
        return Ok(Json(ApiResponse::err(&format!(
            "도메인을 찾을 수 없습니다: {}",
            id
        ))));
    }

    // 디렉토리 삭제
    if let Err(e) = remove_domain_dir(&id) {
        return Ok(Json(ApiResponse::err(&e)));
    }

    // 레지스트리에서 제거
    registry.remove(&id);
    if let Err(e) = save_registry(&registry) {
        return Ok(Json(ApiResponse::err(&e)));
    }

    Ok(Json(ApiResponse::ok(())))
}

/// GET /api/domains/graph - 의존성 그래프
pub async fn domains_graph_handler() -> Result<Json<ApiResponse<GraphResponse>>, StatusCode> {
    let registry = match load_registry() {
        Ok(r) => r,
        Err(e) => return Ok(Json(ApiResponse::err(&e))),
    };

    if registry.is_empty() {
        return Ok(Json(ApiResponse::ok(GraphResponse {
            format: "mermaid".to_string(),
            content: "graph TD\n    empty[No domains]".to_string(),
            has_cycles: false,
            cycles: vec![],
            build_order: vec![],
        })));
    }

    // Mermaid 그래프 생성
    let mut lines = vec!["graph TD".to_string()];

    for domain in registry.list() {
        let spec_count = domain.specs.len();
        let label = if spec_count > 0 {
            format!("{}[{}<br/>specs: {}]", domain.id, domain.id, spec_count)
        } else {
            format!("{}[{}]", domain.id, domain.id)
        };
        lines.push(format!("    {}", label));
    }

    lines.push(String::new());

    for domain in registry.list() {
        for dep in &domain.dependencies {
            let arrow = match dep.dependency_type {
                DependencyType::Uses => "-->",
                DependencyType::Extends => "-.->",
                DependencyType::Implements => "==>",
            };
            lines.push(format!("    {}{}{}", domain.id, arrow, dep.target));
        }
    }

    let content = lines.join("\n");

    // 사이클 감지
    let cycle_result = detect_cycles(&registry).unwrap_or_default();

    // 빌드 순서
    let build_order = topological_sort(&registry).unwrap_or_default();

    Ok(Json(ApiResponse::ok(GraphResponse {
        format: "mermaid".to_string(),
        content,
        has_cycles: cycle_result.has_cycle,
        cycles: cycle_result.cycles,
        build_order,
    })))
}

/// POST /api/domains/{id}/link - 스펙 연결
pub async fn link_specs_handler(
    Path(id): Path<String>,
    Json(req): Json<LinkSpecsRequest>,
) -> Result<Json<ApiResponse<Domain>>, StatusCode> {
    let mut registry = match load_registry() {
        Ok(r) => r,
        Err(e) => return Ok(Json(ApiResponse::err(&e))),
    };

    let domain = match registry.get_mut(&id) {
        Some(d) => d,
        None => {
            return Ok(Json(ApiResponse::err(&format!(
                "도메인을 찾을 수 없습니다: {}",
                id
            ))));
        }
    };

    for spec_id in &req.specs {
        domain.link_spec(spec_id);
    }

    let domain_clone = domain.clone();

    // 메타데이터 업데이트
    if let Err(e) = create_domain_metadata(&domain_clone) {
        return Ok(Json(ApiResponse::err(&e)));
    }

    // 저장
    if let Err(e) = save_registry(&registry) {
        return Ok(Json(ApiResponse::err(&e)));
    }

    Ok(Json(ApiResponse::ok(domain_clone)))
}

/// POST /api/domains/{id}/unlink - 스펙 연결 해제
pub async fn unlink_specs_handler(
    Path(id): Path<String>,
    Json(req): Json<LinkSpecsRequest>,
) -> Result<Json<ApiResponse<Domain>>, StatusCode> {
    let mut registry = match load_registry() {
        Ok(r) => r,
        Err(e) => return Ok(Json(ApiResponse::err(&e))),
    };

    let domain = match registry.get_mut(&id) {
        Some(d) => d,
        None => {
            return Ok(Json(ApiResponse::err(&format!(
                "도메인을 찾을 수 없습니다: {}",
                id
            ))));
        }
    };

    for spec_id in &req.specs {
        domain.unlink_spec(spec_id);
    }

    let domain_clone = domain.clone();

    // 메타데이터 업데이트
    if let Err(e) = create_domain_metadata(&domain_clone) {
        return Ok(Json(ApiResponse::err(&e)));
    }

    // 저장
    if let Err(e) = save_registry(&registry) {
        return Ok(Json(ApiResponse::err(&e)));
    }

    Ok(Json(ApiResponse::ok(domain_clone)))
}

/// 사이클 감지 결과 기본값
impl Default for crate::commands::domain::types::CycleResult {
    fn default() -> Self {
        Self {
            has_cycle: false,
            cycles: vec![],
        }
    }
}
