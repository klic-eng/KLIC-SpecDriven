//! 검색, Diff, Export, Impact 핸들러
//!
//! 스펙 내용 검색, 변경 이력, 내보내기, 영향 분석 기능

use axum::{
    extract::{Path, Query},
    response::Json,
    http::StatusCode,
};
use serde::{Deserialize, Serialize};

use super::super::types::*;
use super::super::helpers::*;

// ═══════════════════════════════════════════════════════════════════════════
// Search API 핸들러
// ═══════════════════════════════════════════════════════════════════════════

#[derive(Deserialize)]
pub struct SearchQuery {
    pub q: Option<String>,
}

pub async fn search_handler(axum::extract::Query(params): axum::extract::Query<SearchQuery>) -> Json<SearchResponse> {
    let query = params.q.unwrap_or_default();
    let mut results = Vec::new();

    if query.is_empty() {
        return Json(SearchResponse {
            query,
            total: 0,
            results: vec![],
        });
    }

    let specs_dir = match find_specs_dir() {
        Some(d) => d,
        None => return Json(SearchResponse { query, total: 0, results: vec![] }),
    };

    // 스펙 디렉토리 순회하며 검색
    if let Ok(entries) = std::fs::read_dir(&specs_dir) {
        for entry in entries.flatten() {
            if entry.path().is_dir() {
                let spec_id = entry.file_name().to_string_lossy().to_string();
                let req_path = entry.path().join("requirements.md");

                if let Ok(content) = std::fs::read_to_string(&req_path) {
                    let (title, ..) = parse_spec_metadata(&content);

                    for (line_num, line) in content.lines().enumerate() {
                        if line.to_lowercase().contains(&query.to_lowercase()) {
                            // 요구사항 ID 추출
                            let req_id = if line.contains("[G-") {
                                let start = line.find("[G-").unwrap();
                                let end = line[start..].find(']').map(|i| start + i + 1).unwrap_or(start + 15);
                                Some(line[start..end].trim_matches(|c| c == '[' || c == ']').to_string())
                            } else {
                                None
                            };

                            // 하이라이트 생성
                            let highlight = line.replace(&query, &format!("**{}**", query));

                            results.push(SearchResult {
                                spec_id: spec_id.clone(),
                                spec_title: title.clone(),
                                requirement_id: req_id,
                                content: line.to_string(),
                                line: (line_num + 1) as u32,
                                highlight,
                            });
                        }
                    }
                }
            }
        }
    }

    let total = results.len() as u32;
    Json(SearchResponse {
        query,
        total,
        results,
    })
}

// ═══════════════════════════════════════════════════════════════════════════
// Diff API 핸들러
// ═══════════════════════════════════════════════════════════════════════════

pub async fn diff_handler(Path(id): Path<String>) -> Result<Json<DiffResponse>, StatusCode> {
    // Git 로그 조회 (간단한 구현)
    let specs_dir = find_specs_dir().ok_or(StatusCode::NOT_FOUND)?;
    let spec_path = specs_dir.join(&id).join("requirements.md");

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
    let spec_path = specs_dir.join(&id);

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
                        csv.push_str(&format!("{},\"SFR\",\"{}\",\"Normal\"\n", req_id, desc.replace("\"", "\"\"")));
                    }
                }
            }
            (csv, format!("{}.csv", id))
        }
        "markdown" => {
            (content.clone(), format!("{}.md", id))
        }
        _ => {
            // JSON 형식
            let json = serde_json::json!({
                "spec_id": id,
                "content": content,
                "exported_at": chrono::Utc::now().to_rfc3339(),
            });
            (serde_json::to_string_pretty(&json).unwrap_or_default(), format!("{}.json", id))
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

#[derive(Serialize)]
pub struct ImpactResponse {
    pub spec_id: String,
    pub affected_files: Vec<AffectedFile>,
    pub dependencies: Vec<DependencyInfo>,
    pub mermaid_diagram: String,
}

#[derive(Serialize)]
pub struct AffectedFile {
    pub path: String,
    pub change_type: String,
    pub lines_changed: u32,
}

#[derive(Serialize)]
pub struct DependencyInfo {
    pub from: String,
    pub to: String,
    #[serde(rename = "type")]
    pub dep_type: String,
}

pub async fn impact_handler(
    Path(id): Path<String>,
) -> Result<Json<ImpactResponse>, StatusCode> {
    let specs_dir = find_specs_dir().ok_or(StatusCode::NOT_FOUND)?;
    let spec_path = specs_dir.join(&id);

    if !spec_path.exists() {
        return Err(StatusCode::NOT_FOUND);
    }

    // 데모 데이터 - 실제로는 코드 분석을 통해 생성
    let affected_files = vec![
        AffectedFile {
            path: format!("src/commands/{}.rs", id.replace("-", "_")),
            change_type: "modified".to_string(),
            lines_changed: 45,
        },
        AffectedFile {
            path: format!("src/handlers/{}_handler.rs", id.replace("-", "_")),
            change_type: "added".to_string(),
            lines_changed: 120,
        },
        AffectedFile {
            path: "src/lib.rs".to_string(),
            change_type: "modified".to_string(),
            lines_changed: 5,
        },
    ];

    let dependencies = vec![
        DependencyInfo {
            from: format!("{}.rs", id.replace("-", "_")),
            to: "lib.rs".to_string(),
            dep_type: "imports".to_string(),
        },
        DependencyInfo {
            from: format!("{}_handler.rs", id.replace("-", "_")),
            to: format!("{}.rs", id.replace("-", "_")),
            dep_type: "uses".to_string(),
        },
        DependencyInfo {
            from: "main.rs".to_string(),
            to: format!("{}_handler.rs", id.replace("-", "_")),
            dep_type: "imports".to_string(),
        },
    ];

    let mermaid = format!(
        r#"graph TD
    A[main.rs] --> B[{}_handler.rs]
    B --> C[{}.rs]
    C --> D[lib.rs]
    B --> E[utils.rs]
    C --> E"#,
        id.replace("-", "_"),
        id.replace("-", "_")
    );

    Ok(Json(ImpactResponse {
        spec_id: id,
        affected_files,
        dependencies,
        mermaid_diagram: mermaid,
    }))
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

    let pii_findings = vec![
        PiiFinding {
            file: "src/data/sample.json".to_string(),
            line: 42,
            pii_type: "email".to_string(),
            severity: "medium".to_string(),
        },
    ];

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
