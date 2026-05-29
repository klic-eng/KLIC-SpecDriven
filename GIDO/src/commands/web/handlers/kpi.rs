//! KPI 통합 API 핸들러
//!
//! fulfills: G-SFR-KPI-001, G-SFR-KPI-002

use axum::{extract::Extension, http::StatusCode, response::Json};
use serde::Serialize;
use std::sync::Arc;

use super::super::cache::ApiCache;
use super::super::helpers::*;

#[derive(Debug, Clone, Serialize)]
pub struct KpiItem {
    pub id: String,
    pub label: String,
    pub value: f64,
    pub unit: String,
    pub delta: f64,
    pub trend: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct KpiResponse {
    pub kpis: Vec<KpiItem>,
}

pub async fn kpi_handler(
    Extension(cache): Extension<Arc<ApiCache>>,
) -> Result<Json<KpiResponse>, StatusCode> {
    let response = generate_kpi_response(cache).await;
    Ok(Json(response))
}

async fn generate_kpi_response(cache: Arc<ApiCache>) -> KpiResponse {
    let specs = load_specs();
    let total = specs.len() as f64;
    if total == 0.0 {
        return default_kpi_response();
    }

    let (implemented, missing) = count_sync_status(&specs);
    let sync_total = implemented + missing;
    let compliance = cache
        .compliance
        .get("project")
        .await
        .and_then(|s| serde_json::from_str::<super::super::helpers::ProjectCompliance>(&s).ok())
        .unwrap_or_else(|| super::super::helpers::calculate_project_compliance());
    if let Ok(serialized) = serde_json::to_string(&compliance) {
        cache
            .compliance
            .set("project".to_string(), serialized, None)
            .await;
    }
    let violations = compliance.violations as f64;
    let compliance_rate = compliance.rate;

    let coverage = if sync_total > 0 {
        (implemented as f64 / sync_total as f64) * 100.0
    } else {
        0.0
    };
    let draft_count = specs.iter().filter(|s| s.status == "draft").count() as f64;
    let active_work = specs
        .iter()
        .filter(|s| matches!(s.status.as_str(), "draft" | "review" | "approved"))
        .count() as f64;
    let tdd_rate = average_quality_score(&specs);
    let build_stability = ((coverage + tdd_rate + compliance_rate) / 3.0).clamp(0.0, 100.0);
    let drift_rate = if sync_total > 0 {
        (missing as f64 / sync_total as f64) * 100.0
    } else {
        0.0
    };

    KpiResponse {
        kpis: vec![
            KpiItem {
                id: "coverage".into(),
                label: "스펙 커버리지".into(),
                value: round1(coverage),
                unit: "%".into(),
                delta: 0.0,
                trend: trend_for(coverage),
            },
            KpiItem {
                id: "tdd_rate".into(),
                label: "TDD 테스트율".into(),
                value: round1(tdd_rate),
                unit: "%".into(),
                delta: 0.0,
                trend: trend_for(tdd_rate),
            },
            KpiItem {
                id: "compliance_score".into(),
                label: "컴플라이언스 점수".into(),
                value: round1(compliance_rate),
                unit: "%".into(),
                delta: 0.0,
                trend: trend_for(compliance_rate),
            },
            KpiItem {
                id: "quality_gate".into(),
                label: "품질 게이트".into(),
                value: if violations == 0.0 { 100.0 } else { 0.0 },
                unit: "%".into(),
                delta: 0.0,
                trend: if violations == 0.0 { "up" } else { "down" }.into(),
            },
            KpiItem {
                id: "active_runs".into(),
                label: "진행 중인 실행".into(),
                value: active_work,
                unit: "".into(),
                delta: 0.0,
                trend: if active_work > 0.0 { "up" } else { "neutral" }.into(),
            },
            KpiItem {
                id: "security_issues".into(),
                label: "보안 이슈".into(),
                value: violations,
                unit: "".into(),
                delta: 0.0,
                trend: if violations > 0.0 { "down" } else { "neutral" }.into(),
            },
            KpiItem {
                id: "build_stability".into(),
                label: "빌드 안정성".into(),
                value: round1(build_stability),
                unit: "%".into(),
                delta: 0.0,
                trend: trend_for(build_stability),
            },
            KpiItem {
                id: "requirements_drift".into(),
                label: "요구사항 드리프트".into(),
                value: round1(drift_rate),
                unit: "%".into(),
                delta: draft_count,
                trend: if drift_rate > 20.0 { "down" } else { "up" }.into(),
            },
        ],
    }
}

fn default_kpi_response() -> KpiResponse {
    KpiResponse {
        kpis: vec![
            KpiItem {
                id: "coverage".into(),
                label: "스펙 커버리지".into(),
                value: 0.0,
                unit: "%".into(),
                delta: 0.0,
                trend: "neutral".into(),
            },
            KpiItem {
                id: "tdd_rate".into(),
                label: "TDD 테스트율".into(),
                value: 0.0,
                unit: "%".into(),
                delta: 0.0,
                trend: "neutral".into(),
            },
            KpiItem {
                id: "compliance_score".into(),
                label: "컴플라이언스 점수".into(),
                value: 0.0,
                unit: "%".into(),
                delta: 0.0,
                trend: "neutral".into(),
            },
            KpiItem {
                id: "quality_gate".into(),
                label: "품질 게이트".into(),
                value: 0.0,
                unit: "%".into(),
                delta: 0.0,
                trend: "neutral".into(),
            },
            KpiItem {
                id: "active_runs".into(),
                label: "진행 중인 실행".into(),
                value: 0.0,
                unit: "".into(),
                delta: 0.0,
                trend: "neutral".into(),
            },
            KpiItem {
                id: "security_issues".into(),
                label: "보안 이슈".into(),
                value: 0.0,
                unit: "".into(),
                delta: 0.0,
                trend: "neutral".into(),
            },
            KpiItem {
                id: "build_stability".into(),
                label: "빌드 안정성".into(),
                value: 0.0,
                unit: "%".into(),
                delta: 0.0,
                trend: "neutral".into(),
            },
            KpiItem {
                id: "requirements_drift".into(),
                label: "요구사항 드리프트".into(),
                value: 0.0,
                unit: "%".into(),
                delta: 0.0,
                trend: "neutral".into(),
            },
        ],
    }
}

fn average_quality_score(specs: &[crate::commands::web::types::SpecSummary]) -> f64 {
    if specs.is_empty() {
        return 0.0;
    }
    specs.iter().map(|s| s.quality_score).sum::<f64>() / specs.len() as f64
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

fn trend_for(v: f64) -> String {
    if v >= 80.0 {
        "up"
    } else if v >= 50.0 {
        "neutral"
    } else {
        "down"
    }
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_kpi_has_dashboard_items() {
        let response = default_kpi_response();
        assert_eq!(response.kpis.len(), 8);
    }

    #[test]
    fn test_default_kpi_values_are_zero() {
        let response = default_kpi_response();
        for kpi in &response.kpis {
            assert_eq!(kpi.value, 0.0);
        }
    }

    #[test]
    fn test_kpi_item_serialization() {
        let item = KpiItem {
            id: "test".into(),
            label: "Test".into(),
            value: 42.5,
            unit: "%".into(),
            delta: 1.3,
            trend: "up".into(),
        };
        let json = serde_json::to_string(&item).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed["id"], "test");
        assert_eq!(parsed["value"], 42.5);
    }

    #[test]
    fn test_trend_for_high() {
        assert_eq!(trend_for(90.0), "up");
    }
    #[test]
    fn test_trend_for_mid() {
        assert_eq!(trend_for(60.0), "neutral");
    }
    #[test]
    fn test_trend_for_low() {
        assert_eq!(trend_for(30.0), "down");
    }

    #[test]
    fn test_round1() {
        assert_eq!(round1(92.45), 92.5);
        assert_eq!(round1(0.0), 0.0);
    }
}
