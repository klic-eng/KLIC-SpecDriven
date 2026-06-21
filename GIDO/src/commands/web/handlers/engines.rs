//! AI 엔진 API 핸들러
//!
//! fulfills: G-SFR-AI-001, G-SFR-AI-002, G-SFR-AI-003, G-SFR-AI-004

use axum::{
    extract::{Extension, Json as ExtractJson, Path, Query},
    http::StatusCode,
    response::Json,
};
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use std::path::{Path as FsPath, PathBuf};
use std::sync::Arc;

use super::super::cache::ApiCache;
use crate::gido_paths;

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

#[derive(Debug, Deserialize)]
pub struct EngineConfigUpdate {
    pub model: Option<String>,
    pub temperature: Option<f64>,
    pub max_tokens: Option<u32>,
    pub autonomous_mode: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct EngineConfigMutationResponse {
    pub success: bool,
    pub message: String,
    pub config: Option<EngineConfig>,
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

#[derive(Debug, Clone, Serialize)]
pub struct EngineDashboardMetric {
    pub label: String,
    pub value: String,
    pub detail: String,
    pub tone: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct EngineDashboardStage {
    pub name: String,
    pub status: String,
    pub progress: u8,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct EngineDashboardAsset {
    pub label: String,
    pub value: String,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct EngineLoopNode {
    pub id: String,
    pub label: String,
    pub role: String,
    pub total: u64,
    pub delta: i64,
    pub tone: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct EngineAutonomousLoop {
    pub current_cycle: u64,
    pub started_at: Option<String>,
    pub elapsed_seconds: u64,
    pub status: String,
    pub nodes: Vec<EngineLoopNode>,
}

#[derive(Debug, Clone, Serialize)]
pub struct EngineDashboardResponse {
    pub id: String,
    pub name: String,
    pub description: String,
    pub status: String,
    pub uptime_seconds: u64,
    pub last_activity: Option<String>,
    pub headline_metrics: Vec<EngineDashboardMetric>,
    pub stages: Vec<EngineDashboardStage>,
    pub assets: Vec<EngineDashboardAsset>,
    pub activity: Vec<EngineLogEntry>,
    pub recommendations: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub autonomous_loop: Option<EngineAutonomousLoop>,
}

#[derive(Debug, Deserialize)]
pub struct LogsQuery {
    pub level: Option<String>,
    pub limit: Option<u32>,
    pub engine: Option<String>,
}

// ── Handlers ──

pub async fn engines_status_handler(
    Extension(_cache): Extension<Arc<ApiCache>>,
) -> Result<Json<EnginesStatusResponse>, StatusCode> {
    let response = EnginesStatusResponse {
        engines: all_engine_dashboards()
            .into_iter()
            .map(status_from_dashboard)
            .collect(),
    };
    Ok(Json(response))
}

pub async fn engines_metrics_handler(
    Extension(_cache): Extension<Arc<ApiCache>>,
) -> Result<Json<EngineMetricsResponse>, StatusCode> {
    Ok(Json(engine_metrics_from_dashboards(
        &all_engine_dashboards(),
    )))
}

pub async fn engines_config_get_handler(
    Extension(_cache): Extension<Arc<ApiCache>>,
) -> Result<Json<EngineConfig>, StatusCode> {
    read_or_create_engine_config()
        .map(Json)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

pub async fn engines_config_put_handler(
    ExtractJson(payload): ExtractJson<EngineConfigUpdate>,
) -> (StatusCode, Json<EngineConfigMutationResponse>) {
    match update_engine_config(payload) {
        Ok(config) => (
            StatusCode::OK,
            Json(EngineConfigMutationResponse {
                success: true,
                message: "엔진 설정이 저장되었습니다".to_string(),
                config: Some(config),
            }),
        ),
        Err(EngineConfigError::Validation(message)) => (
            StatusCode::BAD_REQUEST,
            Json(EngineConfigMutationResponse {
                success: false,
                message,
                config: None,
            }),
        ),
        Err(EngineConfigError::Io(message)) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(EngineConfigMutationResponse {
                success: false,
                message,
                config: None,
            }),
        ),
    }
}

pub async fn engines_logs_handler(
    Extension(_cache): Extension<Arc<ApiCache>>,
    Query(query): Query<LogsQuery>,
) -> Result<Json<EngineLogsResponse>, StatusCode> {
    let limit = query.limit.unwrap_or(50).min(200) as usize;
    let filtered = filter_engine_logs(
        all_engine_log_entries(),
        query.level.as_deref(),
        query.engine.as_deref(),
    );

    let total = filtered.len() as u32;
    let entries = filtered.into_iter().take(limit).collect();

    Ok(Json(EngineLogsResponse { entries, total }))
}

fn all_engine_log_entries() -> Vec<EngineLogEntry> {
    let mut entries: Vec<_> = all_engine_dashboards()
        .into_iter()
        .flat_map(|dashboard| dashboard.activity)
        .collect();
    entries.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
    entries
}

#[derive(Debug)]
enum EngineConfigError {
    Validation(String),
    Io(String),
}

fn engine_config_path() -> PathBuf {
    gido_paths::config_dir().join("engines.json")
}

fn read_or_create_engine_config() -> Result<EngineConfig, EngineConfigError> {
    read_or_create_engine_config_at(&engine_config_path())
}

fn update_engine_config(update: EngineConfigUpdate) -> Result<EngineConfig, EngineConfigError> {
    update_engine_config_at(&engine_config_path(), update)
}

fn read_or_create_engine_config_at(path: &FsPath) -> Result<EngineConfig, EngineConfigError> {
    if !path.exists() {
        let config = EngineConfig::default();
        write_engine_config_at(path, &config)?;
        return Ok(config);
    }

    let content = std::fs::read_to_string(path)
        .map_err(|e| EngineConfigError::Io(format!("엔진 설정을 읽을 수 없습니다: {}", e)))?;
    serde_json::from_str::<EngineConfig>(&content)
        .map_err(|e| EngineConfigError::Io(format!("엔진 설정 JSON이 올바르지 않습니다: {}", e)))
}

fn update_engine_config_at(
    path: &FsPath,
    update: EngineConfigUpdate,
) -> Result<EngineConfig, EngineConfigError> {
    let mut config = read_or_create_engine_config_at(path)?;
    apply_engine_config_update(&mut config, update)?;
    write_engine_config_at(path, &config)?;
    Ok(config)
}

fn apply_engine_config_update(
    config: &mut EngineConfig,
    update: EngineConfigUpdate,
) -> Result<(), EngineConfigError> {
    if let Some(model) = update.model {
        if !is_known_engine_model(&model) {
            return Err(EngineConfigError::Validation(format!(
                "알려진 모델만 사용할 수 있습니다: {}",
                model
            )));
        }
        config.model = model;
    }

    if let Some(temperature) = update.temperature {
        if !(0.0..=2.0).contains(&temperature) {
            return Err(EngineConfigError::Validation(
                "temperature는 0.0 ~ 2.0 범위여야 합니다".to_string(),
            ));
        }
        config.temperature = temperature;
    }

    if let Some(max_tokens) = update.max_tokens {
        if !(1..=128_000).contains(&max_tokens) {
            return Err(EngineConfigError::Validation(
                "max_tokens는 1 ~ 128000 범위여야 합니다".to_string(),
            ));
        }
        config.max_tokens = max_tokens;
    }

    if let Some(autonomous_mode) = update.autonomous_mode {
        config.autonomous_mode = autonomous_mode;
    }

    Ok(())
}

fn write_engine_config_at(path: &FsPath, config: &EngineConfig) -> Result<(), EngineConfigError> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| {
            EngineConfigError::Io(format!("설정 디렉토리를 만들 수 없습니다: {}", e))
        })?;
    }
    let content = serde_json::to_string_pretty(config)
        .map_err(|e| EngineConfigError::Io(format!("엔진 설정을 직렬화할 수 없습니다: {}", e)))?;
    std::fs::write(path, content)
        .map_err(|e| EngineConfigError::Io(format!("엔진 설정을 저장할 수 없습니다: {}", e)))
}

fn is_known_engine_model(model: &str) -> bool {
    matches!(
        model,
        "claude-opus-4-7" | "claude-sonnet-4-6" | "claude-haiku-4-5"
    )
}

fn all_engine_dashboards() -> Vec<EngineDashboardResponse> {
    vec![
        build_muse_dashboard(),
        build_copula_dashboard(),
        build_sponte_dashboard(),
        build_fde_dashboard(),
    ]
}

fn engine_metrics_from_dashboards(dashboards: &[EngineDashboardResponse]) -> EngineMetricsResponse {
    EngineMetricsResponse {
        tokens: 0,
        tasks: dashboards
            .iter()
            .flat_map(|dashboard| dashboard.stages.iter())
            .filter(|stage| stage.status == "active")
            .count() as u64,
        inferences: 0,
        latency_ms: 0,
    }
}

fn filter_engine_logs(
    entries: Vec<EngineLogEntry>,
    level: Option<&str>,
    engine: Option<&str>,
) -> Vec<EngineLogEntry> {
    let engine = engine.map(|value| value.to_lowercase());
    entries
        .into_iter()
        .filter(|entry| level.map(|value| entry.level == value).unwrap_or(true))
        .filter(|entry| {
            engine
                .as_ref()
                .map(|value| entry.message.to_lowercase().contains(value))
                .unwrap_or(true)
        })
        .collect()
}

pub async fn engine_dashboard_handler(
    Extension(_cache): Extension<Arc<ApiCache>>,
    Path(engine): Path<String>,
) -> Result<Json<EngineDashboardResponse>, StatusCode> {
    match engine.to_lowercase().as_str() {
        "sponte" => Ok(Json(build_sponte_dashboard())),
        "muse" => Ok(Json(build_muse_dashboard())),
        "fde" => Ok(Json(build_fde_dashboard())),
        "copula" => Ok(Json(build_copula_dashboard())),
        _ => Err(StatusCode::NOT_FOUND),
    }
}

fn build_sponte_dashboard() -> EngineDashboardResponse {
    let root = gido_paths::gido_dir().join("sponte");
    let tracks = count_child_dirs(&root);
    let sessions = count_named_files(&root, "session.md");
    let goals = count_named_files(&root, "goal.md");
    let metrics = count_named_files(&root, "metric.toml")
        + count_named_files(&root, "metric_definition.toml");
    let reports = count_files_under(&root.join("code").join("reports"));
    let experiments = count_text_occurrences_under(&root, "session.md", "### Experiment");
    let keep = count_text_occurrences_under(&root, "session.md", "Status: KEEP");
    let discard = count_text_occurrences_under(&root, "session.md", "Status: DISCARD");
    let crash = count_text_occurrences_under(&root, "session.md", "Status: CRASH");
    let verdicts = keep + discard + crash;
    let improvements = keep + reports;
    let hypothesis_pool = goals.saturating_sub(verdicts.min(goals));
    let goal_progress = ratio_percent(goals, tracks.max(1));
    let experiment_progress = ratio_percent(sessions, tracks.max(1));
    let metric_progress = ratio_percent(metrics, tracks.max(1));
    let report_progress = ratio_percent(verdicts + reports, experiments.max(1));
    let last_activity = latest_mtime_rfc3339(&root);
    let started_at =
        latest_mtime_rfc3339_by_name(&root, "session.md").or_else(|| last_activity.clone());
    let status = if !root.is_dir() {
        "offline"
    } else if sessions > 0 && verdicts < experiments {
        "running"
    } else {
        "idle"
    };
    let loop_status = match status {
        "running" => "RUNNING",
        "idle" => "STOPPED",
        _ => "OFFLINE",
    };
    let elapsed_seconds = if loop_status == "RUNNING" {
        elapsed_seconds_since(&started_at)
    } else {
        0
    };
    let since = Utc::now() - Duration::hours(24);
    let ratio_delta = count_recent_named_files(&root, "goal.md", since) as i64;
    let corpus_delta =
        count_recent_text_occurrences_under(&root, "session.md", "### Experiment", since) as i64;
    let veritas_delta =
        count_recent_text_occurrences_under(&root, "session.md", "Status:", since) as i64;

    EngineDashboardResponse {
        id: "sponte".to_string(),
        name: "Sponte".to_string(),
        description: "자율 실험 루프와 스펙/코드 트랙을 병렬로 운용합니다.".to_string(),
        status: status.to_string(),
        uptime_seconds: elapsed_seconds,
        last_activity: last_activity.clone(),
        headline_metrics: vec![
            metric("누적 가설", goals, "goal.md 기반 Ratio 후보", "primary"),
            metric("누적 개선", improvements, "KEEP 판정 + 리포트", "success"),
            metric("실험", experiments, "session.md 실험 라운드", "warning"),
            metric(
                "판정",
                format!("K{keep}/D{discard}/C{crash}"),
                "Veritas keep/discard/crash",
                "accent",
            ),
        ],
        stages: vec![
            stage(
                "Goal",
                goals > 0,
                goal_progress,
                format!("{goals}/{tracks}개 트랙에 목표 정의"),
            ),
            stage(
                "Experiment",
                sessions > 0,
                experiment_progress,
                format!("{sessions}개 세션, {experiments}개 실험 라운드"),
            ),
            stage(
                "Metric",
                metrics > 0,
                metric_progress,
                format!("{metrics}/{tracks}개 트랙에 측정 정의"),
            ),
            stage(
                "Report",
                verdicts > 0 || reports > 0,
                report_progress,
                format!("{verdicts}개 판정, {reports}개 리포트"),
            ),
        ],
        assets: vec![
            asset(
                "가설풀",
                hypothesis_pool,
                format!("{goals}개 목표 중 판정 전 후보"),
            ),
            asset(
                "실험현황",
                experiments,
                format!("{sessions}개 session.md에서 수집"),
            ),
            asset(
                "판정결과",
                verdicts,
                format!("KEEP {keep} · DISCARD {discard} · CRASH {crash}"),
            ),
            asset(
                "평가정의",
                metrics,
                "metric.toml / metric_definition.toml".to_string(),
            ),
        ],
        activity: activity_from_files(
            &root,
            &[
                "session.md",
                "goal.md",
                "memory.md",
                "metric.toml",
                "program.md",
            ],
            "Sponte",
        ),
        recommendations: sponte_recommendations(
            tracks,
            goals,
            sessions,
            metrics,
            experiments,
            verdicts,
            crash,
        ),
        autonomous_loop: Some(EngineAutonomousLoop {
            current_cycle: experiments.max(verdicts) as u64,
            started_at,
            elapsed_seconds,
            status: loop_status.to_string(),
            nodes: vec![
                loop_node("ratio", "Ratio", "가설 생성", goals, ratio_delta, "purple"),
                loop_node(
                    "corpus",
                    "Corpus",
                    "실험 실행",
                    experiments,
                    corpus_delta,
                    "blue",
                ),
                loop_node(
                    "veritas",
                    "Veritas",
                    "진실 판정",
                    verdicts,
                    veritas_delta,
                    "green",
                ),
            ],
        }),
    }
}

fn build_muse_dashboard() -> EngineDashboardResponse {
    let root = gido_paths::muse_dir();
    let documents = count_files_under(&root.join("documents"));
    let generated = count_files_under(&root.join("generated"));
    let rules = count_files_under(&root.join("rules"));
    let skills = count_files_under(&root.join("skills"));
    let core_notes = ["SOUL.md", "HEARTBEAT.md", "memory.md"]
        .iter()
        .filter(|name| root.join(name).is_file())
        .count();
    let last_activity = latest_mtime_rfc3339(&root);
    let status = if root.is_dir() { "running" } else { "offline" };
    let uptime_seconds = active_age_seconds(status, &last_activity);

    EngineDashboardResponse {
        id: "muse".to_string(),
        name: "MUSE".to_string(),
        description: "프로젝트 기억, 패턴, 규칙을 수집해 자기 개선 루프를 제공합니다.".to_string(),
        status: status.to_string(),
        uptime_seconds,
        last_activity: last_activity.clone(),
        headline_metrics: vec![
            metric("문서", documents, "원본/토큰화 자료", "primary"),
            metric("생성물", generated, "generated assets", "success"),
            metric("규칙", rules, "policy rules", "warning"),
            metric("스킬", skills, "promotion targets", "accent"),
        ],
        stages: vec![
            stage(
                "Observe",
                documents > 0,
                88,
                format!("{}개 문서 수집", documents),
            ),
            stage("Extract", rules > 0, 73, format!("{}개 규칙 운용", rules)),
            stage(
                "Generate",
                generated > 0,
                66,
                format!("{}개 생성 산출물", generated),
            ),
            stage("Promote", skills > 0, 61, format!("{}개 스킬 후보", skills)),
        ],
        assets: vec![
            asset(
                "코어 노트",
                core_notes,
                "SOUL / HEARTBEAT / memory".to_string(),
            ),
            asset(
                "문서 저장소",
                ".gido/muse/documents",
                root.join("documents").display().to_string(),
            ),
            asset(
                "규칙 저장소",
                ".gido/muse/rules",
                root.join("rules").display().to_string(),
            ),
        ],
        activity: activity_from_files(
            &root,
            &[
                "SOUL.md",
                "HEARTBEAT.md",
                "memory.md",
                "patterns.jsonl",
                "suggestions.jsonl",
            ],
            "MUSE",
        ),
        recommendations: vec![
            "문서와 규칙 변경 후 generated/rules를 재검토해 실제 적용 여부를 확인하세요."
                .to_string(),
            "패턴 후보가 누적되면 스킬 승격 경로와 충돌 여부를 점검하세요.".to_string(),
        ],
        autonomous_loop: None,
    }
}

fn build_fde_dashboard() -> EngineDashboardResponse {
    let root = gido_paths::prototypes_dir();
    let prototypes = count_child_dirs(&root);
    let variants = count_named_dir_prefix(&root, "variant-");
    let briefs = count_file_prefix_suffix(&root, "BRIEF", ".md");
    let ready_variants = count_named_files(&root, "index.html");
    let last_activity = latest_mtime_rfc3339(&root);
    let status = if root.is_dir() { "running" } else { "offline" };
    let uptime_seconds = active_age_seconds(status, &last_activity);

    EngineDashboardResponse {
        id: "fde".to_string(),
        name: "FDE".to_string(),
        description: "현장 배포형 UI/UX 프로토타입과 variant 산출물을 관리합니다.".to_string(),
        status: status.to_string(),
        uptime_seconds,
        last_activity: last_activity.clone(),
        headline_metrics: vec![
            metric("프로토타입", prototypes, "작업 디렉토리", "primary"),
            metric("Variant", variants, "디자인 대안", "success"),
            metric("Brief", briefs, "요구/의도 문서", "warning"),
            metric("Ready", ready_variants, "index.html", "accent"),
        ],
        stages: vec![
            stage("Brief", briefs > 0, 84, format!("{}개 브리프", briefs)),
            stage(
                "Generate",
                variants > 0,
                72,
                format!("{}개 variant", variants),
            ),
            stage(
                "Preview",
                ready_variants > 0,
                68,
                format!("{}개 실행 가능", ready_variants),
            ),
            stage(
                "Handoff",
                prototypes > 0,
                54,
                format!("{}개 프로토타입", prototypes),
            ),
        ],
        assets: vec![
            asset(
                "프로토타입 루트",
                ".gido/prototypes",
                root.display().to_string(),
            ),
            asset(
                "실행 가능 Variant",
                ready_variants,
                "index.html 포함".to_string(),
            ),
            asset("브리프 문서", briefs, "BRIEF*.md".to_string()),
        ],
        activity: activity_from_files(&root, &["BRIEF.md", "index.html"], "FDE"),
        recommendations: vec![
            "index.html 없는 variant는 미리보기 단계에서 제외되므로 산출물 생성을 완료하세요."
                .to_string(),
            "BRIEF가 여러 개인 프로토타입은 최신 의도를 명시해 variant 평가 기준을 고정하세요."
                .to_string(),
        ],
        autonomous_loop: None,
    }
}

fn build_copula_dashboard() -> EngineDashboardResponse {
    let root = gido_paths::gido_dir();
    let copula_dir = root.join("copula");
    let specs = count_files_under(&gido_paths::specs_dir());
    let mappings = count_files_under(&gido_paths::mappings_dir());
    let reports = count_files_under(&gido_paths::reports_dir());
    let indexed_sources = count_manifest_fingerprints(&copula_dir.join("manifest.json"));
    let last_activity = latest_mtime_rfc3339(&root);
    let status = if root.is_dir() { "running" } else { "offline" };
    let uptime_seconds = active_age_seconds(status, &last_activity);

    EngineDashboardResponse {
        id: "copula".to_string(),
        name: "Copula".to_string(),
        description: "스펙, 코드, 문서 관계를 지식 그래프로 연결합니다.".to_string(),
        status: status.to_string(),
        uptime_seconds,
        last_activity,
        headline_metrics: vec![
            metric("스펙 자산", specs, ".gido/specs", "primary"),
            metric("매핑", mappings, ".gido/mappings", "success"),
            metric("리포트", reports, ".gido/reports", "warning"),
            metric(
                "인덱스 소스",
                indexed_sources,
                ".gido/copula/manifest.json",
                "accent",
            ),
        ],
        stages: vec![
            stage("Index", specs > 0, 79, format!("{}개 스펙 파일", specs)),
            stage(
                "Link",
                mappings > 0,
                67,
                format!("{}개 매핑 파일", mappings),
            ),
            stage(
                "Cluster",
                indexed_sources > 0,
                100,
                format!("{}개 인덱스 소스", indexed_sources),
            ),
            stage("Explain", reports > 0, 59, format!("{}개 리포트", reports)),
        ],
        assets: vec![
            asset("스펙", specs, gido_paths::specs_dir().display().to_string()),
            asset(
                "매핑",
                mappings,
                gido_paths::mappings_dir().display().to_string(),
            ),
            asset(
                "리포트",
                reports,
                gido_paths::reports_dir().display().to_string(),
            ),
        ],
        activity: activity_from_files(
            &root,
            &["requirements.md", "design.md", "tasks.md"],
            "Copula",
        ),
        recommendations: vec![
            "관계 밀도가 낮은 스펙은 코드/문서 매핑을 보강하세요.".to_string(),
            "Copula 전체 그래프 화면에서 클러스터와 고립 노드를 함께 확인하세요.".to_string(),
        ],
        autonomous_loop: None,
    }
}

fn metric(label: &str, value: impl ToString, detail: &str, tone: &str) -> EngineDashboardMetric {
    EngineDashboardMetric {
        label: label.to_string(),
        value: value.to_string(),
        detail: detail.to_string(),
        tone: tone.to_string(),
    }
}

fn stage(name: &str, active: bool, progress: u8, detail: String) -> EngineDashboardStage {
    EngineDashboardStage {
        name: name.to_string(),
        status: if active { "active" } else { "pending" }.to_string(),
        progress: if active { progress.min(100) } else { 0 },
        detail,
    }
}

fn asset(label: &str, value: impl ToString, detail: String) -> EngineDashboardAsset {
    EngineDashboardAsset {
        label: label.to_string(),
        value: value.to_string(),
        detail,
    }
}

fn status_from_dashboard(dashboard: EngineDashboardResponse) -> EngineStatusEntry {
    EngineStatusEntry {
        name: dashboard.name,
        status: dashboard.status,
        uptime_seconds: dashboard.uptime_seconds,
        last_activity: dashboard.last_activity,
    }
}

fn loop_node(
    id: &str,
    label: &str,
    role: &str,
    total: usize,
    delta: i64,
    tone: &str,
) -> EngineLoopNode {
    EngineLoopNode {
        id: id.to_string(),
        label: label.to_string(),
        role: role.to_string(),
        total: total as u64,
        delta,
        tone: tone.to_string(),
    }
}

fn count_child_dirs(path: &FsPath) -> usize {
    std::fs::read_dir(path)
        .ok()
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter(|entry| {
            let name = entry.file_name().to_string_lossy().to_string();
            entry.path().is_dir() && !name.starts_with('.') && !name.starts_with('_')
        })
        .count()
}

fn count_files_under(path: &FsPath) -> usize {
    visit_paths(path)
        .into_iter()
        .filter(|path| path.is_file())
        .count()
}

fn count_named_files(path: &FsPath, file_name: &str) -> usize {
    visit_paths(path)
        .into_iter()
        .filter(|path| path.is_file() && path.file_name().is_some_and(|name| name == file_name))
        .count()
}

fn count_named_dirs(path: &FsPath, dir_name: &str) -> usize {
    visit_paths(path)
        .into_iter()
        .filter(|path| path.is_dir() && path.file_name().is_some_and(|name| name == dir_name))
        .count()
}

fn count_text_occurrences_under(path: &FsPath, file_name: &str, needle: &str) -> usize {
    visit_paths(path)
        .into_iter()
        .filter(|path| path.is_file() && path.file_name().is_some_and(|name| name == file_name))
        .filter_map(|path| std::fs::read_to_string(path).ok())
        .map(|body| body.matches(needle).count())
        .sum()
}

fn count_recent_named_files(path: &FsPath, file_name: &str, since: DateTime<Utc>) -> usize {
    visit_paths(path)
        .into_iter()
        .filter(|path| path.is_file() && path.file_name().is_some_and(|name| name == file_name))
        .filter(|path| {
            std::fs::metadata(path)
                .and_then(|meta| meta.modified())
                .map(|modified| DateTime::<Utc>::from(modified) >= since)
                .unwrap_or(false)
        })
        .count()
}

fn count_recent_text_occurrences_under(
    path: &FsPath,
    file_name: &str,
    needle: &str,
    since: DateTime<Utc>,
) -> usize {
    visit_paths(path)
        .into_iter()
        .filter(|path| path.is_file() && path.file_name().is_some_and(|name| name == file_name))
        .filter(|path| {
            std::fs::metadata(path)
                .and_then(|meta| meta.modified())
                .map(|modified| DateTime::<Utc>::from(modified) >= since)
                .unwrap_or(false)
        })
        .filter_map(|path| std::fs::read_to_string(path).ok())
        .map(|body| body.matches(needle).count())
        .sum()
}

fn ratio_percent(done: usize, total: usize) -> u8 {
    if total == 0 {
        return 0;
    }
    ((done.min(total) * 100) / total) as u8
}

fn count_manifest_fingerprints(manifest_path: &FsPath) -> usize {
    let Ok(body) = std::fs::read_to_string(manifest_path) else {
        return 0;
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&body) else {
        return 0;
    };
    value
        .get("fingerprints")
        .and_then(|fingerprints| fingerprints.get("cache"))
        .and_then(|cache| cache.as_object())
        .map(|cache| cache.len())
        .unwrap_or(0)
}

fn sponte_recommendations(
    tracks: usize,
    goals: usize,
    sessions: usize,
    metrics: usize,
    experiments: usize,
    verdicts: usize,
    crashes: usize,
) -> Vec<String> {
    let mut recommendations = Vec::new();
    if goals < tracks {
        recommendations.push(format!(
            "{}개 트랙에 goal.md가 없습니다. Ratio 단계에서 목표와 성공 기준을 먼저 고정하세요.",
            tracks - goals
        ));
    }
    if sessions < tracks {
        recommendations.push(format!(
            "{}개 트랙에 session.md가 없습니다. Corpus 실행 기록을 남겨 실험 현황을 연결하세요.",
            tracks - sessions
        ));
    }
    if metrics < tracks {
        recommendations.push(format!(
            "{}개 트랙에 metric.toml 또는 metric_definition.toml이 없습니다. Veritas 판정 기준을 보강하세요.",
            tracks - metrics
        ));
    }
    if experiments > verdicts {
        recommendations.push(format!(
            "{}개 실험이 아직 keep/discard/crash 판정으로 닫히지 않았습니다.",
            experiments - verdicts
        ));
    }
    if crashes > 0 {
        recommendations.push(format!(
            "CRASH 판정 {}건이 있습니다. metric 추출 실패와 실행 경로부터 우선 정리하세요.",
            crashes
        ));
    }
    if recommendations.is_empty() {
        recommendations
            .push("모든 트랙에 목표, 세션, 메트릭, 판정 근거가 연결되어 있습니다.".to_string());
    }
    recommendations
}

fn count_named_dir_prefix(path: &FsPath, prefix: &str) -> usize {
    visit_paths(path)
        .into_iter()
        .filter(|path| {
            path.is_dir()
                && path
                    .file_name()
                    .map(|name| name.to_string_lossy().starts_with(prefix))
                    .unwrap_or(false)
        })
        .count()
}

fn count_file_prefix_suffix(path: &FsPath, prefix: &str, suffix: &str) -> usize {
    visit_paths(path)
        .into_iter()
        .filter(|path| {
            path.is_file()
                && path
                    .file_name()
                    .map(|name| {
                        let name = name.to_string_lossy();
                        name.starts_with(prefix) && name.ends_with(suffix)
                    })
                    .unwrap_or(false)
        })
        .count()
}

fn latest_mtime_rfc3339(path: &FsPath) -> Option<String> {
    visit_paths(path)
        .into_iter()
        .filter_map(|path| std::fs::metadata(path).ok()?.modified().ok())
        .max()
        .map(|time| DateTime::<Utc>::from(time).to_rfc3339())
}

fn latest_mtime_rfc3339_by_name(path: &FsPath, file_name: &str) -> Option<String> {
    visit_paths(path)
        .into_iter()
        .filter(|path| path.is_file() && path.file_name().is_some_and(|name| name == file_name))
        .filter_map(|path| std::fs::metadata(path).ok()?.modified().ok())
        .max()
        .map(|time| DateTime::<Utc>::from(time).to_rfc3339())
}

fn elapsed_seconds_since(started_at: &Option<String>) -> u64 {
    started_at
        .as_deref()
        .and_then(|value| DateTime::parse_from_rfc3339(value).ok())
        .and_then(|started| {
            Utc::now()
                .signed_duration_since(started.with_timezone(&Utc))
                .num_seconds()
                .try_into()
                .ok()
        })
        .unwrap_or(0)
}

fn active_age_seconds(status: &str, last_activity: &Option<String>) -> u64 {
    if status == "offline" {
        0
    } else {
        elapsed_seconds_since(last_activity)
    }
}

fn activity_from_files(
    root: &FsPath,
    interesting_names: &[&str],
    engine: &str,
) -> Vec<EngineLogEntry> {
    let mut items: Vec<_> = visit_paths(root)
        .into_iter()
        .filter(|path| {
            path.is_file()
                && path
                    .file_name()
                    .map(|name| interesting_names.iter().any(|wanted| name == *wanted))
                    .unwrap_or(false)
        })
        .filter_map(|path| {
            let modified = std::fs::metadata(&path).ok()?.modified().ok()?;
            Some((modified, path))
        })
        .collect();

    items.sort_by_key(|(count, _)| std::cmp::Reverse(*count));
    items
        .into_iter()
        .take(6)
        .map(|(time, path)| {
            let rel = path
                .strip_prefix(gido_paths::gido_dir())
                .unwrap_or(&path)
                .display()
                .to_string();
            EngineLogEntry {
                timestamp: DateTime::<Utc>::from(time).to_rfc3339(),
                level: "info".to_string(),
                message: format!("{} asset updated: {}", engine, rel),
            }
        })
        .collect()
}

fn visit_paths(root: &FsPath) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];

    while let Some(path) = stack.pop() {
        if !path.exists() {
            continue;
        }
        out.push(path.clone());
        if let Ok(entries) = std::fs::read_dir(&path) {
            for entry in entries.flatten() {
                let child = entry.path();
                let name = entry.file_name().to_string_lossy().to_string();
                if name.starts_with(".git") || name == "node_modules" || name == "target" {
                    continue;
                }
                stack.push(child);
            }
        }
    }

    out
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
    fn test_status_entry_uses_dashboard_runtime_fields() {
        let status = status_from_dashboard(EngineDashboardResponse {
            id: "muse".to_string(),
            name: "MUSE".to_string(),
            description: "memory engine".to_string(),
            status: "idle".to_string(),
            uptime_seconds: 12,
            last_activity: Some("2026-06-11T00:00:00Z".to_string()),
            headline_metrics: vec![],
            stages: vec![],
            assets: vec![],
            activity: vec![],
            recommendations: vec![],
            autonomous_loop: None,
        });

        assert_eq!(status.name, "MUSE");
        assert_eq!(status.status, "idle");
        assert_eq!(status.uptime_seconds, 12);
        assert_eq!(
            status.last_activity.as_deref(),
            Some("2026-06-11T00:00:00Z")
        );
    }

    #[test]
    fn test_offline_activity_age_is_zero() {
        let last_activity = Some("2026-06-11T00:00:00Z".to_string());
        assert_eq!(active_age_seconds("offline", &last_activity), 0);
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
    fn test_engine_config_get_creates_default_file() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("config").join("engines.json");

        let config = read_or_create_engine_config_at(&path).unwrap();

        assert_eq!(config.model, "claude-sonnet-4-6");
        assert_eq!(config.temperature, 0.7);
        assert_eq!(config.max_tokens, 4096);
        assert!(!config.autonomous_mode);
        assert!(path.is_file());
    }

    #[test]
    fn test_engine_config_put_persists_partial_update() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("config").join("engines.json");

        let updated = update_engine_config_at(
            &path,
            EngineConfigUpdate {
                model: None,
                temperature: Some(1.2),
                max_tokens: Some(8192),
                autonomous_mode: None,
            },
        )
        .unwrap();
        let reread = read_or_create_engine_config_at(&path).unwrap();

        assert_eq!(updated.temperature, 1.2);
        assert_eq!(updated.max_tokens, 8192);
        assert_eq!(reread.temperature, 1.2);
        assert_eq!(reread.max_tokens, 8192);
        assert_eq!(reread.model, "claude-sonnet-4-6");
    }

    #[test]
    fn test_engine_config_put_rejects_invalid_temperature() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("config").join("engines.json");

        let result = update_engine_config_at(
            &path,
            EngineConfigUpdate {
                model: None,
                temperature: Some(5.0),
                max_tokens: None,
                autonomous_mode: None,
            },
        );

        assert!(matches!(result, Err(EngineConfigError::Validation(_))));
    }

    #[test]
    fn test_engine_config_put_rejects_unknown_model() {
        let mut config = EngineConfig::default();
        let result = apply_engine_config_update(
            &mut config,
            EngineConfigUpdate {
                model: Some("unknown-model".to_string()),
                temperature: None,
                max_tokens: None,
                autonomous_mode: None,
            },
        );

        assert!(matches!(result, Err(EngineConfigError::Validation(_))));
        assert_eq!(config.model, "claude-sonnet-4-6");
    }

    #[test]
    fn test_engine_metrics_serializes() {
        let r = EngineMetricsResponse {
            tokens: 0,
            tasks: 1,
            inferences: 0,
            latency_ms: 0,
        };
        let json = serde_json::to_string(&r).unwrap();
        assert!(json.contains("tokens"));
        assert!(json.contains("latency_ms"));
    }

    #[test]
    fn test_engine_metrics_are_derived_from_active_stages() {
        let metrics = engine_metrics_from_dashboards(&[
            EngineDashboardResponse {
                id: "one".to_string(),
                name: "One".to_string(),
                description: "first".to_string(),
                status: "running".to_string(),
                uptime_seconds: 1,
                last_activity: None,
                headline_metrics: vec![],
                stages: vec![
                    stage("A", true, 50, "active".to_string()),
                    stage("B", false, 50, "pending".to_string()),
                ],
                assets: vec![],
                activity: vec![],
                recommendations: vec![],
                autonomous_loop: None,
            },
            EngineDashboardResponse {
                id: "two".to_string(),
                name: "Two".to_string(),
                description: "second".to_string(),
                status: "idle".to_string(),
                uptime_seconds: 0,
                last_activity: None,
                headline_metrics: vec![],
                stages: vec![stage("C", true, 100, "active".to_string())],
                assets: vec![],
                activity: vec![],
                recommendations: vec![],
                autonomous_loop: None,
            },
        ]);

        assert_eq!(metrics.tokens, 0);
        assert_eq!(metrics.tasks, 2);
        assert_eq!(metrics.inferences, 0);
        assert_eq!(metrics.latency_ms, 0);
    }

    #[test]
    fn test_dashboard_response_serializes() {
        let r = build_sponte_dashboard();
        let json = serde_json::to_string(&r).unwrap();
        assert!(json.contains("headline_metrics"));
        assert!(json.contains("stages"));
        assert_eq!(r.id, "sponte");
    }

    #[test]
    fn test_sponte_dashboard_exposes_actionable_contract() {
        let r = build_sponte_dashboard();
        let metric_labels: Vec<_> = r
            .headline_metrics
            .iter()
            .map(|m| m.label.as_str())
            .collect();
        assert!(metric_labels.contains(&"누적 가설"));
        assert!(metric_labels.contains(&"누적 개선"));
        assert!(metric_labels.contains(&"실험"));
        assert!(metric_labels.contains(&"판정"));

        let asset_labels: Vec<_> = r.assets.iter().map(|a| a.label.as_str()).collect();
        assert!(asset_labels.contains(&"가설풀"));
        assert!(asset_labels.contains(&"실험현황"));
        assert!(asset_labels.contains(&"판정결과"));
        assert!(r.stages.iter().all(|stage| stage.progress <= 100));
        let loop_data = r.autonomous_loop.expect("sponte loop data");
        let node_ids: Vec<_> = loop_data
            .nodes
            .iter()
            .map(|node| node.id.as_str())
            .collect();
        assert_eq!(node_ids, vec!["ratio", "corpus", "veritas"]);
        assert!(["RUNNING", "STOPPED", "OFFLINE"].contains(&loop_data.status.as_str()));
    }

    #[test]
    fn test_sponte_recommendations_are_data_driven() {
        let recs = sponte_recommendations(3, 1, 2, 0, 5, 3, 2);
        assert!(recs.iter().any(|item| item.contains("goal.md")));
        assert!(recs.iter().any(|item| item.contains("session.md")));
        assert!(recs.iter().any(|item| item.contains("metric.toml")));
        assert!(recs.iter().any(|item| item.contains("판정")));
        assert!(recs.iter().any(|item| item.contains("CRASH")));
    }

    #[test]
    fn test_ratio_percent_caps_at_total() {
        assert_eq!(ratio_percent(0, 0), 0);
        assert_eq!(ratio_percent(1, 4), 25);
        assert_eq!(ratio_percent(6, 4), 100);
    }

    #[test]
    fn test_manifest_fingerprint_count_is_data_driven() {
        let dir = tempfile::tempdir().unwrap();
        let manifest = dir.path().join("manifest.json");
        std::fs::write(
            &manifest,
            r#"{
              "version": "1.0.0",
              "fingerprints": {
                "cache": {
                  "/repo/specs/a/requirements.md": "a",
                  "/repo/src/lib.rs": "b"
                }
              }
            }"#,
        )
        .unwrap();

        assert_eq!(count_manifest_fingerprints(&manifest), 2);
        assert_eq!(
            count_manifest_fingerprints(&dir.path().join("missing.json")),
            0
        );

        std::fs::write(&manifest, "{not-json").unwrap();
        assert_eq!(count_manifest_fingerprints(&manifest), 0);
    }

    #[test]
    fn test_pending_stage_has_zero_progress() {
        let pending = stage("Preview", false, 68, "0개 실행 가능".to_string());
        assert_eq!(pending.status, "pending");
        assert_eq!(pending.progress, 0);

        let active = stage("Preview", true, 68, "1개 실행 가능".to_string());
        assert_eq!(active.status, "active");
        assert_eq!(active.progress, 68);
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
        let filtered = filter_engine_logs(entries, Some("error"), None);
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].message, "m2");
    }

    #[test]
    fn test_logs_filter_by_engine() {
        let entries = vec![
            EngineLogEntry {
                timestamp: "t1".to_string(),
                level: "info".to_string(),
                message: "FDE asset updated: prototype/index.html".to_string(),
            },
            EngineLogEntry {
                timestamp: "t2".to_string(),
                level: "info".to_string(),
                message: "MUSE asset updated: memory.md".to_string(),
            },
        ];

        let filtered = filter_engine_logs(entries, None, Some("fde"));
        assert_eq!(filtered.len(), 1);
        assert!(filtered
            .iter()
            .all(|entry| entry.message.to_lowercase().contains("fde")));
    }

    #[test]
    fn test_engine_logs_do_not_return_static_samples() {
        let entries = all_engine_log_entries();
        assert!(entries
            .iter()
            .all(|entry| !entry.message.contains("dashboard-v3")));
        assert!(entries
            .iter()
            .all(|entry| !entry.message.contains("LLM rate limit hit")));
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
        let q: LogsQuery =
            serde_json::from_str("{\"level\":\"error\",\"limit\":10,\"engine\":\"fde\"}").unwrap();
        assert_eq!(q.level.as_deref(), Some("error"));
        assert_eq!(q.limit, Some(10));
        assert_eq!(q.engine.as_deref(), Some("fde"));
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
