//! 스펙 관련 API 핸들러
//!
//! 대시보드, 스펙 목록, 상세 조회, CRUD 기능

use axum::{
    extract::{Extension, Path, Query},
    http::StatusCode,
    response::Json,
};
use serde::Deserialize;
use std::sync::Arc;

use super::super::cache::ApiCache;
use super::super::helpers::*;
use super::super::types::*;
use crate::analyzers::SpecTrust10Analyzer;

/// Extract category counts from requirements.md content.
/// Matches patterns like G-SFR-AUTH-001 → "G-SFR", G-ECR-INFRA-001 → "G-ECR", etc.
fn count_categories_from_content(
    content: &str,
    categories: &mut std::collections::HashMap<String, u32>,
) {
    let Ok(re) = requirement_category_regex() else {
        return;
    };
    for cap in re.captures_iter(content) {
        if let Some(prefix) = cap.get(1) {
            *categories.entry(prefix.as_str().to_string()).or_insert(0) += 1;
        }
    }
}

fn requirement_category_regex() -> Result<regex::Regex, regex::Error> {
    regex::Regex::new(r"\[?(G-[A-Z]{2,5})-[A-Z]+-\d{3}\]?")
}

fn is_valid_spec_id(id: &str) -> Result<bool, regex::Error> {
    Ok(regex::Regex::new(r"^[a-z0-9-]+$")?.is_match(id))
}

fn quote_yaml_value(value: &str) -> String {
    format!("\"{}\"", value.replace('"', "\\\""))
}

fn update_frontmatter_field(content: &str, key: &str, value: &str) -> String {
    let line_value = quote_yaml_value(value);
    upsert_frontmatter_line(content, key, &format!("{key}: {line_value}"))
}

fn update_frontmatter_tags(content: &str, tags: &[String]) -> String {
    let values = tags
        .iter()
        .map(|tag| quote_yaml_value(tag))
        .collect::<Vec<_>>()
        .join(", ");
    upsert_frontmatter_line(content, "tags", &format!("tags: [{values}]"))
}

fn upsert_frontmatter_line(content: &str, key: &str, new_line: &str) -> String {
    let lines: Vec<&str> = content.lines().collect();
    if lines
        .first()
        .map(|line| line.trim() == "---")
        .unwrap_or(false)
    {
        if let Some(end_index) = lines
            .iter()
            .enumerate()
            .skip(1)
            .find_map(|(index, line)| (line.trim() == "---").then_some(index))
        {
            let prefix = format!("{key}:");
            let mut replaced = false;
            let mut output = Vec::with_capacity(lines.len() + 1);

            for (index, line) in lines.iter().enumerate() {
                if index > 0 && index < end_index && line.trim_start().starts_with(&prefix) {
                    if !replaced {
                        output.push(new_line.to_string());
                        replaced = true;
                    }
                } else if index == end_index && !replaced {
                    output.push(new_line.to_string());
                    output.push((*line).to_string());
                    replaced = true;
                } else {
                    output.push((*line).to_string());
                }
            }

            return output.join("\n");
        }
    }

    format!("---\n{new_line}\n---\n\n{content}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_valid_spec_id_accepts_kebab_case_ids() {
        assert!(is_valid_spec_id("sample-spec-1").expect("regex should compile"));
        assert!(!is_valid_spec_id("../outside").expect("regex should compile"));
        assert!(!is_valid_spec_id("SampleSpec").expect("regex should compile"));
    }

    #[test]
    fn update_frontmatter_field_replaces_only_frontmatter_value() {
        let content = "---\nstatus: \"draft\"\n---\n\nstatus: \"draft\" in body\n";

        let updated = update_frontmatter_field(content, "status", "approved");

        assert!(updated.contains("status: \"approved\"\n---"));
        assert!(updated.contains("status: \"draft\" in body"));
    }

    #[test]
    fn update_frontmatter_field_inserts_missing_key_before_closing_marker() {
        let content = "---\ntitle: \"Auth\"\n---\n\n# Body\n";

        let updated = update_frontmatter_field(content, "status", "review");

        assert!(updated.contains("title: \"Auth\"\nstatus: \"review\"\n---"));
    }

    #[test]
    fn update_frontmatter_field_prepends_frontmatter_when_missing() {
        let updated = update_frontmatter_field("# Body\n", "status", "approved");

        assert!(updated.starts_with("---\nstatus: \"approved\"\n---\n\n# Body"));
    }

    #[test]
    fn update_frontmatter_tags_writes_yaml_list() {
        let content = "---\ntitle: \"Auth\"\n---\n";

        let updated = update_frontmatter_tags(content, &["api".to_string(), "auth".to_string()]);

        assert!(updated.contains("tags: [\"api\", \"auth\"]"));
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// 대시보드 핸들러
// ═══════════════════════════════════════════════════════════════════════════

pub async fn dashboard_handler(
    Extension(cache): Extension<Arc<ApiCache>>,
) -> Json<DashboardResponse> {
    // 실제 데이터 로드 (utils 모듈 활용)
    let specs = load_specs();
    let (implemented, missing) = count_sync_status(&specs);

    let mut categories = std::collections::HashMap::new();
    let mut tiers = TierDistribution {
        mvp: 0,
        core: 0,
        product: 0,
        rfp: 0,
    };
    let mut total_reqs = 0u32;

    for spec in &specs {
        total_reqs += spec.requirements.total;
        tiers.mvp += spec.requirements.mvp;
        tiers.core += spec.requirements.core;
        tiers.product += spec.requirements.product;
        tiers.rfp += spec.requirements.rfp;

        // 카테고리 집계: 실제 요구사항 ID prefix (G-SFR, G-ECR, G-SER 등)별 카운트
        if let Some(reqs) = find_specs_dir().and_then(|d| {
            let p = d.join(&spec.id).join("requirements.md");
            std::fs::read_to_string(p).ok()
        }) {
            count_categories_from_content(&reqs, &mut categories);
        }
    }

    if categories.is_empty() {
        categories.insert("G-SFR".to_string(), total_reqs);
    }

    let sync_rate = if implemented + missing > 0 {
        (implemented as f64 / (implemented + missing) as f64) * 100.0
    } else {
        0.0
    };

    // 실제 준수율 계산 (캐시 사용)
    let pc = if let Some(cached) = cache.compliance.get("project").await {
        serde_json::from_str::<ProjectCompliance>(&cached).unwrap_or_default()
    } else {
        let pc = calculate_project_compliance();
        if let Ok(serialized) = serde_json::to_string(&pc) {
            cache
                .compliance
                .set("project".to_string(), serialized, None)
                .await;
        }
        pc
    };
    let compliance = ComplianceInfo {
        rate: pc.rate,
        violations: pc.violations,
        warnings: pc.warnings,
    };

    Json(DashboardResponse {
        project: ProjectInfo {
            name: "GIDO".to_string(),
            specs_count: specs.len() as u32,
            requirements_count: total_reqs,
        },
        compliance,
        sync: SyncInfo {
            rate: sync_rate,
            implemented,
            missing,
        },
        tiers,
        categories,
        recent_specs: specs.into_iter().take(5).collect(),
    })
}

// ═══════════════════════════════════════════════════════════════════════════
// 스펙 목록/상세 핸들러
// ═══════════════════════════════════════════════════════════════════════════

#[derive(Debug, Deserialize, Default)]
pub struct SpecListQuery {
    pub tier: Option<String>,
    pub status: Option<String>,
    pub search: Option<String>,
}

pub async fn specs_list_handler(Query(query): Query<SpecListQuery>) -> Json<SpecListResponse> {
    let all_specs = load_specs();

    let filtered: Vec<_> = all_specs
        .into_iter()
        .filter(|spec| {
            if let Some(ref tier) = query.tier {
                if !tier.is_empty() && spec.tier.to_lowercase() != tier.to_lowercase() {
                    return false;
                }
            }
            if let Some(ref status) = query.status {
                if !status.is_empty() && spec.status.to_lowercase() != status.to_lowercase() {
                    return false;
                }
            }
            if let Some(ref search) = query.search {
                if !search.is_empty() {
                    let needle = search.to_lowercase();
                    let hay = format!(
                        "{} {} {}",
                        spec.id.to_lowercase(),
                        spec.title.to_lowercase(),
                        spec.tags.join(" ").to_lowercase()
                    );
                    if !hay.contains(&needle) {
                        return false;
                    }
                }
            }
            true
        })
        .collect();

    let total = filtered.len() as u32;
    Json(SpecListResponse {
        specs: filtered,
        total,
        filters: SpecFilters {
            tier: query.tier,
            status: query.status,
            search: query.search,
        },
    })
}

pub async fn spec_detail_handler(Path(id): Path<String>) -> Result<Json<SpecDetail>, StatusCode> {
    get_spec_detail(&id).await
}

pub async fn spec_detail_with_phase_handler(
    Path((id, phase)): Path<(String, String)>,
) -> Result<Json<SpecDetail>, StatusCode> {
    let full_id = format!("{}/{}", id, phase);
    get_spec_detail(&full_id).await
}

async fn get_spec_detail(id: &str) -> Result<Json<SpecDetail>, StatusCode> {
    let specs_dir = find_specs_dir().ok_or(StatusCode::NOT_FOUND)?;
    let spec_dir = safe_spec_dir_path(&specs_dir, id).map_err(|_| StatusCode::BAD_REQUEST)?;

    if !spec_dir.exists() {
        return Err(StatusCode::NOT_FOUND);
    }

    // requirements.md 읽기
    let req_path = spec_dir.join("requirements.md");
    let requirements_content = std::fs::read_to_string(&req_path).unwrap_or_default();

    // design.md 읽기 (있으면)
    let design_path = spec_dir.join("design.md");
    let design_content = std::fs::read_to_string(&design_path).ok();

    // tasks.md 읽기 (있으면)
    let tasks_path = spec_dir.join("tasks.md");
    let tasks_content = std::fs::read_to_string(&tasks_path).ok();

    // acceptance.md 읽기 (있으면)
    let acceptance_path = spec_dir.join("acceptance.md");
    let acceptance_content = std::fs::read_to_string(&acceptance_path).ok();

    // 메타데이터 파싱
    let (title, tier, status, priority, tags) = parse_spec_metadata(&requirements_content);

    // 요구사항 파싱
    let requirements = parse_requirements(&requirements_content);
    let _req_counts = count_requirements(&requirements);

    let implemented = requirements.iter().filter(|r| r.implemented).count() as u32;
    let missing = requirements.len() as u32 - implemented;
    let sync_rate = if requirements.is_empty() {
        0.0
    } else {
        (implemented as f64 / requirements.len() as f64) * 100.0
    };

    // TRUST 5 스펙 품질 분석 수행
    let analyzer = SpecTrust10Analyzer::new(&spec_dir);
    let analysis = analyzer.analyze();

    let trust10 = Trust10Scores {
        traceability: analysis.traceability,
        tested: analysis.tested,
        rapid: analysis.rapid,
        readable: analysis.readable,
        user_centric: analysis.user_centric,
        unified: analysis.unified,
        standard: analysis.standard,
        secured: analysis.secured,
        test_driven: analysis.test_driven,
        trackable: analysis.trackable,
        details: Trust10ScoreDetails {
            has_rtm: analysis.details.has_rtm,
            rtm_entries: analysis.details.rtm_entries,
            requirement_to_design_link: analysis.details.requirement_to_design_link,
            requirement_to_task_link: analysis.details.requirement_to_task_link,
            has_acceptance: analysis.details.has_acceptance,
            acceptance_criteria_count: analysis.details.acceptance_criteria_count,
            has_test_checklist: analysis.details.has_test_checklist,
            test_checklist_count: analysis.details.test_checklist_count,
            has_sprint_plan: analysis.details.has_sprint_plan,
            sprint_count: analysis.details.sprint_count,
            has_risk_management: analysis.details.has_risk_management,
            ears_format_count: analysis.details.ears_format_count,
            total_requirements: analysis.details.total_requirements,
            ears_compliance_rate: analysis.details.ears_compliance_rate,
            has_proper_sections: analysis.details.has_proper_sections,
            has_glossary: analysis.details.has_glossary,
            has_user_stories: analysis.details.has_user_stories,
            user_story_count: analysis.details.user_story_count,
            has_feedback_section: analysis.details.has_feedback_section,
            has_frontmatter: analysis.details.has_frontmatter,
            has_requirements_md: analysis.details.has_requirements_md,
            has_design_md: analysis.details.has_design_md,
            has_tasks_md: analysis.details.has_tasks_md,
            template_compliance_rate: analysis.details.template_compliance_rate,
            has_egovframe: analysis.details.has_egovframe,
            follows_nia_standards: analysis.details.follows_nia_standards,
            has_compliance_checklist: analysis.details.has_compliance_checklist,
            security_requirements_count: analysis.details.security_requirements_count,
            has_security_section: analysis.details.has_security_section,
            has_tdd_section: analysis.details.has_tdd_section,
            tdd_mention_count: analysis.details.tdd_mention_count,
            requirement_ids_count: analysis.details.requirement_ids_count,
            has_status_tracking: analysis.details.has_status_tracking,
            tasks_with_status: analysis.details.tasks_with_status,
            total_tasks: analysis.details.total_tasks,
        },
    };

    Ok(Json(SpecDetail {
        id: id.to_string(),
        title,
        title_en: None,
        metadata: SpecMetadata {
            version: "1.0.0".to_string(),
            tier,
            status,
            priority,
            tags,
            created_at: "2026-01-25".to_string(),
            updated_at: "2026-01-25".to_string(),
        },
        content: SpecContent {
            requirements: requirements_content,
            design: design_content,
            tasks: tasks_content,
            acceptance: acceptance_content,
        },
        requirements,
        sync_status: SpecSyncStatus {
            implemented,
            missing,
            rate: sync_rate,
        },
        quality: SpecQuality {
            overall_score: analysis.overall_score(),
            trust10,
        },
    }))
}

// ═══════════════════════════════════════════════════════════════════════════
// Spec CRUD 핸들러
// ═══════════════════════════════════════════════════════════════════════════

pub async fn create_spec_handler(
    Json(payload): Json<CreateSpecRequest>,
) -> Result<Json<SpecMutationResponse>, StatusCode> {
    let specs_dir = find_specs_dir().ok_or(StatusCode::INTERNAL_SERVER_ERROR)?;

    // 스펙 ID 검증 (알파벳, 숫자, 하이픈만 허용)
    let valid_spec_id =
        is_valid_spec_id(&payload.id).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    if !valid_spec_id {
        return Ok(Json(SpecMutationResponse {
            success: false,
            spec_id: payload.id,
            message: "스펙 ID는 영소문자, 숫자, 하이픈만 사용할 수 있습니다".to_string(),
        }));
    }

    let spec_dir =
        safe_spec_dir_path(&specs_dir, &payload.id).map_err(|_| StatusCode::BAD_REQUEST)?;

    // 이미 존재하는지 확인
    if spec_dir.exists() {
        return Ok(Json(SpecMutationResponse {
            success: false,
            spec_id: payload.id,
            message: "동일한 ID의 스펙이 이미 존재합니다".to_string(),
        }));
    }

    // 디렉토리 생성
    std::fs::create_dir_all(&spec_dir).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // YAML frontmatter + requirements 내용 생성
    let tags_str = payload
        .tags
        .iter()
        .map(|t| format!("\"{}\"", t))
        .collect::<Vec<_>>()
        .join(", ");

    let content = format!(
        r#"---
title: "{}"
tier: "{}"
priority: "{}"
status: "draft"
tags: [{}]
created_at: "{}"
updated_at: "{}"
---

# {} - 요구사항 명세서

## 1. 개요

{}
"#,
        payload.title,
        payload.tier,
        payload.priority,
        tags_str,
        chrono::Local::now().format("%Y-%m-%d"),
        chrono::Local::now().format("%Y-%m-%d"),
        payload.title,
        payload.requirements_content
    );

    // requirements.md 파일 작성
    let req_path = spec_dir.join("requirements.md");
    std::fs::write(&req_path, content).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(SpecMutationResponse {
        success: true,
        spec_id: payload.id,
        message: "스펙이 생성되었습니다".to_string(),
    }))
}

pub async fn update_spec_handler(
    Path(id): Path<String>,
    Json(payload): Json<UpdateSpecRequest>,
) -> Result<Json<SpecMutationResponse>, StatusCode> {
    let specs_dir = find_specs_dir().ok_or(StatusCode::NOT_FOUND)?;
    let spec_dir = safe_spec_dir_path(&specs_dir, &id).map_err(|_| StatusCode::BAD_REQUEST)?;

    if !spec_dir.exists() {
        return Err(StatusCode::NOT_FOUND);
    }

    // requirements.md 읽기
    let req_path = spec_dir.join("requirements.md");
    let mut content = std::fs::read_to_string(&req_path).unwrap_or_default();

    // requirements_content 업데이트
    if let Some(new_content) = &payload.requirements_content {
        // YAML frontmatter 보존하고 내용만 교체
        if let Some(end_idx) = content.find("\n---\n") {
            let yaml_part = &content[..end_idx + 5];
            content = format!("{}\n{}", yaml_part, new_content);
        } else {
            content = new_content.clone();
        }
    }

    // YAML frontmatter 메타데이터 업데이트
    if payload.title.is_some()
        || payload.tier.is_some()
        || payload.priority.is_some()
        || payload.status.is_some()
        || payload.tags.is_some()
    {
        if let Some(ref title) = payload.title {
            content = update_frontmatter_field(&content, "title", title);
        }
        if let Some(ref tier) = payload.tier {
            content = update_frontmatter_field(&content, "tier", tier);
        }
        if let Some(ref priority) = payload.priority {
            content = update_frontmatter_field(&content, "priority", priority);
        }
        if let Some(ref status) = payload.status {
            content = update_frontmatter_field(&content, "status", status);
        }
        if let Some(ref tags) = payload.tags {
            content = update_frontmatter_tags(&content, tags);
        }

        // updated_at 업데이트
        let today = chrono::Local::now().format("%Y-%m-%d").to_string();
        content = update_frontmatter_field(&content, "updated_at", &today);
    }

    std::fs::write(&req_path, content).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // design.md 업데이트
    if let Some(design_content) = &payload.design_content {
        let design_path = spec_dir.join("design.md");
        std::fs::write(&design_path, design_content)
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    }

    // tasks.md 업데이트
    if let Some(tasks_content) = &payload.tasks_content {
        let tasks_path = spec_dir.join("tasks.md");
        std::fs::write(&tasks_path, tasks_content)
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    }

    Ok(Json(SpecMutationResponse {
        success: true,
        spec_id: id,
        message: "스펙이 수정되었습니다".to_string(),
    }))
}

pub async fn delete_spec_handler(
    Path(id): Path<String>,
) -> Result<Json<SpecMutationResponse>, StatusCode> {
    let specs_dir = find_specs_dir().ok_or(StatusCode::NOT_FOUND)?;
    let spec_dir = safe_spec_dir_path(&specs_dir, &id).map_err(|_| StatusCode::BAD_REQUEST)?;

    // 안전 검증: 정규화된 경로가 specs_dir 내에 있는지 확인
    let canonical_specs = specs_dir
        .canonicalize()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let canonical_spec = spec_dir.canonicalize().map_err(|_| StatusCode::NOT_FOUND)?;

    if !canonical_spec.starts_with(&canonical_specs) {
        return Err(StatusCode::BAD_REQUEST);
    }

    // specs_dir 자체를 삭제하려는 시도 방지
    if canonical_spec == canonical_specs {
        return Err(StatusCode::BAD_REQUEST);
    }

    if !spec_dir.exists() {
        return Err(StatusCode::NOT_FOUND);
    }

    // requirements.md가 있는 실제 스펙 디렉토리인지 확인
    if !spec_dir.join("requirements.md").exists() {
        return Err(StatusCode::BAD_REQUEST);
    }

    // 디렉토리와 모든 파일 삭제
    std::fs::remove_dir_all(&spec_dir).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(SpecMutationResponse {
        success: true,
        spec_id: id,
        message: "스펙이 삭제되었습니다".to_string(),
    }))
}
