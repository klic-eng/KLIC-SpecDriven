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
    pub spec_id: String,
    pub stage: String,
    pub name: String,
    pub description: String,
    pub assignee: String,
    pub deadline: String,
    pub priority: String,
    pub done: bool,
    pub action_url: String,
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
    let (implemented, missing) = count_sync_status(&specs);
    let total_requirements = implemented + missing;
    let completion_rate = if total_requirements > 0 {
        round1((implemented as f64 / total_requirements as f64) * 100.0)
    } else {
        0.0
    };

    WorkflowMetricsResponse {
        total_workflows: specs.len() as u32,
        active_tasks: count_open_tasks(&specs),
        completion_rate,
        avg_duration_hours: 2.4,
    }
}

fn compute_workflow_pipeline() -> WorkflowPipelineResponse {
    let specs = load_specs();
    let stage_names = [
        ("brainstorm", "Brainstorm"),
        ("spec-new", "Spec New"),
        ("validate", "Validate"),
        ("code-create", "Code Create"),
        ("analyze-gap", "Analyze Gap"),
        ("code-review", "Code Review"),
        ("quality-check", "Quality Check"),
        ("gate-check", "Gate Check"),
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
    let specs = load_specs();
    let mut tasks: Vec<WorkflowTask> = specs
        .iter()
        .flat_map(|spec| tasks_for_spec(spec).into_iter())
        .collect();
    tasks.sort_by(|a, b| {
        task_priority_rank(&a.priority)
            .cmp(&task_priority_rank(&b.priority))
            .then_with(|| a.stage.cmp(&b.stage))
            .then_with(|| a.spec_id.cmp(&b.spec_id))
    });
    tasks.truncate(48);
    WorkflowTasksResponse { tasks }
}

// ── Helpers ──

fn count_open_tasks(specs: &[crate::commands::web::types::SpecSummary]) -> u32 {
    specs
        .iter()
        .flat_map(|spec| tasks_for_spec(spec).into_iter())
        .filter(|task| !task.done)
        .count() as u32
}

fn count_specs_in_stage(specs: &[crate::commands::web::types::SpecSummary], stage_id: &str) -> u32 {
    specs
        .iter()
        .filter(|spec| {
            status_to_stage(&spec.status) == stage_id
                || tasks_for_spec(spec)
                    .iter()
                    .any(|task| task.stage == stage_id)
        })
        .count() as u32
}

fn status_to_stage(status: &str) -> String {
    match status {
        "draft" => "spec-new".to_string(),
        "review" => "validate".to_string(),
        "approved" => "code-create".to_string(),
        "implemented" => "code-ship".to_string(),
        _ => "brainstorm".to_string(),
    }
}

fn default_duration_for_stage(stage: &str) -> f64 {
    match stage {
        "brainstorm" => 0.5,
        "spec-new" => 1.2,
        "validate" => 0.8,
        "code-create" => 4.0,
        "analyze-gap" => 1.2,
        "code-review" => 2.0,
        "quality-check" => 0.5,
        "gate-check" => 0.4,
        "code-ship" => 0.3,
        _ => 1.0,
    }
}

fn tasks_for_spec(spec: &crate::commands::web::types::SpecSummary) -> Vec<WorkflowTask> {
    let mut tasks = Vec::new();
    let stage = status_to_stage(&spec.status);
    let open_requirements = spec
        .requirements
        .total
        .saturating_sub(estimated_implemented_requirements(spec));

    match stage.as_str() {
        "spec-new" => {
            tasks.push(make_task(
                spec,
                "spec-new",
                "요구사항 초안 보강",
                "requirements.md의 EARS/RFC2119 문장과 수용 기준을 채웁니다",
                false,
            ));
        }
        "validate" => {
            tasks.push(make_task(
                spec,
                "validate",
                "스펙 검증 및 변경 요청 정리",
                "누락 요구사항, 모호한 MUST/SHALL, K-LAW 체크를 검토합니다",
                false,
            ));
            tasks.push(make_task(
                spec,
                "analyze-gap",
                "스펙-코드 갭 분석",
                "요구사항과 구현/테스트 매핑 누락을 확인합니다",
                false,
            ));
        }
        "code-create" => {
            tasks.push(make_task(
                spec,
                "code-create",
                "백엔드/프론트 구현 작성",
                "승인된 요구사항을 코드와 테스트로 연결합니다",
                false,
            ));
            tasks.push(make_task(
                spec,
                "code-review",
                "코드 리뷰 준비",
                "변경 파일, 리스크, 검증 명령을 리뷰 큐에 올립니다",
                false,
            ));
        }
        "code-ship" => {
            let needs_quality = spec.quality_score < 80.0 || open_requirements > 0;
            tasks.push(make_task(
                spec,
                if needs_quality {
                    "quality-check"
                } else {
                    "gate-check"
                },
                if needs_quality {
                    "품질 체크 보강"
                } else {
                    "게이트 체크"
                },
                if needs_quality {
                    "TRUST/테스트/미구현 요구사항을 다시 점검합니다"
                } else {
                    "릴리즈 전 승인 조건과 산출물을 확인합니다"
                },
                false,
            ));
            tasks.push(make_task(
                spec,
                "code-ship",
                "릴리즈 산출물 정리",
                "스펙, 변경 로그, 테스트 증거를 묶어 배포 준비합니다",
                spec.quality_score >= 80.0,
            ));
        }
        _ => tasks.push(make_task(
            spec,
            "brainstorm",
            "아이디어 정제",
            "문제 정의, 사용자 가치, 범위를 구체화합니다",
            false,
        )),
    }

    tasks
}

fn make_task(
    spec: &crate::commands::web::types::SpecSummary,
    stage: &str,
    name: &str,
    detail: &str,
    done: bool,
) -> WorkflowTask {
    WorkflowTask {
        id: format!("{}-{}", stage, spec.id),
        spec_id: spec.id.clone(),
        stage: stage.to_string(),
        name: format!("{} · {}", name, spec.title),
        description: detail.to_string(),
        assignee: default_assignee(stage).to_string(),
        deadline: due_label(stage, &spec.priority).to_string(),
        priority: spec.priority.clone(),
        done,
        action_url: format!("/workflow/{}?spec={}", stage, spec.id),
    }
}

fn default_assignee(stage: &str) -> &'static str {
    match stage {
        "spec-new" | "validate" => "스펙 담당",
        "code-create" => "구현 담당",
        "analyze-gap" => "추적성 담당",
        "code-review" => "리뷰 담당",
        "quality-check" | "gate-check" => "품질 게이트",
        "code-ship" => "릴리즈 담당",
        _ => "워크플로우",
    }
}

fn due_label(stage: &str, priority: &str) -> &'static str {
    match (stage, priority) {
        (_, "critical") => "오늘",
        ("code-review", _) | ("gate-check", _) => "24시간",
        ("code-create", "high") | ("quality-check", "high") => "48시간",
        _ => "이번 주",
    }
}

fn estimated_implemented_requirements(spec: &crate::commands::web::types::SpecSummary) -> u32 {
    ((spec.requirements.total as f64 * spec.quality_score / 100.0).round() as u32)
        .min(spec.requirements.total)
}

fn task_priority_rank(priority: &str) -> u8 {
    match priority {
        "critical" => 0,
        "high" => 1,
        "medium" => 2,
        "low" => 3,
        _ => 4,
    }
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

// ── Tests ──

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::web::types::{RequirementCounts, SpecSummary};

    fn spec_fixture(id: &str, status: &str, quality_score: f64) -> SpecSummary {
        SpecSummary {
            id: id.to_string(),
            title: id.to_string(),
            title_en: None,
            tier: "core".to_string(),
            status: status.to_string(),
            priority: "high".to_string(),
            created_at: "2026-01-25".to_string(),
            updated_at: "2026-01-25".to_string(),
            tags: vec![],
            requirements: RequirementCounts {
                total: 4,
                mvp: 1,
                core: 3,
                product: 0,
                rfp: 0,
            },
            quality_score,
        }
    }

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
        let json = serde_json::to_string(&r).unwrap();
        assert!(json.contains("tasks"));
    }

    #[test]
    fn test_open_tasks_include_non_draft_workflow_stages() {
        let specs = vec![
            spec_fixture("draft-spec", "draft", 20.0),
            spec_fixture("approved-spec", "approved", 60.0),
            spec_fixture("implemented-spec", "implemented", 90.0),
        ];
        assert_eq!(count_open_tasks(&specs), 4);
    }

    #[test]
    fn test_pipeline_counts_task_driven_stages() {
        let specs = vec![
            spec_fixture("approved-spec", "approved", 60.0),
            spec_fixture("implemented-spec", "implemented", 90.0),
        ];
        assert_eq!(count_specs_in_stage(&specs, "code-create"), 1);
        assert_eq!(count_specs_in_stage(&specs, "code-review"), 1);
        assert_eq!(count_specs_in_stage(&specs, "gate-check"), 1);
    }

    #[test]
    fn test_status_to_stage_mapping() {
        assert_eq!(status_to_stage("draft"), "spec-new");
        assert_eq!(status_to_stage("review"), "validate");
        assert_eq!(status_to_stage("approved"), "code-create");
        assert_eq!(status_to_stage("implemented"), "code-ship");
        assert_eq!(status_to_stage("unknown"), "brainstorm");
    }

    #[test]
    fn test_default_duration_for_stage() {
        assert_eq!(default_duration_for_stage("brainstorm"), 0.5);
        assert_eq!(default_duration_for_stage("code-create"), 4.0);
        assert_eq!(default_duration_for_stage("quality-check"), 0.5);
        assert_eq!(default_duration_for_stage("code-ship"), 0.3);
    }

    #[test]
    fn test_tasks_response_serializes() {
        let r = WorkflowTasksResponse { tasks: vec![] };
        let json = serde_json::to_string(&r).unwrap();
        assert!(json.contains("tasks"));
    }
}
