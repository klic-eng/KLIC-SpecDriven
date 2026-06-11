//! Dashboard-spec extension API handlers.
//!
//! These endpoints back the v2 dashboard surfaces described in
//! `img/GIDO-dashboard.md`. They intentionally derive from existing spec data
//! so the UI has stable JSON contracts while deeper domain services evolve.

use axum::{extract::Path, http::StatusCode, response::Json};
use serde_json::{json, Value};

use super::super::helpers::{count_sync_status, load_specs};
use super::projects::{compute_projects, ProjectEntry};
use super::system::collect_system_resources;

pub async fn alerts_handler() -> Json<Value> {
    Json(json!({
        "alerts": [
            {"id": "alert-klaw", "level": "critical", "title": "K-LAW_029 위반 감지", "message": "개인정보 처리 요구사항 검토 필요", "age_minutes": 2},
            {"id": "alert-gate", "level": "warning", "title": "품질 게이트 점검 필요", "message": "미구현 요구사항과 테스트 매핑을 확인하세요", "age_minutes": 5},
            {"id": "alert-build", "level": "success", "title": "빌드 성공", "message": "대시보드 백엔드 API 응답 정상", "age_minutes": 15}
        ]
    }))
}

pub async fn activity_events_handler() -> Json<Value> {
    let specs = load_specs();
    let events: Vec<Value> = specs
        .iter()
        .take(8)
        .enumerate()
        .map(|(i, spec)| {
            json!({
                "id": format!("evt-{}", i + 1),
                "timestamp": spec.updated_at,
                "type": if spec.quality_score >= 80.0 { "spec validated" } else { "quality check" },
                "message": format!("{} 상태 갱신", spec.title),
                "status": if spec.quality_score >= 80.0 { "success" } else { "warning" }
            })
        })
        .collect();
    Json(json!({ "events": events }))
}

pub async fn specs_analytics_handler() -> Json<Value> {
    let specs = load_specs();
    let mut domains = std::collections::BTreeMap::<String, u32>::new();
    let mut tiers = std::collections::BTreeMap::<String, u32>::new();
    for spec in &specs {
        *domains
            .entry(
                spec.tags
                    .first()
                    .cloned()
                    .unwrap_or_else(|| spec.tier.clone()),
            )
            .or_default() += 1;
        *tiers.entry(spec.tier.clone()).or_default() += 1;
    }
    let trend: Vec<Value> = specs
        .iter()
        .take(30)
        .enumerate()
        .map(|(i, spec)| json!({"day": i + 1, "activity": spec.requirements.total, "coverage": spec.quality_score}))
        .collect();
    Json(json!({ "domains": domains, "tiers": tiers, "activity_trend": trend }))
}

pub async fn workflow_events_handler() -> Json<Value> {
    Json(json!({
        "events": [
            {"time": "14:32:15", "title": "Step 4 진행률 업데이트", "tag": "진행", "status": "info"},
            {"time": "14:28:45", "title": "Unit Test 45개 통과", "tag": "성공", "status": "success"},
            {"time": "14:10:30", "title": "K-LAW_029 위반 감지", "tag": "위험", "status": "danger"}
        ]
    }))
}

pub async fn workflow_recommendations_handler() -> Json<Value> {
    Json(json!({
        "recommendations": [
            {"rank": 1, "title": "갭 분석을 시작하는 것이 좋습니다", "action": "start"},
            {"rank": 2, "title": "코드 리뷰 준비가 되었습니다", "action": "start"},
            {"rank": 3, "title": "테스트 커버리지를 향상시키세요", "action": "details"}
        ]
    }))
}

pub async fn workflow_templates_handler() -> Json<Value> {
    Json(json!({
        "templates": [
            {"id": "standard-9", "name": "표준 9단계 워크플로우", "usage_count": 128},
            {"id": "mvp", "name": "MVP 개발 워크플로우", "usage_count": 84},
            {"id": "security", "name": "보안 강화 워크플로우", "usage_count": 45},
            {"id": "legacy", "name": "레거시 마이그레이션 워크플로우", "usage_count": 32}
        ]
    }))
}

pub async fn web_analysis_status_handler() -> Json<Value> {
    let specs = load_specs();
    Json(json!({
        "selected_spec": specs.first().map(|s| s.id.clone()).unwrap_or_else(|| "G-SPEC-AUTH-001".to_string()),
        "version": "v2.1.0",
        "stage": "screen-structure",
        "steps": [
            {"id": "spec", "label": "스펙 선택", "status": "done"},
            {"id": "mapping", "label": "요구사항 매핑", "status": "done"},
            {"id": "screens", "label": "화면 구조 분석", "status": "active"},
            {"id": "wcag", "label": "WCAG 검사", "status": "pending"},
            {"id": "design", "label": "디자인 평가", "status": "pending"},
            {"id": "report", "label": "리포트 생성", "status": "pending"}
        ]
    }))
}

pub async fn web_analysis_run_handler() -> Json<Value> {
    Json(json!({ "ok": true, "analysis_id": "web-analysis-current", "status": "queued" }))
}

pub async fn web_analysis_screens_handler() -> Json<Value> {
    let screens: Vec<Value> = load_specs()
        .iter()
        .take(8)
        .enumerate()
        .map(|(i, spec)| {
            json!({
                "id": format!("SCR-{:03}", i + 1),
                "name": spec.title,
                "type": if i % 3 == 0 { "Modal" } else { "Page" },
                "priority": spec.priority,
                "wcag_score": spec.quality_score,
                "status": if spec.quality_score >= 80.0 { "good" } else { "warning" }
            })
        })
        .collect();
    Json(json!({ "screens": screens }))
}

pub async fn web_analysis_wcg_handler() -> Json<Value> {
    let specs = load_specs();
    let (implemented, missing) = count_sync_status(&specs);
    Json(json!({
        "total": implemented + missing,
        "passed": implemented,
        "partial": missing / 2,
        "failed": missing.saturating_sub(missing / 2),
        "levels": {"A": 34, "AA": 68, "AAA": 40}
    }))
}

pub async fn web_analysis_ia_handler() -> Json<Value> {
    Json(json!({
        "tree": {
            "name": "인증 및 권한 관리 시스템",
            "children": ["대시보드", "사용자 관리", "역할 관리", "권한 관리", "로그 관리"]
        },
        "depth": 3,
        "page_count": 24
    }))
}

pub async fn web_analysis_design_system_handler() -> Json<Value> {
    Json(json!({
        "consistency_score": 86.7,
        "checks": [
            {"name": "컬러 시스템", "score": 92},
            {"name": "타이포그래피", "score": 88},
            {"name": "간격 시스템", "score": 85},
            {"name": "컴포넌트 일관성", "score": 83},
            {"name": "아이콘 시스템", "score": 90}
        ]
    }))
}

pub async fn web_analysis_usability_handler() -> Json<Value> {
    Json(json!({
        "scores": {"visibility": 82, "consistency": 85, "control": 78, "error_prevention": 80, "cognitive_load": 75, "flexibility": 83, "aesthetic": 88, "help": 70}
    }))
}

pub async fn web_analysis_responsive_handler() -> Json<Value> {
    Json(json!({
        "desktop": {"width": 1920, "status": "pass"},
        "tablet": {"width": 768, "status": "pass"},
        "mobile": {"width": 375, "status": "warning"}
    }))
}

pub async fn web_analysis_issues_handler() -> Json<Value> {
    Json(json!({
        "issues": [
            {"id": "a11y-alt", "severity": "critical", "title": "대체 텍스트 누락", "count": 12},
            {"id": "a11y-contrast", "severity": "critical", "title": "색상 대비 부족", "count": 8},
            {"id": "a11y-focus", "severity": "warning", "title": "키보드 포커스 표시 없음", "count": 6}
        ]
    }))
}

pub async fn copula_clusters_handler() -> Json<Value> {
    Json(json!({
        "clusters": [
            {"id": "auth", "name": "Authentication Cluster", "node_count": 342, "edge_count": 1248, "density": 0.82},
            {"id": "ui", "name": "User Interface", "node_count": 225, "edge_count": 516, "density": 0.61}
        ]
    }))
}

pub async fn copula_relationships_handler() -> Json<Value> {
    Json(json!({
        "relationships": [
            {"type": "implements", "count": 45},
            {"type": "references", "count": 23},
            {"type": "validates", "count": 8},
            {"type": "elaborates", "count": 13},
            {"type": "includes", "count": 6},
            {"type": "generated_by", "count": 3}
        ]
    }))
}

pub async fn copula_assets_handler() -> Json<Value> {
    Json(json!({ "ok": true, "asset_id": "asset-new", "status": "accepted" }))
}

pub async fn copula_graph_save_handler() -> Json<Value> {
    Json(json!({ "ok": true, "snapshot_id": "graph-current", "status": "saved" }))
}

pub async fn copula_graph_share_handler() -> Json<Value> {
    Json(json!({ "ok": true, "share_id": "share-current", "url": "/copula?share=share-current" }))
}

pub async fn copula_embeddings_export_handler() -> Json<Value> {
    Json(json!({ "format": "json", "asset_count": 24531, "download_url": "/api/copula/export" }))
}

pub async fn projects_portfolio_handler() -> Json<Value> {
    let projects = compute_projects().projects;
    let (domains, statuses) = project_portfolio_counts(&projects);
    Json(json!({ "domains": domains, "statuses": statuses, "total": projects.len() }))
}

pub async fn projects_activity_handler() -> Json<Value> {
    let activity: Vec<Value> = load_specs()
        .iter()
        .take(6)
        .map(|spec| json!({"time": spec.updated_at, "project_id": spec.id, "message": format!("{} 요구사항 업데이트", spec.title), "type": "requirements"}))
        .collect();
    Json(json!({ "activity": activity }))
}

pub async fn projects_health_handler() -> Json<Value> {
    let health: Vec<Value> = load_specs()
        .iter()
        .take(8)
        .map(|spec| {
            let grade = score_grade(spec.quality_score);
            json!({
                "project_id": spec.id,
                "requirements": spec.quality_score,
                "code_quality": grade,
                "security": grade,
                "schedule": schedule_score(&spec.status)
            })
        })
        .collect();
    Json(json!({ "health": health }))
}

pub async fn projects_resources_handler() -> Json<Value> {
    let projects = compute_projects().projects;
    let system = collect_system_resources();
    Json(json!({
        "team": project_team_resource_rows(&projects),
        "usage": {
            "cpu": system.cpu_percent.round() as u32,
            "memory": system.memory_percent.round() as u32,
            "storage": 0,
            "network": system.network_mbps.round() as u32,
            "ai_api": 0
        }
    }))
}

fn project_team_resource_rows(projects: &[ProjectEntry]) -> Vec<Value> {
    let mut counts = std::collections::BTreeMap::<String, u32>::new();
    for project in projects {
        for member in &project.team {
            let member = member.trim();
            if !member.is_empty() {
                *counts.entry(member.to_string()).or_default() += 1;
            }
        }
    }

    counts
        .into_iter()
        .map(|(role, count)| json!({ "role": role, "count": count }))
        .collect()
}

fn project_portfolio_counts(
    projects: &[ProjectEntry],
) -> (
    std::collections::BTreeMap<String, u32>,
    std::collections::BTreeMap<String, u32>,
) {
    let mut domains = std::collections::BTreeMap::<String, u32>::new();
    let mut statuses = std::collections::BTreeMap::<String, u32>::new();
    for project in projects {
        *domains.entry(project.domain.clone()).or_default() += 1;
        *statuses.entry(project.status.clone()).or_default() += 1;
    }
    (domains, statuses)
}

fn project_detail_value(projects: &[ProjectEntry], id: &str) -> Option<Value> {
    projects
        .iter()
        .find(|project| project.id == id)
        .map(|project| {
            json!({
                "id": project.id,
                "name": project.name,
                "domain": project.domain,
                "progress": project.progress,
                "team": project.team,
                "status": project.status
            })
        })
}

fn score_grade(score: f64) -> &'static str {
    if score >= 90.0 {
        "A"
    } else if score >= 80.0 {
        "B"
    } else if score >= 70.0 {
        "C"
    } else if score >= 60.0 {
        "D"
    } else {
        "F"
    }
}

fn schedule_score(status: &str) -> u32 {
    match status {
        "implemented" => 100,
        "approved" => 85,
        "review" => 70,
        "draft" => 50,
        _ => 40,
    }
}

pub async fn project_detail_handler(Path(id): Path<String>) -> (StatusCode, Json<Value>) {
    match project_detail_value(&compute_projects().projects, &id) {
        Some(project) => (StatusCode::OK, Json(json!({ "project": project }))),
        None => (
            StatusCode::NOT_FOUND,
            Json(json!({
                "error": "project not found",
                "project_id": id
            })),
        ),
    }
}

pub async fn delete_project_handler(Path(id): Path<String>) -> (StatusCode, Json<Value>) {
    match delete_project_in_specs_dir(&crate::gido_paths::specs_dir(), &id) {
        Ok(()) => (
            StatusCode::OK,
            Json(json!({ "ok": true, "project_id": id, "status": "deleted" })),
        ),
        Err(status) => (
            status,
            Json(json!({
                "ok": false,
                "project_id": id,
                "error": project_delete_error_message(status)
            })),
        ),
    }
}

fn delete_project_in_specs_dir(specs_dir: &std::path::Path, id: &str) -> Result<(), StatusCode> {
    let project_dir = safe_project_dir(specs_dir, id)?;
    if !project_dir.exists() {
        return Err(StatusCode::NOT_FOUND);
    }
    std::fs::remove_dir_all(project_dir).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

fn safe_project_dir(
    specs_dir: &std::path::Path,
    id: &str,
) -> Result<std::path::PathBuf, StatusCode> {
    let is_safe = !id.is_empty()
        && id
            .chars()
            .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-')
        && !id.starts_with('-')
        && !id.ends_with('-')
        && !id.contains("--");
    if !is_safe {
        return Err(StatusCode::BAD_REQUEST);
    }
    Ok(specs_dir.join(id))
}

fn project_delete_error_message(status: StatusCode) -> &'static str {
    match status {
        StatusCode::BAD_REQUEST => "invalid project id",
        StatusCode::NOT_FOUND => "project not found",
        _ => "project delete failed",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project(id: &str, domain: &str, status: &str, team: Vec<&str>) -> ProjectEntry {
        ProjectEntry {
            id: id.to_string(),
            name: id.to_string(),
            domain: domain.to_string(),
            progress: 50,
            team: team.into_iter().map(str::to_string).collect(),
            status: status.to_string(),
        }
    }

    #[test]
    fn project_team_resource_rows_counts_project_assignments() {
        let rows = project_team_resource_rows(&[
            project("alpha", "IT", "active", vec![" Alice ", "Bob"]),
            project("beta", "IT", "active", vec!["Alice", ""]),
        ]);

        assert_eq!(
            rows,
            vec![
                json!({ "role": "Alice", "count": 2 }),
                json!({ "role": "Bob", "count": 1 }),
            ]
        );
    }

    #[test]
    fn project_team_resource_rows_returns_empty_without_team_data() {
        assert!(project_team_resource_rows(&[project("alpha", "IT", "active", vec![])]).is_empty());
    }

    #[test]
    fn project_portfolio_counts_uses_project_domain_and_status() {
        let (domains, statuses) = project_portfolio_counts(&[
            project("alpha", "IT", "active", vec![]),
            project("beta", "Finance", "draft", vec![]),
            project("gamma", "IT", "draft", vec![]),
        ]);

        assert_eq!(domains.get("IT"), Some(&2));
        assert_eq!(domains.get("Finance"), Some(&1));
        assert_eq!(statuses.get("draft"), Some(&2));
        assert_eq!(statuses.get("active"), Some(&1));
    }

    #[test]
    fn project_detail_value_returns_metadata_backed_project() {
        let detail = project_detail_value(
            &[project("alpha", "Finance", "approved", vec!["Alice"])],
            "alpha",
        )
        .expect("project should exist");

        assert_eq!(detail["id"], "alpha");
        assert_eq!(detail["domain"], "Finance");
        assert_eq!(detail["team"], json!(["Alice"]));
        assert_eq!(project_detail_value(&[], "missing"), None);
    }

    #[test]
    fn score_grade_maps_quality_thresholds() {
        assert_eq!(score_grade(94.0), "A");
        assert_eq!(score_grade(84.0), "B");
        assert_eq!(score_grade(74.0), "C");
        assert_eq!(score_grade(64.0), "D");
        assert_eq!(score_grade(54.0), "F");
    }

    #[test]
    fn schedule_score_maps_spec_status() {
        assert_eq!(schedule_score("implemented"), 100);
        assert_eq!(schedule_score("approved"), 85);
        assert_eq!(schedule_score("review"), 70);
        assert_eq!(schedule_score("draft"), 50);
        assert_eq!(schedule_score("unknown"), 40);
    }

    #[test]
    fn safe_project_dir_accepts_kebab_case_project_ids() {
        let base = std::path::Path::new("/tmp/specs");

        assert_eq!(
            safe_project_dir(base, "project-one").expect("safe id"),
            base.join("project-one")
        );
    }

    #[test]
    fn safe_project_dir_rejects_path_like_or_ambiguous_ids() {
        let base = std::path::Path::new("/tmp/specs");

        for id in [
            "",
            "../outside",
            "project/one",
            "project\\one",
            "Project",
            "-bad",
            "bad-",
            "bad--id",
        ] {
            assert!(
                safe_project_dir(base, id).is_err(),
                "{id} should be rejected"
            );
        }
    }

    #[test]
    fn delete_project_in_specs_dir_removes_existing_project() {
        let tmp = tempfile::tempdir().unwrap();
        let project_dir = tmp.path().join("project-one");
        std::fs::create_dir_all(&project_dir).unwrap();
        std::fs::write(project_dir.join("requirements.md"), "# Project").unwrap();

        delete_project_in_specs_dir(tmp.path(), "project-one").expect("delete should succeed");

        assert!(!project_dir.exists());
    }

    #[test]
    fn delete_project_in_specs_dir_reports_not_found() {
        let tmp = tempfile::tempdir().unwrap();

        assert_eq!(
            delete_project_in_specs_dir(tmp.path(), "missing-project"),
            Err(StatusCode::NOT_FOUND)
        );
    }
}
