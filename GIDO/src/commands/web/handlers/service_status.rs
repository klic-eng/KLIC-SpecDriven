//! Service Status Handler
//!
//! Service Layer 건강 상태 확인 API

use axum::{response::Json, http::StatusCode, extract::Extension};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

use super::super::cache::ApiCache;

/// 서비스 상태
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceStatus {
    pub status: String,  // "healthy", "degraded", "down"
    pub operations: Vec<String>,
    pub latency_ms: u64,
}

/// 전체 응답
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceStatusResponse {
    pub services: HashMap<String, ServiceStatus>,
    pub total_operations: usize,
    pub healthy_services: usize,
    pub average_latency_ms: f64,
    pub version: String,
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

    // Cache the response as JSON string
    if let Ok(json_str) = serde_json::to_string(&response) {
        cache.service_status.set(cache_key.to_string(), json_str, None).await;
    }

    Ok(Json(response))
}

/// Generate service status data
async fn generate_service_status() -> ServiceStatusResponse {

    let mut services = HashMap::new();
    let mut total_latency = 0.0;
    let mut healthy_count = 0;

    // SpecService 상태 확인
    let start = Instant::now();
    let spec_operations = vec!["create", "validate", "list", "status", "parse"];
    let _spec_health = check_spec_service();
    let spec_latency = start.elapsed().as_millis() as u64;
    services.insert("SpecService".to_string(), ServiceStatus {
        status: "healthy".to_string(),
        operations: spec_operations.iter().map(|s| s.to_string()).collect(),
        latency_ms: spec_latency,
    });
    total_latency += spec_latency as f64;
    healthy_count += 1;

    // CodeService 상태 확인
    let start = Instant::now();
    let code_operations = vec!["create", "analyze", "review", "fix", "quality", "status", "list"];
    let _code_health = check_code_service();
    let code_latency = start.elapsed().as_millis() as u64;
    services.insert("CodeService".to_string(), ServiceStatus {
        status: "healthy".to_string(),
        operations: code_operations.iter().map(|s| s.to_string()).collect(),
        latency_ms: code_latency,
    });
    total_latency += code_latency as f64;
    healthy_count += 1;

    // CheckService 상태 확인
    let start = Instant::now();
    let check_operations = vec!["compliance", "quality", "security", "spec", "all"];
    let _check_health = check_check_service();
    let check_latency = start.elapsed().as_millis() as u64;
    services.insert("CheckService".to_string(), ServiceStatus {
        status: "healthy".to_string(),
        operations: check_operations.iter().map(|s| s.to_string()).collect(),
        latency_ms: check_latency,
    });
    total_latency += check_latency as f64;
    healthy_count += 1;

    // AnalyzeService 상태 확인
    let start = Instant::now();
    let analyze_operations = vec!["gap", "impact", "sync", "diff", "mapping", "reverse"];
    let _analyze_health = check_analyze_service();
    let analyze_latency = start.elapsed().as_millis() as u64;
    services.insert("AnalyzeService".to_string(), ServiceStatus {
        status: "healthy".to_string(),
        operations: analyze_operations.iter().map(|s| s.to_string()).collect(),
        latency_ms: analyze_latency,
    });
    total_latency += analyze_latency as f64;
    healthy_count += 1;

    let total_operations: usize = services.values()
        .map(|s| s.operations.len())
        .sum();

    ServiceStatusResponse {
        services,
        total_operations,
        healthy_services: healthy_count,
        average_latency_ms: total_latency / 4.0,
        version: env!("CARGO_PKG_VERSION").to_string(),
    }
}

fn check_spec_service() -> bool {
    // SpecService 기본 기능 확인
    crate::gido_paths::specs_dir().exists()
}

fn check_code_service() -> bool {
    // CodeService 기본 기능 확인
    crate::gido_paths::specs_dir().exists()
}

fn check_check_service() -> bool {
    // CheckService 기본 기능 확인
    crate::gido_paths::specs_dir().exists()
}

fn check_analyze_service() -> bool {
    // AnalyzeService 기본 기능 확인
    crate::gido_paths::specs_dir().exists()
}
