//! Quality Trends Handler
//!
//! JSON 파일 기반 품질 추적 API

use axum::{response::Json, extract::{Query, Extension}, http::StatusCode};
use serde::{Deserialize, Serialize};
use std::fs;
use std::sync::Arc;
use chrono::{Utc, Duration};

use super::super::cache::ApiCache;

const TRENDS_DIR: &str = ".gido/data/trends";

#[derive(Debug, Deserialize)]
pub struct TrendsQuery {
    spec: Option<String>,
    days: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QualitySnapshot {
    pub date: String,
    pub timestamp: i64,
    pub spec_id: String,
    pub trust_score: f64,
    pub t_map: f64,
    pub r_syntax: f64,
    pub u_std: f64,
    pub s_sec: f64,
    pub t_cov: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TrendSummary {
    pub spec_id: String,
    pub period_days: u64,
    pub snapshots: Vec<QualitySnapshot>,
    pub latest_score: f64,
    pub earliest_score: f64,
    pub change_percent: f64,
    pub trend: String,  // "improving", "declining", "stable"
}

/// Quality Trends 핸들러 with caching
pub async fn get_quality_trends(
    Query(query): Query<TrendsQuery>,
    Extension(cache): Extension<Arc<ApiCache>>,
) -> Result<Json<Vec<TrendSummary>>, StatusCode> {
    // Generate cache key from query parameters
    let cache_key = format!("trends:{}:{}", query.spec.as_deref().unwrap_or("all"), query.days.unwrap_or(30));

    // Try cache first
    if let Some(cached) = cache.quality_trends.get(&cache_key).await {
        if let Ok(data) = serde_json::from_str::<Vec<TrendSummary>>(&cached) {
            return Ok(Json(data));
        }
    }

    // Generate fresh data
    let trends_dir = crate::gido_paths::project_root().join(TRENDS_DIR);

    if !trends_dir.exists() {
        return Ok(Json(vec![]));
    }

    let days = query.days.unwrap_or(30);
    let since = Utc::now() - Duration::days(days as i64);

    // Read all trend files
    let mut summaries: Vec<TrendSummary> = Vec::new();

    let entries = fs::read_dir(&trends_dir)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("json") {
            continue;
        }

        let spec_id = path.file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("unknown")
            .to_string();

        // Filter by spec if specified
        if let Some(ref query_spec) = query.spec {
            if spec_id != *query_spec {
                continue;
            }
        }

        // Read snapshots
        let content = fs::read_to_string(&path)
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        let snapshots: Vec<QualitySnapshot> = serde_json::from_str(&content)
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        // Filter by date
        let filtered: Vec<_> = snapshots.into_iter()
            .filter(|s| {
                if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(&s.date) {
                    dt.with_timezone(&Utc) > since
                } else {
                    false
                }
            })
            .collect();

        if filtered.is_empty() {
            continue;
        }

        let earliest_score = filtered.first().unwrap().trust_score;
        let latest_score = filtered.last().unwrap().trust_score;
        let change_percent = if earliest_score > 0.0 {
            ((latest_score - earliest_score) / earliest_score) * 100.0
        } else {
            0.0
        };

        let trend = if change_percent > 5.0 {
            "improving".to_string()
        } else if change_percent < -5.0 {
            "declining".to_string()
        } else {
            "stable".to_string()
        };

        summaries.push(TrendSummary {
            spec_id,
            period_days: days,
            snapshots: filtered.clone(),
            latest_score,
            earliest_score,
            change_percent,
            trend,
        });
    }

    summaries.sort_by(|a, b| b.spec_id.cmp(&a.spec_id));

    // Cache the result
    if let Ok(json_str) = serde_json::to_string(&summaries) {
        cache.quality_trends.set(cache_key, json_str, None).await;
    }

    Ok(Json(summaries))
}

/// Save quality snapshot (internal use by quality checker)
pub fn save_quality_snapshot(spec_id: &str, scores: &QualityScores) -> Result<(), String> {
    let trends_dir = crate::gido_paths::project_root().join(TRENDS_DIR);
    fs::create_dir_all(&trends_dir)
        .map_err(|e| format!("Failed to create trends directory: {}", e))?;

    let snapshot_file = trends_dir.join(format!("{}.json", spec_id));

    // Read existing snapshots
    let mut snapshots: Vec<QualitySnapshot> = if snapshot_file.exists() {
        let content = fs::read_to_string(&snapshot_file)
            .map_err(|e| format!("Failed to read snapshots: {}", e))?;
        serde_json::from_str(&content)
            .unwrap_or_default()
    } else {
        Vec::new()
    };

    // Add new snapshot
    let now = Utc::now();
    snapshots.push(QualitySnapshot {
        date: now.to_rfc3339(),
        timestamp: now.timestamp(),
        spec_id: spec_id.to_string(),
        trust_score: scores.trust_score,
        t_map: scores.t_map,
        r_syntax: scores.r_syntax,
        u_std: scores.u_std,
        s_sec: scores.s_sec,
        t_cov: scores.t_cov,
    });

    // Keep only last 90 days
    let cutoff = now - Duration::days(90);
    snapshots.retain(|s| {
        if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(&s.date) {
            dt.with_timezone(&Utc) > cutoff
        } else {
            false
        }
    });

    // Write back
    let json = serde_json::to_string_pretty(&snapshots)
        .map_err(|e| format!("Failed to serialize snapshots: {}", e))?;

    fs::write(&snapshot_file, json)
        .map_err(|e| format!("Failed to write snapshots: {}", e))?;

    Ok(())
}

#[derive(Debug, Clone)]
pub struct QualityScores {
    pub trust_score: f64,
    pub t_map: f64,
    pub r_syntax: f64,
    pub u_std: f64,
    pub s_sec: f64,
    pub t_cov: f64,
}
