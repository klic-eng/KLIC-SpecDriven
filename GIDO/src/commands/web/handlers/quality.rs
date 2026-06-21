//! Quality API 핸들러
//!
//! 품질 분석 및 리포트 REST API 핸들러

use axum::{extract::Extension, http::StatusCode, response::Json};
use serde::{Deserialize, Serialize};
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use super::super::cache::ApiCache;
use super::super::scan_state::{ScanState, ScanStateInfo, ScanStatus};
use super::quality_trends::{save_quality_snapshot, QualityScores};
use gido::code_quality::{MetricValue, RuleChecker, TRUSTScore};

#[derive(Serialize, Deserialize)]
pub struct QualityAnalysisResponse {
    pub trust_score: f64,
    pub grade: String,
    pub metrics: MetricScores,
    pub file_count: usize,
    pub violation_count: usize,
}

#[derive(Serialize, Deserialize)]
pub struct MetricScores {
    pub test: f64,
    pub refactor: f64,
    pub usability: f64,
    pub security: f64,
    pub time: f64,
}

#[derive(Deserialize)]
pub struct QualityCheckRequest {
    pub path: String,
    pub max_complexity: Option<usize>,
}

#[derive(Serialize)]
pub struct QualityCheckResponse {
    pub violations: Vec<ViolationInfo>,
    pub total_count: usize,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct ViolationInfo {
    pub rule_id: String,
    pub file: String,
    pub line: usize,
    pub message: String,
    pub severity: String,
}

/// Per-file violation summary (matches frontend CodeFileViolation)
#[derive(Serialize, Deserialize, Clone)]
pub struct CodeFileViolation {
    pub path: String,
    pub violation_count: usize,
    pub critical_count: usize,
    pub violations: Vec<ViolationInfo>,
}

/// Response for GET /api/quality/code (matches frontend CodeQualityResponse)
#[derive(Serialize, Deserialize)]
pub struct CodeQualityResponse {
    pub files: Vec<CodeFileViolation>,
    pub total_files: usize,
    pub total_violations: usize,
}

#[derive(Serialize)]
pub struct QualityReportResponse {
    pub format: String,
    pub content: String,
    pub generated_at: String,
}

fn safe_quality_relative_path(path: Option<&str>) -> Result<PathBuf, StatusCode> {
    let trimmed = path.unwrap_or(".").trim();
    if trimmed.is_empty() || trimmed == "." {
        return Ok(PathBuf::from("."));
    }
    if trimmed.contains('\\') {
        return Err(StatusCode::BAD_REQUEST);
    }

    let relative = PathBuf::from(trimmed);
    let safe = relative
        .components()
        .all(|component| matches!(component, Component::Normal(_) | Component::CurDir));

    if safe {
        Ok(relative)
    } else {
        Err(StatusCode::BAD_REQUEST)
    }
}

fn safe_existing_quality_file(
    project_root: &Path,
    relative_path: &Path,
) -> Result<Option<PathBuf>, StatusCode> {
    let target_path = project_root.join(relative_path);
    if !path_exists_no_follow(&target_path) {
        return Ok(None);
    }
    if !is_real_file(&target_path) {
        return Err(StatusCode::BAD_REQUEST);
    }
    ensure_project_child(project_root, &target_path)?;

    Ok(Some(target_path))
}

fn safe_existing_quality_dir(
    project_root: &Path,
    relative_path: &Path,
) -> Result<Option<PathBuf>, StatusCode> {
    let target_path = project_root.join(relative_path);
    if !path_exists_no_follow(&target_path) {
        return Ok(None);
    }
    if !is_real_dir(&target_path) {
        return Err(StatusCode::BAD_REQUEST);
    }
    ensure_project_child(project_root, &target_path)?;

    Ok(Some(target_path))
}

fn ensure_project_child(project_root: &Path, target_path: &Path) -> Result<(), StatusCode> {
    let root = project_root
        .canonicalize()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let target = target_path
        .canonicalize()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if target != root && !target.starts_with(&root) {
        return Err(StatusCode::BAD_REQUEST);
    }

    Ok(())
}

fn path_exists_no_follow(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok()
}

fn is_real_file(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_file())
}

fn is_real_dir(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_dir())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_quality_relative_path_accepts_relative_paths() {
        assert_eq!(
            safe_quality_relative_path(Some("GIDO/src/main.rs")).expect("safe relative path"),
            PathBuf::from("GIDO/src/main.rs")
        );
        assert_eq!(
            safe_quality_relative_path(Some("")).expect("empty path defaults to root"),
            PathBuf::from(".")
        );
        assert_eq!(
            safe_quality_relative_path(None).expect("missing path defaults to root"),
            PathBuf::from(".")
        );
    }

    #[test]
    fn safe_quality_relative_path_rejects_escape_paths() {
        for path in [
            "../Cargo.toml",
            "src/../Cargo.toml",
            "/tmp/file.rs",
            r"src\main.rs",
        ] {
            assert_eq!(
                safe_quality_relative_path(Some(path)).expect_err("unsafe path"),
                StatusCode::BAD_REQUEST
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn safe_existing_quality_file_rejects_symlinked_files() {
        let root = tempfile::tempdir().expect("root dir");
        let outside = tempfile::NamedTempFile::new().expect("outside file");
        std::os::unix::fs::symlink(outside.path(), root.path().join("main.rs"))
            .expect("file symlink");

        assert_eq!(
            safe_existing_quality_file(root.path(), &PathBuf::from("main.rs"))
                .expect_err("symlinked file must be rejected"),
            StatusCode::BAD_REQUEST
        );
    }

    #[cfg(unix)]
    #[test]
    fn safe_existing_quality_dir_rejects_symlinked_dirs() {
        let root = tempfile::tempdir().expect("root dir");
        let outside = tempfile::tempdir().expect("outside dir");
        std::os::unix::fs::symlink(outside.path(), root.path().join("src")).expect("dir symlink");

        assert_eq!(
            safe_existing_quality_dir(root.path(), &PathBuf::from("src"))
                .expect_err("symlinked dir must be rejected"),
            StatusCode::BAD_REQUEST
        );
    }

    #[cfg(unix)]
    #[test]
    fn count_code_files_does_not_follow_symlinked_directories() {
        let dir = tempfile::tempdir().expect("temp dir");
        let outside = tempfile::tempdir().expect("outside dir");
        std::fs::write(dir.path().join("local.rs"), "fn local() {}").expect("local file");
        std::fs::write(outside.path().join("outside.rs"), "fn outside() {}").expect("outside file");
        std::os::unix::fs::symlink(outside.path(), dir.path().join("linked")).expect("symlink dir");

        assert_eq!(count_code_files(&dir.path().to_path_buf()), 1);
    }
}

pub async fn analyze_quality(
    Extension(cache): Extension<Arc<ApiCache>>,
) -> Result<Json<QualityAnalysisResponse>, StatusCode> {
    // Try cache first
    let cache_key = "quality_analyze_global";
    if let Some(cached) = cache.quality_analysis.get(cache_key).await {
        if let Ok(data) = serde_json::from_str::<QualityAnalysisResponse>(&cached) {
            return Ok(Json(data));
        }
    }

    let _project_root = std::env::current_dir().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let checker = RuleChecker::new();

    let mut secret_count = 0;
    let mut complexity_count = 0;
    let mut file_count = 0;

    let target_path = PathBuf::from(".");
    if target_path.is_dir() {
        for entry in walkdir::WalkDir::new(&target_path)
            .follow_links(false)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if !entry.file_type().is_file() {
                continue;
            }

            // Skip build artifacts, dependencies, and cache directories
            let path_str = entry.path().to_string_lossy();
            if path_str.contains("/target/")
                || path_str.contains("/node_modules/")
                || path_str.contains("/.git/")
                || path_str.contains("/vendor/")
                || path_str.contains("/dist/")
                || path_str.contains("/build/")
                || path_str.contains("/.venv/")
                || path_str.contains("/venv/")
                || path_str.contains("/__pycache__/")
                || path_str.contains("/.next/")
                || path_str.contains("/.nuxt/")
                || path_str.contains("/.cache/")
            {
                continue;
            }

            if let Some(ext) = entry.path().extension().and_then(|e| e.to_str()) {
                if matches!(ext, "rs" | "ts" | "tsx" | "js" | "jsx" | "py" | "go") {
                    file_count += 1;
                    if let Ok(code) = std::fs::read_to_string(entry.path()) {
                        secret_count += checker.check_secrets(&code).len();
                        complexity_count += checker.check_complexity(&code, 10).len();
                    }
                }
            }
        }
    }

    // Calculate TRUST score based on findings
    let test_score = MetricValue::Percentage(75.0);
    let refactor_score = if complexity_count > 0 {
        MetricValue::Percentage(60.0)
    } else {
        MetricValue::Percentage(90.0)
    };
    let usability_score = MetricValue::Percentage(80.0);
    let security_score = if secret_count > 0 {
        MetricValue::Percentage(50.0)
    } else {
        MetricValue::Percentage(95.0)
    };
    let time_score = MetricValue::Score(4);

    let trust = TRUSTScore {
        test: test_score,
        refactor: refactor_score,
        usability: usability_score,
        security: security_score,
        time: time_score,
    };

    let overall = trust.calculate_overall();
    let grade = trust.get_grade();

    // Auto-save quality snapshot for trends tracking
    // Use "global" as spec_id for project-wide analysis
    let scores = QualityScores {
        trust_score: overall,
        t_map: 0.0, // Not calculated in project-wide analysis
        r_syntax: 0.0,
        u_std: 0.0,
        s_sec: security_score.to_percentage(),
        t_cov: test_score.to_percentage(),
    };
    let _ = save_quality_snapshot("global", &scores); // Non-blocking: save fails silently

    let response = QualityAnalysisResponse {
        trust_score: overall,
        grade: grade.as_str().to_string(),
        metrics: MetricScores {
            test: test_score.to_percentage(),
            refactor: refactor_score.to_percentage(),
            usability: usability_score.to_percentage(),
            security: security_score.to_percentage(),
            time: time_score.to_percentage(),
        },
        file_count,
        violation_count: secret_count + complexity_count,
    };

    // Cache the result
    if let Ok(json_str) = serde_json::to_string(&response) {
        cache
            .quality_analysis
            .set(cache_key.to_string(), json_str, None)
            .await;
    }

    Ok(Json(response))
}

pub async fn check_quality(
    Json(payload): Json<QualityCheckRequest>,
) -> Result<Json<QualityCheckResponse>, StatusCode> {
    let project_root = std::env::current_dir().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let checker = RuleChecker::new();
    let relative_path = safe_quality_relative_path(Some(&payload.path))?;
    let max_complexity = payload.max_complexity.unwrap_or(10);

    let mut all_violations = Vec::new();

    if let Some(target_path) = safe_existing_quality_file(&project_root, &relative_path)? {
        if let Ok(code) = std::fs::read_to_string(&target_path) {
            all_violations.extend(checker.check_secrets(&code));
            all_violations.extend(checker.check_complexity(&code, max_complexity));
        }
    }

    let display_path = relative_path.display().to_string();
    let violations: Vec<ViolationInfo> = all_violations
        .iter()
        .map(|v| ViolationInfo {
            rule_id: v.rule_id.clone(),
            file: display_path.clone(),
            line: v.line,
            message: v.message.clone(),
            severity: format!("{:?}", v.severity),
        })
        .collect();

    let total_count = violations.len();

    Ok(Json(QualityCheckResponse {
        violations,
        total_count,
    }))
}

/// Query parameters for report generation
#[derive(Deserialize)]
pub struct ReportQuery {
    /// Output format: json, markdown, html (default: json)
    pub format: Option<String>,
}

pub async fn generate_report(
    query: axum::extract::Query<ReportQuery>,
) -> Result<Json<QualityReportResponse>, StatusCode> {
    use crate::commands::quality::report::{to_html, to_json, to_markdown, QualityReportGenerator};

    let specs_dir = crate::gido_paths::specs_dir();
    let fmt = query.format.as_deref().unwrap_or("json");

    if !specs_dir.exists() {
        // No specs directory — return empty report
        return Ok(Json(QualityReportResponse {
            format: fmt.to_string(),
            content: match fmt {
                "markdown" | "md" => {
                    "# 품질 리포트\n\n스펙이 없습니다. `gido spec new`로 스펙을 생성하세요."
                        .to_string()
                }
                "html" => "<h1>품질 리포트</h1><p>스펙이 없습니다.</p>".to_string(),
                _ => r#"{"summary":{"total_specs":0,"overall_score":0}}"#.to_string(),
            },
            generated_at: chrono::Local::now().to_rfc3339(),
        }));
    }

    let generator = QualityReportGenerator::new(specs_dir);
    let report = generator
        .generate()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let content = match fmt {
        "markdown" | "md" => to_markdown(&report),
        "html" => to_html(&report).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
        _ => to_json(&report).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
    };

    Ok(Json(QualityReportResponse {
        format: fmt.to_string(),
        content,
        generated_at: chrono::Local::now().to_rfc3339(),
    }))
}

/// Query parameters for code quality endpoint
#[derive(Deserialize)]
pub struct CodeQualityQuery {
    /// Optional path to scan (defaults to project root)
    pub path: Option<String>,
}

/// GET /api/quality/code — file-level violation details
pub async fn code_quality(
    Extension(cache): Extension<Arc<ApiCache>>,
    axum::extract::Query(query): axum::extract::Query<CodeQualityQuery>,
) -> Result<Json<CodeQualityResponse>, StatusCode> {
    let project_root = std::env::current_dir().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let target_path = safe_quality_relative_path(query.path.as_deref())?;

    let cache_key = format!("quality_code_{}", target_path.display());

    // Try cache first
    if let Some(cached) = cache.quality_code.get(&cache_key).await {
        if let Ok(data) = serde_json::from_str::<CodeQualityResponse>(&cached) {
            return Ok(Json(data));
        }
    }

    let checker = RuleChecker::new();

    let mut file_violations: Vec<CodeFileViolation> = Vec::new();
    let mut total_violations = 0usize;

    if let Some(scan_root) = safe_existing_quality_dir(&project_root, &target_path)? {
        for entry in walkdir::WalkDir::new(&scan_root)
            .follow_links(false)
            .max_depth(10)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if !entry.file_type().is_file() {
                continue;
            }

            let path = entry.path();

            // Skip build artifacts, dependencies, and cache directories
            let path_str = path.to_string_lossy();
            if path_str.contains("/target/")
                || path_str.contains("/node_modules/")
                || path_str.contains("/.git/")
                || path_str.contains("/vendor/")
                || path_str.contains("/dist/")
                || path_str.contains("/build/")
                || path_str.contains("/.venv/")
                || path_str.contains("/venv/")
                || path_str.contains("/__pycache__/")
                || path_str.contains("/.next/")
                || path_str.contains("/.nuxt/")
                || path_str.contains("/.cache/")
                || path_str.contains("/site-packages/")
                || path_str.contains("/pkg/mod/")
                || path_str.contains("/.m2/repository")
                || path_str.contains("/.cargo/registry/")
            {
                continue;
            }

            let _ext = match path.extension().and_then(|e| e.to_str()) {
                Some(ext) if matches!(ext, "rs" | "ts" | "tsx" | "js" | "jsx" | "py" | "go") => ext,
                _ => continue,
            };

            let code = match std::fs::read_to_string(path) {
                Ok(c) => c,
                Err(_) => continue,
            };

            let raw_violations = checker.check_all(&code, 10, 4, 150, 5);
            if raw_violations.is_empty() {
                continue;
            }

            let display_path = path
                .strip_prefix(&project_root)
                .unwrap_or(path)
                .display()
                .to_string();
            let mut critical_count = 0usize;

            let violations: Vec<ViolationInfo> = raw_violations
                .iter()
                .map(|v| {
                    if matches!(v.severity, gido::code_quality::RuleSeverity::Critical) {
                        critical_count += 1;
                    }
                    ViolationInfo {
                        rule_id: v.rule_id.clone(),
                        file: display_path.clone(),
                        line: v.line,
                        message: v.message.clone(),
                        severity: format!("{:?}", v.severity),
                    }
                })
                .collect();

            let count = violations.len();
            total_violations += count;

            file_violations.push(CodeFileViolation {
                path: display_path,
                violation_count: count,
                critical_count,
                violations,
            });
        }
    }

    // Sort by violation count descending
    file_violations.sort_by_key(|file| std::cmp::Reverse(file.violation_count));

    let total_files = file_violations.len();

    let response = CodeQualityResponse {
        files: file_violations.clone(),
        total_files,
        total_violations,
    };

    // Cache the result for 5 minutes
    if let Ok(json_str) = serde_json::to_string(&response) {
        cache
            .quality_code
            .set(
                cache_key,
                json_str,
                Some(std::time::Duration::from_secs(300)),
            )
            .await;
    }

    Ok(Json(response))
}

// ========== Manual Scan Handlers ==========

/// POST /api/quality/scan/start - 수동 스캔 시작
pub async fn start_scan(
    Extension(cache): Extension<Arc<ApiCache>>,
    Extension(scan_state): Extension<Arc<ScanState>>,
) -> Result<Json<ScanStateInfo>, StatusCode> {
    // 이미 실행 중인지 확인
    let current_state = scan_state.get().await;
    if current_state.status == ScanStatus::Running {
        return Ok(Json(current_state));
    }

    // 백그라운드에서 스캔 실행
    let scan_state_clone = scan_state.clone();
    let cache_clone = cache.clone();

    tokio::spawn(async move {
        // 파일 개수 먼저 파악
        let target_path = PathBuf::from(".");
        let total_files = count_code_files(&target_path);

        scan_state_clone.start(total_files).await;

        match run_code_scan(&scan_state_clone, &cache_clone).await {
            Ok(_) => {
                scan_state_clone.complete("스캔 완료".to_string()).await;
                // 캐시 무효화 (새 데이터가 있으므로)
                cache_clone
                    .quality_code
                    .invalidate("quality_code_global")
                    .await;
            }
            Err(e) => {
                scan_state_clone.fail(e).await;
            }
        }
    });

    Ok(Json(scan_state.get().await))
}

/// GET /api/quality/scan/status - 스캔 상태 조회
pub async fn get_scan_status(
    Extension(scan_state): Extension<Arc<ScanState>>,
) -> Result<Json<ScanStateInfo>, StatusCode> {
    Ok(Json(scan_state.get().await))
}

/// 코드 파일 개수 계산
fn count_code_files(path: &PathBuf) -> usize {
    let mut count = 0;
    if path.is_dir() {
        for entry in walkdir::WalkDir::new(path)
            .follow_links(false)
            .max_depth(10)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if !entry.file_type().is_file() {
                continue;
            }

            let path_str = entry.path().to_string_lossy();
            // Skip build artifacts, dependencies, and cache directories
            if path_str.contains("/target/")
                || path_str.contains("/node_modules/")
                || path_str.contains("/.git/")
                || path_str.contains("/vendor/")
                || path_str.contains("/dist/")
                || path_str.contains("/build/")
                || path_str.contains("/.venv/")
                || path_str.contains("/venv/")
                || path_str.contains("/__pycache__/")
                || path_str.contains("/.next/")
                || path_str.contains("/.nuxt/")
                || path_str.contains("/.cache/")
            {
                continue;
            }

            if let Some(ext) = entry.path().extension().and_then(|e| e.to_str()) {
                if matches!(ext, "rs" | "ts" | "tsx" | "js" | "jsx" | "py" | "go") {
                    count += 1;
                }
            }
        }
    }
    count
}

/// 백그라운드 스캔 실행
async fn run_code_scan(scan_state: &ScanState, cache: &Arc<ApiCache>) -> Result<(), String> {
    use std::time::Duration;
    let checker = RuleChecker::new();
    let target_path = PathBuf::from(".");

    let mut file_violations: Vec<CodeFileViolation> = Vec::new();
    let mut total_violations = 0usize;
    let mut files_scanned = 0usize;

    if target_path.is_dir() {
        for entry in walkdir::WalkDir::new(&target_path)
            .follow_links(false)
            .max_depth(10)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if !entry.file_type().is_file() {
                continue;
            }

            let path = entry.path();
            let path_str = path.to_string_lossy();

            // Skip directories
            if path_str.contains("/target/")
                || path_str.contains("/node_modules/")
                || path_str.contains("/.git/")
            {
                continue;
            }

            let _ext = match path.extension().and_then(|e| e.to_str()) {
                Some(ext) if matches!(ext, "rs" | "ts" | "tsx" | "js" | "jsx" | "py" | "go") => ext,
                _ => continue,
            };

            let code = match std::fs::read_to_string(path) {
                Ok(c) => c,
                Err(_) => continue,
            };

            let raw_violations = checker.check_all(&code, 10, 4, 150, 5);
            if raw_violations.is_empty() {
                files_scanned += 1;
                // 10개 파일마다 진행률 업데이트
                if files_scanned.is_multiple_of(10) {
                    scan_state
                        .update_progress(
                            files_scanned,
                            format!(
                                "스캔 중... ({}/{})",
                                files_scanned,
                                scan_state.get().await.total_files
                            ),
                        )
                        .await;
                }
                continue;
            }

            let display_path = path
                .strip_prefix("./")
                .unwrap_or(path)
                .display()
                .to_string();
            let mut critical_count = 0usize;

            let violations: Vec<ViolationInfo> = raw_violations
                .iter()
                .map(|v| {
                    if matches!(v.severity, gido::code_quality::RuleSeverity::Critical) {
                        critical_count += 1;
                    }
                    ViolationInfo {
                        rule_id: v.rule_id.clone(),
                        file: display_path.clone(),
                        line: v.line,
                        message: v.message.clone(),
                        severity: format!("{:?}", v.severity),
                    }
                })
                .collect();

            let count = violations.len();
            total_violations += count;
            files_scanned += 1;

            file_violations.push(CodeFileViolation {
                path: display_path,
                violation_count: count,
                critical_count,
                violations,
            });
        }
    }

    // Sort by violation count descending
    file_violations.sort_by_key(|file| std::cmp::Reverse(file.violation_count));

    let total_files = file_violations.len();

    let response = CodeQualityResponse {
        files: file_violations,
        total_files,
        total_violations,
    };

    // 캐시에 저장
    if let Ok(json_str) = serde_json::to_string(&response) {
        cache
            .quality_code
            .set(
                "quality_code_global".to_string(),
                json_str,
                Some(Duration::from_secs(300)),
            )
            .await;
    }

    Ok(())
}
