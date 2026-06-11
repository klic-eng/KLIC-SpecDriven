//! Quality Trends Handler
//!
//! JSON 파일 기반 품질 추적 API

use axum::{
    extract::{Extension, Query},
    http::StatusCode,
    response::Json,
};
use chrono::{Duration, Utc};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::super::cache::ApiCache;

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
    pub trend: String, // "improving", "declining", "stable"
}

fn build_trend_summary(
    spec_id: String,
    days: u64,
    snapshots: Vec<QualitySnapshot>,
) -> Option<TrendSummary> {
    let earliest_score = snapshots.first()?.trust_score;
    let latest_score = snapshots.last()?.trust_score;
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

    Some(TrendSummary {
        spec_id,
        period_days: days,
        snapshots,
        latest_score,
        earliest_score,
        change_percent,
        trend,
    })
}

fn trends_dir_path() -> PathBuf {
    crate::gido_paths::data_dir().join("trends")
}

fn existing_trends_dir_path(trends_dir: &Path) -> Result<Option<PathBuf>, StatusCode> {
    if !path_exists_no_follow(trends_dir) {
        return Ok(None);
    }
    if !is_real_dir(trends_dir) {
        return Err(StatusCode::BAD_REQUEST);
    }

    Ok(Some(trends_dir.to_path_buf()))
}

fn writable_trends_dir_path(trends_dir: &Path) -> Result<PathBuf, String> {
    if path_exists_no_follow(trends_dir) && !is_real_dir(trends_dir) {
        return Err(format!(
            "트렌드 경로가 실제 디렉토리가 아닙니다: {}",
            trends_dir.display()
        ));
    }

    fs::create_dir_all(trends_dir).map_err(|e| format!("트렌드 디렉토리 생성 실패: {}", e))?;

    if !is_real_dir(trends_dir) {
        return Err(format!(
            "트렌드 경로가 실제 디렉토리가 아닙니다: {}",
            trends_dir.display()
        ));
    }

    Ok(trends_dir.to_path_buf())
}

fn writable_trend_snapshot_file_path(trends_dir: &Path, spec_id: &str) -> Result<PathBuf, String> {
    if !is_real_dir(trends_dir) {
        return Err(format!(
            "트렌드 경로가 실제 디렉토리가 아닙니다: {}",
            trends_dir.display()
        ));
    }

    let path = trend_snapshot_file_path(trends_dir, spec_id)?;
    if path_exists_no_follow(&path) && !is_real_file(&path) {
        return Err(format!(
            "스냅샷 경로가 실제 파일이 아닙니다: {}",
            path.display()
        ));
    }

    Ok(path)
}

fn path_exists_no_follow(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok()
}

fn is_real_file(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_file())
}

fn is_real_dir(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_dir())
}

/// Quality Trends 핸들러 with caching
pub async fn get_quality_trends(
    Query(query): Query<TrendsQuery>,
    Extension(cache): Extension<Arc<ApiCache>>,
) -> Result<Json<Vec<TrendSummary>>, StatusCode> {
    // Generate cache key from query parameters
    let cache_key = format!(
        "trends:{}:{}",
        query.spec.as_deref().unwrap_or("all"),
        query.days.unwrap_or(30)
    );

    // Try cache first
    if let Some(cached) = cache.quality_trends.get(&cache_key).await {
        if let Ok(data) = serde_json::from_str::<Vec<TrendSummary>>(&cached) {
            return Ok(Json(data));
        }
    }

    // Generate fresh data
    let Some(trends_dir) = existing_trends_dir_path(&trends_dir_path())? else {
        return Ok(Json(vec![]));
    };

    let days = query.days.unwrap_or(30);
    let since = Utc::now() - Duration::days(days as i64);

    // Read all trend files
    let mut summaries: Vec<TrendSummary> = Vec::new();

    let entries = fs::read_dir(&trends_dir).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    for entry in entries.flatten() {
        if !entry.file_type().is_ok_and(|file_type| file_type.is_file()) {
            continue;
        }

        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("json") {
            continue;
        }

        let spec_id = path
            .file_stem()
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
        let content = fs::read_to_string(&path).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        let snapshots: Vec<QualitySnapshot> =
            serde_json::from_str(&content).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        // Filter by date
        let filtered: Vec<_> = snapshots
            .into_iter()
            .filter(|s| {
                if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(&s.date) {
                    dt.with_timezone(&Utc) > since
                } else {
                    false
                }
            })
            .collect();

        if let Some(summary) = build_trend_summary(spec_id, days, filtered) {
            summaries.push(summary);
        }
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
    let trends_dir = writable_trends_dir_path(&trends_dir_path())?;
    let snapshot_file = writable_trend_snapshot_file_path(&trends_dir, spec_id)?;

    // Read existing snapshots
    let mut snapshots: Vec<QualitySnapshot> = if path_exists_no_follow(&snapshot_file) {
        let content =
            fs::read_to_string(&snapshot_file).map_err(|e| format!("스냅샷 읽기 실패: {}", e))?;
        serde_json::from_str(&content).unwrap_or_default()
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
        .map_err(|e| format!("스냅샷 직렬화 실패: {}", e))?;

    fs::write(&snapshot_file, json).map_err(|e| format!("스냅샷 쓰기 실패: {}", e))?;

    Ok(())
}

fn trend_snapshot_file_path(trends_dir: &Path, spec_id: &str) -> Result<PathBuf, String> {
    let trimmed = spec_id.trim();
    let is_safe = !trimmed.is_empty()
        && trimmed
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_'));

    if !is_safe {
        return Err(format!("Unsafe quality trend spec id: {}", spec_id));
    }

    Ok(trends_dir.join(format!("{trimmed}.json")))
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

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot(score: f64) -> QualitySnapshot {
        QualitySnapshot {
            date: "2026-01-01T00:00:00Z".to_string(),
            timestamp: 1_767_225_600,
            spec_id: "quality-spec".to_string(),
            trust_score: score,
            t_map: score,
            r_syntax: score,
            u_std: score,
            s_sec: score,
            t_cov: score,
        }
    }

    #[test]
    fn build_trend_summary_returns_none_for_empty_snapshots() {
        assert!(build_trend_summary("quality-spec".to_string(), 30, vec![]).is_none());
    }

    #[test]
    fn build_trend_summary_uses_first_and_last_scores() {
        let summary = build_trend_summary(
            "quality-spec".to_string(),
            30,
            vec![snapshot(50.0), snapshot(60.0)],
        )
        .expect("non-empty snapshots should create summary");

        assert_eq!(summary.earliest_score, 50.0);
        assert_eq!(summary.latest_score, 60.0);
        assert_eq!(summary.change_percent, 20.0);
        assert_eq!(summary.trend, "improving");
    }

    #[test]
    fn trend_snapshot_file_path_accepts_safe_ids() {
        let dir = Path::new("/tmp/trends");

        assert_eq!(
            trend_snapshot_file_path(dir, "global").expect("safe trend id"),
            dir.join("global.json")
        );
        assert_eq!(
            trend_snapshot_file_path(dir, "spec_1-alpha").expect("safe trend id"),
            dir.join("spec_1-alpha.json")
        );
    }

    #[test]
    fn trend_snapshot_file_path_rejects_path_like_ids() {
        let dir = Path::new("/tmp/trends");

        for spec_id in ["", "../outside", "nested/spec", r"nested\spec", "spec.json"] {
            assert!(trend_snapshot_file_path(dir, spec_id).is_err());
        }
    }

    #[cfg(unix)]
    #[test]
    fn existing_trends_dir_path_rejects_symlinked_dirs() {
        let dir = tempfile::tempdir().expect("trend root");
        let outside = tempfile::tempdir().expect("outside dir");
        let link = dir.path().join("trends");
        std::os::unix::fs::symlink(outside.path(), &link).expect("trend dir symlink");

        assert_eq!(
            existing_trends_dir_path(&link).expect_err("symlinked trend dir must be rejected"),
            StatusCode::BAD_REQUEST
        );
    }

    #[cfg(unix)]
    #[test]
    fn writable_trend_snapshot_file_path_rejects_symlinked_files() {
        let dir = tempfile::tempdir().expect("trends dir");
        let outside = tempfile::NamedTempFile::new().expect("outside file");
        std::os::unix::fs::symlink(outside.path(), dir.path().join("quality-spec.json"))
            .expect("snapshot symlink");

        assert!(
            writable_trend_snapshot_file_path(dir.path(), "quality-spec").is_err(),
            "symlinked snapshot file must be rejected"
        );
    }
}
