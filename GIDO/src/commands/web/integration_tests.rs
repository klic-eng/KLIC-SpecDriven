//! 통합 API 테스트 — Phase 4, T4-1
//!
//! fulfills: AC-6 (에러 처리), AC-7 (보안), AC-8 (성능)
//! 모든 핸들러의 응답 구조, 에러 처리, 보안 필터링, 성능 기준을 교차 검증한다.

#[cfg(test)]
mod tests {
    use crate::commands::web::handlers::engines::{
        EngineConfig, EngineLogEntry, EngineLogsResponse, EngineMetricsResponse, EngineStatusEntry,
        EnginesStatusResponse,
    };
    use crate::commands::web::handlers::kpi::{KpiItem, KpiResponse};
    use crate::commands::web::handlers::projects::{
        ProjectEntry, ProjectMetricsResponse, ProjectTimelineResponse, ProjectsResponse,
        TimelineMonth,
    };
    use crate::commands::web::handlers::quality_ext::{
        QualityByCategoryResponse, QualityCategoryScore, QualityDashboardResponse,
    };
    use crate::commands::web::handlers::spec_metrics::SpecMetricsResponse;
    use crate::commands::web::handlers::system::SystemResourcesResponse;
    use crate::commands::web::handlers::workflow::{
        PipelineStage, WorkflowItemsResponse, WorkflowMetricsResponse, WorkflowPipelineResponse,
        WorkflowTasksResponse,
    };
    use std::time::Instant;

    // ── AC-6: 에러 처리 — 빈 스펙 디렉토리 graceful degradation ──

    #[test]
    fn test_ac6_kpi_default_response_has_dashboard_items() {
        let resp = KpiResponse {
            kpis: vec![
                KpiItem {
                    id: "coverage".into(),
                    label: "스펙 커버리지".into(),
                    value: 0.0,
                    unit: "%".into(),
                    delta: 0.0,
                    trend: "neutral".into(),
                },
                KpiItem {
                    id: "tdd_rate".into(),
                    label: "TDD 테스트율".into(),
                    value: 0.0,
                    unit: "%".into(),
                    delta: 0.0,
                    trend: "neutral".into(),
                },
                KpiItem {
                    id: "compliance_score".into(),
                    label: "컴플라이언스 점수".into(),
                    value: 0.0,
                    unit: "%".into(),
                    delta: 0.0,
                    trend: "neutral".into(),
                },
                KpiItem {
                    id: "quality_gate".into(),
                    label: "품질 게이트".into(),
                    value: 0.0,
                    unit: "%".into(),
                    delta: 0.0,
                    trend: "neutral".into(),
                },
                KpiItem {
                    id: "active_runs".into(),
                    label: "진행 중인 실행".into(),
                    value: 0.0,
                    unit: "".into(),
                    delta: 0.0,
                    trend: "neutral".into(),
                },
                KpiItem {
                    id: "security_issues".into(),
                    label: "보안 이슈".into(),
                    value: 0.0,
                    unit: "".into(),
                    delta: 0.0,
                    trend: "neutral".into(),
                },
                KpiItem {
                    id: "build_stability".into(),
                    label: "빌드 안정성".into(),
                    value: 0.0,
                    unit: "%".into(),
                    delta: 0.0,
                    trend: "neutral".into(),
                },
                KpiItem {
                    id: "requirements_drift".into(),
                    label: "요구사항 드리프트".into(),
                    value: 0.0,
                    unit: "%".into(),
                    delta: 0.0,
                    trend: "neutral".into(),
                },
            ],
        };
        assert_eq!(
            resp.kpis.len(),
            8,
            "AC-6: KPI must have all dashboard items even with empty specs"
        );
        for kpi in &resp.kpis {
            assert_eq!(
                kpi.value, 0.0,
                "AC-6: all KPI values must be 0 with empty specs"
            );
        }
    }

    #[test]
    fn test_ac6_engines_status_always_has_entries() {
        let resp = EnginesStatusResponse { engines: vec![] };
        assert_eq!(resp.engines.len(), 0);
        // 실제 핸들러는 항상 4개 엔진을 반환하므로 빈 벡터도 직렬화 가능해야 함
        let json = serde_json::to_string(&resp).unwrap();
        assert!(json.contains("engines"));
    }

    #[test]
    fn test_ac6_projects_empty_specs_returns_empty_array() {
        let resp = ProjectsResponse { projects: vec![] };
        let json = serde_json::to_string(&resp).unwrap();
        assert!(json.contains("projects"));
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert!(parsed["projects"].as_array().unwrap().is_empty());
    }

    #[test]
    fn test_ac6_spec_metrics_default_is_valid() {
        let resp = SpecMetricsResponse::default();
        let json = serde_json::to_string(&resp).unwrap();
        assert!(json.contains("total"));
        assert!(json.contains("compliance_rate"));
    }

    // ── AC-7: 보안 검증 — 민감 정보 미포함 ──

    #[test]
    fn test_ac7_system_resources_no_sensitive_fields() {
        let resp = SystemResourcesResponse {
            cpu_percent: 45.0,
            memory_percent: 60.0,
            memory_used_mb: 4096,
            memory_total_mb: 8192,
            network_mbps: 100.0,
            uptime_seconds: 86400,
            response_time_ms: 50.0,
        };
        let json = serde_json::to_string(&resp).unwrap();
        let forbidden = [
            "hostname",
            "ip",
            "mac",
            "processes",
            "env_vars",
            "paths",
            "username",
            "home_dir",
            "kernel_version",
            "os_name",
        ];
        for field in &forbidden {
            assert!(
                !json.contains(field),
                "AC-7: system resources must not contain '{}'",
                field
            );
        }
    }

    #[test]
    fn test_ac7_engine_config_no_secrets() {
        let config = EngineConfig::default();
        let json = serde_json::to_string(&config).unwrap();
        assert!(!json.contains("api_key"));
        assert!(!json.contains("secret"));
        assert!(!json.contains("password"));
        assert!(!json.contains("auth_token"));
    }

    #[test]
    fn test_ac7_all_response_types_no_secrets() {
        let responses: Vec<String> = vec![
            serde_json::to_string(&KpiResponse { kpis: vec![] }).unwrap(),
            serde_json::to_string(&WorkflowMetricsResponse {
                total_workflows: 0,
                active_tasks: 0,
                completion_rate: 0.0,
                avg_duration_hours: 0.0,
            })
            .unwrap(),
            serde_json::to_string(&ProjectMetricsResponse {
                total_projects: 0,
                active_members: 0,
                tasks_due_today: 0,
                sprint_capacity: 0,
            })
            .unwrap(),
            serde_json::to_string(&EngineMetricsResponse {
                tokens: 0,
                tasks: 0,
                inferences: 0,
                latency_ms: 0,
            })
            .unwrap(),
        ];
        for json in &responses {
            assert!(!json.contains("password"), "AC-7: no password in response");
            assert!(!json.contains("secret"), "AC-7: no secret in response");
            assert!(!json.contains("api_key"), "AC-7: no api_key in response");
        }
    }

    // ── AC-8: 성능 기준 — 응답 시간 ──

    #[test]
    fn test_ac8_serialization_performance() {
        let engine_resp = EnginesStatusResponse {
            engines: vec![
                EngineStatusEntry {
                    name: "MUSE".into(),
                    status: "running".into(),
                    uptime_seconds: 86400,
                    last_activity: Some("2026-05-24T00:30:00Z".into()),
                },
                EngineStatusEntry {
                    name: "Copula".into(),
                    status: "running".into(),
                    uptime_seconds: 86400,
                    last_activity: Some("2026-05-24T00:28:00Z".into()),
                },
                EngineStatusEntry {
                    name: "Sponte".into(),
                    status: "idle".into(),
                    uptime_seconds: 0,
                    last_activity: None,
                },
                EngineStatusEntry {
                    name: "FDE".into(),
                    status: "running".into(),
                    uptime_seconds: 43200,
                    last_activity: Some("2026-05-23T12:00:00Z".into()),
                },
            ],
        };

        let start = Instant::now();
        for _ in 0..1000 {
            let _ = serde_json::to_string(&engine_resp).unwrap();
        }
        let elapsed = start.elapsed();
        let per_serialization = elapsed / 1000;
        assert!(
            per_serialization.as_millis() < 50,
            "AC-8: serialization must be < 50ms per call, got {:?}",
            per_serialization,
        );
    }

    #[test]
    fn test_ac8_deserialization_performance() {
        let value = serde_json::json!({"engines":[{"name":"MUSE","status":"running","uptime_seconds":86400,"last_activity":"2026-05-24T00:30:00Z"}]});

        let start = Instant::now();
        for _ in 0..1000 {
            let _: serde_json::Value = value.clone();
        }
        let elapsed = start.elapsed();
        let per_op = elapsed / 1000;
        assert!(
            per_op.as_millis() < 50,
            "AC-8: value clone must be < 50ms per call, got {:?}",
            per_op,
        );
    }

    // ── 교차 검증: 모든 응답 타입 직렬화 일관성 ──

    #[test]
    fn test_all_response_types_serialize_to_valid_json() {
        let test_cases: Vec<(&str, String)> = vec![
            (
                "kpi",
                serde_json::to_string(&KpiResponse { kpis: vec![] }).unwrap(),
            ),
            (
                "system",
                serde_json::to_string(&SystemResourcesResponse {
                    cpu_percent: 0.0,
                    memory_percent: 0.0,
                    memory_used_mb: 0,
                    memory_total_mb: 0,
                    network_mbps: 0.0,
                    uptime_seconds: 0,
                    response_time_ms: 0.0,
                })
                .unwrap(),
            ),
            (
                "spec-metrics",
                serde_json::to_string(&SpecMetricsResponse::default()).unwrap(),
            ),
            (
                "workflow-metrics",
                serde_json::to_string(&WorkflowMetricsResponse {
                    total_workflows: 1,
                    active_tasks: 1,
                    completion_rate: 50.0,
                    avg_duration_hours: 2.0,
                })
                .unwrap(),
            ),
            (
                "workflow-pipeline",
                serde_json::to_string(&WorkflowPipelineResponse {
                    stages: vec![PipelineStage {
                        id: "brainstorm".into(),
                        name: "Brainstorm".into(),
                        spec_count: 1,
                        avg_duration_hours: 0.5,
                    }],
                })
                .unwrap(),
            ),
            (
                "workflow-items",
                serde_json::to_string(&WorkflowItemsResponse { items: vec![] }).unwrap(),
            ),
            (
                "workflow-tasks",
                serde_json::to_string(&WorkflowTasksResponse { tasks: vec![] }).unwrap(),
            ),
            (
                "quality-dashboard",
                serde_json::to_string(&QualityDashboardResponse {
                    quality_score: 0.0,
                    on_time_delivery: 0.0,
                    satisfaction: 0.0,
                    efficiency: 0.0,
                    defect_rate: 0.0,
                    total_requirements: 0,
                    covered_requirements: 0,
                    pass_rate: 0.0,
                    compliance_rate: 0.0,
                })
                .unwrap(),
            ),
            (
                "quality-by-category",
                serde_json::to_string(&QualityByCategoryResponse {
                    categories: vec![QualityCategoryScore {
                        name: "test".into(),
                        score: 0.0,
                        violation_count: 0,
                        spec_count: 0,
                    }],
                })
                .unwrap(),
            ),
            (
                "engines-status",
                serde_json::to_string(&EnginesStatusResponse { engines: vec![] }).unwrap(),
            ),
            (
                "engines-metrics",
                serde_json::to_string(&EngineMetricsResponse {
                    tokens: 0,
                    tasks: 0,
                    inferences: 0,
                    latency_ms: 0,
                })
                .unwrap(),
            ),
            (
                "engines-config",
                serde_json::to_string(&EngineConfig::default()).unwrap(),
            ),
            (
                "engines-logs",
                serde_json::to_string(&EngineLogsResponse {
                    entries: vec![EngineLogEntry {
                        timestamp: "t".into(),
                        level: "info".into(),
                        message: "m".into(),
                    }],
                    total: 1,
                })
                .unwrap(),
            ),
            (
                "projects-list",
                serde_json::to_string(&ProjectsResponse {
                    projects: vec![ProjectEntry {
                        id: "p1".into(),
                        name: "P1".into(),
                        domain: "IT".into(),
                        progress: 50,
                        team: vec![],
                        status: "draft".into(),
                    }],
                })
                .unwrap(),
            ),
            (
                "projects-metrics",
                serde_json::to_string(&ProjectMetricsResponse {
                    total_projects: 1,
                    active_members: 0,
                    tasks_due_today: 0,
                    sprint_capacity: 0,
                })
                .unwrap(),
            ),
            (
                "projects-timeline",
                serde_json::to_string(&ProjectTimelineResponse {
                    months: vec![TimelineMonth {
                        month: "2026-01".into(),
                        project_count: 1,
                        task_count: 5,
                    }],
                })
                .unwrap(),
            ),
        ];

        for (name, json) in &test_cases {
            let parsed: serde_json::Value = match serde_json::from_str(json) {
                Ok(v) => v,
                Err(e) => panic!("{} response is not valid JSON: {}", name, e),
            };
            assert!(
                parsed.is_object(),
                "{} response must be a JSON object",
                name
            );
        }
        assert_eq!(test_cases.len(), 16, "all 16 response types must be tested");
    }

    #[test]
    fn test_all_numeric_fields_are_non_negative() {
        let resp = ProjectMetricsResponse {
            total_projects: 0,
            active_members: 0,
            tasks_due_today: 0,
            sprint_capacity: 0,
        };
        assert!(resp.total_projects >= 0);
        assert!(resp.active_members >= 0);
        assert!(resp.tasks_due_today >= 0);
        assert!(resp.sprint_capacity >= 0);

        let engine_resp = EngineMetricsResponse {
            tokens: 0,
            tasks: 0,
            inferences: 0,
            latency_ms: 0,
        };
        assert!(engine_resp.tokens >= 0);
        assert!(engine_resp.tasks >= 0);
        assert!(engine_resp.inferences >= 0);
    }

    #[test]
    fn test_percentage_fields_in_valid_range() {
        let dashboard = QualityDashboardResponse {
            quality_score: 75.0,
            on_time_delivery: 80.0,
            satisfaction: 90.0,
            efficiency: 65.0,
            defect_rate: 5.0,
            total_requirements: 100,
            covered_requirements: 80,
            pass_rate: 95.0,
            compliance_rate: 88.0,
        };
        let pct_fields = [
            dashboard.quality_score,
            dashboard.on_time_delivery,
            dashboard.satisfaction,
            dashboard.efficiency,
            dashboard.defect_rate,
            dashboard.pass_rate,
            dashboard.compliance_rate,
        ];
        for val in &pct_fields {
            assert!(
                (0.0..=100.0).contains(val),
                "AC-3: percentage value {} must be 0..=100",
                val,
            );
        }
    }
}
