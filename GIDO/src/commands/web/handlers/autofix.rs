//! 웹 대시보드용 Auto-Fix API 핸들러

use axum::{
    extract::{Path, Query},
    http::StatusCode,
    response::Json,
};
use chrono::Local;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path as FsPath, PathBuf};
use std::sync::{LazyLock, Mutex, MutexGuard};

use crate::commands::web::helpers::{find_specs_dir, is_safe_spec_id, safe_spec_dir_path};

static FIX_SESSIONS: LazyLock<Mutex<HashMap<String, FixSession>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

fn sessions_store() -> Result<MutexGuard<'static, HashMap<String, FixSession>>, StatusCode> {
    FIX_SESSIONS
        .lock()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

#[derive(Debug, Deserialize)]
pub struct IssuesQuery {
    pub spec_id: Option<String>,
    pub severity: Option<String>,
    pub auto_fixable_only: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct AnalyzeRequest {
    pub spec_id: String,
}

#[derive(Debug, Deserialize)]
pub struct GenerateRequest {
    pub spec_id: String,
    pub issue_ids: Vec<String>,
    pub use_llm: Option<bool>,
    pub style: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ApplyRequest {
    pub session_id: String,
    pub issue_ids: Vec<String>,
    pub backup: Option<bool>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FixIssueType {
    EarsViolation,
    RfcKeywordError,
    MissingSection,
    AmbiguousTerm,
    DuplicateContent,
    IdFormatError,
    MissingValidationCriteria,
    Other,
}

impl FixIssueType {
    fn as_str(&self) -> &'static str {
        match self {
            FixIssueType::EarsViolation => "ears_violation",
            FixIssueType::RfcKeywordError => "rfc_keyword_error",
            FixIssueType::MissingSection => "missing_section",
            FixIssueType::AmbiguousTerm => "ambiguous_term",
            FixIssueType::DuplicateContent => "duplicate_content",
            FixIssueType::IdFormatError => "id_format_error",
            FixIssueType::MissingValidationCriteria => "missing_validation_criteria",
            FixIssueType::Other => "other",
        }
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FixSeverity {
    Error,
    Warning,
    Suggestion,
    Info,
}

impl FixSeverity {
    fn as_str(&self) -> &'static str {
        match self {
            FixSeverity::Error => "error",
            FixSeverity::Warning => "warning",
            FixSeverity::Suggestion => "suggestion",
            FixSeverity::Info => "info",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct FixAlternative {
    pub id: String,
    pub content: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct FixSuggestion {
    pub content: String,
    pub reason: String,
    pub expected_effect: Option<String>,
    pub alternatives: Vec<FixAlternative>,
}

#[derive(Debug, Clone, Serialize)]
pub struct FixIssue {
    pub id: String,
    pub spec_id: String,
    pub issue_type: FixIssueType,
    pub severity: FixSeverity,
    pub line: Option<usize>,
    pub requirement_id: Option<String>,
    pub title: String,
    pub description: String,
    pub original_content: Option<String>,
    pub suggestion: FixSuggestion,
    pub auto_fixable: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FixSessionStatus {
    Ready,
    Completed,
    Error,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FixMethod {
    Auto,
    Manual,
}

#[derive(Debug, Clone, Serialize)]
pub struct AppliedFix {
    pub issue_id: String,
    pub applied_at: String,
    pub original: String,
    pub modified: String,
    pub method: FixMethod,
}

#[derive(Debug, Clone, Serialize)]
pub struct FixSession {
    pub id: String,
    pub spec_id: String,
    pub created_at: String,
    pub issues: Vec<FixIssue>,
    pub applied_fixes: Vec<AppliedFix>,
    pub status: FixSessionStatus,
}

#[derive(Debug, Clone, Serialize)]
pub struct FixError {
    pub issue_id: String,
    pub error: String,
}

#[derive(Serialize)]
pub struct IssuesResponse {
    pub issues: Vec<FixIssue>,
    pub total: u32,
}

#[derive(Serialize)]
pub struct FixAnalysis {
    pub spec_id: String,
    pub total_issues: u32,
    pub auto_fixable_count: u32,
    pub by_severity: HashMap<String, u32>,
    pub by_type: HashMap<String, u32>,
    pub estimated_time_minutes: u32,
}

#[derive(Serialize)]
pub struct GenerateResponse {
    pub session_id: String,
    pub issues: Vec<FixIssue>,
    pub estimated_time_minutes: u32,
}

#[derive(Serialize)]
pub struct ApplyResponse {
    pub session_id: String,
    pub succeeded: Vec<String>,
    pub failed: Vec<FixError>,
    pub backup_path: Option<String>,
}

pub async fn autofix_issues_handler(
    Query(params): Query<IssuesQuery>,
) -> Result<Json<IssuesResponse>, StatusCode> {
    let mut issues = load_issues(params.spec_id.as_deref())?;
    filter_issues(&mut issues, &params);

    Ok(Json(IssuesResponse {
        total: issues.len() as u32,
        issues,
    }))
}

pub async fn autofix_analyze_handler(
    Json(req): Json<AnalyzeRequest>,
) -> Result<Json<FixAnalysis>, StatusCode> {
    let content = read_spec_requirements(&req.spec_id)?;
    let issues = analyze_spec_content(&req.spec_id, &content);

    Ok(Json(create_analysis(&req.spec_id, &issues)))
}

pub async fn autofix_generate_handler(
    Json(req): Json<GenerateRequest>,
) -> Result<Json<GenerateResponse>, StatusCode> {
    let content = read_spec_requirements(&req.spec_id)?;
    let mut issues = analyze_spec_content(&req.spec_id, &content);
    issues.retain(|issue| req.issue_ids.contains(&issue.id));

    if req.use_llm.unwrap_or(false) {
        mark_llm_generation_unavailable(&mut issues, req.style.as_deref());
    }

    let session_id = generate_session_id();
    let session = FixSession {
        id: session_id.clone(),
        spec_id: req.spec_id,
        created_at: Local::now().to_rfc3339(),
        issues: issues.clone(),
        applied_fixes: vec![],
        status: FixSessionStatus::Ready,
    };

    sessions_store()?.insert(session_id.clone(), session);

    Ok(Json(GenerateResponse {
        session_id,
        estimated_time_minutes: estimate_minutes(&issues),
        issues,
    }))
}

pub async fn autofix_apply_handler(
    Json(req): Json<ApplyRequest>,
) -> Result<Json<ApplyResponse>, StatusCode> {
    let session = {
        let sessions = sessions_store()?;
        sessions
            .get(&req.session_id)
            .cloned()
            .ok_or(StatusCode::NOT_FOUND)?
    };

    let req_path = spec_requirements_path(&session.spec_id)?;
    let backup_path = if req.backup.unwrap_or(true) {
        Some(
            backup_spec_file(&req_path)
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
                .to_string_lossy()
                .to_string(),
        )
    } else {
        None
    };

    let content =
        std::fs::read_to_string(&req_path).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let mut lines: Vec<String> = content.lines().map(str::to_string).collect();

    let (succeeded, failed, applied_fixes) =
        apply_selected_issues(&mut lines, &session.issues, &req.issue_ids);
    std::fs::write(&req_path, lines.join("\n")).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if let Some(stored_session) = sessions_store()?.get_mut(&req.session_id) {
        stored_session.status = FixSessionStatus::Completed;
        stored_session.applied_fixes.extend(applied_fixes);
    }

    Ok(Json(ApplyResponse {
        session_id: req.session_id,
        succeeded,
        failed,
        backup_path,
    }))
}

pub async fn autofix_session_handler(
    Path(session_id): Path<String>,
) -> Result<Json<FixSession>, StatusCode> {
    let sessions = sessions_store()?;
    let session = sessions
        .get(&session_id)
        .cloned()
        .ok_or(StatusCode::NOT_FOUND)?;

    Ok(Json(session))
}

pub async fn autofix_sessions_handler() -> Result<Json<serde_json::Value>, StatusCode> {
    let sessions = sessions_store()?;
    let session_list: Vec<FixSession> = sessions.values().cloned().collect();

    Ok(Json(serde_json::json!({
        "sessions": session_list,
        "total": session_list.len(),
    })))
}

fn load_issues(spec_id: Option<&str>) -> Result<Vec<FixIssue>, StatusCode> {
    match spec_id {
        Some(id) => {
            let content = read_spec_requirements(id)?;
            Ok(analyze_spec_content(id, &content))
        }
        None => {
            let specs_dir = find_specs_dir().ok_or(StatusCode::NOT_FOUND)?;
            let mut issues = Vec::new();
            collect_spec_issues(&specs_dir, &specs_dir, &mut issues)?;
            Ok(issues)
        }
    }
}

fn collect_spec_issues(
    base_dir: &FsPath,
    current_dir: &FsPath,
    issues: &mut Vec<FixIssue>,
) -> Result<(), StatusCode> {
    for entry in std::fs::read_dir(current_dir).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)? {
        let entry = entry.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        if !entry.file_type().is_ok_and(|file_type| file_type.is_dir()) {
            continue;
        }

        let path = entry.path();
        if !is_real_dir(&path) {
            continue;
        }

        let req_path = path.join("requirements.md");
        if is_real_file(&req_path) {
            let spec_id = path
                .strip_prefix(base_dir)
                .map(|p| p.to_string_lossy().replace('\\', "/"))
                .unwrap_or_else(|_| entry.file_name().to_string_lossy().to_string());
            let content = std::fs::read_to_string(&req_path)
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
            issues.extend(analyze_spec_content(&spec_id, &content));
        } else {
            collect_spec_issues(base_dir, &path, issues)?;
        }
    }

    Ok(())
}

fn filter_issues(issues: &mut Vec<FixIssue>, params: &IssuesQuery) {
    if let Some(severity) = &params.severity {
        issues.retain(|issue| issue.severity.as_str() == severity);
    }

    if params.auto_fixable_only.unwrap_or(false) {
        issues.retain(|issue| issue.auto_fixable);
    }
}

fn read_spec_requirements(spec_id: &str) -> Result<String, StatusCode> {
    let req_path = spec_requirements_path(spec_id)?;
    std::fs::read_to_string(req_path).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

fn existing_requirements_path(spec_dir: &FsPath) -> Result<PathBuf, StatusCode> {
    if !path_exists_no_follow(spec_dir) {
        return Err(StatusCode::NOT_FOUND);
    }
    if !is_real_dir(spec_dir) {
        return Err(StatusCode::BAD_REQUEST);
    }

    let req_path = spec_dir.join("requirements.md");
    if !path_exists_no_follow(&req_path) {
        return Err(StatusCode::NOT_FOUND);
    }
    if !is_real_file(&req_path) {
        return Err(StatusCode::BAD_REQUEST);
    }

    Ok(req_path)
}

fn spec_requirements_path(spec_id: &str) -> Result<PathBuf, StatusCode> {
    if !is_safe_spec_id(spec_id) {
        return Err(StatusCode::BAD_REQUEST);
    }

    let specs_dir = find_specs_dir().ok_or(StatusCode::NOT_FOUND)?;
    let spec_dir = safe_spec_dir_path(&specs_dir, spec_id).map_err(|_| StatusCode::BAD_REQUEST)?;
    existing_requirements_path(&spec_dir)
}

fn analyze_spec_content(spec_id: &str, content: &str) -> Vec<FixIssue> {
    let mut issues = Vec::new();

    if !contains_requirements_section(content) {
        issues.push(section_issue(
            spec_id,
            "requirements",
            "요구사항 섹션 누락",
            "requirements.md에 `## 요구사항` 또는 `## Requirements` 섹션이 없습니다.",
            "## 요구사항\n\n",
        ));
    }

    if !contains_validation_section(content) {
        issues.push(section_issue(
            spec_id,
            "validation",
            "검증 기준 섹션 누락",
            "검증 기준 또는 acceptance 섹션이 없어 구현 완료 판정이 어렵습니다.",
            "\n## 검증 기준\n\n- 각 요구사항은 테스트 또는 리뷰 기준을 포함한다.\n",
        ));
    }

    let mut seen_ids: HashMap<String, usize> = HashMap::new();
    for (index, line) in content.lines().enumerate() {
        let line_no = index + 1;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        if let Some(req_id) = extract_requirement_id(trimmed) {
            if let Some(first_line) = seen_ids.insert(req_id.clone(), line_no) {
                issues.push(FixIssue {
                    id: format!("{spec_id}-duplicate-{line_no}"),
                    spec_id: spec_id.to_string(),
                    issue_type: FixIssueType::DuplicateContent,
                    severity: FixSeverity::Error,
                    line: Some(line_no),
                    requirement_id: Some(req_id.clone()),
                    title: "중복 요구사항 ID".to_string(),
                    description: format!(
                        "`{req_id}`가 {first_line}행과 {line_no}행에 중복으로 등장합니다."
                    ),
                    original_content: Some(line.to_string()),
                    suggestion: FixSuggestion {
                        content: line.to_string(),
                        reason: "중복 ID는 사람이 의미에 맞게 재부여해야 합니다.".to_string(),
                        expected_effect: Some("요구사항 추적성 회복".to_string()),
                        alternatives: vec![],
                    },
                    auto_fixable: false,
                });
            }
        }

        if is_requirement_like(trimmed) && !has_rfc_keyword(trimmed) {
            issues.push(FixIssue {
                id: format!("{spec_id}-rfc-{line_no}"),
                spec_id: spec_id.to_string(),
                issue_type: FixIssueType::RfcKeywordError,
                severity: FixSeverity::Warning,
                line: Some(line_no),
                requirement_id: extract_requirement_id(trimmed),
                title: "RFC 2119 키워드 누락".to_string(),
                description: "요구사항 문장에 MUST/SHALL/SHOULD/MAY 키워드가 없습니다.".to_string(),
                original_content: Some(line.to_string()),
                suggestion: FixSuggestion {
                    content: add_must_keyword(line),
                    reason: "명시적인 필수/권고 수준을 부여합니다.".to_string(),
                    expected_effect: Some("RFC 2119 준수율 개선".to_string()),
                    alternatives: vec![],
                },
                auto_fixable: true,
            });
        }

        if is_requirement_like(trimmed) && !has_ears_trigger(trimmed) {
            issues.push(FixIssue {
                id: format!("{spec_id}-ears-{line_no}"),
                spec_id: spec_id.to_string(),
                issue_type: FixIssueType::EarsViolation,
                severity: FixSeverity::Suggestion,
                line: Some(line_no),
                requirement_id: extract_requirement_id(trimmed),
                title: "EARS 트리거 누락".to_string(),
                description: "WHEN/IF/WHILE/WHERE 또는 동등한 조건 트리거가 없습니다.".to_string(),
                original_content: Some(line.to_string()),
                suggestion: FixSuggestion {
                    content: format!("WHEN <조건>이면, {trimmed}"),
                    reason: "조건 기반 요구사항 문장으로 바꿔야 합니다.".to_string(),
                    expected_effect: Some("EARS 형식 명확성 개선".to_string()),
                    alternatives: vec![],
                },
                auto_fixable: false,
            });
        }
    }

    issues
}

fn section_issue(
    spec_id: &str,
    suffix: &str,
    title: &str,
    description: &str,
    content: &str,
) -> FixIssue {
    FixIssue {
        id: format!("{spec_id}-missing-{suffix}"),
        spec_id: spec_id.to_string(),
        issue_type: FixIssueType::MissingSection,
        severity: FixSeverity::Warning,
        line: None,
        requirement_id: None,
        title: title.to_string(),
        description: description.to_string(),
        original_content: None,
        suggestion: FixSuggestion {
            content: content.to_string(),
            reason: "스펙 구조를 완성해야 합니다.".to_string(),
            expected_effect: Some("스펙 탐색성과 검증 가능성 개선".to_string()),
            alternatives: vec![],
        },
        auto_fixable: false,
    }
}

fn create_analysis(spec_id: &str, issues: &[FixIssue]) -> FixAnalysis {
    let mut by_severity = HashMap::new();
    let mut by_type = HashMap::new();

    for issue in issues {
        *by_severity
            .entry(issue.severity.as_str().to_string())
            .or_insert(0) += 1;
        *by_type
            .entry(issue.issue_type.as_str().to_string())
            .or_insert(0) += 1;
    }

    FixAnalysis {
        spec_id: spec_id.to_string(),
        total_issues: issues.len() as u32,
        auto_fixable_count: issues.iter().filter(|issue| issue.auto_fixable).count() as u32,
        by_severity,
        by_type,
        estimated_time_minutes: estimate_minutes(issues),
    }
}

fn apply_selected_issues(
    lines: &mut [String],
    issues: &[FixIssue],
    issue_ids: &[String],
) -> (Vec<String>, Vec<FixError>, Vec<AppliedFix>) {
    let mut succeeded = Vec::new();
    let mut failed = Vec::new();
    let mut applied_fixes = Vec::new();

    for issue_id in issue_ids {
        let Some(issue) = issues.iter().find(|issue| &issue.id == issue_id) else {
            failed.push(FixError {
                issue_id: issue_id.clone(),
                error: "세션에서 이슈를 찾을 수 없음".to_string(),
            });
            continue;
        };

        if !issue.auto_fixable {
            failed.push(FixError {
                issue_id: issue.id.clone(),
                error: "자동 적용 불가 - 수동 검토 필요".to_string(),
            });
            continue;
        }

        let Some(line_no) = issue.line else {
            failed.push(FixError {
                issue_id: issue.id.clone(),
                error: "줄 번호가 없어 자동 적용할 수 없음".to_string(),
            });
            continue;
        };

        let Some(line) = lines.get_mut(line_no.saturating_sub(1)) else {
            failed.push(FixError {
                issue_id: issue.id.clone(),
                error: "대상 줄이 현재 파일 범위를 벗어남".to_string(),
            });
            continue;
        };

        let original = line.clone();
        *line = issue.suggestion.content.clone();
        succeeded.push(issue.id.clone());
        applied_fixes.push(AppliedFix {
            issue_id: issue.id.clone(),
            applied_at: Local::now().to_rfc3339(),
            original,
            modified: issue.suggestion.content.clone(),
            method: FixMethod::Auto,
        });
    }

    (succeeded, failed, applied_fixes)
}

fn mark_llm_generation_unavailable(issues: &mut [FixIssue], style: Option<&str>) {
    let style_label = style.unwrap_or("template_compliant");
    for issue in issues {
        if !issue.auto_fixable {
            issue.suggestion.reason = format!(
                "LLM 생성은 웹 백엔드에서 아직 활성화되지 않았습니다. 요청 스타일: {style_label}"
            );
        }
    }
}

fn backup_spec_file(path: &FsPath) -> Result<PathBuf, String> {
    let timestamp = Local::now().format("%Y%m%d%H%M%S%3f");
    let backup_path = path.with_extension(format!("md.bak.{timestamp}"));
    if path_exists_no_follow(&backup_path) {
        return Err(format!(
            "backup path already exists: {}",
            backup_path.display()
        ));
    }

    std::fs::copy(path, &backup_path)
        .map_err(|e| format!("backup failed: {e}"))
        .map(|_| backup_path)
}

fn path_exists_no_follow(path: &FsPath) -> bool {
    std::fs::symlink_metadata(path).is_ok()
}

fn is_real_file(path: &FsPath) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_file())
}

fn is_real_dir(path: &FsPath) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_dir())
}

fn generate_session_id() -> String {
    format!("fix-{}", Local::now().timestamp_millis())
}

fn estimate_minutes(issues: &[FixIssue]) -> u32 {
    issues
        .iter()
        .map(|issue| if issue.auto_fixable { 1 } else { 5 })
        .sum::<u32>()
        .max(1)
}

fn contains_requirements_section(content: &str) -> bool {
    content.contains("## 요구사항") || content.contains("## Requirements")
}

fn contains_validation_section(content: &str) -> bool {
    content.contains("## 검증")
        || content.contains("## Acceptance")
        || content.contains("## Validation")
}

fn is_requirement_like(line: &str) -> bool {
    line.contains("G-")
        || line.contains("WHEN ")
        || line.contains("IF ")
        || line.contains("시스템은")
        || line.contains('🟢')
        || line.contains('🔵')
        || line.contains('🟡')
        || line.contains('🔴')
}

fn has_rfc_keyword(line: &str) -> bool {
    ["MUST", "SHALL", "SHOULD", "MAY"]
        .iter()
        .any(|keyword| line.contains(keyword))
}

fn has_ears_trigger(line: &str) -> bool {
    ["WHEN", "IF", "WHILE", "WHERE", "경우", "하면", "때"]
        .iter()
        .any(|trigger| line.contains(trigger))
}

fn extract_requirement_id(line: &str) -> Option<String> {
    line.split(|c: char| c.is_whitespace() || matches!(c, '[' | ']' | '(' | ')' | ':' | ','))
        .find(|part| part.starts_with("G-") && part.matches('-').count() >= 2)
        .map(str::to_string)
}

fn add_must_keyword(line: &str) -> String {
    if line.contains("시스템은") {
        line.replacen("시스템은", "시스템은 **MUST**", 1)
    } else {
        format!("{line} **MUST**")
    }
}

#[cfg(test)]
mod tests {
    use super::{
        add_must_keyword, analyze_spec_content, apply_selected_issues, collect_spec_issues,
        existing_requirements_path, spec_requirements_path,
    };
    use axum::http::StatusCode;

    #[test]
    fn analyze_spec_content_flags_rfc_keyword_gap() {
        let content = "## 요구사항\n\n🟢 [G-SFR-AUTH-001] WHEN 사용자가 로그인하면, 시스템은 JWT를 발급한다\n\n## 검증 기준\n";

        let issues = analyze_spec_content("auth", content);

        assert!(issues
            .iter()
            .any(|issue| issue.id == "auth-rfc-3" && issue.auto_fixable));
        assert!(issues.iter().all(|issue| issue.spec_id == "auth"));
    }

    #[test]
    fn apply_selected_issues_replaces_auto_fixable_line() {
        let content = "## 요구사항\n\n🟢 [G-SFR-AUTH-001] WHEN 사용자가 로그인하면, 시스템은 JWT를 발급한다\n\n## 검증 기준\n";
        let issues = analyze_spec_content("auth", content);
        let issue_id = "auth-rfc-3".to_string();
        let mut lines: Vec<String> = content.lines().map(str::to_string).collect();

        let (succeeded, failed, applied) = apply_selected_issues(&mut lines, &issues, &[issue_id]);

        assert_eq!(succeeded, vec!["auth-rfc-3"]);
        assert!(failed.is_empty());
        assert_eq!(applied.len(), 1);
        assert!(lines[2].contains("**MUST**"));
    }

    #[test]
    fn add_must_keyword_keeps_non_system_lines_readable() {
        assert_eq!(
            add_must_keyword("G-SFR-AUTH-001 토큰을 발급한다"),
            "G-SFR-AUTH-001 토큰을 발급한다 **MUST**"
        );
    }

    #[test]
    fn spec_requirements_path_rejects_invalid_id_before_specs_lookup() {
        assert_eq!(
            spec_requirements_path("../auth").expect_err("invalid id"),
            StatusCode::BAD_REQUEST
        );
    }

    #[cfg(unix)]
    #[test]
    fn existing_requirements_path_rejects_symlinked_requirements() {
        let spec_dir = tempfile::tempdir().expect("spec dir");
        let outside = tempfile::NamedTempFile::new().expect("outside file");
        std::os::unix::fs::symlink(outside.path(), spec_dir.path().join("requirements.md"))
            .expect("requirements symlink");

        assert_eq!(
            existing_requirements_path(spec_dir.path()).expect_err("symlinked requirements"),
            StatusCode::BAD_REQUEST
        );
    }

    #[cfg(unix)]
    #[test]
    fn collect_spec_issues_skips_symlinked_spec_dirs() {
        let specs_dir = tempfile::tempdir().expect("specs dir");
        let outside = tempfile::tempdir().expect("outside spec");
        std::fs::write(
            outside.path().join("requirements.md"),
            "## 요구사항\n\nG-SFR-AUTH-001 로그인한다\n",
        )
        .expect("outside requirements");
        std::os::unix::fs::symlink(outside.path(), specs_dir.path().join("auth"))
            .expect("spec dir symlink");

        let mut issues = Vec::new();
        collect_spec_issues(specs_dir.path(), specs_dir.path(), &mut issues)
            .expect("collection should succeed");

        assert!(issues.is_empty(), "symlinked spec dir must not be scanned");
    }
}
