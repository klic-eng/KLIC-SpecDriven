//! Dashboard-spec extension API handlers.
//!
//! These endpoints back the v2 dashboard surfaces described in
//! `img/GIDO-dashboard.md`. They intentionally derive from existing spec data
//! so the UI has stable JSON contracts while deeper domain services evolve.

use axum::{extract::Path, http::StatusCode, response::Json};
use chrono::{NaiveDate, Utc};
use serde_json::{json, Value};

use super::super::helpers::load_specs;
use super::super::types::{RequirementCounts, SpecSummary};
use super::projects::{compute_projects, ProjectEntry};
use super::system::collect_system_resources;

pub async fn alerts_handler() -> Json<Value> {
    let specs = load_specs();
    Json(json!({ "alerts": build_alerts(&specs, Utc::now().date_naive()) }))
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
    let specs = load_specs();
    Json(json!({ "events": build_workflow_events(&specs) }))
}

pub async fn workflow_recommendations_handler() -> Json<Value> {
    let specs = load_specs();
    Json(json!({ "recommendations": build_workflow_recommendations(&specs) }))
}

pub async fn workflow_templates_handler() -> Json<Value> {
    let specs = load_specs();
    Json(json!({ "templates": build_workflow_templates(&specs) }))
}

pub async fn web_analysis_status_handler() -> Json<Value> {
    let specs = load_specs();
    Json(build_web_analysis_status(&specs))
}

pub async fn web_analysis_run_handler(Json(body): Json<Value>) -> (StatusCode, Json<Value>) {
    let specs = load_specs();
    let requested = body
        .get("spec_id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|spec_id| !spec_id.is_empty());
    match select_web_analysis_spec(&specs, requested) {
        Ok(spec) => (
            StatusCode::OK,
            Json(json!({
                "ok": true,
                "analysis_id": format!("web-analysis-{}-{}", spec.id, spec.requirements.total),
                "status": "completed"
            })),
        ),
        Err(status) => (
            status,
            Json(json!({
                "ok": false,
                "analysis_id": "",
                "status": web_analysis_run_error_status(status),
                "error": web_analysis_run_error_message(status)
            })),
        ),
    }
}

pub async fn web_analysis_screens_handler() -> Json<Value> {
    let specs = load_specs();
    Json(json!({ "screens": build_web_analysis_screens(&specs) }))
}

pub async fn web_analysis_wcg_handler() -> Json<Value> {
    let specs = load_specs();
    Json(build_web_analysis_wcg(&specs))
}

pub async fn web_analysis_ia_handler() -> Json<Value> {
    let specs = load_specs();
    Json(build_web_analysis_ia(&specs))
}

pub async fn web_analysis_design_system_handler() -> Json<Value> {
    let specs = load_specs();
    Json(build_web_analysis_design_system(&specs))
}

pub async fn web_analysis_usability_handler() -> Json<Value> {
    let specs = load_specs();
    Json(build_web_analysis_usability(&specs))
}

pub async fn web_analysis_responsive_handler() -> Json<Value> {
    let specs = load_specs();
    Json(build_web_analysis_responsive(&specs))
}

pub async fn web_analysis_issues_handler() -> Json<Value> {
    let specs = load_specs();
    Json(json!({ "issues": build_web_analysis_issues(&specs) }))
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

fn build_alerts(specs: &[SpecSummary], today: NaiveDate) -> Vec<Value> {
    let mut alerts = Vec::new();
    for spec in specs {
        let age_minutes = age_minutes_since(&spec.updated_at, today);
        if spec.requirements.total == 0 {
            alerts.push(json!({
                "id": format!("alert-{}-requirements", spec.id),
                "level": "critical",
                "title": "요구사항 없음",
                "message": format!("{} 스펙에 요구사항 항목이 없습니다", spec.title),
                "age_minutes": age_minutes
            }));
        }

        if spec.quality_score < 70.0 {
            let level = if spec.quality_score < 50.0 {
                "critical"
            } else {
                "warning"
            };
            alerts.push(json!({
                "id": format!("alert-{}-quality", spec.id),
                "level": level,
                "title": "품질 게이트 점검 필요",
                "message": format!("{} TRUST+ 점수 {:.0}점", spec.title, spec.quality_score),
                "age_minutes": age_minutes
            }));
        }

        let deferred = deferred_requirements(&spec.requirements);
        if deferred > 0 && spec.status != "implemented" {
            alerts.push(json!({
                "id": format!("alert-{}-gap", spec.id),
                "level": "warning",
                "title": "갭 분석 필요",
                "message": format!("{} Core/Product/RFP 요구사항 {}개 확인 필요", spec.title, deferred),
                "age_minutes": age_minutes
            }));
        }
    }

    if alerts.is_empty() {
        alerts.push(json!({
            "id": "alert-specs-stable",
            "level": "success",
            "title": "스펙 상태 안정",
            "message": format!("{}개 스펙 기준 주요 경고 없음", specs.len()),
            "age_minutes": 0
        }));
    }

    alerts.truncate(5);
    alerts
}

fn age_minutes_since(updated_at: &str, today: NaiveDate) -> u32 {
    NaiveDate::parse_from_str(updated_at, "%Y-%m-%d")
        .ok()
        .map(|date| {
            let days = today.signed_duration_since(date).num_days().max(0) as u64;
            days.saturating_mul(1440).min(u32::MAX as u64) as u32
        })
        .unwrap_or(0)
}

fn build_workflow_events(specs: &[SpecSummary]) -> Vec<Value> {
    specs
        .iter()
        .take(6)
        .map(|spec| {
            json!({
                "time": spec.updated_at,
                "title": format!("{} {}", spec.title, workflow_status_label(&spec.status)),
                "tag": workflow_status_label(&spec.status),
                "status": workflow_event_status(spec)
            })
        })
        .collect()
}

fn workflow_status_label(status: &str) -> &'static str {
    match status {
        "implemented" => "구현 완료",
        "approved" => "승인",
        "review" => "검토",
        "draft" => "초안",
        _ => "상태 갱신",
    }
}

fn workflow_event_status(spec: &SpecSummary) -> &'static str {
    if spec.requirements.total == 0 || spec.quality_score < 50.0 {
        "danger"
    } else if spec.status == "implemented" || spec.quality_score >= 80.0 {
        "success"
    } else if spec.status == "review" || spec.quality_score < 80.0 {
        "warning"
    } else {
        "info"
    }
}

fn build_workflow_recommendations(specs: &[SpecSummary]) -> Vec<Value> {
    let mut recommendations = Vec::<(String, &'static str)>::new();
    if specs.is_empty() {
        recommendations.push((
            "첫 스펙을 생성해 워크플로우를 시작하세요".to_string(),
            "create",
        ));
    } else {
        if let Some(spec) = specs.iter().min_by(|a, b| {
            a.quality_score
                .partial_cmp(&b.quality_score)
                .unwrap_or(std::cmp::Ordering::Equal)
        }) {
            if spec.quality_score < 70.0 {
                recommendations.push((
                    format!("{} 품질 점수를 먼저 개선하세요", spec.title),
                    "details",
                ));
            }
        }

        let deferred: u32 = specs
            .iter()
            .map(|spec| deferred_requirements(&spec.requirements))
            .sum();
        if deferred > 0 {
            recommendations.push((
                format!("Core/Product/RFP 요구사항 {}개를 갭 분석하세요", deferred),
                "start",
            ));
        }

        let draft_count = specs.iter().filter(|spec| spec.status == "draft").count();
        if draft_count > 0 {
            recommendations.push((
                format!("초안 스펙 {}개를 검토 단계로 넘기세요", draft_count),
                "start",
            ));
        }
    }

    if recommendations.is_empty() {
        recommendations.push((
            "구현 완료 스펙의 릴리즈 증거를 정리하세요".to_string(),
            "details",
        ));
    }

    recommendations
        .into_iter()
        .take(3)
        .enumerate()
        .map(|(index, (title, action))| {
            json!({
                "rank": index + 1,
                "title": title,
                "action": action
            })
        })
        .collect()
}

fn build_workflow_templates(specs: &[SpecSummary]) -> Vec<Value> {
    let mvp = specs.iter().filter(|spec| spec.tier == "mvp").count();
    let security = specs.iter().filter(|spec| is_security_spec(spec)).count();
    let legacy = specs.iter().filter(|spec| is_legacy_spec(spec)).count();
    vec![
        json!({"id": "standard-9", "name": "표준 9단계 워크플로우", "usage_count": specs.len()}),
        json!({"id": "mvp", "name": "MVP 개발 워크플로우", "usage_count": mvp}),
        json!({"id": "security", "name": "보안 강화 워크플로우", "usage_count": security}),
        json!({"id": "legacy", "name": "레거시 마이그레이션 워크플로우", "usage_count": legacy}),
    ]
}

fn build_web_analysis_status(specs: &[SpecSummary]) -> Value {
    let avg_quality = average_quality(specs);
    let has_specs = !specs.is_empty();
    let issues = build_web_analysis_issues(specs);
    let stage = if !has_specs {
        "spec-selection"
    } else if avg_quality < 70.0 {
        "wcag"
    } else if issues.is_empty() {
        "report"
    } else {
        "design"
    };

    json!({
        "selected_spec": specs.first().map(|spec| spec.id.clone()).unwrap_or_else(|| "no-specs".to_string()),
        "version": env!("CARGO_PKG_VERSION"),
        "stage": stage,
        "steps": [
            {"id": "spec", "label": "스펙 선택", "status": if has_specs { "complete" } else { "running" }},
            {"id": "mapping", "label": "요구사항 매핑", "status": if has_specs { "complete" } else { "pending" }},
            {"id": "screens", "label": "화면 구조 분석", "status": if has_specs { "complete" } else { "pending" }},
            {"id": "wcag", "label": "WCAG 검사", "status": if avg_quality >= 70.0 { "complete" } else if has_specs { "running" } else { "pending" }},
            {"id": "design", "label": "디자인 평가", "status": if avg_quality >= 80.0 { "complete" } else if has_specs { "running" } else { "pending" }},
            {"id": "report", "label": "리포트 생성", "status": if has_specs && issues.is_empty() { "complete" } else { "pending" }}
        ]
    })
}

fn select_web_analysis_spec<'a>(
    specs: &'a [SpecSummary],
    requested: Option<&str>,
) -> Result<&'a SpecSummary, StatusCode> {
    if specs.is_empty() {
        return Err(StatusCode::NOT_FOUND);
    }

    match requested {
        Some(spec_id) => specs
            .iter()
            .find(|spec| spec.id == spec_id)
            .ok_or(StatusCode::NOT_FOUND),
        None => specs.first().ok_or(StatusCode::NOT_FOUND),
    }
}

fn web_analysis_run_error_status(status: StatusCode) -> &'static str {
    match status {
        StatusCode::NOT_FOUND => "not_found",
        _ => "failed",
    }
}

fn web_analysis_run_error_message(status: StatusCode) -> &'static str {
    match status {
        StatusCode::NOT_FOUND => "spec not found",
        _ => "web analysis failed",
    }
}

fn build_web_analysis_screens(specs: &[SpecSummary]) -> Vec<Value> {
    specs
        .iter()
        .take(8)
        .enumerate()
        .map(|(index, spec)| {
            json!({
                "id": format!("SCR-{:03}", index + 1),
                "name": spec.title,
                "type": web_analysis_screen_type(spec),
                "priority": spec.priority,
                "wcag_score": bounded_score(spec.quality_score),
                "status": web_analysis_status_for_score(spec.quality_score, spec.requirements.total)
            })
        })
        .collect()
}

fn build_web_analysis_wcg(specs: &[SpecSummary]) -> Value {
    let levels = [
        ("A", wcag_level_summary(specs, 70.0, 50.0)),
        ("AA", wcag_level_summary(specs, 80.0, 65.0)),
        ("AAA", wcag_level_summary(specs, 90.0, 75.0)),
    ];
    let total: u32 = levels
        .iter()
        .map(|(_, (passed, partial, failed))| passed + partial + failed)
        .sum();
    let passed: u32 = levels.iter().map(|(_, (passed, _, _))| passed).sum();
    let partial: u32 = levels.iter().map(|(_, (_, partial, _))| partial).sum();
    let failed: u32 = levels.iter().map(|(_, (_, _, failed))| failed).sum();
    let mut level_map = serde_json::Map::new();
    for (level, (passed, partial, failed)) in levels {
        level_map.insert(
            level.to_string(),
            json!({"passed": passed, "partial": partial, "failed": failed}),
        );
    }

    json!({
        "total": total,
        "passed": passed,
        "partial": partial,
        "failed": failed,
        "levels": level_map
    })
}

fn wcag_level_summary(
    specs: &[SpecSummary],
    pass_threshold: f64,
    partial_threshold: f64,
) -> (u32, u32, u32) {
    let mut passed = 0;
    let mut partial = 0;
    let mut failed = 0;
    for spec in specs {
        if spec.requirements.total == 0 || spec.quality_score < partial_threshold {
            failed += 1;
        } else if spec.quality_score >= pass_threshold {
            passed += 1;
        } else {
            partial += 1;
        }
    }
    (passed, partial, failed)
}

fn build_web_analysis_ia(specs: &[SpecSummary]) -> Value {
    let mut groups = std::collections::BTreeMap::<String, Vec<&SpecSummary>>::new();
    for spec in specs {
        groups.entry(spec_domain(spec)).or_default().push(spec);
    }
    let children = groups
        .into_iter()
        .map(|(name, specs)| {
            json!({
                "name": name,
                "children": specs
                    .into_iter()
                    .map(|spec| json!({"name": spec.title}))
                    .collect::<Vec<_>>()
            })
        })
        .collect::<Vec<_>>();

    json!({
        "tree": {
            "name": "GIDO Specs",
            "children": children
        },
        "depth": if specs.is_empty() { 1 } else { 3 },
        "page_count": specs.len()
    })
}

fn build_web_analysis_design_system(specs: &[SpecSummary]) -> Value {
    let quality = average_quality(specs);
    let metadata_score = percent_score(specs, |spec| {
        !spec.tags.is_empty() && !spec.priority.is_empty() && !spec.status.is_empty()
    });
    let requirement_score = percent_score(specs, |spec| spec.requirements.total > 0);
    let status_score = percent_score(specs, |spec| {
        matches!(spec.status.as_str(), "implemented" | "approved" | "review")
    });
    let consistency = average_values(&[quality, metadata_score, requirement_score, status_score]);

    JsonValueBuilder::design_system(
        consistency,
        vec![
            ("품질 일관성", quality),
            ("메타데이터 완성도", metadata_score),
            ("요구사항 구조", requirement_score),
            ("워크플로우 상태", status_score),
        ],
    )
}

fn build_web_analysis_usability(specs: &[SpecSummary]) -> Value {
    let avg_quality = average_quality(specs);
    let metadata_score = percent_score(specs, |spec| !spec.tags.is_empty());
    let requirement_score = percent_score(specs, |spec| spec.requirements.total > 0);
    let deferred_total: u32 = specs
        .iter()
        .map(|spec| deferred_requirements(&spec.requirements))
        .sum();
    let cognitive_load = if specs.is_empty() {
        0.0
    } else {
        (100.0 - (deferred_total as f64 / specs.len() as f64) * 8.0).max(0.0)
    };

    json!({
        "scores": {
            "visibility": bounded_score(avg_quality),
            "consistency": bounded_score(metadata_score),
            "control": bounded_score(requirement_score),
            "error_prevention": bounded_score(average_values(&[avg_quality, requirement_score])),
            "cognitive_load": bounded_score(cognitive_load),
            "flexibility": bounded_score(percent_score(specs, |spec| spec.tier == "mvp" || spec.tier == "core")),
            "aesthetic": bounded_score(average_values(&[avg_quality, metadata_score])),
            "help": bounded_score(percent_score(specs, |spec| !spec.title.trim().is_empty()))
        }
    })
}

fn build_web_analysis_responsive(specs: &[SpecSummary]) -> Value {
    let avg_quality = average_quality(specs);
    json!({
        "desktop": {"width": 1440, "status": if avg_quality >= 60.0 { "pass" } else { "warning" }},
        "tablet": {"width": 768, "status": if avg_quality >= 70.0 { "pass" } else { "warning" }},
        "mobile": {"width": 390, "status": if avg_quality >= 85.0 { "pass" } else { "warning" }}
    })
}

fn build_web_analysis_issues(specs: &[SpecSummary]) -> Vec<Value> {
    let missing_requirements = specs
        .iter()
        .filter(|spec| spec.requirements.total == 0)
        .count();
    let low_quality = specs
        .iter()
        .filter(|spec| spec.quality_score < 70.0)
        .count();
    let untagged = specs.iter().filter(|spec| spec.tags.is_empty()).count();
    let mut issues = Vec::new();
    if missing_requirements > 0 {
        issues.push(json!({
            "id": "WA-REQ-001",
            "severity": "critical",
            "title": "요구사항 없는 화면 후보",
            "count": missing_requirements
        }));
    }
    if low_quality > 0 {
        issues.push(json!({
            "id": "WA-WCAG-001",
            "severity": if specs.iter().any(|spec| spec.quality_score < 50.0) { "critical" } else { "warning" },
            "title": "WCAG 점수 낮음",
            "count": low_quality
        }));
    }
    if untagged > 0 {
        issues.push(json!({
            "id": "WA-IA-001",
            "severity": "info",
            "title": "화면 분류 태그 없음",
            "count": untagged
        }));
    }
    issues
}

struct JsonValueBuilder;

impl JsonValueBuilder {
    fn design_system(consistency: f64, checks: Vec<(&'static str, f64)>) -> Value {
        json!({
            "consistency_score": bounded_score(consistency),
            "checks": checks
                .into_iter()
                .map(|(name, score)| {
                    let score = bounded_score(score);
                    json!({
                        "name": name,
                        "score": score,
                        "status": if score >= 80.0 { "pass" } else if score >= 60.0 { "warning" } else { "fail" }
                    })
                })
                .collect::<Vec<_>>()
        })
    }
}

fn average_quality(specs: &[SpecSummary]) -> f64 {
    if specs.is_empty() {
        0.0
    } else {
        specs.iter().map(|spec| spec.quality_score).sum::<f64>() / specs.len() as f64
    }
}

fn average_values(values: &[f64]) -> f64 {
    if values.is_empty() {
        0.0
    } else {
        values.iter().sum::<f64>() / values.len() as f64
    }
}

fn percent_score<F>(specs: &[SpecSummary], predicate: F) -> f64
where
    F: Fn(&SpecSummary) -> bool,
{
    if specs.is_empty() {
        0.0
    } else {
        let matched = specs.iter().filter(|spec| predicate(spec)).count();
        matched as f64 * 100.0 / specs.len() as f64
    }
}

fn bounded_score(score: f64) -> f64 {
    if score.is_finite() {
        score.clamp(0.0, 100.0).round()
    } else {
        0.0
    }
}

fn web_analysis_status_for_score(score: f64, requirement_count: u32) -> &'static str {
    if requirement_count == 0 || score < 50.0 {
        "fail"
    } else if score >= 80.0 {
        "pass"
    } else {
        "warning"
    }
}

fn web_analysis_screen_type(spec: &SpecSummary) -> &'static str {
    let tag_text = spec.tags.join(" ").to_lowercase();
    if tag_text.contains("modal") || tag_text.contains("dialog") {
        "Modal"
    } else if tag_text.contains("panel") || tag_text.contains("widget") {
        "Panel"
    } else if spec.requirements.total > 5 {
        "Flow"
    } else {
        "Page"
    }
}

fn spec_domain(spec: &SpecSummary) -> String {
    spec.tags
        .first()
        .filter(|tag| !tag.trim().is_empty())
        .cloned()
        .unwrap_or_else(|| spec.tier.clone())
}

fn deferred_requirements(requirements: &RequirementCounts) -> u32 {
    requirements.core + requirements.product + requirements.rfp
}

fn is_security_spec(spec: &SpecSummary) -> bool {
    let haystack = format!("{} {} {}", spec.id, spec.title, spec.tags.join(" ")).to_lowercase();
    haystack.contains("security")
        || haystack.contains("보안")
        || haystack.contains("-sec")
        || haystack.contains("sec-")
}

fn is_legacy_spec(spec: &SpecSummary) -> bool {
    let haystack = format!("{} {} {}", spec.id, spec.title, spec.tags.join(" ")).to_lowercase();
    haystack.contains("legacy")
        || haystack.contains("migration")
        || haystack.contains("마이그레이션")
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
    let project_dir = existing_project_dir(specs_dir, id)?;
    std::fs::remove_dir_all(project_dir).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

fn existing_project_dir(
    specs_dir: &std::path::Path,
    id: &str,
) -> Result<std::path::PathBuf, StatusCode> {
    if !path_exists_no_follow(specs_dir) {
        return Err(StatusCode::NOT_FOUND);
    }
    if !is_real_dir(specs_dir) {
        return Err(StatusCode::BAD_REQUEST);
    }

    let project_dir = safe_project_dir(specs_dir, id)?;
    if !path_exists_no_follow(&project_dir) {
        return Err(StatusCode::NOT_FOUND);
    }
    if !is_real_dir(&project_dir) {
        return Err(StatusCode::BAD_REQUEST);
    }

    Ok(project_dir)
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

fn path_exists_no_follow(path: &std::path::Path) -> bool {
    std::fs::symlink_metadata(path).is_ok()
}

fn is_real_dir(path: &std::path::Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_dir())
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

    fn spec(
        id: &str,
        title: &str,
        tier: &str,
        status: &str,
        updated_at: &str,
        requirements: RequirementCounts,
        quality_score: f64,
        tags: Vec<&str>,
    ) -> SpecSummary {
        SpecSummary {
            id: id.to_string(),
            title: title.to_string(),
            title_en: None,
            tier: tier.to_string(),
            status: status.to_string(),
            priority: "medium".to_string(),
            created_at: updated_at.to_string(),
            updated_at: updated_at.to_string(),
            tags: tags.into_iter().map(str::to_string).collect(),
            requirements,
            quality_score,
        }
    }

    fn reqs(total: u32, mvp: u32, core: u32, product: u32, rfp: u32) -> RequirementCounts {
        RequirementCounts {
            total,
            mvp,
            core,
            product,
            rfp,
        }
    }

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
    fn build_alerts_reports_real_spec_risks() {
        let today = NaiveDate::from_ymd_opt(2026, 6, 11).unwrap();
        let alerts = build_alerts(
            &[
                spec(
                    "empty",
                    "Empty Spec",
                    "mvp",
                    "draft",
                    "2026-06-10",
                    reqs(0, 0, 0, 0, 0),
                    92.0,
                    vec![],
                ),
                spec(
                    "quality",
                    "Quality Spec",
                    "core",
                    "review",
                    "2026-06-09",
                    reqs(3, 0, 2, 1, 0),
                    48.0,
                    vec![],
                ),
            ],
            today,
        );

        assert!(alerts
            .iter()
            .any(|alert| alert["id"] == "alert-empty-requirements"));
        assert!(alerts
            .iter()
            .any(|alert| alert["id"] == "alert-quality-quality" && alert["level"] == "critical"));
        assert!(alerts
            .iter()
            .any(|alert| alert["id"] == "alert-quality-gap"));
        assert_eq!(alerts[0]["age_minutes"], 1440);
    }

    #[test]
    fn build_alerts_returns_success_when_specs_have_no_major_risks() {
        let today = NaiveDate::from_ymd_opt(2026, 6, 11).unwrap();
        let alerts = build_alerts(
            &[spec(
                "stable",
                "Stable Spec",
                "mvp",
                "implemented",
                "2026-06-11",
                reqs(1, 1, 0, 0, 0),
                91.0,
                vec![],
            )],
            today,
        );

        assert_eq!(alerts.len(), 1);
        assert_eq!(alerts[0]["level"], "success");
        assert_eq!(alerts[0]["id"], "alert-specs-stable");
    }

    #[test]
    fn build_workflow_events_uses_spec_status_and_quality() {
        let events = build_workflow_events(&[
            spec(
                "done",
                "Done Spec",
                "mvp",
                "implemented",
                "2026-06-11",
                reqs(1, 1, 0, 0, 0),
                91.0,
                vec![],
            ),
            spec(
                "risk",
                "Risk Spec",
                "core",
                "draft",
                "2026-06-10",
                reqs(0, 0, 0, 0, 0),
                30.0,
                vec![],
            ),
        ]);

        assert_eq!(events[0]["status"], "success");
        assert_eq!(events[0]["tag"], "구현 완료");
        assert_eq!(events[1]["status"], "danger");
    }

    #[test]
    fn build_workflow_recommendations_prioritizes_low_quality_and_gaps() {
        let recommendations = build_workflow_recommendations(&[spec(
            "risk",
            "Risk Spec",
            "core",
            "draft",
            "2026-06-10",
            reqs(3, 0, 2, 1, 0),
            48.0,
            vec![],
        )]);

        assert_eq!(recommendations[0]["rank"], 1);
        assert!(recommendations[0]["title"]
            .as_str()
            .unwrap()
            .contains("Risk Spec"));
        assert_eq!(recommendations[1]["action"], "start");
        assert_eq!(recommendations[2]["action"], "start");
    }

    #[test]
    fn build_workflow_templates_counts_matching_specs() {
        let templates = build_workflow_templates(&[
            spec(
                "auth",
                "Auth",
                "mvp",
                "implemented",
                "2026-06-11",
                reqs(1, 1, 0, 0, 0),
                91.0,
                vec![],
            ),
            spec(
                "g-snr-sec-001",
                "Security Baseline",
                "core",
                "review",
                "2026-06-11",
                reqs(1, 0, 1, 0, 0),
                80.0,
                vec!["security"],
            ),
            spec(
                "legacy-api",
                "Legacy API",
                "product",
                "draft",
                "2026-06-11",
                reqs(1, 0, 0, 1, 0),
                75.0,
                vec!["migration"],
            ),
        ]);

        assert_eq!(templates[0]["usage_count"], 3);
        assert_eq!(templates[1]["usage_count"], 1);
        assert_eq!(templates[2]["usage_count"], 1);
        assert_eq!(templates[3]["usage_count"], 1);
    }

    #[test]
    fn build_web_analysis_wcg_returns_structured_level_summaries() {
        let wcag = build_web_analysis_wcg(&[
            spec(
                "pass",
                "Pass Spec",
                "mvp",
                "implemented",
                "2026-06-11",
                reqs(1, 1, 0, 0, 0),
                92.0,
                vec![],
            ),
            spec(
                "partial",
                "Partial Spec",
                "core",
                "review",
                "2026-06-11",
                reqs(1, 0, 1, 0, 0),
                78.0,
                vec![],
            ),
            spec(
                "fail",
                "Fail Spec",
                "product",
                "draft",
                "2026-06-11",
                reqs(0, 0, 0, 0, 0),
                40.0,
                vec![],
            ),
        ]);

        assert_eq!(wcag["total"], 9);
        assert_eq!(wcag["levels"]["AA"]["passed"], 1);
        assert_eq!(wcag["levels"]["AA"]["partial"], 1);
        assert_eq!(wcag["levels"]["AA"]["failed"], 1);
    }

    #[test]
    fn build_web_analysis_issues_reflects_spec_data() {
        let issues = build_web_analysis_issues(&[
            spec(
                "empty",
                "Empty Spec",
                "mvp",
                "draft",
                "2026-06-11",
                reqs(0, 0, 0, 0, 0),
                45.0,
                vec![],
            ),
            spec(
                "untagged",
                "Untagged Spec",
                "core",
                "review",
                "2026-06-11",
                reqs(1, 0, 1, 0, 0),
                72.0,
                vec![],
            ),
        ]);

        assert_eq!(issues[0]["id"], "WA-REQ-001");
        assert_eq!(issues[0]["severity"], "critical");
        assert_eq!(issues[1]["id"], "WA-WCAG-001");
        assert_eq!(issues[1]["severity"], "critical");
        assert_eq!(issues[2]["id"], "WA-IA-001");
        assert_eq!(issues[2]["count"], 2);
    }

    #[test]
    fn build_web_analysis_status_tracks_empty_and_report_ready_states() {
        let empty = build_web_analysis_status(&[]);
        assert_eq!(empty["selected_spec"], "no-specs");
        assert_eq!(empty["stage"], "spec-selection");
        assert_eq!(empty["steps"][0]["status"], "running");

        let ready = build_web_analysis_status(&[spec(
            "ready",
            "Ready Spec",
            "mvp",
            "implemented",
            "2026-06-11",
            reqs(1, 1, 0, 0, 0),
            91.0,
            vec!["dashboard"],
        )]);
        assert_eq!(ready["selected_spec"], "ready");
        assert_eq!(ready["stage"], "report");
        assert_eq!(ready["steps"][5]["status"], "complete");
    }

    #[test]
    fn select_web_analysis_spec_uses_requested_spec_id() {
        let specs = vec![
            spec(
                "first",
                "First Spec",
                "mvp",
                "implemented",
                "2026-06-11",
                reqs(1, 1, 0, 0, 0),
                91.0,
                vec!["dashboard"],
            ),
            spec(
                "second",
                "Second Spec",
                "core",
                "review",
                "2026-06-11",
                reqs(2, 1, 1, 0, 0),
                82.0,
                vec!["panel"],
            ),
        ];

        assert_eq!(
            select_web_analysis_spec(&specs, Some("second"))
                .expect("requested spec should resolve")
                .id,
            "second"
        );
        assert_eq!(
            select_web_analysis_spec(&specs, None)
                .expect("default spec should resolve")
                .id,
            "first"
        );
    }

    #[test]
    fn select_web_analysis_spec_rejects_missing_specs() {
        assert_eq!(
            select_web_analysis_spec(&[], Some("missing")).err(),
            Some(StatusCode::NOT_FOUND)
        );
        assert_eq!(
            select_web_analysis_spec(
                &[spec(
                    "first",
                    "First Spec",
                    "mvp",
                    "implemented",
                    "2026-06-11",
                    reqs(1, 1, 0, 0, 0),
                    91.0,
                    vec!["dashboard"],
                )],
                Some("missing"),
            )
            .err(),
            Some(StatusCode::NOT_FOUND)
        );
    }

    #[test]
    fn web_analysis_run_error_metadata_maps_status_code() {
        assert_eq!(
            web_analysis_run_error_status(StatusCode::NOT_FOUND),
            "not_found"
        );
        assert_eq!(
            web_analysis_run_error_message(StatusCode::NOT_FOUND),
            "spec not found"
        );
        assert_eq!(
            web_analysis_run_error_status(StatusCode::INTERNAL_SERVER_ERROR),
            "failed"
        );
        assert_eq!(
            web_analysis_run_error_message(StatusCode::INTERNAL_SERVER_ERROR),
            "web analysis failed"
        );
    }

    #[test]
    fn build_web_analysis_screens_derives_type_and_status() {
        let screens = build_web_analysis_screens(&[
            spec(
                "dialog",
                "Dialog Spec",
                "mvp",
                "review",
                "2026-06-11",
                reqs(2, 1, 1, 0, 0),
                82.0,
                vec!["modal"],
            ),
            spec(
                "risk",
                "Risk Spec",
                "core",
                "draft",
                "2026-06-11",
                reqs(0, 0, 0, 0, 0),
                42.0,
                vec![],
            ),
        ]);

        assert_eq!(screens[0]["type"], "Modal");
        assert_eq!(screens[0]["status"], "pass");
        assert_eq!(screens[1]["status"], "fail");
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

    #[cfg(unix)]
    #[test]
    fn delete_project_in_specs_dir_rejects_symlinked_project_dir() {
        let tmp = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        let link = tmp.path().join("project-one");
        std::os::unix::fs::symlink(outside.path(), &link).unwrap();

        assert_eq!(
            delete_project_in_specs_dir(tmp.path(), "project-one"),
            Err(StatusCode::BAD_REQUEST)
        );
        assert!(
            outside.path().exists(),
            "outside directory must remain untouched"
        );
    }
}
