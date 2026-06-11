//! 품질 대시보드 API 핸들러
//!
//! fulfills: G-SFR-QA-001, G-SFR-QA-002

use axum::{extract::Extension, http::StatusCode, response::Json};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::Duration;

use super::super::cache::ApiCache;
use super::super::helpers::{calculate_project_compliance, load_specs};

const QUALITY_DASHBOARD_CACHE_KEY: &str = "dashboard";
const QUALITY_CATEGORY_CACHE_KEY: &str = "by_category";
const QUALITY_CACHE_TTL: Duration = Duration::from_secs(60 * 60);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QualityDashboardResponse {
    pub quality_score: f64,
    pub on_time_delivery: f64,
    pub satisfaction: f64,
    pub efficiency: f64,
    pub defect_rate: f64,
    pub total_requirements: u32,
    pub covered_requirements: u32,
    pub pass_rate: f64,
    pub compliance_rate: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QualityCategoryScore {
    pub name: String,
    pub score: f64,
    pub violation_count: u32,
    pub spec_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QualityByCategoryResponse {
    pub categories: Vec<QualityCategoryScore>,
}

// ── Handlers ──

pub async fn quality_dashboard_handler(
    Extension(cache): Extension<Arc<ApiCache>>,
) -> Result<Json<QualityDashboardResponse>, StatusCode> {
    let response = cached_quality_dashboard(cache).await;
    Ok(Json(response))
}

pub async fn quality_by_category_handler(
    Extension(cache): Extension<Arc<ApiCache>>,
) -> Result<Json<QualityByCategoryResponse>, StatusCode> {
    let response = cached_quality_by_category(cache).await;
    Ok(Json(response))
}

pub async fn quality_sync_handler(
    Extension(cache): Extension<Arc<ApiCache>>,
) -> Result<Json<QualityDashboardResponse>, StatusCode> {
    let dashboard = compute_quality_dashboard();
    let by_category = compute_quality_by_category();
    store_quality_dashboard(&cache, &dashboard).await;
    store_quality_by_category(&cache, &by_category).await;
    Ok(Json(dashboard))
}

async fn cached_quality_dashboard(cache: Arc<ApiCache>) -> QualityDashboardResponse {
    if let Some(cached) = cache
        .quality_analysis
        .get(QUALITY_DASHBOARD_CACHE_KEY)
        .await
    {
        if let Ok(response) = serde_json::from_str::<QualityDashboardResponse>(&cached) {
            return response;
        }
    }

    let response = compute_quality_dashboard();
    store_quality_dashboard(&cache, &response).await;
    response
}

async fn cached_quality_by_category(cache: Arc<ApiCache>) -> QualityByCategoryResponse {
    if let Some(cached) = cache.quality_analysis.get(QUALITY_CATEGORY_CACHE_KEY).await {
        if let Ok(response) = serde_json::from_str::<QualityByCategoryResponse>(&cached) {
            return response;
        }
    }

    let response = compute_quality_by_category();
    store_quality_by_category(&cache, &response).await;
    response
}

async fn store_quality_dashboard(cache: &ApiCache, response: &QualityDashboardResponse) {
    if let Ok(serialized) = serde_json::to_string(response) {
        cache
            .quality_analysis
            .set(
                QUALITY_DASHBOARD_CACHE_KEY.to_string(),
                serialized,
                Some(QUALITY_CACHE_TTL),
            )
            .await;
    }
}

async fn store_quality_by_category(cache: &ApiCache, response: &QualityByCategoryResponse) {
    if let Ok(serialized) = serde_json::to_string(response) {
        cache
            .quality_analysis
            .set(
                QUALITY_CATEGORY_CACHE_KEY.to_string(),
                serialized,
                Some(QUALITY_CACHE_TTL),
            )
            .await;
    }
}

// ── Computation ──

fn compute_quality_dashboard() -> QualityDashboardResponse {
    let specs = load_specs();
    let compliance = calculate_project_compliance();

    let mut total_reqs = 0u32;
    let mut total_quality = 0.0f64;
    for spec in &specs {
        total_reqs += spec.requirements.total;
        total_quality += spec.quality_score;
    }

    let avg_quality = if !specs.is_empty() {
        round1(total_quality / specs.len() as f64)
    } else {
        0.0
    };

    let covered = (total_reqs as f64 * avg_quality / 100.0) as u32;
    let pass_rate = if total_reqs > 0 {
        round1((covered as f64 / total_reqs as f64) * 100.0)
    } else {
        0.0
    };
    let defect_rate = if total_reqs > 0 {
        round1((compliance.violations as f64 / total_reqs as f64) * 100.0)
    } else {
        0.0
    };

    QualityDashboardResponse {
        quality_score: avg_quality,
        on_time_delivery: 0.0,
        satisfaction: 0.0,
        efficiency: 0.0,
        defect_rate,
        total_requirements: total_reqs,
        covered_requirements: covered,
        pass_rate,
        compliance_rate: round1(compliance.rate),
    }
}

fn compute_quality_by_category() -> QualityByCategoryResponse {
    let specs = load_specs();
    let compliance = calculate_project_compliance();

    let categories = vec![
        QualityCategoryScore {
            name: "Functional".to_string(),
            score: avg_quality_for_tier(&specs, "mvp"),
            violation_count: 0,
            spec_count: count_specs_with_tier(&specs, "mvp"),
        },
        QualityCategoryScore {
            name: "Security".to_string(),
            score: avg_quality_for_tier(&specs, "core"),
            violation_count: 0,
            spec_count: count_specs_with_tier(&specs, "core"),
        },
        QualityCategoryScore {
            name: "Performance".to_string(),
            score: avg_quality_for_tier(&specs, "product"),
            violation_count: 0,
            spec_count: count_specs_with_tier(&specs, "product"),
        },
        QualityCategoryScore {
            name: "Compliance".to_string(),
            score: round1(compliance.rate),
            violation_count: compliance.violations,
            spec_count: count_specs_with_tier(&specs, "rfp"),
        },
    ];

    QualityByCategoryResponse { categories }
}

// ── Helpers ──

fn count_specs_with_tier(specs: &[crate::commands::web::types::SpecSummary], tier: &str) -> u32 {
    specs.iter().filter(|s| s.tier == tier).count() as u32
}

fn avg_quality_for_tier(specs: &[crate::commands::web::types::SpecSummary], tier: &str) -> f64 {
    let mut count = 0u32;
    let mut total = 0.0;
    for spec in specs.iter().filter(|spec| spec.tier == tier) {
        count += 1;
        total += spec.quality_score;
    }
    if count == 0 {
        0.0
    } else {
        round1(total / count as f64)
    }
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

// ── Tests ──

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::web::types::{RequirementCounts, SpecSummary};

    fn spec_fixture(id: &str, tier: &str, quality_score: f64) -> SpecSummary {
        SpecSummary {
            id: id.to_string(),
            title: id.to_string(),
            title_en: None,
            tier: tier.to_string(),
            status: "approved".to_string(),
            priority: "medium".to_string(),
            created_at: "2026-01-01".to_string(),
            updated_at: "2026-01-01".to_string(),
            tags: vec![],
            requirements: RequirementCounts {
                total: 1,
                mvp: 1,
                core: 0,
                product: 0,
                rfp: 0,
            },
            quality_score,
        }
    }

    #[test]
    fn test_quality_dashboard_serializes() {
        let r = QualityDashboardResponse {
            quality_score: 92.0,
            on_time_delivery: 0.0,
            satisfaction: 0.0,
            efficiency: 0.0,
            defect_rate: 0.0,
            total_requirements: 248,
            covered_requirements: 214,
            pass_rate: 86.3,
            compliance_rate: 97.0,
        };
        let json = serde_json::to_string(&r).unwrap();
        assert!(json.contains("quality_score"));
        assert!(json.contains("total_requirements"));
        assert!(json.contains("compliance_rate"));
    }

    #[test]
    fn test_quality_by_category_serializes() {
        let r = QualityByCategoryResponse {
            categories: vec![QualityCategoryScore {
                name: "Functional".to_string(),
                score: 94.0,
                violation_count: 2,
                spec_count: 15,
            }],
        };
        let json = serde_json::to_string(&r).unwrap();
        assert!(json.contains("categories"));
        assert!(json.contains("violation_count"));
    }

    #[test]
    fn test_quality_dashboard_fields() {
        let r = compute_quality_dashboard();
        assert!(r.quality_score >= 0.0);
        assert_eq!(r.on_time_delivery, 0.0);
        assert_eq!(r.satisfaction, 0.0);
        assert_eq!(r.efficiency, 0.0);
        assert!(r.compliance_rate >= 0.0);
        assert!(r.compliance_rate <= 100.0);
    }

    #[test]
    fn test_avg_quality_for_tier_is_data_derived() {
        let specs = vec![
            spec_fixture("mvp-a", "mvp", 70.0),
            spec_fixture("mvp-b", "mvp", 85.0),
            spec_fixture("core-a", "core", 91.0),
        ];

        assert_eq!(avg_quality_for_tier(&specs, "mvp"), 77.5);
        assert_eq!(avg_quality_for_tier(&specs, "core"), 91.0);
        assert_eq!(avg_quality_for_tier(&specs, "product"), 0.0);
    }

    #[test]
    fn test_quality_by_category_has_four() {
        let r = compute_quality_by_category();
        assert_eq!(r.categories.len(), 4);
        assert_eq!(r.categories[0].name, "Functional");
        assert_eq!(r.categories[3].name, "Compliance");
        assert!(r.categories[3].score <= 100.0);
    }
}
