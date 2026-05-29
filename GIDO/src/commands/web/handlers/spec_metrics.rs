//! 스펙 메트릭 API 핸들러
//!
//! fulfills: G-SFR-SPEC-001

use axum::{extract::Extension, http::StatusCode, response::Json};
use serde::Serialize;
use std::sync::Arc;

use super::super::cache::ApiCache;
use super::super::helpers::*;

#[derive(Debug, Clone, Serialize, Default)]
pub struct TierDistribution {
    pub mvp: u32,
    pub core: u32,
    pub product: u32,
    pub rfp: u32,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct SpecMetricsResponse {
    pub total: u32,
    pub approved: u32,
    pub in_review: u32,
    pub draft: u32,
    pub closed: u32,
    pub compliance_rate: f64,
    pub quality_score: f64,
    pub tier_distribution: TierDistribution,
}

pub async fn spec_metrics_handler(
    Extension(cache): Extension<Arc<ApiCache>>,
) -> Result<Json<SpecMetricsResponse>, StatusCode> {
    let response = collect_spec_metrics(cache).await;
    Ok(Json(response))
}

async fn collect_spec_metrics(cache: Arc<ApiCache>) -> SpecMetricsResponse {
    let specs = load_specs();
    let total = specs.len() as u32;
    if total == 0 {
        return SpecMetricsResponse {
            total: 0,
            approved: 0,
            in_review: 0,
            draft: 0,
            closed: 0,
            compliance_rate: 0.0,
            quality_score: 0.0,
            tier_distribution: TierDistribution {
                mvp: 0,
                core: 0,
                product: 0,
                rfp: 0,
            },
        };
    }

    let approved = specs
        .iter()
        .filter(|s| s.status == "approved" || s.status == "implemented")
        .count() as u32;
    let in_review = specs.iter().filter(|s| s.status == "review").count() as u32;
    let draft = specs.iter().filter(|s| s.status == "draft").count() as u32;
    let closed = specs.iter().filter(|s| s.status == "closed").count() as u32;

    let compliance_rate = cache
        .compliance
        .get("project")
        .await
        .and_then(|s| serde_json::from_str::<super::super::helpers::ProjectCompliance>(&s).ok())
        .map(|pc| pc.rate)
        .unwrap_or(0.0);

    let (implemented, missing) = count_sync_status(&specs);
    let sync_total = implemented + missing;
    let quality_score = if sync_total > 0 {
        (implemented as f64 / sync_total as f64) * 100.0
    } else {
        0.0
    };

    let mut tiers = TierDistribution {
        mvp: 0,
        core: 0,
        product: 0,
        rfp: 0,
    };
    for spec in &specs {
        match spec.tier.as_str() {
            "mvp" => tiers.mvp += 1,
            "core" => tiers.core += 1,
            "product" => tiers.product += 1,
            "rfp" => tiers.rfp += 1,
            _ => {}
        }
    }

    SpecMetricsResponse {
        total,
        approved,
        in_review,
        draft,
        closed,
        compliance_rate: round1(compliance_rate),
        quality_score: round1(quality_score),
        tier_distribution: tiers,
    }
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_spec_metrics_default() {
        let response = SpecMetricsResponse {
            total: 0,
            approved: 0,
            in_review: 0,
            draft: 0,
            closed: 0,
            compliance_rate: 0.0,
            quality_score: 0.0,
            tier_distribution: TierDistribution {
                mvp: 0,
                core: 0,
                product: 0,
                rfp: 0,
            },
        };
        let json = serde_json::to_string(&response).unwrap();
        assert!(json.contains("total"));
        assert!(json.contains("tier_distribution"));
    }

    #[test]
    fn test_tier_distribution_serializes() {
        let td = TierDistribution {
            mvp: 5,
            core: 3,
            product: 2,
            rfp: 1,
        };
        let json = serde_json::to_string(&td).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed["mvp"], 5);
        assert_eq!(parsed["rfp"], 1);
    }

    #[test]
    fn test_round1() {
        assert_eq!(round1(97.45), 97.5);
        assert_eq!(round1(0.0), 0.0);
    }
}
