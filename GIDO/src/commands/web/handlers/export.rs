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
use std::sync::Arc;
use std::time::Duration;

use super::super::cache::ApiCache;
use super::super::helpers::*;
use super::super::types::*;

fn spec_dir_path(specs_dir: &std::path::Path, id: &str) -> Result<std::path::PathBuf, StatusCode> {
    if id.is_empty() || id.starts_with('/') || id.starts_with('\\') || id.contains('\\') {
        return Err(StatusCode::BAD_REQUEST);
    }

    let mut path = specs_dir.to_path_buf();
    for segment in id.split('/') {
        if segment.is_empty() || segment == "." || segment.contains("..") {
            return Err(StatusCode::BAD_REQUEST);
        }
        path.push(segment);
    }

    Ok(path)
}

fn compile_regex(pattern: &str) -> Result<regex::Regex, regex::Error> {
    regex::Regex::new(pattern)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spec_dir_path_rejects_path_traversal_segments() {
        let base = std::path::Path::new("/tmp/specs");

        assert!(spec_dir_path(base, "../outside").is_err());
        assert!(spec_dir_path(base, "spec/../../outside").is_err());
        assert!(spec_dir_path(base, "/absolute").is_err());
        assert!(spec_dir_path(base, r"spec\phase").is_err());
        assert!(spec_dir_path(base, "spec//phase").is_err());
    }

    #[test]
    fn spec_dir_path_accepts_single_and_phase_ids() {
        let base = std::path::Path::new("/tmp/specs");

        assert_eq!(
            spec_dir_path(base, "spec-a").expect("single id should be accepted"),
            base.join("spec-a")
        );
        assert_eq!(
            spec_dir_path(base, "spec-a/phase-b").expect("phase id should be accepted"),
            base.join("spec-a").join("phase-b")
        );
    }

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

pub async fn diff_handler(Path(id): Path<String>) -> Result<Json<DiffResponse>, StatusCode> {
    // Git 로그 조회 (간단한 구현)
    let specs_dir = find_specs_dir().ok_or(StatusCode::NOT_FOUND)?;
    let spec_path = spec_dir_path(&specs_dir, &id)?.join("requirements.md");

    if !spec_path.exists() {
        return Err(StatusCode::NOT_FOUND);
    }

    // Git 히스토리 조회 (실제 구현에서는 git2 크레이트 사용)
    let commits = vec![
        CommitInfo {
            hash: "abc1234".to_string(),
            message: "feat: 요구사항 추가".to_string(),
            author: "GIDO".to_string(),
            date: "2026-01-25".to_string(),
            additions: 15,
            deletions: 2,
        },
        CommitInfo {
            hash: "def5678".to_string(),
            message: "docs: 초안 작성".to_string(),
            author: "GIDO".to_string(),
            date: "2026-01-24".to_string(),
            additions: 50,
            deletions: 0,
        },
    ];

    Ok(Json(DiffResponse {
        spec_id: id,
        commits,
    }))
}

pub async fn export_handler(
    Path(id): Path<String>,
    Query(query): Query<ExportQuery>,
) -> Result<Json<ExportResponse>, StatusCode> {
    let specs_dir = find_specs_dir().ok_or(StatusCode::NOT_FOUND)?;
    let spec_path = spec_dir_path(&specs_dir, &id)?;

    if !spec_path.exists() {
        return Err(StatusCode::NOT_FOUND);
    }

    let format = query.format.unwrap_or_else(|| "json".to_string());

    // requirements.md 읽기
    let req_path = spec_path.join("requirements.md");
    let content = std::fs::read_to_string(&req_path).unwrap_or_default();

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
            // 요구사항 추출 (간단한 구현)
            let mut csv = String::from("ID,Type,Description,Priority\n");
            let re = regex::Regex::new(r"(G-[A-Z]+-[A-Z-]+-\d+)").ok();

            for line in content.lines() {
                if let Some(ref re) = re {
                    if let Some(caps) = re.captures(line) {
                        let req_id = &caps[1];
                        let desc = line.trim();
                        csv.push_str(&format!(
                            "{},\"SFR\",\"{}\",\"Normal\"\n",
                            req_id,
                            desc.replace("\"", "\"\"")
                        ));
                    }
                }
            }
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
    let spec_path = spec_dir_path(&specs_dir, &id)?;

    if !spec_path.exists() {
        return Err(StatusCode::NOT_FOUND);
    }

    // design.md 읽어서 Mermaid 다이어그램 추출
    let design_path = spec_path.join("design.md");
    let mermaid_diagram = if let Ok(content) = std::fs::read_to_string(&design_path) {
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
    let tasks_path = spec_path.join("tasks.md");
    let dependencies = if let Ok(content) = std::fs::read_to_string(&tasks_path) {
        extract_tasks_dependencies(&content)
    } else {
        vec![]
    };

    // 영향받는 파일 (requirements.md의 related_files 기반)
    let req_path = spec_path.join("requirements.md");
    let affected_files = if let Ok(content) = std::fs::read_to_string(&req_path) {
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

pub async fn ai_compliance_handler() -> Json<AiComplianceResponse> {
    // 데모 데이터
    let checks = vec![
        AiComplianceCheck {
            id: "AI-001".to_string(),
            name: "고위험 AI 판단".to_string(),
            status: "pass".to_string(),
            description: "고위험 AI 시스템에 해당하지 않음".to_string(),
        },
        AiComplianceCheck {
            id: "AI-002".to_string(),
            name: "투명성 요구사항".to_string(),
            status: "pass".to_string(),
            description: "AI 생성 콘텐츠 명시됨".to_string(),
        },
        AiComplianceCheck {
            id: "AI-003".to_string(),
            name: "데이터 품질".to_string(),
            status: "warning".to_string(),
            description: "학습 데이터 문서화 필요".to_string(),
        },
        AiComplianceCheck {
            id: "AI-004".to_string(),
            name: "인간 감독".to_string(),
            status: "pass".to_string(),
            description: "인간 검토 프로세스 존재".to_string(),
        },
    ];

    let pii_findings = vec![PiiFinding {
        file: "src/data/sample.json".to_string(),
        line: 42,
        pii_type: "email".to_string(),
        severity: "medium".to_string(),
    }];

    let deepfake_risk = DeepfakeRisk {
        level: "low".to_string(),
        score: 15.0,
        factors: vec![
            "텍스트 생성만 수행".to_string(),
            "이미지/음성 생성 없음".to_string(),
        ],
    };

    let pass_count = checks.iter().filter(|c| c.status == "pass").count();
    let overall = (pass_count as f32 / checks.len() as f32) * 100.0;

    Json(AiComplianceResponse {
        overall_score: overall,
        checks,
        pii_findings,
        deepfake_risk,
    })
}
