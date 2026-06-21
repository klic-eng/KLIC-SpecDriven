//! 웹 대시보드 서버 (Phase Web)
//!
//! GIDO 웹 대시보드를 제공하는 Axum 기반 서버입니다.
//! React SPA를 정적 파일로 제공하고 REST API를 통해 스펙 데이터를 전달합니다.

use axum::{
    extract::Path,
    http::{header, StatusCode, Uri},
    response::{IntoResponse, Response},
    routing::{get, post},
    Router,
};
use clap::Subcommand;
use colored::Colorize;
use include_dir::{include_dir, Dir};
use std::future::Future;
use std::net::SocketAddr;
use std::path::{Component, Path as FsPath, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use tower_http::cors::{Any, CorsLayer};

// 정적 파일 (빌드 시 포함)
static WEB_DIST: Dir = include_dir!("$CARGO_MANIFEST_DIR/web/dist");

pub mod cache;
pub mod handlers;
pub mod helpers;
pub mod integration_tests;
pub mod scan_state;
pub mod types;

pub use cache::*;
pub use handlers::*;
pub use helpers::*;
pub use scan_state::*;

async fn wait_for_shutdown_signal<F>(signal: F) -> Result<(), String>
where
    F: Future<Output = std::io::Result<()>>,
{
    signal
        .await
        .map_err(|e| format!("Ctrl+C 핸들러 오류: {}", e))
}

#[derive(Subcommand, Clone)]
pub enum WebAction {
    /// 웹 대시보드 서버 시작
    Start {
        /// 포트 번호 (기본: 5555)
        #[arg(short, long, default_value = "5555")]
        port: u16,

        /// 바인딩 호스트 주소 (기본: 127.0.0.1, 외부 접근: 0.0.0.0)
        #[arg(long, default_value = "127.0.0.1")]
        host: String,

        /// 브라우저 자동 열기
        #[arg(long)]
        open: bool,

        /// 백그라운드에서 실행
        #[arg(short, long)]
        background: bool,
    },

    /// 웹 대시보드 서버 중지
    Stop,

    /// 웹 대시보드 서버 상태 확인
    Status,
}

// 정적 파일 핸들러
async fn static_handler(uri: Uri) -> Response {
    let path = uri.path().trim_start_matches('/');
    let path = if path.is_empty() { "index.html" } else { path };

    match WEB_DIST.get_file(path) {
        Some(file) => {
            let mime = mime_guess::from_path(path).first_or_octet_stream();
            ([(header::CONTENT_TYPE, mime.as_ref())], file.contents()).into_response()
        }
        None => {
            // SPA fallback - index.html 반환
            match WEB_DIST.get_file("index.html") {
                Some(file) => {
                    ([(header::CONTENT_TYPE, "text/html")], file.contents()).into_response()
                }
                None => StatusCode::NOT_FOUND.into_response(),
            }
        }
    }
}

// .gido/prototypes/ 정적 파일 핸들러 (파일시스템에서 직접 서빙)
async fn prototype_static_handler(Path(path): Path<String>) -> Response {
    let prototypes_dir = crate::gido_paths::prototypes_dir();
    filesystem_static_response(&prototypes_dir, &path)
}

// _vendor/ 정적 파일 핸들러 (프로토타입 공유 라이브러리)
async fn vendor_static_handler(Path(path): Path<String>) -> Response {
    let vendor_dir = crate::gido_paths::prototypes_dir().join("_vendor");
    filesystem_static_response(&vendor_dir, &path)
}

fn filesystem_static_response(base_dir: &FsPath, path: &str) -> Response {
    match safe_static_file_path(base_dir, path) {
        Ok(canonical) => match std::fs::read(&canonical) {
            Ok(contents) => {
                let mime = mime_guess::from_path(&canonical).first_or_octet_stream();
                (
                    [(header::CONTENT_TYPE, mime.as_ref().to_string())],
                    contents,
                )
                    .into_response()
            }
            Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        },
        Err(status) => status.into_response(),
    }
}

fn safe_static_file_path(base_dir: &FsPath, path: &str) -> Result<PathBuf, StatusCode> {
    let trimmed = path.trim_start_matches('/');
    if trimmed.is_empty() || trimmed.contains('\\') {
        return Err(StatusCode::BAD_REQUEST);
    }

    let relative = PathBuf::from(trimmed);
    let mut has_normal_component = false;
    let safe = relative.components().all(|component| match component {
        Component::Normal(_) => {
            has_normal_component = true;
            true
        }
        Component::CurDir => true,
        _ => false,
    });
    if !safe || !has_normal_component {
        return Err(StatusCode::BAD_REQUEST);
    }

    let base = base_dir.canonicalize().map_err(|_| StatusCode::NOT_FOUND)?;
    let canonical = base_dir
        .join(relative)
        .canonicalize()
        .map_err(|_| StatusCode::NOT_FOUND)?;

    if !canonical.starts_with(base) {
        return Err(StatusCode::FORBIDDEN);
    }
    if !canonical.is_file() {
        return Err(StatusCode::NOT_FOUND);
    }

    Ok(canonical)
}

pub fn handle_web(action: WebAction) -> Result<(), String> {
    match action {
        WebAction::Start {
            port,
            host,
            open,
            background,
        } => {
            // 이미 실행 중인지 확인 (자기 자신이 아닌 다른 프로세스만 체크)
            let current_pid = std::process::id();
            if let Some(pid) = read_pid() {
                if pid != current_pid && is_process_running(pid) {
                    println!(
                        "{} 웹 대시보드가 이미 실행 중입니다 (PID: {})",
                        "Info:".cyan(),
                        pid
                    );
                    println!(
                        "  {} http://{}:{}",
                        "URL:".cyan(),
                        if host == "0.0.0.0" {
                            "localhost"
                        } else {
                            &host
                        },
                        port
                    );
                    println!("  {} gido web stop", "Stop:".cyan());
                    return Ok(());
                }
            }

            if background {
                // 백그라운드 실행
                use std::process::{Command, Stdio};

                let exe = std::env::current_exe()
                    .map_err(|e| format!("실행 파일 경로 가져오기 실패: {}", e))?;

                let current_dir = std::env::current_dir()
                    .map_err(|e| format!("현재 디렉토리 가져오기 실패: {}", e))?;

                let mut cmd = Command::new(&exe);
                cmd.args(["web", "start", "-p", &port.to_string(), "--host", &host]);
                if open {
                    cmd.arg("--open");
                }

                // 현재 디렉토리 유지
                cmd.current_dir(&current_dir);

                // 로그 파일로 출력 리디렉션
                let log_dir = crate::gido_paths::gido_dir();
                if !log_dir.exists() {
                    let _ = std::fs::create_dir_all(&log_dir);
                }
                let log_file = std::fs::File::create(crate::gido_paths::web_log_file())
                    .map_err(|e| format!("로그 파일 생성 실패: {}", e))?;
                let log_file_err = log_file
                    .try_clone()
                    .map_err(|e| format!("로그 파일 복제 실패: {}", e))?;

                cmd.stdin(Stdio::null())
                    .stdout(Stdio::from(log_file))
                    .stderr(Stdio::from(log_file_err));

                #[cfg(unix)]
                {
                    use std::os::unix::process::CommandExt;
                    // setsid로 새 세션 생성 (터미널과 분리)
                    unsafe {
                        cmd.pre_exec(|| {
                            libc::setsid();
                            Ok(())
                        });
                    }
                }

                let child = cmd
                    .spawn()
                    .map_err(|e| format!("백그라운드 프로세스 시작 실패: {}", e))?;

                let pid = child.id();
                write_pid(pid);

                let display_host = if host == "0.0.0.0" {
                    "localhost"
                } else {
                    &host
                };
                println!(
                    "{} 웹 대시보드를 백그라운드에서 시작했습니다",
                    "시작됨".green().bold()
                );
                println!("  {} {}", "PID:".cyan(), pid);
                println!("  {} http://{}:{}", "URL:".cyan(), display_host, port);
                if host == "0.0.0.0" {
                    println!("  {} 외부 접근 가능 (0.0.0.0)", "모드:".cyan());
                }
                println!("  {} gido web stop", "중지:".cyan());
                println!("  {} gido web status", "상태:".cyan());
                println!(
                    "  {} {}",
                    "로그:".cyan(),
                    crate::gido_paths::web_log_file().display()
                );

                // 서버 시작 대기 후 브라우저 열기
                if open {
                    let url = format!("http://localhost:{}", port);
                    std::thread::sleep(std::time::Duration::from_millis(1000));
                    if let Err(e) = open::that(&url) {
                        eprintln!("{} 브라우저 열기 실패: {}", "경고:".yellow(), e);
                    }
                }

                Ok(())
            } else {
                // PID 저장 (포그라운드 실행)
                write_pid(std::process::id());
                start_server(port, &host, open)
            }
        }
        WebAction::Stop => {
            if let Some(pid) = read_pid() {
                if is_process_running(pid) {
                    #[cfg(unix)]
                    {
                        use std::process::Command;
                        // SIGINT (Ctrl+C) 전송 — graceful shutdown 트리거
                        // SIGTERM 대신 SIGINT를 사용하면 tokio::signal::ctrl_c가
                        // 이를 감지하여 Memvid Drop → commit()이 안전하게 실행됨
                        let _ = Command::new("kill")
                            .args(["-s", "INT", &pid.to_string()])
                            .status();
                        // graceful shutdown 대기 (Memvid commit 시간 확보)
                        std::thread::sleep(std::time::Duration::from_secs(2));
                    }
                    #[cfg(windows)]
                    {
                        use std::process::Command;
                        let _ = Command::new("taskkill")
                            .args(["/F", "/PID", &pid.to_string()])
                            .status();
                    }
                    remove_pid();
                    println!(
                        "{} 웹 대시보드를 중지했습니다 (PID: {})",
                        "Stopped".red().bold(),
                        pid
                    );
                } else {
                    remove_pid();
                    println!("{} 웹 대시보드가 실행 중이 아닙니다", "Info:".yellow());
                }
            } else {
                println!("{} 웹 대시보드가 실행 중이 아닙니다", "Info:".yellow());
            }
            Ok(())
        }
        WebAction::Status => {
            if let Some(pid) = read_pid() {
                if is_process_running(pid) {
                    println!("{} 웹 대시보드가 실행 중입니다", "실행 중".green().bold());
                    println!("  {} {}", "PID:".cyan(), pid);
                    println!("  {} gido web stop", "Stop:".cyan());
                } else {
                    remove_pid();
                    println!(
                        "{} 웹 대시보드가 실행 중이 아닙니다",
                        "Stopped".red().bold()
                    );
                }
            } else {
                println!(
                    "{} 웹 대시보드가 실행 중이 아닙니다",
                    "Stopped".red().bold()
                );
            }
            Ok(())
        }
    }
}

#[tokio::main]
async fn start_server(port: u16, host: &str, open_browser: bool) -> Result<(), String> {
    // CORS 설정
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // API Cache 생성
    let api_cache = Arc::new(ApiCache::new());

    // Scan State 생성
    let scan_state = Arc::new(ScanState::new());

    // MuseStore 생성
    let muse_store = gido::muse::shared_store::shared_muse_store()
        .map_err(|e| format!("Failed to open MUSE store: {e}"))?;

    // Indexing-in-progress flag (prevents concurrent indexing)
    let indexing_flag = Arc::new(AtomicBool::new(false));

    // API 라우터 (레이어 적용)
    let api_routes = Router::new()
        // API 라우트
        .route("/api/dashboard", get(dashboard_handler))
        .route(
            "/api/specs",
            get(specs_list_handler).post(create_spec_handler),
        )
        .route(
            "/api/specs/{id}",
            get(spec_detail_handler)
                .put(update_spec_handler)
                .delete(delete_spec_handler),
        )
        .route("/api/specs/{id}/validate", get(spec_validation_handler))
        .route("/api/specs/{id}/gap", get(spec_gap_handler))
        .route(
            "/api/specs/{id}/{phase}",
            get(spec_detail_with_phase_handler),
        )
        .route("/api/constitution", get(constitution_handler))
        .route("/api/sync", get(sync_handler))
        // Core 티어 API
        .route("/api/validate", get(validation_handler))
        .route("/api/gap", get(gap_handler))
        .route("/api/quality", get(quality_handler))
        .route("/api/phases", get(phases_handler))
        .route("/api/search", get(search_handler))
        .route("/api/diff/{id}", get(diff_handler))
        .route("/api/export/{id}", get(export_handler))
        // Product 티어 API
        .route("/api/code-deps/{id}", get(code_dependencies_handler))
        .route("/api/impact/{id}", get(impact_handler))
        .route("/api/impact/{id}/{phase}", get(impact_handler_with_phase))
        .route("/api/compliance", get(ai_compliance_handler))
        .route(
            "/api/plan",
            get(plan_handler).post(create_plan_session_handler),
        )
        .route(
            "/api/plan/{id}",
            get(plan_session_detail_handler)
                .put(update_plan_session_handler)
                .delete(delete_plan_session_handler),
        )
        .route("/api/amen", get(amen_handler).post(execute_amen_handler))
        // Auto-Fix API
        .route("/api/autofix/issues", get(autofix_issues_handler))
        .route("/api/autofix/analyze", post(autofix_analyze_handler))
        .route("/api/autofix/generate", post(autofix_generate_handler))
        .route("/api/autofix/apply", post(autofix_apply_handler))
        .route("/api/autofix/sessions", get(autofix_sessions_handler))
        .route(
            "/api/autofix/sessions/{session_id}",
            get(autofix_session_handler),
        )
        // Dashboard Backend API (gido-dashboard-backend)
        .route("/api/kpi", get(kpi_handler))
        .route("/api/system/resources", get(system_resources_handler))
        .route("/api/alerts", get(alerts_handler))
        .route("/api/activity/events", get(activity_events_handler))
        .route("/api/specs/metrics", get(spec_metrics_handler))
        .route("/api/specs/analytics", get(specs_analytics_handler))
        // Workflow API (Phase 2 — G-SFR-WF-001~004)
        .route("/api/workflow/metrics", get(workflow_metrics_handler))
        .route("/api/workflow/pipeline", get(workflow_pipeline_handler))
        .route("/api/workflow/items", get(workflow_items_handler))
        .route("/api/workflow/tasks", get(workflow_tasks_handler))
        .route("/api/workflow/trigger", post(workflow_trigger_handler))
        .route("/api/workflow/events", get(workflow_events_handler))
        .route(
            "/api/workflow/recommendations",
            get(workflow_recommendations_handler),
        )
        .route("/api/workflow/templates", get(workflow_templates_handler))
        // Web Analysis API
        .route("/api/web-analysis/status", get(web_analysis_status_handler))
        .route(
            "/api/web-analysis/run",
            axum::routing::post(web_analysis_run_handler),
        )
        .route(
            "/api/web-analysis/screens",
            get(web_analysis_screens_handler),
        )
        .route("/api/web-analysis/wcag", get(web_analysis_wcg_handler))
        .route("/api/web-analysis/ia", get(web_analysis_ia_handler))
        .route(
            "/api/web-analysis/design-system",
            get(web_analysis_design_system_handler),
        )
        .route(
            "/api/web-analysis/usability",
            get(web_analysis_usability_handler),
        )
        .route(
            "/api/web-analysis/responsive",
            get(web_analysis_responsive_handler),
        )
        .route("/api/web-analysis/issues", get(web_analysis_issues_handler))
        // Quality Dashboard API (Phase 2 — G-SFR-QA-001~002)
        .route("/api/quality/dashboard", get(quality_dashboard_handler))
        .route("/api/quality/by-category", get(quality_by_category_handler))
        .route("/api/quality/sync", post(quality_sync_handler))
        // AI Engine API (Phase 3 — G-SFR-AI-001~004)
        .route("/api/engines/status", get(engines_status_handler))
        .route("/api/engines/metrics", get(engines_metrics_handler))
        .route(
            "/api/engines/config",
            get(engines_config_get_handler).put(engines_config_put_handler),
        )
        .route("/api/engines/logs", get(engines_logs_handler))
        .route(
            "/api/engines/{engine}/dashboard",
            get(engine_dashboard_handler),
        )
        // Projects API (Phase 3 — G-SFR-PROJ-001~003)
        .route("/api/projects/list", get(projects_handler))
        .route(
            "/api/projects",
            get(projects_handler).post(create_project_handler),
        )
        .route(
            "/api/projects/{id}",
            get(project_detail_handler).delete(delete_project_handler),
        )
        .route("/api/projects/metrics", get(project_metrics_handler))
        .route("/api/projects/timeline", get(project_timeline_handler))
        .route("/api/projects/portfolio", get(projects_portfolio_handler))
        .route("/api/projects/activity", get(projects_activity_handler))
        .route("/api/projects/health", get(projects_health_handler))
        .route("/api/projects/resources", get(projects_resources_handler))
        // LLM API
        .route("/api/llm/commands", get(llm_commands_handler))
        .route("/api/llm/specs", get(llm_specs_handler))
        .route("/api/llm/providers", get(llm_providers_handler))
        .route(
            "/api/llm/execute",
            get(llm_execute_handler).post(llm_execute_json_handler),
        )
        // Domain API
        .route(
            "/api/domains",
            get(domains_list_handler).post(create_domain_handler),
        )
        .route("/api/domains/graph", get(domains_graph_handler))
        .route(
            "/api/domains/{id}",
            get(domain_detail_handler)
                .put(update_domain_handler)
                .delete(delete_domain_handler),
        )
        .route(
            "/api/domains/{id}/link",
            axum::routing::post(link_specs_handler),
        )
        .route(
            "/api/domains/{id}/unlink",
            axum::routing::post(unlink_specs_handler),
        )
        // Change API
        .route(
            "/api/changes",
            get(changes_list_handler).post(create_change_handler),
        )
        .route(
            "/api/changes/{id}",
            get(change_detail_handler).put(update_change_handler),
        )
        .route(
            "/api/changes/{id}/status",
            axum::routing::post(change_status_handler),
        )
        .route(
            "/api/changes/{id}/apply",
            axum::routing::post(apply_change_handler),
        )
        .route(
            "/api/changes/{id}/archive",
            axum::routing::post(archive_change_handler),
        )
        .route("/api/changes/{id}/diff", get(change_diff_handler))
        // Mapping API
        .route("/api/mapping/list", axum::routing::get(list_mappings))
        .route("/api/mapping/{spec_id}", axum::routing::get(get_mapping))
        .route("/api/mapping/add", axum::routing::post(add_mapping))
        .route("/api/mapping/remove", axum::routing::post(remove_mapping))
        .route("/api/mapping/sync", axum::routing::get(sync_mappings))
        .route("/api/mapping/scan", axum::routing::get(scan_directory))
        .route("/api/mapping/quality", axum::routing::get(mapping_quality))
        .route(
            "/api/mapping/quality/{spec_id}",
            axum::routing::get(spec_mapping_quality),
        )
        // FDE (Forward Deployed Engineer) API
        .route(
            "/api/fde/prototypes",
            get(fde_list_handler).post(fde_create_handler),
        )
        .route(
            "/api/fde/prototypes/{name}",
            axum::routing::put(fde_rename_handler).delete(fde_delete_handler),
        )
        .route("/api/fde/prototypes/{name}/export", get(fde_export_handler))
        .route(
            "/api/fde/prototypes/{name}/tokens",
            get(fde_design_tokens_handler),
        )
        .route("/api/fde/prototypes/{name}/share", get(fde_share_handler))
        .route(
            "/api/fde/brief/{name}/{brief}",
            get(fde_brief_handler)
                .put(fde_brief_save_handler)
                .delete(fde_brief_delete_handler),
        )
        .route(
            "/api/fde/variant/{name}/{variant}",
            axum::routing::delete(fde_variant_delete_handler),
        )
        // Quality API
        .route("/api/quality/analyze", axum::routing::get(analyze_quality))
        .route("/api/quality/check", axum::routing::post(check_quality))
        .route("/api/quality/report", axum::routing::get(generate_report))
        .route("/api/quality/code", axum::routing::get(code_quality))
        .route(
            "/api/quality/trends",
            axum::routing::get(get_quality_trends),
        )
        .route("/api/quality/gate", axum::routing::get(quality_gate))
        .route(
            "/api/quality/spec/{id}",
            axum::routing::get(get_spec_quality),
        )
        // Manual Scan API
        .route("/api/quality/scan/start", axum::routing::post(start_scan))
        // Project Context API
        .route(
            "/api/analyze/context",
            axum::routing::get(project_context_handler),
        )
        .route(
            "/api/quality/scan/status",
            axum::routing::get(get_scan_status),
        )
        // Service Layer Status API
        .route(
            "/api/service-status",
            axum::routing::get(get_service_status),
        )
        // HADA Review API
        .route(
            "/api/hada/reviews",
            axum::routing::get(list_reviews_handler).post(create_review_handler),
        )
        .route(
            "/api/hada/reviews/{id}",
            axum::routing::get(get_review_handler).delete(delete_review_handler),
        )
        .route(
            "/api/hada/agent",
            axum::routing::post(execute_agent_handler),
        )
        // MUSE API
        .route("/api/muse/status", axum::routing::get(get_muse_status))
        .route(
            "/api/muse/observations",
            axum::routing::get(get_observations),
        )
        .route(
            "/api/muse/observations/stats",
            axum::routing::get(get_observations_stats),
        )
        .route("/api/muse/patterns", axum::routing::get(get_patterns))
        .route("/api/muse/patterns/{id}", axum::routing::get(get_pattern))
        .route("/api/muse/instincts", axum::routing::get(get_instincts))
        .route("/api/muse/instincts/{id}", axum::routing::get(get_instinct))
        .route(
            "/api/muse/instincts/export",
            axum::routing::get(export_instincts),
        )
        .route(
            "/api/muse/instincts/import",
            axum::routing::post(import_instincts),
        )
        .route("/api/muse/suggestions", axum::routing::get(get_suggestions))
        .route(
            "/api/muse/suggestions/{id}/accept",
            axum::routing::post(accept_suggestion),
        )
        .route(
            "/api/muse/suggestions/{id}/reject",
            axum::routing::post(reject_suggestion),
        )
        .route(
            "/api/muse/evolve/{domain}",
            axum::routing::post(evolve_domain),
        )
        .route("/api/muse/errors", axum::routing::get(get_errors))
        .route("/api/muse/errors/{id}", axum::routing::get(get_error))
        .route(
            "/api/muse/errors/{id}/generate-hook",
            axum::routing::post(generate_error_hook),
        )
        .route("/api/muse/rules", axum::routing::get(get_rules))
        .route("/api/muse/rules", axum::routing::post(add_rule))
        .route("/api/muse/rules/{id}", axum::routing::delete(remove_rule))
        .route(
            "/api/muse/rules/{id}/enable",
            axum::routing::post(enable_rule),
        )
        .route(
            "/api/muse/rules/{id}/disable",
            axum::routing::post(disable_rule),
        )
        .route("/api/muse/memory", axum::routing::get(get_memory_summary))
        .route(
            "/api/muse/markdown/{type}",
            axum::routing::get(get_markdown).put(update_markdown),
        )
        .route("/api/muse/search", axum::routing::get(search_memory))
        .route(
            "/api/muse/context/search",
            axum::routing::get(search_memory),
        )
        .route("/api/muse/memory/search", axum::routing::get(search_memory))
        .route("/api/muse/domains", axum::routing::get(get_domains))
        // Steering API
        .route(
            "/api/specs/{id}/steering",
            axum::routing::get(get_steering_handler).put(update_steering_handler),
        )
        .route(
            "/api/specs/{id}/pre-steering",
            axum::routing::post(generate_pre_steering_handler),
        )
        // Copula Knowledge Graph API
        .route("/api/copula/graph", axum::routing::get(get_graph))
        .route("/api/copula/graph/save", axum::routing::post(save_snapshot))
        .route("/api/copula/graph/share", axum::routing::post(share_graph))
        .route("/api/copula/structure", axum::routing::get(get_structure))
        .route(
            "/api/copula/communities",
            axum::routing::get(get_communities),
        )
        .route("/api/copula/search", axum::routing::get(search))
        .route(
            "/api/copula/search/structure",
            axum::routing::get(search_structure),
        )
        .route(
            "/api/copula/search/navigate",
            axum::routing::get(search_navigate),
        )
        .route(
            "/api/copula/search/content",
            axum::routing::get(search_content),
        )
        .route("/api/copula/gaps", axum::routing::get(get_gaps))
        .route("/api/copula/analysis", axum::routing::get(get_analysis))
        .route("/api/copula/clusters", axum::routing::get(get_clusters))
        .route(
            "/api/copula/relationships",
            axum::routing::get(get_relationships),
        )
        .route("/api/copula/assets", axum::routing::post(create_asset))
        .route(
            "/api/copula/embeddings/export",
            axum::routing::get(export_embeddings_manifest),
        )
        .route("/api/copula/index", axum::routing::post(trigger_index))
        .route(
            "/api/copula/ai/generate",
            axum::routing::post(generate_with_ai),
        )
        .route("/api/copula/export", axum::routing::post(export_graph))
        .route(
            "/api/copula/snapshots",
            axum::routing::get(list_snapshots).post(save_snapshot),
        )
        .route(
            "/api/copula/snapshots/diff",
            axum::routing::get(diff_snapshots),
        )
        .route("/api/copula/health", axum::routing::get(get_health))
        .route(
            "/api/copula/config",
            axum::routing::get(get_config).put(update_config),
        )
        .route(
            "/api/copula/config/sources",
            axum::routing::post(add_source).delete(remove_source),
        )
        .route(
            "/api/copula/config/browse",
            axum::routing::get(browse_directory),
        )
        .layer(axum::extract::Extension(api_cache))
        .layer(axum::extract::Extension(scan_state))
        .layer(axum::extract::Extension(muse_store))
        .layer(axum::extract::Extension(indexing_flag.clone()))
        .layer(cors);

    // 프로토타입 정적 파일 서빙 (파일시스템)
    let app = api_routes
        .route("/.gido/prototypes/{*path}", get(prototype_static_handler))
        .route("/_vendor/{*path}", get(vendor_static_handler))
        .fallback(static_handler);

    // 호스트 주소 파싱
    let ip: std::net::IpAddr = host
        .parse()
        .map_err(|_| format!("잘못된 호스트 주소: {}", host))?;
    let addr = SocketAddr::from((ip, port));

    let display_host = if host == "0.0.0.0" { "localhost" } else { host };
    let url = format!("http://{}:{}", display_host, port);

    println!("{} 웹 대시보드", "시작 중".green().bold());
    println!("  {} {}", "URL:".cyan(), url.yellow());
    if host == "0.0.0.0" {
        println!("  {} 외부 접근 가능 (0.0.0.0)", "모드:".cyan());
    }
    println!("  {} Ctrl+C", "중지:".cyan());
    println!();

    // 브라우저 열기
    if open_browser {
        if let Err(e) = open::that(&url) {
            eprintln!("{} 브라우저 열기 실패: {}", "경고:".yellow(), e);
        }
    }

    // 서버 시작 (graceful shutdown — memvid 파일 손상 방지)
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .map_err(|e| format!("포트 {} 바인드 실패: {}", port, e))?;

    // Ctrl+C 또는 SIGTERM 시 Memvid Drop → commit()이 실행되도록
    // graceful shutdown 신호 대기
    let shutdown = async {
        if let Err(e) = wait_for_shutdown_signal(tokio::signal::ctrl_c()).await {
            eprintln!("{} {}", "경고:".yellow(), e);
        }
        eprintln!("\n{} 서버를 안전하게 종료합니다...", "종료:".yellow());
    };

    // Auto-index copula on start if configured (non-blocking)
    {
        let config = gido::muse::copula::config::CopulaConfig::load_or_create();
        if config.auto_index_on_start {
            eprintln!("{} 코푸라 자동 인덱싱 (백그라운드)...", "인덱스:".cyan());
            let flag = indexing_flag.clone();
            tokio::spawn(async move {
                flag.store(true, std::sync::atomic::Ordering::Relaxed);
                match gido::muse::copula::indexer::CopulaIndexer::new().await {
                    Ok(mut indexer) => match indexer.index_smart().await {
                        Ok(result) => {
                            eprintln!(
                                "{} 인덱싱 완료: {} 노드, {} 엣지 ({}ms)",
                                "인덱스:".cyan(),
                                result.nodes_added,
                                result.edges_added,
                                result.duration_ms,
                            );
                        }
                        Err(e) => {
                            eprintln!("{} 인덱싱 오류 (무시함): {}", "경고:".yellow(), e);
                        }
                    },
                    Err(e) => {
                        eprintln!(
                            "{} 코푸라 인덱서 초기화 실패 (무시함): {}",
                            "경고:".yellow(),
                            e
                        );
                    }
                }
                flag.store(false, std::sync::atomic::Ordering::Relaxed);
            });
        }
    }

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown)
        .await
        .map_err(|e| format!("서버 오류: {}", e))?;

    // Memview Drop이 호출되어 dirty 상태면 commit() 실행됨
    // (shared_muse_store의 Arc가 여기서 해제됨)
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io;

    #[tokio::test]
    async fn wait_for_shutdown_signal_accepts_success() {
        let result = wait_for_shutdown_signal(async { Ok(()) }).await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn wait_for_shutdown_signal_reports_errors() {
        let result =
            wait_for_shutdown_signal(async { Err(io::Error::other("handler unavailable")) }).await;

        let message = result.unwrap_err();
        assert!(message.contains("handler unavailable"));
    }

    #[test]
    fn safe_static_file_path_accepts_files_under_base_dir() {
        let dir = tempfile::tempdir().expect("temp dir");
        let file = dir.path().join("index.html");
        std::fs::write(&file, "<h1>ok</h1>").expect("fixture file");

        assert_eq!(
            safe_static_file_path(dir.path(), "./index.html").expect("safe file"),
            file.canonicalize().expect("canonical file")
        );
    }

    #[test]
    fn safe_static_file_path_rejects_traversal_paths() {
        let dir = tempfile::tempdir().expect("temp dir");

        for path in [
            "",
            "../secret.txt",
            "nested/../../secret.txt",
            r"nested\file.css",
        ] {
            assert_eq!(
                safe_static_file_path(dir.path(), path),
                Err(StatusCode::BAD_REQUEST)
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn safe_static_file_path_rejects_symlink_escape() {
        let dir = tempfile::tempdir().expect("temp dir");
        let outside = tempfile::tempdir().expect("outside dir");
        let secret = outside.path().join("secret.txt");
        std::fs::write(&secret, "secret").expect("outside file");
        std::os::unix::fs::symlink(&secret, dir.path().join("link.txt")).expect("symlink");

        assert_eq!(
            safe_static_file_path(dir.path(), "link.txt"),
            Err(StatusCode::FORBIDDEN)
        );
    }
}
