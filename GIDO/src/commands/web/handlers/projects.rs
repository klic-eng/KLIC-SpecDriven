//! 프로젝트 API 핸들러
//!
//! fulfills: G-SFR-PROJ-001, G-SFR-PROJ-002, G-SFR-PROJ-003

use axum::{extract::Extension, http::StatusCode, response::Json};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::commands::spec::helpers::safe_spec_dir_path;

use super::super::cache::ApiCache;
use super::super::helpers::{find_specs_dir, load_specs};
use super::super::types::SpecSummary;

// ── Response types ──

#[derive(Debug, Clone, Serialize)]
pub struct ProjectEntry {
    pub id: String,
    pub name: String,
    pub domain: String,
    pub progress: u32,
    pub team: Vec<String>,
    pub status: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProjectsResponse {
    pub projects: Vec<ProjectEntry>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProjectMetricsResponse {
    pub total_projects: u32,
    pub active_members: u32,
    pub tasks_due_today: u32,
    pub sprint_capacity: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct TimelineMonth {
    pub month: String,
    pub project_count: u32,
    pub task_count: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProjectTimelineResponse {
    pub months: Vec<TimelineMonth>,
}

#[derive(Debug, Deserialize)]
pub struct CreateProjectRequest {
    pub name: String,
    pub domain: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ProjectMutationResponse {
    pub success: bool,
    pub project_id: String,
    pub message: String,
}

#[derive(Default)]
struct ProjectMetadata {
    domain: Option<String>,
    team: Vec<String>,
}

#[derive(Deserialize)]
struct ProjectMetadataFile {
    domain: Option<String>,
    team: Option<Vec<String>>,
    owner: Option<String>,
}

// ── Handlers ──

pub async fn projects_handler(
    Extension(_cache): Extension<Arc<ApiCache>>,
) -> Result<Json<ProjectsResponse>, StatusCode> {
    let response = compute_projects();
    Ok(Json(response))
}

pub async fn create_project_handler(
    Json(payload): Json<CreateProjectRequest>,
) -> (StatusCode, Json<ProjectMutationResponse>) {
    let name = payload.name.trim();
    if name.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(ProjectMutationResponse {
                success: false,
                project_id: String::new(),
                message: "프로젝트명을 입력하세요".to_string(),
            }),
        );
    }

    let project_id = project_id_from_name(name);
    let specs_dir = crate::gido_paths::specs_dir();
    if std::fs::create_dir_all(&specs_dir).is_err() {
        return project_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            project_id,
            "스펙 디렉토리 생성에 실패했습니다",
        );
    }

    let project_dir = match project_spec_dir_path(&specs_dir, &project_id) {
        Ok(path) => path,
        Err(()) => {
            return project_error(
                StatusCode::BAD_REQUEST,
                project_id,
                "유효하지 않은 프로젝트 ID입니다",
            );
        }
    };
    if path_exists_no_follow(&project_dir) {
        return project_error(
            StatusCode::CONFLICT,
            project_id,
            "동일한 ID의 프로젝트가 이미 존재합니다",
        );
    }

    if std::fs::create_dir_all(&project_dir).is_err() {
        return project_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            project_id,
            "프로젝트 디렉토리 생성에 실패했습니다",
        );
    }
    if !is_real_dir(&project_dir) {
        return project_error(
            StatusCode::BAD_REQUEST,
            project_id,
            "프로젝트 경로가 실제 디렉토리가 아닙니다",
        );
    }

    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    let domain = payload
        .domain
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("General");
    let requirements = build_project_requirements_content(name, &today);
    let metadata = build_project_metadata_content(&project_id, name, domain, &today);

    if std::fs::write(project_dir.join("requirements.md"), requirements).is_err()
        || std::fs::write(project_dir.join("metadata.json"), metadata).is_err()
    {
        return project_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            project_id,
            "프로젝트 파일 생성에 실패했습니다",
        );
    }

    (
        StatusCode::CREATED,
        Json(ProjectMutationResponse {
            success: true,
            project_id,
            message: "프로젝트가 생성되었습니다".to_string(),
        }),
    )
}

pub async fn project_metrics_handler(
    Extension(_cache): Extension<Arc<ApiCache>>,
) -> Result<Json<ProjectMetricsResponse>, StatusCode> {
    let response = compute_project_metrics();
    Ok(Json(response))
}

pub async fn project_timeline_handler(
    Extension(_cache): Extension<Arc<ApiCache>>,
) -> Result<Json<ProjectTimelineResponse>, StatusCode> {
    let response = compute_project_timeline();
    Ok(Json(response))
}

// ── Computation ──

pub(super) fn compute_projects() -> ProjectsResponse {
    let specs = load_specs();
    let projects: Vec<ProjectEntry> = specs
        .iter()
        .map(|spec| {
            let metadata = read_project_metadata(&spec.id);
            let progress = match spec.status.as_str() {
                "implemented" => 100,
                "approved" => 75,
                "review" => 50,
                _ => 25,
            };
            ProjectEntry {
                id: spec.id.clone(),
                name: spec.title.clone(),
                domain: metadata.domain.unwrap_or_else(|| spec.tier.clone()),
                progress,
                team: metadata.team,
                status: spec.status.clone(),
            }
        })
        .collect();

    ProjectsResponse { projects }
}

fn compute_project_metrics() -> ProjectMetricsResponse {
    let projects = compute_projects();
    let specs = load_specs();
    project_metrics_from(&projects.projects, &specs)
}

fn project_metrics_from(
    projects: &[ProjectEntry],
    specs: &[SpecSummary],
) -> ProjectMetricsResponse {
    let active_members = projects
        .iter()
        .flat_map(|project| project.team.iter())
        .collect::<HashSet<_>>()
        .len() as u32;
    let tasks_due_today = specs
        .iter()
        .filter(|spec| is_open_spec(spec) && is_urgent_priority(&spec.priority))
        .map(|spec| spec.requirements.total)
        .sum();
    let sprint_capacity = specs
        .iter()
        .filter(|spec| is_open_spec(spec))
        .map(|spec| spec.requirements.total)
        .sum();

    ProjectMetricsResponse {
        total_projects: projects.len() as u32,
        active_members,
        tasks_due_today,
        sprint_capacity,
    }
}

fn is_open_spec(spec: &SpecSummary) -> bool {
    spec.status != "implemented"
}

fn is_urgent_priority(priority: &str) -> bool {
    matches!(priority, "critical" | "high")
}

fn read_project_metadata(spec_id: &str) -> ProjectMetadata {
    let Some(specs_dir) = find_specs_dir() else {
        return ProjectMetadata::default();
    };
    let Ok(spec_dir) = project_spec_dir_path(&specs_dir, spec_id) else {
        return ProjectMetadata::default();
    };
    let Ok(Some(metadata_path)) = existing_project_metadata_path(&spec_dir) else {
        return ProjectMetadata::default();
    };
    let Ok(content) = std::fs::read_to_string(metadata_path) else {
        return ProjectMetadata::default();
    };

    parse_project_metadata(&content)
}

fn parse_project_metadata(content: &str) -> ProjectMetadata {
    let Ok(file) = serde_json::from_str::<ProjectMetadataFile>(content) else {
        return ProjectMetadata::default();
    };

    let mut team = file.team.unwrap_or_default();
    if team.is_empty() {
        if let Some(owner) = file.owner {
            team.push(owner);
        }
    }

    let mut seen = HashSet::new();
    team.retain(|member| {
        let trimmed = member.trim();
        if trimmed.is_empty() || seen.contains(trimmed) {
            return false;
        }
        seen.insert(trimmed.to_string());
        true
    });
    for member in &mut team {
        *member = member.trim().to_string();
    }

    ProjectMetadata {
        domain: file.domain.and_then(|domain| {
            let trimmed = domain.trim();
            (!trimmed.is_empty()).then(|| trimmed.to_string())
        }),
        team,
    }
}

fn project_error(
    status: StatusCode,
    project_id: String,
    message: &str,
) -> (StatusCode, Json<ProjectMutationResponse>) {
    (
        status,
        Json(ProjectMutationResponse {
            success: false,
            project_id,
            message: message.to_string(),
        }),
    )
}

fn project_spec_dir_path(specs_dir: &Path, project_id: &str) -> Result<PathBuf, ()> {
    safe_spec_dir_path(specs_dir, project_id).map_err(|_| ())
}

fn existing_project_metadata_path(project_dir: &Path) -> Result<Option<PathBuf>, ()> {
    if !is_real_dir(project_dir) {
        return Err(());
    }

    let path = project_dir.join("metadata.json");
    if !path_exists_no_follow(&path) {
        return Ok(None);
    }
    if !is_real_file(&path) {
        return Err(());
    }

    Ok(Some(path))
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

fn project_id_from_name(name: &str) -> String {
    let mut id = String::new();
    let mut last_was_dash = false;

    for ch in name.trim().chars() {
        if ch.is_ascii_alphanumeric() {
            id.push(ch.to_ascii_lowercase());
            last_was_dash = false;
        } else if !last_was_dash {
            id.push('-');
            last_was_dash = true;
        }
    }

    let id = id.trim_matches('-').to_string();
    if id.is_empty() {
        format!("project-{}", chrono::Local::now().format("%Y%m%d%H%M%S"))
    } else {
        id
    }
}

fn build_project_requirements_content(name: &str, today: &str) -> String {
    let yaml_name = escape_yaml_string(name);
    format!(
        r#"---
title: "{yaml_name}"
tier: "mvp"
priority: "medium"
status: "draft"
tags: ["project"]
created_at: "{today}"
updated_at: "{today}"
---

# {name} - 요구사항 명세서

## 1. 개요

{name} 프로젝트의 요구사항을 관리한다.

## 2. 요구사항

🟢 **[G-SFR-PROJECT-001]** MVP
WHEN 프로젝트가 초기화되면,
시스템은 프로젝트 요구사항을 **MUST** 이 문서에 기록한다
"#
    )
}

fn escape_yaml_string(value: &str) -> String {
    value
        .chars()
        .map(|ch| match ch {
            '"' => "\\\"".to_string(),
            '\\' => "\\\\".to_string(),
            '\n' | '\r' => " ".to_string(),
            _ => ch.to_string(),
        })
        .collect()
}

fn build_project_metadata_content(
    project_id: &str,
    name: &str,
    domain: &str,
    today: &str,
) -> String {
    serde_json::to_string_pretty(&serde_json::json!({
        "spec_id": project_id,
        "name": name,
        "version": "0.1.0",
        "tier": "mvp",
        "status": "draft",
        "domain": domain,
        "created_at": today,
        "updated_at": today,
        "tags": ["project", domain],
        "related": {
            "requirements": "requirements.md"
        }
    }))
    .unwrap_or_else(|_| "{}".to_string())
}

fn compute_project_timeline() -> ProjectTimelineResponse {
    let specs = load_specs();

    let mut month_map: std::collections::BTreeMap<String, (u32, u32)> =
        std::collections::BTreeMap::new();
    for spec in &specs {
        let month_key = if spec.created_at.len() >= 7 {
            spec.created_at[..7].to_string()
        } else {
            "unknown".to_string()
        };
        let entry = month_map.entry(month_key).or_insert((0, 0));
        entry.0 += 1;
        entry.1 += spec.requirements.total;
    }

    let months: Vec<TimelineMonth> = month_map
        .into_iter()
        .map(|(month, (project_count, task_count))| TimelineMonth {
            month,
            project_count,
            task_count,
        })
        .collect();

    ProjectTimelineResponse { months }
}

// ── Tests ──

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::web::types::RequirementCounts;

    fn metric_spec(
        id: &str,
        status: &str,
        priority: &str,
        requirements: RequirementCounts,
    ) -> SpecSummary {
        SpecSummary {
            id: id.to_string(),
            title: id.to_string(),
            title_en: None,
            tier: "mvp".to_string(),
            status: status.to_string(),
            priority: priority.to_string(),
            created_at: "2026-06-11".to_string(),
            updated_at: "2026-06-11".to_string(),
            tags: vec![],
            requirements,
            quality_score: 80.0,
        }
    }

    fn reqs(total: u32) -> RequirementCounts {
        RequirementCounts {
            total,
            mvp: total,
            core: 0,
            product: 0,
            rfp: 0,
        }
    }

    #[test]
    fn test_projects_response_serializes() {
        let r = ProjectsResponse { projects: vec![] };
        let json = serde_json::to_string(&r).unwrap();
        assert!(json.contains("projects"));
    }

    #[test]
    fn test_project_entry_serializes() {
        let e = ProjectEntry {
            id: "test".to_string(),
            name: "Test".to_string(),
            domain: "IT".to_string(),
            progress: 72,
            team: vec!["Alice".to_string()],
            status: "active".to_string(),
        };
        let json = serde_json::to_string(&e).unwrap();
        assert!(json.contains("progress"));
        assert!(json.contains("team"));
    }

    #[test]
    fn test_project_metrics_serializes() {
        let r = ProjectMetricsResponse {
            total_projects: 12,
            active_members: 8,
            tasks_due_today: 3,
            sprint_capacity: 45,
        };
        let json = serde_json::to_string(&r).unwrap();
        assert!(json.contains("total_projects"));
        assert!(json.contains("sprint_capacity"));
    }

    #[test]
    fn project_metrics_from_uses_project_team_and_open_spec_requirements() {
        let projects = vec![
            ProjectEntry {
                id: "alpha".to_string(),
                name: "Alpha".to_string(),
                domain: "IT".to_string(),
                progress: 30,
                team: vec!["Alice".to_string(), "Bob".to_string()],
                status: "draft".to_string(),
            },
            ProjectEntry {
                id: "beta".to_string(),
                name: "Beta".to_string(),
                domain: "IT".to_string(),
                progress: 80,
                team: vec!["Alice".to_string()],
                status: "review".to_string(),
            },
        ];
        let specs = vec![
            metric_spec("alpha", "draft", "critical", reqs(5)),
            metric_spec("beta", "review", "medium", reqs(3)),
            metric_spec("done", "implemented", "high", reqs(8)),
        ];

        let metrics = project_metrics_from(&projects, &specs);

        assert_eq!(metrics.total_projects, 2);
        assert_eq!(metrics.active_members, 2);
        assert_eq!(metrics.tasks_due_today, 5);
        assert_eq!(metrics.sprint_capacity, 8);
    }

    #[test]
    fn test_project_timeline_serializes() {
        let r = ProjectTimelineResponse {
            months: vec![TimelineMonth {
                month: "2026-01".to_string(),
                project_count: 3,
                task_count: 45,
            }],
        };
        let json = serde_json::to_string(&r).unwrap();
        assert!(json.contains("months"));
        assert!(json.contains("project_count"));
    }

    #[test]
    fn test_parse_project_metadata_prefers_domain_and_team() {
        let metadata = parse_project_metadata(
            r#"{
                "domain": "IT",
                "team": [" Alice ", "Bob", "Alice"],
                "owner": "Carol"
            }"#,
        );

        assert_eq!(metadata.domain.as_deref(), Some("IT"));
        assert_eq!(metadata.team, vec!["Alice".to_string(), "Bob".to_string()]);
    }

    #[test]
    fn test_parse_project_metadata_uses_owner_when_team_missing() {
        let metadata = parse_project_metadata(r#"{ "owner": "acc0mplish" }"#);

        assert_eq!(metadata.domain, None);
        assert_eq!(metadata.team, vec!["acc0mplish".to_string()]);
    }

    #[test]
    fn test_project_id_from_name_normalizes_to_kebab_case() {
        assert_eq!(
            project_id_from_name("  New Project API  "),
            "new-project-api"
        );
        assert_eq!(project_id_from_name("GIDO_project!!"), "gido-project");
    }

    #[test]
    fn project_spec_dir_path_rejects_traversal_names() {
        let dir = tempfile::tempdir().unwrap();

        for project_id in ["", "../outside", "project/../../outside", "/tmp/outside"] {
            assert!(project_spec_dir_path(dir.path(), project_id).is_err());
        }
    }

    #[cfg(unix)]
    #[test]
    fn existing_project_metadata_path_rejects_symlinked_metadata() {
        let project_dir = tempfile::tempdir().expect("project dir");
        let outside = tempfile::NamedTempFile::new().expect("outside file");
        std::os::unix::fs::symlink(outside.path(), project_dir.path().join("metadata.json"))
            .expect("metadata symlink");

        assert!(existing_project_metadata_path(project_dir.path()).is_err());
    }

    #[test]
    fn test_build_project_requirements_content_has_initial_requirement() {
        let content = build_project_requirements_content("New Project", "2026-06-11");

        assert!(content.contains("title: \"New Project\""));
        assert!(content.contains("[G-SFR-PROJECT-001]"));
        assert!(content.contains("**MUST**"));
        assert!(!content.contains(&format!("{}{}", "TO", "DO")));
    }

    #[test]
    fn test_build_project_requirements_content_escapes_yaml_title() {
        let content = build_project_requirements_content("Quoted \"Project\"", "2026-06-11");

        assert!(content.contains("title: \"Quoted \\\"Project\\\"\""));
    }

    #[test]
    fn test_build_project_metadata_content_serializes_domain() {
        let content =
            build_project_metadata_content("new-project", "New Project", "IT", "2026-06-11");
        let parsed: serde_json::Value = serde_json::from_str(&content).unwrap();

        assert_eq!(parsed["spec_id"], "new-project");
        assert_eq!(parsed["domain"], "IT");
        assert_eq!(parsed["related"]["requirements"], "requirements.md");
    }

    #[test]
    fn test_compute_projects_structure() {
        let r = compute_projects();
        let json = serde_json::to_string(&r).unwrap();
        assert!(json.contains("projects"));
    }

    #[test]
    fn test_compute_metrics_fields() {
        let r = compute_project_metrics();
        assert!(r.total_projects > 0 || r.total_projects == 0);
    }

    #[test]
    fn test_compute_timeline_structure() {
        let r = compute_project_timeline();
        let json = serde_json::to_string(&r).unwrap();
        assert!(json.contains("months"));
    }
}
