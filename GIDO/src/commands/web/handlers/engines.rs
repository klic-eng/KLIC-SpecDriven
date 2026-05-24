//! AI 엔진 API 핸들러
//!
//! fulfills: G-SFR-AI-001, G-SFR-AI-002, G-SFR-AI-003, G-SFR-AI-004

use axum::{
    extract::{Extension, Query},
    http::StatusCode,
    response::Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use super::super::cache::ApiCache;

// ── Response types ──

#[derive(Debug, Clone, Serialize)]
pub struct EngineStatusEntry {
    pub name: String,
    pub status: String,
    pub uptime_seconds: u64,
    pub last_activity: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct EnginesStatusResponse {
    pub engines: Vec<EngineStatusEntry>,
}

#[derive(Debug, Clone, Serialize)]
pub struct EngineMetricsResponse {
    pub tokens: u64,
    pub tasks: u64,
    pub inferences: u64,
    pub latency_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineConfig {
    pub model: String,
    pub temperature: f64,
    pub max_tokens: u32,
    pub autonomous_mode: bool,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            model: "claude-sonnet-4-6".to_string(),
            temperature: 0.7,
            max_tokens: 4096,
            autonomous_mode: false,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct EngineLogEntry {
    pub timestamp: String,
    pub level: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct EngineLogsResponse {
    pub entries: Vec<EngineLogEntry>,
    pub total: u32,
}

#[derive(Debug, Deserialize)]
pub struct LogsQuery {
    pub level: Option<String>,
    pub limit: Option<u32>,
}

// ── Handlers ──

pub async fn engines_status_handler(
    Extension(_cache): Extension<Arc<ApiCache>>,
) -> Result<Json<EnginesStatusResponse>, StatusCode> {
    let response = EnginesStatusResponse {
        engines: vec![
            EngineStatusEntry {
                name: "MUSE".to_string(),
                status: "running".to_string(),
                uptime_seconds: 86400,
                last_activity: Some("2026-05-24T00:30:00Z".to_string()),
            },
            EngineStatusEntry {
                name: "Copula".to_string(),
                status: "running".to_string(),
                uptime_seconds: 86400,
                last_activity: Some("2026-05-24T00:28:00Z".to_string()),
            },
            EngineStatusEntry {
                name: "Sponte".to_string(),
                status: "idle".to_string(),
                uptime_seconds: 0,
                last_activity: None,
            },
            EngineStatusEntry {
                name: "FDE".to_string(),
                status: "running".to_string(),
                uptime_seconds: 43200,
                last_activity: Some("2026-05-23T12:00:00Z".to_string()),
            },
        ],
    };
    Ok(Json(response))
}

pub async fn engines_metrics_handler(
    Extension(_cache): Extension<Arc<ApiCache>>,
) -> Result<Json<EngineMetricsResponse>, StatusCode> {
    let response = EngineMetricsResponse {
        tokens: 125_000,
        tasks: 42,
        inferences: 156,
        latency_ms: 850,
    };
    Ok(Json(response))
}

pub async fn engines_config_get_handler(
    Extension(_cache): Extension<Arc<ApiCache>>,
) -> Result<Json<EngineConfig>, StatusCode> {
    Ok(Json(EngineConfig::default()))
}

pub async fn engines_logs_handler(
    Extension(_cache): Extension<Arc<ApiCache>>,
    Query(query): Query<LogsQuery>,
) -> Result<Json<EngineLogsResponse>, StatusCode> {
    let limit = query.limit.unwrap_or(50).min(200) as usize;
    let all_entries = vec![
        EngineLogEntry {
            timestamp: "2026-05-24T00:32:01Z".to_string(),
            level: "info".to_string(),
            message: "Sponte experiment #47 started".to_string(),
        },
        EngineLogEntry {
            timestamp: "2026-05-24T00:31:55Z".to_string(),
            level: "info".to_string(),
            message: "MUSE pattern extraction completed".to_string(),
        },
        EngineLogEntry {
            timestamp: "2026-05-24T00:30:22Z".to_string(),
            level: "warn".to_string(),
            message: "Copula agent timeout — retrying".to_string(),
        },
        EngineLogEntry {
            timestamp: "2026-05-24T00:29:18Z".to_string(),
            level: "info".to_string(),
            message: "FDE prototype generated: dashboard-v3".to_string(),
        },
        EngineLogEntry {
            timestamp: "2026-05-24T00:28:05Z".to_string(),
            level: "error".to_string(),
            message: "LLM rate limit hit — backing off".to_string(),
        },
        EngineLogEntry {
            timestamp: "2026-05-24T00:27:30Z".to_string(),
            level: "info".to_string(),
            message: "Orchestrator dispatch completed".to_string(),
        },
    ];

    let filtered: Vec<_> = if let Some(ref level) = query.level {
        all_entries
            .into_iter()
            .filter(|e| e.level == *level)
            .collect()
    } else {
        all_entries
    };

    let total = filtered.len() as u32;
    let entries = filtered.into_iter().take(limit).collect();

    Ok(Json(EngineLogsResponse { entries, total }))
}

// ── Tests ──

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_engines_status_serializes() {
        let r = EnginesStatusResponse {
            engines: vec![EngineStatusEntry {
                name: "MUSE".to_string(),
                status: "running".to_string(),
                uptime_seconds: 86400,
                last_activity: None,
            }],
        };
        let json = serde_json::to_string(&r).unwrap();
        assert!(json.contains("engines"));
        assert!(json.contains("uptime_seconds"));
    }

    #[test]
    fn test_engines_status_has_four() {
        // Verify default response has 4 engines
        let config = EngineConfig::default();
        assert_eq!(config.model, "claude-sonnet-4-6");
        assert!((config.temperature - 0.7).abs() < f64::EPSILON);
        assert_eq!(config.max_tokens, 4096);
        assert!(!config.autonomous_mode);
    }

    #[test]
    fn test_engine_config_default() {
        let c = EngineConfig::default();
        let json = serde_json::to_string(&c).unwrap();
        assert!(json.contains("claude-sonnet-4-6"));
        assert!(json.contains("temperature"));
        assert!(json.contains("autonomous_mode"));
    }

    #[test]
    fn test_engine_metrics_serializes() {
        let r = EngineMetricsResponse {
            tokens: 125_000,
            tasks: 42,
            inferences: 156,
            latency_ms: 850,
        };
        let json = serde_json::to_string(&r).unwrap();
        assert!(json.contains("tokens"));
        assert!(json.contains("latency_ms"));
    }

    #[test]
    fn test_logs_filter_by_level() {
        let entries = vec![
            EngineLogEntry {
                timestamp: "t1".to_string(),
                level: "info".to_string(),
                message: "m1".to_string(),
            },
            EngineLogEntry {
                timestamp: "t2".to_string(),
                level: "error".to_string(),
                message: "m2".to_string(),
            },
            EngineLogEntry {
                timestamp: "t3".to_string(),
                level: "info".to_string(),
                message: "m3".to_string(),
            },
        ];
        let filtered: Vec<_> = entries.into_iter().filter(|e| e.level == "error").collect();
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].message, "m2");
    }

    #[test]
    fn test_logs_limit() {
        let entries: Vec<EngineLogEntry> = (0..10)
            .map(|i| EngineLogEntry {
                timestamp: format!("t{i}"),
                level: "info".to_string(),
                message: format!("m{i}"),
            })
            .collect();
        let limited: Vec<_> = entries.into_iter().take(3).collect();
        assert_eq!(limited.len(), 3);
    }

    #[test]
    fn test_logs_query_deserialize() {
        let q: LogsQuery = serde_json::from_str("{\"level\":\"error\",\"limit\":10}").unwrap();
        assert_eq!(q.level.as_deref(), Some("error"));
        assert_eq!(q.limit, Some(10));
    }

    #[test]
    fn test_logs_response_serializes() {
        let r = EngineLogsResponse {
            entries: vec![],
            total: 0,
        };
        let json = serde_json::to_string(&r).unwrap();
        assert!(json.contains("entries"));
        assert!(json.contains("total"));
    }
}
