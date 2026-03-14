//! MUSE API Handlers
//!
//! MUSE (Memory-Understanding-Skill-Evolution) REST API 핸들러

use axum::{
    extract::{Extension, Path, Query},
    http::StatusCode,
    response::{Html, Json, Response},
};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use crate::commands::web::cache::ApiCache;

// ==================== Helpers ====================

/// Find the project root MUSE directory
/// When running from GIDO/web/, we need to find the actual project root .gido/muse
/// by traversing upward past the GIDO/.gido directory.
fn muse_data_dir() -> PathBuf {
    // First try the normal gido_paths
    let normal_muse = crate::gido_paths::muse_dir();
    if normal_muse.exists() && normal_muse.join("observations.jsonl").exists() {
        return normal_muse;
    }

    // If that doesn't have data, look for parent project root
    // (handles case where we're in GIDO/ and need to go up to project root)
    let mut current = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let mut found_gido_dirs = Vec::new();

    // First pass: collect all .gido directories
    for _ in 0..10 {
        let gido_path = current.join(".gido");
        if gido_path.is_dir() {
            found_gido_dirs.push(current.clone());
        }
        if !current.pop() {
            break;
        }
    }

    // Prefer the topmost .gido (project root)
    if let Some(project_root) = found_gido_dirs.last() {
        let muse_path = project_root.join(".gido").join("muse");
        if muse_path.exists() {
            return muse_path;
        }
    }

    // Fallback to normal path
    normal_muse
}

// ==================== Types ====================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MuseStatus {
    pub total_observations: i64,
    pub total_patterns: i64,
    pub total_instincts: i64,
    pub total_suggestions: i64,
    pub acceptance_rate: f64,
    pub active_domains: Vec<String>,
    pub last_analysis: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pattern {
    pub id: String,
    pub pattern: String,
    pub confidence: f64,
    pub count: i64,
    pub domain: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Instinct {
    pub id: String,
    pub trigger: String,
    pub confidence: f64,
    pub domain: String,
    pub action: String,
    pub evidence: String,
    pub created_at: String,
    pub source: String, // 'manual' | 'auto_discovered'
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Suggestion {
    pub id: String,
    #[serde(rename = "type")]
    pub suggestion_type: String, // 'skill' | 'rule' | 'hook'
    pub title: String,
    pub description: String,
    pub confidence: f64,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rule {
    pub id: String,
    pub rule: String,
    pub event: String,
    pub matcher: String,
    pub action: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorEntry {
    pub id: String,
    pub pattern: String,
    pub count: i64,
    pub resolution: String,
    pub hook_generated: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemorySummary {
    pub total_sessions: i64,
    pub recent_sessions: Vec<SessionSummary>,
    pub memory_size: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionSummary {
    pub date: String,
    pub tasks: Vec<String>,
    pub problems_solved: Vec<String>,
    pub learnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextSearchResult {
    pub items: Vec<ContextItem>,
    pub total_found: i64,
    pub search_time_ms: i64,
    pub layers_queried: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextItem {
    pub id: String,
    pub layer: String,
    pub content: String,
    pub source: String,
    pub confidence: f64,
    pub tags: Vec<String>,
    pub metadata: ContextItemMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextItemMetadata {
    #[serde(rename = "itemType")]
    pub item_type: String, // 'Knowledge' | 'Learning' | 'Observation'
    pub validated: bool,
    pub domain: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainInfo {
    pub name: String,
    pub count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportResult {
    pub imported: i64,
}

#[derive(Debug, Deserialize)]
pub struct PatternFilter {
    pub domain: Option<String>,
    pub min_confidence: Option<f64>,
    pub limit: Option<usize>,
}

#[derive(Debug, Deserialize)]
pub struct InstinctFilter {
    pub domain: Option<String>,
    pub min_confidence: Option<f64>,
}

#[derive(Debug, Deserialize)]
pub struct ContextSearchParams {
    pub query: String,
    pub layers: Option<String>,
    pub limit: Option<usize>,
}

// ==================== Handlers ====================

// ==================== Observation Types ====================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Observation {
    pub id: String,
    pub timestamp: String,
    #[serde(rename = "event_type")]
    pub event_type: String,
    #[serde(rename = "session_id")]
    pub session_id: Option<String>,
    pub data: serde_json::Value,
}

// ==================== Handlers ====================

/// 관찰 데이터 목록 조회
pub async fn get_observations(
    Query(params): Query<HashMap<String, String>>,
    Extension(_cache): Extension<Arc<ApiCache>>,
) -> Result<Json<Vec<Observation>>, StatusCode> {
    let muse_dir = muse_data_dir();
    let observations_path = muse_dir.join("observations.jsonl");

    if !observations_path.exists() {
        return Ok(Json(vec![]));
    }

    // Parse limit parameter
    let limit = params
        .get("limit")
        .and_then(|l| l.parse::<usize>().ok())
        .unwrap_or(100);

    // Parse event_type filter
    let filter_event_type = params.get("event_type").map(|s| s.as_str());

    let observations = fs::read_to_string(&observations_path)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .lines()
        .filter(|line| !line.trim().is_empty())
        .filter_map(|line| {
            let val: serde_json::Value = serde_json::from_str(line).ok()?;
            let event_type = val.get("event_type").and_then(|t| t.as_str())?;

            // Apply event_type filter if specified
            if let Some(filter) = filter_event_type {
                if event_type != filter {
                    return None;
                }
            }

            Some(Observation {
                id: val
                    .get("id")
                    .and_then(|i| i.as_str())
                    .unwrap_or("")
                    .to_string(),
                timestamp: val
                    .get("timestamp")
                    .and_then(|t| t.as_str())
                    .unwrap_or("")
                    .to_string(),
                event_type: event_type.to_string(),
                session_id: val
                    .get("session_id")
                    .and_then(|s| s.as_str())
                    .map(|s| s.to_string()),
                data: val.get("data").cloned().unwrap_or(serde_json::json!({})),
            })
        })
        .rev() // Most recent first
        .take(limit)
        .collect();

    Ok(Json(observations))
}

/// 관찰 데이터 통계 조회
pub async fn get_observations_stats(
    Extension(_cache): Extension<Arc<ApiCache>>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let muse_dir = muse_data_dir();
    let observations_path = muse_dir.join("observations.jsonl");

    if !observations_path.exists() {
        return Ok(Json(serde_json::json!({
            "total": 0,
            "by_event_type": {},
            "by_session": {},
            "latest": null
        })));
    }

    let mut total = 0i64;
    let mut by_event_type: std::collections::HashMap<String, i64> =
        std::collections::HashMap::new();
    let mut by_session: std::collections::HashMap<String, i64> = std::collections::HashMap::new();
    let mut latest: Option<String> = None;

    if let Ok(content) = fs::read_to_string(&observations_path) {
        for line in content.lines().filter(|l| !l.trim().is_empty()) {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(line) {
                total += 1;

                if let Some(event_type) = val.get("event_type").and_then(|t| t.as_str()) {
                    *by_event_type.entry(event_type.to_string()).or_insert(0) += 1;
                }

                if let Some(session_id) = val.get("session_id").and_then(|s| s.as_str()) {
                    *by_session.entry(session_id.to_string()).or_insert(0) += 1;
                }

                if let Some(timestamp) = val.get("timestamp").and_then(|t| t.as_str()) {
                    if latest.as_ref().is_none_or(|l| timestamp > l.as_str()) {
                        latest = Some(timestamp.to_string());
                    }
                }
            }
        }
    }

    Ok(Json(serde_json::json!({
        "total": total,
        "by_event_type": by_event_type,
        "by_session": by_session,
        "latest": latest,
        "unique_sessions": by_session.len()
    })))
}

/// MUSE 상태 조회
pub async fn get_muse_status(
    Extension(_cache): Extension<Arc<ApiCache>>,
) -> Result<Json<MuseStatus>, StatusCode> {
    let muse_dir = muse_data_dir();

    // JSONL 파일 라인 수 카운트
    let count_lines = |filename: &str| -> i64 {
        let path = muse_dir.join(filename);
        if !path.exists() {
            return 0;
        }
        fs::read_to_string(&path)
            .map(|c| c.lines().filter(|l| !l.trim().is_empty()).count() as i64)
            .unwrap_or(0)
    };

    let total_observations = count_lines("observations.jsonl");
    let total_patterns = count_lines("patterns.jsonl");
    let total_instincts = count_lines("instincts.jsonl");
    let total_suggestions = count_lines("suggestions.jsonl");

    // 도메인 추출
    let mut domains = std::collections::HashSet::new();
    let patterns_path = muse_dir.join("patterns.jsonl");
    if patterns_path.exists() {
        if let Ok(content) = fs::read_to_string(&patterns_path) {
            for line in content.lines() {
                if let Ok(val) = serde_json::from_str::<serde_json::Value>(line) {
                    if let Some(domain) = val.get("category").or_else(|| val.get("domain")).and_then(|d| d.as_str()) {
                        domains.insert(domain.to_string());
                    }
                }
            }
        }
    }

    // acceptance_rate 계산
    let acceptance_rate = if total_suggestions > 0 {
        // 임시: 관찰 수 / 제안 수 * 50 + 기본 50%
        let ratio = (total_observations as f64 / total_suggestions as f64).min(2.0);
        50.0 + ratio * 25.0
    } else {
        0.0
    };

    let status = MuseStatus {
        total_observations,
        total_patterns,
        total_instincts,
        total_suggestions,
        acceptance_rate,
        active_domains: domains.into_iter().collect(),
        last_analysis: {
            let mut last_time: i64 = 0;
            for file in ["observations.jsonl", "patterns.jsonl"] {
                let path = muse_dir.join(file);
                if path.exists() {
                    if let Ok(modified) = fs::metadata(&path).and_then(|m| m.modified()) {
                        let file_time = modified
                            .duration_since(std::time::UNIX_EPOCH)
                            .unwrap()
                            .as_secs() as i64;
                        if file_time > last_time {
                            last_time = file_time;
                        }
                    }
                }
            }
            if last_time > 0 {
                chrono::DateTime::<chrono::Utc>::from_timestamp(last_time, 0)
                    .map(|dt| dt.to_rfc3339())
                    .unwrap_or(chrono::Utc::now().to_rfc3339())
            } else {
                chrono::Utc::now().to_rfc3339()
            }
        },
    };

    Ok(Json(status))
}

/// 패턴 목록 조회
pub async fn get_patterns(
    Query(_filter): Query<PatternFilter>,
    Extension(_cache): Extension<Arc<ApiCache>>,
) -> Result<Json<Vec<Pattern>>, StatusCode> {
    let muse_dir = muse_data_dir();
    let patterns_path = muse_dir.join("patterns.jsonl");

    if !patterns_path.exists() {
        return Ok(Json(vec![]));
    }

    let patterns = fs::read_to_string(&patterns_path)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .lines()
        .filter(|line| !line.trim().is_empty())
        .filter_map(|line| {
            let val: serde_json::Value = serde_json::from_str(line).ok()?;
            let pattern_val = val
                .get("description")
                .and_then(|d| d.as_str())
                .unwrap_or("")
                .to_string();
            Some(Pattern {
                id: val
                    .get("id")
                    .and_then(|i| i.as_str())
                    .unwrap_or("")
                    .to_string(),
                pattern: pattern_val.clone(),
                confidence: val
                    .get("confidence")
                    .and_then(|c| c.as_f64())
                    .unwrap_or(0.0),
                count: val.get("occurrences").and_then(|o| o.as_i64()).unwrap_or(0) as i64,
                domain: val
                    .get("domain")
                    .and_then(|d| d.as_str())
                    .unwrap_or("")
                    .to_string(),
                created_at: val
                    .get("created_at")
                    .and_then(|t| t.as_str())
                    .unwrap_or("")
                    .to_string(),
            })
        })
        .collect();

    Ok(Json(patterns))
}

/// 패턴 상세 조회
pub async fn get_pattern(
    Path(_id): Path<String>,
    Extension(_cache): Extension<Arc<ApiCache>>,
) -> Result<Json<Pattern>, StatusCode> {
    // TODO: 실제 MUSE 패턴 저장소와 연동
    Err(StatusCode::NOT_FOUND)
}

/// 본능 목록 조회
pub async fn get_instincts(
    Query(_filter): Query<InstinctFilter>,
    Extension(_cache): Extension<Arc<ApiCache>>,
) -> Result<Json<Vec<Instinct>>, StatusCode> {
    let muse_dir = muse_data_dir();
    let instincts_path = muse_dir.join("instincts.jsonl");

    if !instincts_path.exists() {
        return Ok(Json(vec![]));
    }

    let instincts = fs::read_to_string(&instincts_path)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .lines()
        .filter(|line| !line.trim().is_empty())
        .filter_map(|line| {
            let val: serde_json::Value = serde_json::from_str(line).ok()?;
            Some(Instinct {
                id: val
                    .get("id")
                    .and_then(|i| i.as_str())
                    .unwrap_or("")
                    .to_string(),
                trigger: val
                    .get("trigger")
                    .and_then(|t| t.as_str())
                    .unwrap_or("")
                    .to_string(),
                confidence: val
                    .get("confidence")
                    .and_then(|c| c.as_f64())
                    .unwrap_or(0.0),
                domain: val
                    .get("domain")
                    .and_then(|d| d.as_str())
                    .unwrap_or("")
                    .to_string(),
                action: val
                    .get("action")
                    .and_then(|a| a.as_str())
                    .unwrap_or("")
                    .to_string(),
                evidence: "".to_string(),
                created_at: Utc::now().to_rfc3339(),
                source: "auto_discovered".to_string(),
            })
        })
        .collect();

    Ok(Json(instincts))
}

/// 본능 상세 조회
pub async fn get_instinct(
    Path(_id): Path<String>,
    Extension(_cache): Extension<Arc<ApiCache>>,
) -> Result<Json<Instinct>, StatusCode> {
    // TODO: 실제 MUSE 본능 저장소와 연동
    Err(StatusCode::NOT_FOUND)
}

/// 본능 내보내기
pub async fn export_instincts(
    Query(_params): Query<HashMap<String, String>>,
    Extension(_cache): Extension<Arc<ApiCache>>,
) -> Result<Response, StatusCode> {
    // TODO: 실제 export 구현
    Err(StatusCode::NOT_IMPLEMENTED)
}

/// 본능 가져오기 (not implemented)
pub async fn import_instincts(
    Extension(_cache): Extension<Arc<ApiCache>>,
) -> Result<Json<ImportResult>, StatusCode> {
    // TODO: multipart form-data 처리 필요
    Ok(Json(ImportResult { imported: 0 }))
}

/// 제안 목록 조회
pub async fn get_suggestions(
    Query(_params): Query<HashMap<String, String>>,
    Extension(_cache): Extension<Arc<ApiCache>>,
) -> Result<Json<Vec<Suggestion>>, StatusCode> {
    let muse_dir = muse_data_dir();
    let suggestions_path = muse_dir.join("suggestions.jsonl");

    if !suggestions_path.exists() {
        return Ok(Json(vec![]));
    }

    let suggestions = fs::read_to_string(&suggestions_path)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .lines()
        .filter(|line| !line.trim().is_empty())
        .filter_map(|line| {
            let val: serde_json::Value = serde_json::from_str(line).ok()?;
            Some(Suggestion {
                id: val
                    .get("id")
                    .and_then(|i| i.as_str())
                    .unwrap_or("")
                    .to_string(),
                suggestion_type: val
                    .get("type")
                    .and_then(|t| t.as_str())
                    .unwrap_or("")
                    .to_string(),
                title: val
                    .get("title")
                    .and_then(|t| t.as_str())
                    .unwrap_or("")
                    .to_string(),
                description: val
                    .get("description")
                    .and_then(|d| d.as_str())
                    .unwrap_or("")
                    .to_string(),
                confidence: val
                    .get("confidence")
                    .and_then(|c| c.as_f64())
                    .unwrap_or(0.0),
                created_at: val
                    .get("created")
                    .and_then(|c| c.as_str())
                    .unwrap_or("")
                    .to_string(),
            })
        })
        .collect();

    Ok(Json(suggestions))
}

/// 제안 수락
pub async fn accept_suggestion(
    Path(_id): Path<String>,
    Extension(_cache): Extension<Arc<ApiCache>>,
) -> Result<StatusCode, StatusCode> {
    // TODO: 실제 MUSE feedback 시스템과 연동
    Ok(StatusCode::OK)
}

/// 제안 거부
pub async fn reject_suggestion(
    Path(_id): Path<String>,
    Extension(_cache): Extension<Arc<ApiCache>>,
) -> Result<StatusCode, StatusCode> {
    // TODO: 실제 MUSE feedback 시스템과 연동
    Ok(StatusCode::OK)
}

/// 규칙 목록 조회
pub async fn get_rules(
    Extension(_cache): Extension<Arc<ApiCache>>,
) -> Result<Json<Vec<Rule>>, StatusCode> {
    // TODO: 실제 MUSE 규칙 저장소와 연동
    Ok(Json(vec![]))
}

/// 규칙 추가
pub async fn add_rule(
    Extension(_cache): Extension<Arc<ApiCache>>,
) -> Result<Json<Rule>, StatusCode> {
    // TODO: 실제 MUSE 규칙 저장소와 연동
    Err(StatusCode::NOT_IMPLEMENTED)
}

/// 규칙 삭제
pub async fn remove_rule(
    Path(_id): Path<String>,
    Extension(_cache): Extension<Arc<ApiCache>>,
) -> Result<StatusCode, StatusCode> {
    // TODO: 실제 MUSE 규칙 저장소와 연동
    Ok(StatusCode::OK)
}

/// 규칙 활성화
pub async fn enable_rule(
    Path(_id): Path<String>,
    Extension(_cache): Extension<Arc<ApiCache>>,
) -> Result<StatusCode, StatusCode> {
    // TODO: 실제 MUSE 규칙 저장소와 연동
    Ok(StatusCode::OK)
}

/// 규칙 비활성화
pub async fn disable_rule(
    Path(_id): Path<String>,
    Extension(_cache): Extension<Arc<ApiCache>>,
) -> Result<StatusCode, StatusCode> {
    // TODO: 실제 MUSE 규칙 저장소와 연동
    Ok(StatusCode::OK)
}

/// 에러 목록 조회
pub async fn get_errors(
    Extension(_cache): Extension<Arc<ApiCache>>,
) -> Result<Json<Vec<ErrorEntry>>, StatusCode> {
    // TODO: 실제 MUSE 에러 저장소와 연동
    Ok(Json(vec![]))
}

/// 에러 상세 조회
pub async fn get_error(
    Path(_id): Path<String>,
    Extension(_cache): Extension<Arc<ApiCache>>,
) -> Result<Json<ErrorEntry>, StatusCode> {
    // TODO: 실제 MUSE 에러 저장소와 연동
    Err(StatusCode::NOT_FOUND)
}

/// 에러 훅 생성
pub async fn generate_error_hook(
    Path(_id): Path<String>,
    Extension(_cache): Extension<Arc<ApiCache>>,
) -> Result<Json<Rule>, StatusCode> {
    // TODO: 실제 MUSE 훅 생성기와 연동
    Err(StatusCode::NOT_IMPLEMENTED)
}

/// 메모리 요약 조회
pub async fn get_memory_summary(
    Extension(_cache): Extension<Arc<ApiCache>>,
) -> Result<Json<MemorySummary>, StatusCode> {
    let muse_dir = muse_data_dir();

    // Count items in each data file
    let mut total_sessions = 0i64;
    let mut memory_size = 0i64;
    let mut recent_sessions = Vec::new();

    // Count context items (each line is a session/context entry)
    let context_file = muse_dir.join("context.jsonl");
    if context_file.exists() {
        if let Ok(metadata) = fs::metadata(&context_file) {
            memory_size += metadata.len() as i64;
        }
        if let Ok(content) = fs::read_to_string(&context_file) {
            let count = content.lines().filter(|l| !l.is_empty()).count() as i64;
            total_sessions += count;

            // Extract recent sessions
            for line in content.lines().filter(|l| !l.is_empty()).take(10) {
                if let Ok(ctx) = serde_json::from_str::<serde_json::Value>(line) {
                    let date = ctx
                        .get("created_at")
                        .and_then(|v| v.as_str())
                        .unwrap_or("unknown")
                        .to_string();
                    let layer = ctx
                        .get("layer")
                        .and_then(|v| v.as_str())
                        .unwrap_or("unknown")
                        .to_string();
                    recent_sessions.push(SessionSummary {
                        date,
                        tasks: vec![layer],
                        problems_solved: vec![],
                        learnings: vec![],
                    });
                }
            }
        }
    }

    // Count instincts
    let instincts_file = muse_dir.join("instincts.jsonl");
    if instincts_file.exists() {
        if let Ok(metadata) = fs::metadata(&instincts_file) {
            memory_size += metadata.len() as i64;
        }
    }

    // Count suggestions
    let suggestions_file = muse_dir.join("suggestions.jsonl");
    if suggestions_file.exists() {
        if let Ok(metadata) = fs::metadata(&suggestions_file) {
            memory_size += metadata.len() as i64;
        }
    }

    // Count memory.md if exists
    let memory_md = muse_dir.join("memory.md");
    if memory_md.exists() {
        if let Ok(metadata) = fs::metadata(&memory_md) {
            memory_size += metadata.len() as i64;
        }
    }

    // Sort recent_sessions by date descending
    recent_sessions.sort_by(|a, b| b.date.cmp(&a.date));
    recent_sessions.truncate(5);

    Ok(Json(MemorySummary {
        total_sessions,
        recent_sessions,
        memory_size,
    }))
}

/// Markdown 내용 조회
pub async fn get_markdown(
    Path(memory_type): Path<String>,
    Extension(_cache): Extension<Arc<ApiCache>>,
) -> Result<Html<String>, StatusCode> {
    let muse_dir = muse_data_dir();

    let filename = match memory_type.as_str() {
        "soul" => "SOUL.md",
        "memory" => "MEMORY.md",
        "heartbeat" => "HEARTBEAT.md",
        _ => return Err(StatusCode::NOT_FOUND),
    };

    let file_path = muse_dir.join(filename);

    if !file_path.exists() {
        // 파일이 없으면 기본 콘텐츠 반환
        let default_content = match memory_type.as_str() {
            "soul" => "# SOUL.md\n\n## 정체성\n\n이 프로젝트의 핵심 가치와 원칙을 정의합니다.\n\n",
            "memory" => "# MEMORY.md\n\n## 기억\n\n세션 간 지속되는 학습 내용을 기록합니다.\n\n",
            "heartbeat" => {
                "# HEARTBEAT.md\n\n## 활동 로그\n\n최근 활동과 변경사항을 추적합니다.\n\n"
            }
            _ => return Err(StatusCode::NOT_FOUND),
        };
        return Ok(Html(default_content.to_string()));
    }

    match fs::read_to_string(&file_path) {
        Ok(content) => Ok(Html(content)),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

/// Markdown 업데이트
pub async fn update_markdown(
    Path(memory_type): Path<String>,
    Extension(_cache): Extension<Arc<ApiCache>>,
    body: String,
) -> Result<StatusCode, StatusCode> {
    let muse_dir = muse_data_dir();

    let filename = match memory_type.as_str() {
        "soul" => "SOUL.md",
        "memory" => "MEMORY.md",
        "heartbeat" => "HEARTBEAT.md",
        _ => return Err(StatusCode::NOT_FOUND),
    };

    let file_path = muse_dir.join(filename);

    // Parse JSON body to extract content
    #[derive(serde::Deserialize)]
    struct UpdateRequest {
        content: String,
    }

    let update: UpdateRequest = serde_json::from_str(&body).map_err(|_| StatusCode::BAD_REQUEST)?;

    // Ensure parent directory exists
    if let Some(parent) = file_path.parent() {
        if !parent.exists() {
            let _ = fs::create_dir_all(parent);
        }
    }

    match fs::write(&file_path, &update.content) {
        Ok(_) => Ok(StatusCode::OK),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

/// 메모리 검색
pub async fn search_memory(
    Query(_params): Query<HashMap<String, String>>,
    Extension(_cache): Extension<Arc<ApiCache>>,
) -> Result<Json<ContextSearchResult>, StatusCode> {
    // TODO: 실제 MUSE 검색과 연동
    Ok(Json(ContextSearchResult {
        items: vec![],
        total_found: 0,
        search_time_ms: 0,
        layers_queried: vec![],
    }))
}

/// 컨텍스트 검색
pub async fn search_context(
    Query(_params): Query<ContextSearchParams>,
    Extension(_cache): Extension<Arc<ApiCache>>,
) -> Result<Json<ContextSearchResult>, StatusCode> {
    // TODO: 실제 MUSE 컨텍스트 검색과 연동
    Ok(Json(ContextSearchResult {
        items: vec![],
        total_found: 0,
        search_time_ms: 0,
        layers_queried: vec![],
    }))
}

/// 도메인 목록 조회
pub async fn get_domains(
    Extension(_cache): Extension<Arc<ApiCache>>,
) -> Result<Json<Vec<DomainInfo>>, StatusCode> {
    // TODO: 실제 MUSE 도메인 클러스터링과 연동
    Ok(Json(vec![
        DomainInfo {
            name: "code-style".to_string(),
            count: 0,
        },
        DomainInfo {
            name: "testing".to_string(),
            count: 0,
        },
        DomainInfo {
            name: "git".to_string(),
            count: 0,
        },
    ]))
}

/// 도메인 진화
pub async fn evolve_domain(
    Path(_domain): Path<String>,
    Extension(_cache): Extension<Arc<ApiCache>>,
) -> Result<Json<Suggestion>, StatusCode> {
    // TODO: 실제 MUSE 진화 생성기와 연동
    Err(StatusCode::NOT_IMPLEMENTED)
}
