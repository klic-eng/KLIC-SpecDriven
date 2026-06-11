//! 검색, Diff, Export, Impact 핸들러
//!
//! 스펙 내용 검색, 변경 이력, 내보내기, 영향 분석 기능

use axum::{
    extract::{Path, Query},
    http::StatusCode,
    response::Json,
    Extension,
};
use serde::{Deserialize, Serialize};
use std::path::{Path as FsPath, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::time::Duration;

use super::super::cache::ApiCache;
use super::super::helpers::*;
use super::super::types::*;
use crate::compliance::pii_filter::{check_pii, PiiSeverity};

fn compile_regex(pattern: &str) -> Result<regex::Regex, regex::Error> {
    regex::Regex::new(pattern)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mermaid_block_bounds_returns_none_for_unclosed_block() {
        assert!(mermaid_block_bounds("```mermaid\ngraph TD\n").is_none());
    }

    #[test]
    fn mermaid_block_bounds_finds_first_block() {
        let content = "before\n```mermaid\ngraph TD\nA-->B\n```\nafter";

        let (start, end) = mermaid_block_bounds(content).expect("block should be found");

        assert_eq!(content[start..end].trim(), "graph TD\nA-->B");
    }

    #[test]
    fn compile_regex_reports_invalid_patterns() {
        assert!(compile_regex("(").is_err());
    }

    #[test]
    fn parse_git_log_numstat_builds_commit_summaries() {
        let log = concat!(
            "1111111\x1fAda\x1f2026-06-10\x1ffeat: update spec\n",
            "12\t3\t.gido/specs/auth/requirements.md\n",
            "-\t-\t.gido/specs/auth/diagram.png\n",
            "2222222\x1fBob\x1f2026-06-09\x1fdocs: initial spec\n",
            "5\t0\t.gido/specs/auth/requirements.md\n",
        );

        let commits = parse_git_log_numstat(log);

        assert_eq!(commits.len(), 2);
        assert_eq!(commits[0].hash, "1111111");
        assert_eq!(commits[0].message, "feat: update spec");
        assert_eq!(commits[0].author, "Ada");
        assert_eq!(commits[0].date, "2026-06-10");
        assert_eq!(commits[0].additions, 12);
        assert_eq!(commits[0].deletions, 3);
        assert_eq!(commits[1].hash, "2222222");
        assert_eq!(commits[1].additions, 5);
        assert_eq!(commits[1].deletions, 0);
    }

    #[test]
    fn requirements_csv_uses_parsed_requirement_fields() {
        let content = r#"🟢 **[G-SFR-AUTH-001]** MVP 사용자는 "로그인"할 수 있어야 한다 MUST"#;

        let csv = requirements_csv(content);

        assert!(csv.starts_with("ID,Type,Description,Priority\n"));
        assert!(csv.contains(
            "\"G-SFR-AUTH-001\",\"SFR\",\"MVP 사용자는 \"\"로그인\"\"할 수 있어야 한다 MUST\",\"mvp\""
        ));
        assert!(!csv.contains("\"Normal\""));
    }

    #[test]
    fn ai_compliance_response_from_specs_dir_uses_real_specs_without_demo_values() {
        let dir = tempfile::tempdir().expect("temp dir");
        let spec_dir = dir.path().join("clean-spec");
        std::fs::create_dir_all(&spec_dir).expect("spec dir");
        std::fs::write(
            spec_dir.join("requirements.md"),
            "# Clean Spec\n\nWHEN 사용자가 요청하면,\n시스템은 결과를 MUST 반환한다\n",
        )
        .expect("requirements");

        let response = ai_compliance_response_from_specs_dir(Some(dir.path()));

        assert!(response
            .checks
            .iter()
            .all(|check| !check.id.starts_with("AI-")));
        assert!(response
            .pii_findings
            .iter()
            .all(|finding| finding.file != "src/data/sample.json"));
        assert!(response
            .checks
            .iter()
            .any(|check| check.id == "K-LAW-PII" && check.status == "pass"));
        assert_eq!(response.deepfake_risk.level, "low");
    }

    #[test]
    fn ai_compliance_response_from_specs_dir_reports_real_pii_locations() {
        let dir = tempfile::tempdir().expect("temp dir");
        let spec_dir = dir.path().join("privacy");
        std::fs::create_dir_all(&spec_dir).expect("spec dir");
        std::fs::write(
            spec_dir.join("requirements.md"),
            "# Privacy\n\nWHEN 담당자가 테스트 데이터를 입력하면,\n시스템은 user@example.com 을 MUST 마스킹한다\n",
        )
        .expect("requirements");

        let response = ai_compliance_response_from_specs_dir(Some(dir.path()));

        let finding = response
            .pii_findings
            .iter()
            .find(|finding| finding.pii_type == "이메일")
            .expect("email finding");

        assert_eq!(finding.file, "privacy/requirements.md");
        assert_eq!(finding.line, 4);
        assert_eq!(finding.severity, "high");
        assert!(response
            .checks
            .iter()
            .any(|check| check.id == "K-LAW-PII" && check.status == "warning"));
    }

    #[cfg(unix)]
    #[test]
    fn collect_requirement_files_skips_symlinked_requirements() {
        let dir = tempfile::tempdir().expect("specs dir");
        let spec_dir = dir.path().join("privacy");
        std::fs::create_dir_all(&spec_dir).expect("spec dir");
        let outside = tempfile::NamedTempFile::new().expect("outside file");
        std::os::unix::fs::symlink(outside.path(), spec_dir.join("requirements.md"))
            .expect("requirements symlink");

        let files = collect_requirement_files(dir.path());

        assert!(
            files.is_empty(),
            "symlinked requirements must not be collected"
        );
    }

    #[cfg(unix)]
    #[test]
    fn existing_export_spec_dir_rejects_symlinked_spec_dirs() {
        let specs_dir = tempfile::tempdir().expect("specs dir");
        let outside = tempfile::tempdir().expect("outside spec");
        std::os::unix::fs::symlink(outside.path(), specs_dir.path().join("privacy"))
            .expect("spec symlink");

        assert_eq!(
            existing_export_spec_dir(specs_dir.path(), "privacy").expect_err("symlinked spec dir"),
            StatusCode::BAD_REQUEST
        );
    }

    #[cfg(unix)]
    #[test]
    fn existing_export_markdown_file_path_rejects_symlinked_files() {
        let spec_dir = tempfile::tempdir().expect("spec dir");
        let outside = tempfile::NamedTempFile::new().expect("outside file");
        std::os::unix::fs::symlink(outside.path(), spec_dir.path().join("requirements.md"))
            .expect("requirements symlink");

        assert_eq!(
            existing_export_markdown_file_path(spec_dir.path(), "requirements.md")
                .expect_err("symlinked requirements"),
            StatusCode::BAD_REQUEST
        );
    }
}

fn existing_export_spec_dir(specs_dir: &FsPath, id: &str) -> Result<PathBuf, StatusCode> {
    let spec_dir = safe_spec_dir_path(specs_dir, id).map_err(|_| StatusCode::BAD_REQUEST)?;
    if !path_exists_no_follow(&spec_dir) {
        return Err(StatusCode::NOT_FOUND);
    }
    if !is_real_dir(&spec_dir) {
        return Err(StatusCode::BAD_REQUEST);
    }

    Ok(spec_dir)
}

fn existing_export_markdown_file_path(
    spec_dir: &FsPath,
    file_name: &str,
) -> Result<Option<PathBuf>, StatusCode> {
    if !is_real_dir(spec_dir) {
        return Err(StatusCode::BAD_REQUEST);
    }

    let path = spec_dir.join(file_name);
    if !path_exists_no_follow(&path) {
        return Ok(None);
    }
    if !is_real_file(&path) {
        return Err(StatusCode::BAD_REQUEST);
    }

    Ok(Some(path))
}

fn required_export_markdown_file_path(
    spec_dir: &FsPath,
    file_name: &str,
) -> Result<PathBuf, StatusCode> {
    existing_export_markdown_file_path(spec_dir, file_name)?.ok_or(StatusCode::NOT_FOUND)
}

fn read_optional_export_markdown(
    spec_dir: &FsPath,
    file_name: &str,
) -> Result<Option<String>, StatusCode> {
    let Some(path) = existing_export_markdown_file_path(spec_dir, file_name)? else {
        return Ok(None);
    };

    std::fs::read_to_string(path)
        .map(Some)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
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

// ═══════════════════════════════════════════════════════════════════════════
// Search API 핸들러
// ═══════════════════════════════════════════════════════════════════════════

#[derive(Deserialize)]
pub struct SearchQuery {
    pub q: Option<String>,
}

pub async fn search_handler(
    axum::extract::Query(params): axum::extract::Query<SearchQuery>,
) -> Json<SearchResponse> {
    let query = params.q.unwrap_or_default();

    if query.is_empty() {
        return Json(SearchResponse {
            query,
            total: 0,
            results: vec![],
        });
    }

    let specs_dir = match find_specs_dir() {
        Some(d) => d,
        None => {
            return Json(SearchResponse {
                query,
                total: 0,
                results: vec![],
            });
        }
    };

    let query_lower = query.to_lowercase();
    let Ok(req_id_re) = compile_regex(r"\[([G]-[A-Z]{2,5}(?:-[A-Z]+)*-\d{3})\]") else {
        return Json(SearchResponse {
            query,
            total: 0,
            results: vec![],
        });
    };

    // Collect scored matches: (spec_id, spec_title, req_id, content, line, score)
    let mut scored: Vec<(String, String, Option<String>, String, u32, f64)> = Vec::new();

    if let Ok(entries) = std::fs::read_dir(&specs_dir) {
        for entry in entries.flatten() {
            if !entry.path().is_dir() {
                continue;
            }
            let spec_id = entry.file_name().to_string_lossy().to_string();
            let req_path = entry.path().join("requirements.md");

            let content = match std::fs::read_to_string(&req_path) {
                Ok(c) => c,
                Err(_) => continue,
            };
            let (title, ..) = parse_spec_metadata(&content);
            let spec_id_lower = spec_id.to_lowercase();

            for (line_num, line) in content.lines().enumerate() {
                let line_lower = line.to_lowercase();
                if !line_lower.contains(&query_lower) {
                    continue;
                }

                // Skip empty / separator / header-only lines
                let trimmed = line.trim();
                if trimmed.is_empty()
                    || trimmed.starts_with('|')
                        && trimmed.chars().all(|c| c == '|' || c == '-' || c == ' ')
                {
                    continue;
                }

                // Extract requirement ID
                let req_id = req_id_re
                    .captures(line)
                    .and_then(|caps| caps.get(1))
                    .map(|m| m.as_str().to_string());

                // Score: ID match > spec_id match > body match
                let mut score = 1.0;
                if let Some(ref rid) = req_id {
                    if rid.to_lowercase().contains(&query_lower) {
                        score += 10.0; // Direct ID match
                    }
                }
                if spec_id_lower.contains(&query_lower) {
                    score += 5.0; // Spec ID match
                }
                if line_lower.contains(&format!("{} ", query_lower))
                    || line_lower.starts_with(&query_lower)
                {
                    score += 2.0; // Word boundary
                }
                // Bonus: requirement lines (have tier icons or EARS keywords)
                if trimmed.contains("MUST") || trimmed.contains("SHALL") || trimmed.contains("WHEN")
                {
                    score += 3.0;
                }

                scored.push((
                    spec_id.clone(),
                    title.clone(),
                    req_id,
                    line.to_string(),
                    (line_num + 1) as u32,
                    score,
                ));
            }
        }
    }

    // Sort by score descending
    scored.sort_by(|a, b| b.5.partial_cmp(&a.5).unwrap_or(std::cmp::Ordering::Equal));

    // Deduplicate by (spec_id, req_id) — keep highest-scored match per requirement
    let mut seen = std::collections::HashSet::new();
    let mut results = Vec::new();
    for (spec_id, spec_title, req_id, content, line, _score) in scored {
        let key = match &req_id {
            Some(id) => format!("{}:{}", spec_id, id),
            None => format!("{}:L{}", spec_id, line),
        };
        if seen.contains(&key) {
            continue;
        }
        seen.insert(key);

        // Case-insensitive highlight
        let highlight = highlight_ci(&content, &query);

        results.push(SearchResult {
            spec_id,
            spec_title,
            requirement_id: req_id,
            content,
            line,
            highlight,
        });

        if results.len() >= 100 {
            break;
        }
    }

    let total = results.len() as u32;
    Json(SearchResponse {
        query,
        total,
        results,
    })
}

/// Case-insensitive highlight: wraps matches in **...**
fn highlight_ci(text: &str, query: &str) -> String {
    let query_lower = query.to_lowercase();
    let text_lower = text.to_lowercase();
    let mut result = String::with_capacity(text.len() + 32);
    let mut last_end = 0;

    let mut start = 0;
    while let Some(pos) = text_lower[start..].find(&query_lower) {
        let abs_pos = start + pos;
        result.push_str(&text[last_end..abs_pos]);
        result.push_str("**");
        result.push_str(&text[abs_pos..abs_pos + query.len()]);
        result.push_str("**");
        last_end = abs_pos + query.len();
        start = last_end;
    }
    result.push_str(&text[last_end..]);
    result
}

// ═══════════════════════════════════════════════════════════════════════════
// Diff API 핸들러
// ═══════════════════════════════════════════════════════════════════════════

fn git_commits_for_path(path: &FsPath) -> Vec<CommitInfo> {
    let canonical_path = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let Some(repo_root) = git_repo_root_for_path(&canonical_path) else {
        return vec![];
    };
    let pathspec = canonical_path
        .strip_prefix(&repo_root)
        .unwrap_or(&canonical_path);

    let output = Command::new("git")
        .arg("-C")
        .arg(&repo_root)
        .args([
            "log",
            "--follow",
            "--numstat",
            "--max-count=50",
            "--date=short",
            "--pretty=format:%H%x1f%an%x1f%ad%x1f%s",
            "--",
        ])
        .arg(pathspec)
        .output();

    let Ok(output) = output else {
        return vec![];
    };
    if !output.status.success() {
        return vec![];
    }

    parse_git_log_numstat(&String::from_utf8_lossy(&output.stdout))
}

fn git_repo_root_for_path(path: &FsPath) -> Option<PathBuf> {
    let start_dir = path.parent().unwrap_or(path);
    let output = Command::new("git")
        .arg("-C")
        .arg(start_dir)
        .args(["rev-parse", "--show-toplevel"])
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let root = String::from_utf8_lossy(&output.stdout).trim().to_string();
    (!root.is_empty()).then(|| PathBuf::from(root))
}

fn parse_git_log_numstat(output: &str) -> Vec<CommitInfo> {
    let mut commits = Vec::new();
    let mut current: Option<CommitInfo> = None;

    for line in output.lines() {
        if line.contains('\x1f') {
            if let Some(commit) = current.take() {
                commits.push(commit);
            }
            let mut parts = line.splitn(4, '\x1f');
            let Some(hash) = parts.next() else {
                continue;
            };
            let Some(author) = parts.next() else {
                continue;
            };
            let Some(date) = parts.next() else {
                continue;
            };
            let Some(message) = parts.next() else {
                continue;
            };

            current = Some(CommitInfo {
                hash: hash.to_string(),
                message: message.to_string(),
                author: author.to_string(),
                date: date.to_string(),
                additions: 0,
                deletions: 0,
            });
            continue;
        }

        let Some(commit) = current.as_mut() else {
            continue;
        };
        let mut columns = line.split_whitespace();
        let Some(additions) = columns.next() else {
            continue;
        };
        let Some(deletions) = columns.next() else {
            continue;
        };

        commit.additions += parse_numstat_count(additions);
        commit.deletions += parse_numstat_count(deletions);
    }

    if let Some(commit) = current {
        commits.push(commit);
    }

    commits
}

fn parse_numstat_count(value: &str) -> u32 {
    value.parse::<u32>().unwrap_or(0)
}

pub async fn diff_handler(Path(id): Path<String>) -> Result<Json<DiffResponse>, StatusCode> {
    let specs_dir = find_specs_dir().ok_or(StatusCode::NOT_FOUND)?;
    let spec_dir = existing_export_spec_dir(&specs_dir, &id)?;
    let spec_path = required_export_markdown_file_path(&spec_dir, "requirements.md")?;

    let commits = git_commits_for_path(&spec_path);

    Ok(Json(DiffResponse {
        spec_id: id,
        commits,
    }))
}

fn requirements_csv(content: &str) -> String {
    let mut csv = String::from("ID,Type,Description,Priority\n");

    for requirement in parse_requirements(content) {
        csv.push_str(&format!(
            "{},{},{},{}\n",
            csv_field(&requirement.id),
            csv_field(&requirement_type(&requirement.id)),
            csv_field(&requirement.description),
            csv_field(&requirement.tier)
        ));
    }

    csv
}

fn requirement_type(requirement_id: &str) -> String {
    requirement_id
        .split('-')
        .nth(1)
        .filter(|part| !part.is_empty())
        .unwrap_or("REQ")
        .to_string()
}

fn csv_field(value: &str) -> String {
    format!(
        "\"{}\"",
        value.replace('"', "\"\"").replace(['\r', '\n'], " ")
    )
}

pub async fn export_handler(
    Path(id): Path<String>,
    Query(query): Query<ExportQuery>,
) -> Result<Json<ExportResponse>, StatusCode> {
    let specs_dir = find_specs_dir().ok_or(StatusCode::NOT_FOUND)?;
    let spec_path = existing_export_spec_dir(&specs_dir, &id)?;

    let format = query.format.unwrap_or_else(|| "json".to_string());

    // requirements.md 읽기
    let content = read_optional_export_markdown(&spec_path, "requirements.md")?.unwrap_or_default();

    let (export_content, filename) = match format.as_str() {
        "html" => {
            // Markdown to HTML 변환
            let parser = pulldown_cmark::Parser::new(&content);
            let mut html_output = String::new();
            pulldown_cmark::html::push_html(&mut html_output, parser);

            let html = format!(
                r#"<!DOCTYPE html>
<html lang="ko">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>{} - GIDO Spec</title>
    <style>
        body {{ font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif; max-width: 900px; margin: 0 auto; padding: 2rem; line-height: 1.6; }}
        h1 {{ color: #1a365d; border-bottom: 2px solid #3182ce; padding-bottom: 0.5rem; }}
        h2 {{ color: #2c5282; margin-top: 2rem; }}
        h3 {{ color: #2b6cb0; }}
        code {{ background: #edf2f7; padding: 0.2rem 0.4rem; border-radius: 4px; font-size: 0.9em; }}
        pre {{ background: #2d3748; color: #e2e8f0; padding: 1rem; border-radius: 8px; overflow-x: auto; }}
        pre code {{ background: none; }}
        table {{ border-collapse: collapse; width: 100%; margin: 1rem 0; }}
        th, td {{ border: 1px solid #e2e8f0; padding: 0.75rem; text-align: left; }}
        th {{ background: #edf2f7; font-weight: 600; }}
        blockquote {{ border-left: 4px solid #3182ce; margin: 1rem 0; padding-left: 1rem; color: #4a5568; }}
    </style>
</head>
<body>
{}
</body>
</html>"#,
                id, html_output
            );
            (html, format!("{}.html", id))
        }
        "csv" => {
            let csv = requirements_csv(&content);
            (csv, format!("{}.csv", id))
        }
        "markdown" => (content.clone(), format!("{}.md", id)),
        _ => {
            // JSON 형식
            let json = serde_json::json!({
                "spec_id": id,
                "content": content,
                "exported_at": chrono::Utc::now().to_rfc3339(),
            });
            (
                serde_json::to_string_pretty(&json).unwrap_or_default(),
                format!("{}.json", id),
            )
        }
    };

    Ok(Json(ExportResponse {
        spec_id: id,
        format,
        content: export_content,
        filename,
    }))
}

// ═══════════════════════════════════════════════════════════════════════════
// Impact 분석 핸들러
// ═══════════════════════════════════════════════════════════════════════════

const IMPACT_CACHE_TTL: Duration = Duration::from_secs(60 * 60);

#[derive(Clone, Serialize, Deserialize)]
pub struct ImpactResponse {
    pub spec_id: String,
    pub affected_files: Vec<AffectedFile>,
    pub dependencies: Vec<DependencyInfo>,
    pub mermaid_diagram: String,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct AffectedFile {
    pub path: String,
    pub change_type: String,
    pub lines_changed: u32,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct DependencyInfo {
    pub from: String,
    pub to: String,
    #[serde(rename = "type")]
    pub dep_type: String,
}

pub async fn impact_handler(
    Path(id): Path<String>,
    Extension(cache): Extension<Arc<ApiCache>>,
) -> Result<Json<ImpactResponse>, StatusCode> {
    impact_cached(id, cache).await
}

pub async fn impact_handler_with_phase(
    Path((id, phase)): Path<(String, String)>,
    Extension(cache): Extension<Arc<ApiCache>>,
) -> Result<Json<ImpactResponse>, StatusCode> {
    let full_id = format!("{}/{}", id, phase);
    impact_cached(full_id, cache).await
}

async fn impact_cached(
    id: String,
    cache: Arc<ApiCache>,
) -> Result<Json<ImpactResponse>, StatusCode> {
    let cache_key = format!("impact:{id}");
    if let Some(cached) = cache.quality_analysis.get(&cache_key).await {
        if let Ok(response) = serde_json::from_str::<ImpactResponse>(&cached) {
            return Ok(Json(response));
        }
    }

    let Json(response) = impact_internal(id).await?;
    if let Ok(serialized) = serde_json::to_string(&response) {
        cache
            .quality_analysis
            .set(cache_key, serialized, Some(IMPACT_CACHE_TTL))
            .await;
    }
    Ok(Json(response))
}

async fn impact_internal(id: String) -> Result<Json<ImpactResponse>, StatusCode> {
    let specs_dir = find_specs_dir().ok_or(StatusCode::NOT_FOUND)?;
    let spec_path = existing_export_spec_dir(&specs_dir, &id)?;

    // design.md 읽어서 Mermaid 다이어그램 추출
    let mermaid_diagram =
        if let Some(content) = read_optional_export_markdown(&spec_path, "design.md")? {
            extract_mermaid_diagram(&content)
        } else {
            // design.md가 없으면 기본 다이어그램
            format!(
                r#"graph TD
    A[{}] --> B[설계 문서 없음]
    B --> C[design.md를 생성해주세요]"#,
                id
            )
        };

    // tasks.md 읽어서 의존성 정보 추출
    let dependencies = if let Some(content) = read_optional_export_markdown(&spec_path, "tasks.md")?
    {
        extract_tasks_dependencies(&content)
    } else {
        vec![]
    };

    // 영향받는 파일 (requirements.md의 related_files 기반)
    let affected_files =
        if let Some(content) = read_optional_export_markdown(&spec_path, "requirements.md")? {
            extract_related_files(&content, &id)
        } else {
            vec![]
        };

    // 의존성 결합 (tasks.md + design.md)
    let design_dependencies = parse_mermaid_dependencies(&mermaid_diagram);
    let dependencies = if dependencies.is_empty() {
        design_dependencies
    } else {
        // 두 의존성 목록 결합 (중복 제거)
        let mut combined = dependencies;
        for dep in design_dependencies {
            if !combined
                .iter()
                .any(|d| d.from == dep.from && d.to == dep.to)
            {
                combined.push(dep);
            }
        }
        combined
    };

    Ok(Json(ImpactResponse {
        spec_id: id,
        affected_files,
        dependencies,
        mermaid_diagram,
    }))
}

/// design.md에서 Mermaid 다이어그램 추출
fn extract_mermaid_diagram(content: &str) -> String {
    mermaid_block_bounds(content)
        .map(|(start, end)| content[start..end].trim().to_string())
        .unwrap_or_default()
}

fn mermaid_block_bounds(content: &str) -> Option<(usize, usize)> {
    let start = content.find("```mermaid")? + "```mermaid".len();
    let end = start + content[start..].find("```")?;
    Some((start, end))
}

/// requirements.md에서 related_files 추출
fn extract_related_files(content: &str, spec_id: &str) -> Vec<AffectedFile> {
    let mut files = Vec::new();
    if let Ok(files_re) = compile_regex(r#"related_files:\s*\n\s*-\s+"([^"]+)""#) {
        for caps in files_re.captures_iter(content) {
            if let Some(file) = caps.get(1) {
                files.push(AffectedFile {
                    path: file.as_str().to_string(),
                    change_type: "modified".to_string(),
                    lines_changed: 0,
                });
            }
        }
    }

    // related_files가 없으면 기본 파일들 추가
    if files.is_empty() {
        files.push(AffectedFile {
            path: format!(
                "src/main/java/egovframework/edu/{}",
                spec_id.replace("-", "/")
            ),
            change_type: "added".to_string(),
            lines_changed: 0,
        });
    }

    files
}

/// Mermaid 다이어그램에서 의존성 관계 파싱
fn parse_mermaid_dependencies(mermaid: &str) -> Vec<DependencyInfo> {
    let mut dependencies = Vec::new();

    // CRLF를 LF로 정규화
    let normalized = mermaid.replace("\r\n", "\n");

    // 간단한 파싱: A --> B 형식 추출 (노드 ID는 영숫자+하이픈 언더스코어)
    // M1, M2, TASK-001, T001, Admin, AuthModule 같은 패턴 지원
    let Ok(edge_re) = compile_regex(r#"([A-Z][A-Za-z0-9_-]*)\s*-->\s*([A-Z][A-Za-z0-9_-]*)"#)
    else {
        return dependencies;
    };

    for caps in edge_re.captures_iter(&normalized) {
        let from = caps.get(1).map(|m| m.as_str()).unwrap_or("").to_string();
        let to = caps.get(2).map(|m| m.as_str()).unwrap_or("").to_string();

        // 관계 유형 추출 (관련 라벨 확인)
        let dep_type = if normalized.contains(&format!("{} --> {} : imports", from, to)) {
            "imports".to_string()
        } else if normalized.contains(&format!("{} --> {} : implements", from, to)) {
            "implements".to_string()
        } else if normalized.contains(&format!("{} --> {} : extends", from, to)) {
            "extends".to_string()
        } else if normalized.contains(&format!("{} --> {} : uses", from, to)) {
            "uses".to_string()
        } else {
            "depends_on".to_string() // 기본값
        };

        dependencies.push(DependencyInfo { from, to, dep_type });
    }

    dependencies
}

/// tasks.md의 Section 2 Dependency Tree에서 Mermaid 다이어그램 추출 후 의존성 파싱
fn extract_tasks_dependencies(content: &str) -> Vec<DependencyInfo> {
    // tasks.md의 Section 2 "Dependency Tree" 찾기 (유연한 패턴)
    let mut dependencies = Vec::new();

    // Section 2의 시작 찾기 ("## 2."로 시작하고 "Dependency" 또는 "의존성" 포함)
    let Ok(section_re) = compile_regex(r"(?m)^## 2\.\s+.*(?:Dependency|의존성)") else {
        return dependencies;
    };
    let section_start = section_re.find(content);

    if let Some(mat) = section_start {
        let remaining = &content[mat.end()..];
        // Section 3 또는 파일 끝까지 찾기
        let section_end = remaining.find("\n## 3.").map_or(remaining.len(), |pos| pos);

        let section_content = &remaining[..section_end];

        // CRLF 정규화
        let normalized = section_content.replace("\r\n", "\n");

        // 직접 파싱으로 mermaid 블록 추출
        let mut search_start = 0;
        while let Some(mermaid_start) = normalized[search_start..].find("```mermaid") {
            let mermaid_start = search_start + mermaid_start + "```mermaid".len();
            let remaining_after = &normalized[mermaid_start..];

            if let Some(mermaid_end) = remaining_after.find("```") {
                let diagram = &remaining_after[..mermaid_end];
                // 이 다이어그램에서 의존성 추출
                dependencies.extend(parse_mermaid_dependencies(diagram));
                search_start = mermaid_start + mermaid_end + 3;
            } else {
                break;
            }
        }
    }

    dependencies
}

// ═══════════════════════════════════════════════════════════════════════════
// AI 준법성 핸들러
// ═══════════════════════════════════════════════════════════════════════════

#[derive(Serialize)]
pub struct AiComplianceResponse {
    pub overall_score: f32,
    pub checks: Vec<AiComplianceCheck>,
    pub pii_findings: Vec<PiiFinding>,
    pub deepfake_risk: DeepfakeRisk,
}

#[derive(Serialize)]
pub struct AiComplianceCheck {
    pub id: String,
    pub name: String,
    pub status: String,
    pub description: String,
}

#[derive(Serialize)]
pub struct PiiFinding {
    pub file: String,
    pub line: u32,
    #[serde(rename = "type")]
    pub pii_type: String,
    pub severity: String,
}

#[derive(Serialize)]
pub struct DeepfakeRisk {
    pub level: String,
    pub score: f32,
    pub factors: Vec<String>,
}

#[derive(Default)]
struct PiiScanSummary {
    findings: Vec<PiiFinding>,
    blocking_findings: u32,
    caution_findings: u32,
}

pub async fn ai_compliance_handler() -> Json<AiComplianceResponse> {
    Json(ai_compliance_response_from_specs_dir(
        find_specs_dir().as_deref(),
    ))
}

fn ai_compliance_response_from_specs_dir(specs_dir: Option<&FsPath>) -> AiComplianceResponse {
    let Some(specs_dir) = specs_dir else {
        let checks = vec![AiComplianceCheck {
            id: "K-LAW-SPEC-SCAN".to_string(),
            name: "스펙 기반 준법성 점검".to_string(),
            status: "warning".to_string(),
            description: "스펙 디렉터리를 찾을 수 없어 자동 점검을 수행하지 못했습니다".to_string(),
        }];
        return AiComplianceResponse {
            overall_score: score_ai_compliance_checks(&checks),
            checks,
            pii_findings: vec![],
            deepfake_risk: DeepfakeRisk {
                level: "low".to_string(),
                score: 0.0,
                factors: vec!["스펙 디렉터리 없음".to_string()],
            },
        };
    };

    let requirement_files = collect_requirement_files(specs_dir);
    let project_compliance = calculate_project_compliance_for_specs_dir(specs_dir);
    let pii_summary = scan_requirement_files_for_pii(specs_dir, &requirement_files);
    let deepfake_risk = assess_deepfake_requirements(&requirement_files);
    let checks = build_ai_compliance_checks(
        requirement_files.len(),
        &project_compliance,
        &pii_summary,
        &deepfake_risk,
    );

    AiComplianceResponse {
        overall_score: score_ai_compliance_checks(&checks),
        checks,
        pii_findings: pii_summary.findings,
        deepfake_risk,
    }
}

fn collect_requirement_files(specs_dir: &FsPath) -> Vec<std::path::PathBuf> {
    let mut files = Vec::new();

    for entry in walkdir::WalkDir::new(specs_dir)
        .follow_links(false)
        .max_depth(3)
        .into_iter()
        .filter_map(|entry| entry.ok())
    {
        if !entry.file_type().is_file() {
            continue;
        }
        let path = entry.path();
        if path.file_name().and_then(|name| name.to_str()) == Some("requirements.md") {
            files.push(path.to_path_buf());
        }
    }

    files.sort();
    files
}

fn scan_requirement_files_for_pii(
    specs_dir: &FsPath,
    requirement_files: &[std::path::PathBuf],
) -> PiiScanSummary {
    let mut summary = PiiScanSummary::default();

    for path in requirement_files {
        let Ok(content) = std::fs::read_to_string(path) else {
            continue;
        };
        let result = check_pii(&content);
        if !result.has_pii {
            continue;
        }

        let file = path
            .strip_prefix(specs_dir)
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/");

        for item in result.detected_items {
            if matches!(item.severity, PiiSeverity::Absolute | PiiSeverity::Critical) {
                summary.blocking_findings += 1;
            } else {
                summary.caution_findings += 1;
            }

            if summary.findings.len() >= 100 {
                continue;
            }

            summary.findings.push(PiiFinding {
                file: file.clone(),
                line: line_number_for_position(&content, item.position),
                pii_type: item.pii_type.as_str().to_string(),
                severity: pii_severity_label(item.severity).to_string(),
            });
        }
    }

    summary
}

fn line_number_for_position(content: &str, position: usize) -> u32 {
    1 + content
        .char_indices()
        .take_while(|(byte_index, _)| *byte_index < position)
        .filter(|(_, ch)| *ch == '\n')
        .count() as u32
}

fn pii_severity_label(severity: PiiSeverity) -> &'static str {
    match severity {
        PiiSeverity::Absolute | PiiSeverity::Critical | PiiSeverity::High => "high",
        PiiSeverity::Medium => "medium",
    }
}

fn assess_deepfake_requirements(requirement_files: &[std::path::PathBuf]) -> DeepfakeRisk {
    let media_keywords = [
        "딥페이크",
        "deepfake",
        "얼굴 합성",
        "음성 합성",
        "voice cloning",
        "face swap",
        "synthetic media",
    ];
    let disclosure_keywords = [
        "ai 생성",
        "ai로 생성",
        "합성 표시",
        "워터마크",
        "watermark",
        "disclosure",
        "generated by ai",
    ];
    let high_risk_keywords = [
        "성적",
        "sexual",
        "porn",
        "선거",
        "정치",
        "정치인",
        "election",
    ];

    let mut media_mentions = 0u32;
    let mut missing_disclosure = 0u32;
    let mut high_risk_mentions = 0u32;

    for path in requirement_files {
        let Ok(content) = std::fs::read_to_string(path) else {
            continue;
        };
        let content_lower = content.to_lowercase();
        let mentions_media = media_keywords
            .iter()
            .any(|keyword| content_lower.contains(keyword));

        if !mentions_media {
            continue;
        }

        media_mentions += 1;

        if !disclosure_keywords
            .iter()
            .any(|keyword| content_lower.contains(keyword))
        {
            missing_disclosure += 1;
        }
        if high_risk_keywords
            .iter()
            .any(|keyword| content_lower.contains(keyword))
        {
            high_risk_mentions += 1;
        }
    }

    if high_risk_mentions > 0 {
        return DeepfakeRisk {
            level: "high".to_string(),
            score: 90.0,
            factors: vec![format!(
                "고위험 딥페이크/합성 콘텐츠 키워드가 포함된 스펙 {}개",
                high_risk_mentions
            )],
        };
    }

    if missing_disclosure > 0 {
        return DeepfakeRisk {
            level: "medium".to_string(),
            score: 50.0,
            factors: vec![format!(
                "합성 콘텐츠 표시 또는 워터마크 근거가 없는 스펙 {}개",
                missing_disclosure
            )],
        };
    }

    if media_mentions > 0 {
        return DeepfakeRisk {
            level: "low".to_string(),
            score: 15.0,
            factors: vec![format!(
                "합성 콘텐츠 요구사항에 표시 근거가 포함된 스펙 {}개",
                media_mentions
            )],
        };
    }

    DeepfakeRisk {
        level: "low".to_string(),
        score: 0.0,
        factors: vec!["스펙에서 딥페이크/합성 콘텐츠 요구사항이 감지되지 않음".to_string()],
    }
}

fn build_ai_compliance_checks(
    requirement_count: usize,
    project_compliance: &ProjectCompliance,
    pii_summary: &PiiScanSummary,
    deepfake_risk: &DeepfakeRisk,
) -> Vec<AiComplianceCheck> {
    let constitution_status = if project_compliance.violations > 0 {
        "fail"
    } else if project_compliance.warnings > 0 || project_compliance.rate < 100.0 {
        "warning"
    } else {
        "pass"
    };
    let pii_status = if pii_summary.blocking_findings > 0 {
        "fail"
    } else if pii_summary.caution_findings > 0 {
        "warning"
    } else {
        "pass"
    };
    let deepfake_status = match deepfake_risk.level.as_str() {
        "high" => "fail",
        "medium" => "warning",
        _ => "pass",
    };

    vec![
        AiComplianceCheck {
            id: "K-LAW-CONST".to_string(),
            name: "헌법 준수 요구사항".to_string(),
            status: constitution_status.to_string(),
            description: format!(
                "requirements.md {}개 기준: 준수율 {:.1}%, 위반 {}건, 경고 {}건",
                requirement_count,
                project_compliance.rate,
                project_compliance.violations,
                project_compliance.warnings
            ),
        },
        AiComplianceCheck {
            id: "K-LAW-PII".to_string(),
            name: "PII 입력 금지".to_string(),
            status: pii_status.to_string(),
            description: format!(
                "스펙에서 차단 대상 {}건, 주의 대상 {}건을 감지했습니다",
                pii_summary.blocking_findings, pii_summary.caution_findings
            ),
        },
        AiComplianceCheck {
            id: "K-LAW-DEEPFAKE".to_string(),
            name: "딥페이크/합성 콘텐츠 표시".to_string(),
            status: deepfake_status.to_string(),
            description: deepfake_risk
                .factors
                .first()
                .cloned()
                .unwrap_or_else(|| "스펙 기반 점검 결과 없음".to_string()),
        },
    ]
}

fn score_ai_compliance_checks(checks: &[AiComplianceCheck]) -> f32 {
    if checks.is_empty() {
        return 100.0;
    }

    let total: f32 = checks
        .iter()
        .map(|check| match check.status.as_str() {
            "pass" => 100.0,
            "warning" => 70.0,
            "fail" => 0.0,
            _ => 0.0,
        })
        .sum();

    total / checks.len() as f32
}
