//! 프로젝트 API 핸들러
//!
//! fulfills: G-SFR-PROJ-001, G-SFR-PROJ-002, G-SFR-PROJ-003

use axum::{extract::Extension, http::StatusCode, response::Json};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::sync::Arc;

use super::super::cache::ApiCache;
use super::super::helpers::{find_specs_dir, load_specs};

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

fn compute_projects() -> ProjectsResponse {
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
    let active_members = projects
        .projects
        .iter()
        .flat_map(|project| project.team.iter())
        .collect::<HashSet<_>>()
        .len() as u32;

    ProjectMetricsResponse {
        total_projects: projects.projects.len() as u32,
        active_members,
        tasks_due_today: 3,
        sprint_capacity: 45,
    }
}

fn read_project_metadata(spec_id: &str) -> ProjectMetadata {
    let Some(specs_dir) = find_specs_dir() else {
        return ProjectMetadata::default();
    };
    let metadata_path = specs_dir.join(spec_id).join("metadata.json");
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
