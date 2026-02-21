//! Service Status Handler
//!
//! Service Layer 건강 상태 확인 API

use axum::{extract::Extension, http::StatusCode, response::Json};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;

use super::super::cache::ApiCache;

/// 서비스 상태
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceStatus {
    pub status: String,    // "healthy", "degraded", "down"
    pub status_kr: String, // 한글 상태: "정상", "저하", "중단"
    pub operations: Vec<String>,
    pub operations_kr: Vec<String>, // 한글 오퍼레이션명
    pub latency_ms: u64,
}

/// 전체 응답
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceStatusResponse {
    pub services: HashMap<String, ServiceStatus>,
    pub services_kr: HashMap<String, String>, // 서비스명 한글
    pub total_operations: usize,
    pub healthy_services: usize,
    pub average_latency_ms: f64,
    pub version: String,
    pub status: String,    // 전체 상태
    pub status_kr: String, // 전체 상태 한글
    pub stub_only: bool,
    pub note: String,
}

/// Service Status 핸들러 with caching
pub async fn get_service_status(
    Extension(cache): Extension<Arc<ApiCache>>,
) -> Result<Json<ServiceStatusResponse>, StatusCode> {
    // Try cache first
    let cache_key = "service_status";
    if let Some(cached) = cache.service_status.get(cache_key).await {
        if let Ok(response) = serde_json::from_str::<ServiceStatusResponse>(&cached) {
            return Ok(Json(response));
        }
        // If cache is corrupted, fall through to generate fresh data
    }

    // Generate fresh data
    let response = generate_service_status().await;

    // Cache the response as JSON string with 60 second TTL
    if let Ok(json_str) = serde_json::to_string(&response) {
        // Cache for 60 seconds to reduce load
        use std::time::Duration;
        cache
            .service_status
            .set(
                cache_key.to_string(),
                json_str,
                Some(Duration::from_secs(60)),
            )
            .await;
    }

    Ok(Json(response))
}

/// Generate service status data
async fn generate_service_status() -> ServiceStatusResponse {
    let mut services = HashMap::new();
    let mut services_kr = HashMap::new();

    let spec_operations = ["create", "validate", "list", "status", "parse"];
    let spec_operations_kr = ["생성", "검증", "목록", "상태", "파싱"];
    services.insert(
        "SpecService".to_string(),
        ServiceStatus {
            status: "stub".to_string(),
            status_kr: "스텁".to_string(),
            operations: spec_operations.iter().map(|s| s.to_string()).collect(),
            operations_kr: spec_operations_kr.iter().map(|s| s.to_string()).collect(),
            latency_ms: 0,
        },
    );
    services_kr.insert("SpecService".to_string(), "스펙 서비스".to_string());

    let code_operations = [
        "create", "analyze", "review", "fix", "quality", "status", "list",
    ];
    let code_operations_kr = ["생성", "분석", "리뷰", "수정", "품질", "상태", "목록"];
    services.insert(
        "CodeService".to_string(),
        ServiceStatus {
            status: "stub".to_string(),
            status_kr: "스텁".to_string(),
            operations: code_operations.iter().map(|s| s.to_string()).collect(),
            operations_kr: code_operations_kr.iter().map(|s| s.to_string()).collect(),
            latency_ms: 0,
        },
    );
    services_kr.insert("CodeService".to_string(), "코드 서비스".to_string());

    let check_operations = ["compliance", "quality", "security", "spec", "all"];
    let check_operations_kr = [
        "준수 검사",
        "품질 검사",
        "보안 검사",
        "스펙 검사",
        "전체 검사",
    ];
    services.insert(
        "CheckService".to_string(),
        ServiceStatus {
            status: "stub".to_string(),
            status_kr: "스텁".to_string(),
            operations: check_operations.iter().map(|s| s.to_string()).collect(),
            operations_kr: check_operations_kr.iter().map(|s| s.to_string()).collect(),
            latency_ms: 0,
        },
    );
    services_kr.insert("CheckService".to_string(), "검사 서비스".to_string());

    let analyze_operations = ["gap", "impact", "sync", "diff", "mapping", "reverse"];
    let analyze_operations_kr = [
        "갭 분석",
        "영향 분석",
        "동기화",
        "차이 비교",
        "매핑",
        "역공학",
    ];
    services.insert(
        "AnalyzeService".to_string(),
        ServiceStatus {
            status: "stub".to_string(),
            status_kr: "스텁".to_string(),
            operations: analyze_operations.iter().map(|s| s.to_string()).collect(),
            operations_kr: analyze_operations_kr
                .iter()
                .map(|s| s.to_string())
                .collect(),
            latency_ms: 0,
        },
    );
    services_kr.insert("AnalyzeService".to_string(), "분석 서비스".to_string());

    let total_operations: usize = services.values().map(|s| s.operations.len()).sum();

    ServiceStatusResponse {
        services,
        services_kr,
        total_operations,
        healthy_services: 0,
        average_latency_ms: 0.0,
        version: env!("CARGO_PKG_VERSION").to_string(),
        status: "stub".to_string(),
        status_kr: "스텁(비핵심)".to_string(),
        stub_only: true,
        note: "Service Layer health endpoint is non-core and returns stub metadata only"
            .to_string(),
    }
}
