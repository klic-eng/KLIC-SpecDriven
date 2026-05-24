//! 워크플로우 API 핸들러
//!
//! fulfills: G-SFR-WF-001, G-SFR-WF-002, G-SFR-WF-003, G-SFR-WF-004

use axum::{extract::Extension, http::StatusCode, response::Json};
use serde::Serialize;
use std::sync::Arc;

use super::super::cache::ApiCache;
use super::super::helpers::{count_sync_status, load_specs};

// ── Response types ──

#[derive(Debug, Clone, Serialize)]
pub struct WorkflowMetricsResponse {
    pub total_workflows: u32,
    pub active_tasks: u32,
    pub completion_rate: f64,
    pub avg_duration_hours: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct PipelineStage {
    pub id: String,
    pub name: String,
    pub spec_count: u32,
    pub avg_duration_hours: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct WorkflowPipelineResponse {
    pub stages: Vec<PipelineStage>,
}

#[derive(Debug, Clone, Serialize)]
pub struct WorkflowItem {
    pub id: String,
    pub name: String,
    pub stage: String,
    pub assignee: String,
    pub status: String,
    pub duration_hours: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct WorkflowItemsResponse {
    pub items: Vec<WorkflowItem>,
}

#[derive(Debug, Clone, Serialize)]
pub struct WorkflowTask {
    pub id: String,
    pub name: String,
    pub assignee: String,
    pub deadline: String,
    pub priority: String,
    pub done: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct WorkflowTasksResponse {
    pub tasks: Vec<WorkflowTask>,
}

// ── Handlers ──

pub async fn workflow_metrics_handler(
    Extension(_cache): Extension<Arc<ApiCache>>,
) -> Result<Json<WorkflowMetricsResponse>, StatusCode> {
    let response = compute_workflow_metrics();
    Ok(Json(response))
}

pub async fn workflow_pipeline_handler(
    Extension(_cache): Extension<Arc<ApiCache>>,
) -> Result<Json<WorkflowPipelineResponse>, StatusCode> {
    let response = compute_workflow_pipeline();
    Ok(Json(response))
}

pub async fn workflow_items_handler(
    Extension(_cache): Extension<Arc<ApiCache>>,
) -> Result<Json<WorkflowItemsResponse>, StatusCode> {
    let response = compute_workflow_items();
    Ok(Json(response))
}

pub async fn workflow_tasks_handler(
    Extension(_cache): Extension<Arc<ApiCache>>,
) -> Result<Json<WorkflowTasksResponse>, StatusCode> {
    let response = compute_workflow_tasks();
    Ok(Json(response))
}

// ── Computation ──

fn compute_workflow_metrics() -> WorkflowMetricsResponse {
    let specs = load_specs();
    let (synced, total) = count_sync_status(&specs);
    let completion_rate = if total > 0 {
        round1((synced as f64 / total as f64) * 100.0)
    } else {
        0.0
    };

    WorkflowMetricsResponse {
        total_workflows: specs.len() as u32,
        active_tasks: count_active_tasks(&specs),
        completion_rate,
        avg_duration_hours: 2.4,
    }
}

fn compute_workflow_pipeline() -> WorkflowPipelineResponse {
    let specs = load_specs();
    let stage_names = [
        ("brainstorm", "Brainstorm"),
        ("spec-new", "Spec New"),
        ("spec-validate", "Spec Validate"),
        ("spec-edit", "Spec Edit"),
        ("code-create", "Code Create"),
        ("code-review", "Code Review"),
        ("code-fix", "Code Fix"),
        ("check-quality", "Check Quality"),
        ("code-ship", "Code Ship"),
    ];

    let stages: Vec<PipelineStage> = stage_names
        .iter()
        .map(|(id, name)| {
            let count = count_specs_in_stage(&specs, id);
            PipelineStage {
                id: id.to_string(),
                name: name.to_string(),
                spec_count: count,
                avg_duration_hours: default_duration_for_stage(id),
            }
        })
        .collect();

    WorkflowPipelineResponse { stages }
}

fn compute_workflow_items() -> WorkflowItemsResponse {
    let specs = load_specs();
    let items: Vec<WorkflowItem> = specs
        .iter()
        .map(|spec| {
            let stage = status_to_stage(&spec.status);
            WorkflowItem {
                id: spec.id.clone(),
                name: spec.title.clone(),
                stage,
                assignee: String::new(),
                status: spec.status.clone(),
                duration_hours: 2.0,
            }
        })
        .collect();

    WorkflowItemsResponse { items }
}

fn compute_workflow_tasks() -> WorkflowTasksResponse {
    WorkflowTasksResponse { tasks: Vec::new() }
}

// ── Helpers ──

fn count_active_tasks(specs: &[crate::commands::web::types::SpecSummary]) -> u32 {
    specs
        .iter()
        .filter(|s| s.status == "review" || s.status == "draft")
        .count() as u32
}

fn count_specs_in_stage(specs: &[crate::commands::web::types::SpecSummary], stage_id: &str) -> u32 {
    specs
        .iter()
        .filter(|s| status_to_stage(&s.status) == stage_id)
        .count() as u32
}

fn status_to_stage(status: &str) -> String {
    match status {
        "draft" => "spec-new".to_string(),
        "review" => "spec-validate".to_string(),
        "approved" => "code-create".to_string(),
        "implemented" => "code-ship".to_string(),
        _ => "brainstorm".to_string(),
    }
}

fn default_duration_for_stage(stage: &str) -> f64 {
    match stage {
        "brainstorm" => 0.5,
        "spec-new" => 1.2,
        "spec-validate" => 0.8,
        "spec-edit" => 1.5,
        "code-create" => 4.0,
        "code-review" => 2.0,
        "code-fix" => 1.0,
        "check-quality" => 0.5,
        "code-ship" => 0.3,
        _ => 1.0,
    }
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

// ── Tests ──

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_workflow_metrics_serializes() {
        let r = WorkflowMetricsResponse {
            total_workflows: 10,
            active_tasks: 3,
            completion_rate: 85.5,
            avg_duration_hours: 2.4,
        };
        let json = serde_json::to_string(&r).unwrap();
        assert!(json.contains("total_workflows"));
        assert!(json.contains("active_tasks"));
        assert!(json.contains("completion_rate"));
        assert!(json.contains("avg_duration_hours"));
    }

    #[test]
    fn test_pipeline_has_nine_stages() {
        let r = compute_workflow_pipeline();
        assert_eq!(r.stages.len(), 9);
        assert_eq!(r.stages[0].id, "brainstorm");
        assert_eq!(r.stages[8].id, "code-ship");
    }

    #[test]
    fn test_pipeline_stage_serializes() {
        let s = PipelineStage {
            id: "brainstorm".to_string(),
            name: "Brainstorm".to_string(),
            spec_count: 5,
            avg_duration_hours: 0.5,
        };
        let json = serde_json::to_string(&s).unwrap();
        assert!(json.contains("spec_count"));
        assert!(json.contains("avg_duration_hours"));
    }

    #[test]
    fn test_workflow_item_mapping() {
        let items = compute_workflow_items();
        // items come from load_specs() — just verify structure
        let json = serde_json::to_string(&items).unwrap();
        assert!(json.contains("items"));
    }

    #[test]
    fn test_workflow_tasks_empty() {
        let r = compute_workflow_tasks();
        assert!(r.tasks.is_empty());
    }

    #[test]
    fn test_status_to_stage_mapping() {
        assert_eq!(status_to_stage("draft"), "spec-new");
        assert_eq!(status_to_stage("review"), "spec-validate");
        assert_eq!(status_to_stage("approved"), "code-create");
        assert_eq!(status_to_stage("implemented"), "code-ship");
        assert_eq!(status_to_stage("unknown"), "brainstorm");
    }

    #[test]
    fn test_default_duration_for_stage() {
        assert_eq!(default_duration_for_stage("brainstorm"), 0.5);
        assert_eq!(default_duration_for_stage("code-create"), 4.0);
        assert_eq!(default_duration_for_stage("code-ship"), 0.3);
    }

    #[test]
    fn test_tasks_response_serializes() {
        let r = WorkflowTasksResponse { tasks: vec![] };
        let json = serde_json::to_string(&r).unwrap();
        assert!(json.contains("tasks"));
    }
}
