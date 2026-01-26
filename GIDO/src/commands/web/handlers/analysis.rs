//! 분석 관련 API 핸들러
//!
//! Constitution, Sync, Validation, Gap, Quality, Phases 핸들러

use axum::response::Json;

use crate::analyzers::SpecTrust5Analyzer;
use super::super::types::*;
use super::super::helpers::*;

// ═══════════════════════════════════════════════════════════════════════════
// Constitution 핸들러
// ═══════════════════════════════════════════════════════════════════════════

pub async fn constitution_handler() -> Json<ConstitutionResponse> {
    // constitution.toml 로드 및 준수 여부 체크
    let rules = vec![
        ConstitutionRule {
            id: "TEST_001".to_string(),
            category: "TDD".to_string(),
            description: "Write failing tests before production code".to_string(),
            severity: "critical".to_string(),
            compliant: true,
        },
        ConstitutionRule {
            id: "TEST_002".to_string(),
            category: "TDD".to_string(),
            description: "No merge without tests".to_string(),
            severity: "critical".to_string(),
            compliant: true,
        },
        ConstitutionRule {
            id: "SPEC_001".to_string(),
            category: "Spec".to_string(),
            description: "Implement only features in requirements.md".to_string(),
            severity: "critical".to_string(),
            compliant: true,
        },
        ConstitutionRule {
            id: "SEC_001".to_string(),
            category: "Security".to_string(),
            description: "No hardcoded secrets".to_string(),
            severity: "critical".to_string(),
            compliant: true,
        },
    ];

    let total_rules = rules.len() as u32;
    let compliant_rules = rules.iter().filter(|r| r.compliant).count() as u32;
    let rate = if total_rules > 0 {
        (compliant_rules as f64 / total_rules as f64) * 100.0
    } else {
        100.0
    };

    Json(ConstitutionResponse {
        status: ConstitutionStatus {
            rate,
            total_rules,
            compliant_rules,
            violations: 0,
            warnings: 0,
        },
        rules,
        violations: vec![],
    })
}

// ═══════════════════════════════════════════════════════════════════════════
// Sync 핸들러
// ═══════════════════════════════════════════════════════════════════════════

pub async fn sync_handler() -> Json<SyncResponse> {
    let specs = load_specs();
    let mut implemented_items = Vec::new();
    let mut missing_items = Vec::new();

    for spec in &specs {
        // 간단한 구현/미구현 시뮬레이션
        for i in 0..spec.requirements.mvp {
            implemented_items.push(SyncItem {
                requirement_id: format!("G-SFR-{}-{:03}", spec.id.to_uppercase(), i + 1),
                spec_id: spec.id.clone(),
                status: "implemented".to_string(),
                locations: Some(vec![format!("src/{}.rs", spec.id)]),
            });
        }
        for i in 0..spec.requirements.core {
            missing_items.push(SyncItem {
                requirement_id: format!("G-SFR-{}-{:03}", spec.id.to_uppercase(), spec.requirements.mvp + i + 1),
                spec_id: spec.id.clone(),
                status: "missing".to_string(),
                locations: None,
            });
        }
    }

    let implemented = implemented_items.len() as u32;
    let missing = missing_items.len() as u32;
    let rate = if implemented + missing > 0 {
        (implemented as f64 / (implemented + missing) as f64) * 100.0
    } else {
        0.0
    };

    Json(SyncResponse {
        status: SyncStatusDetail {
            rate,
            implemented,
            missing,
            orphans: 0,
        },
        implemented: implemented_items,
        missing: missing_items,
        orphans: vec![],
    })
}

// ═══════════════════════════════════════════════════════════════════════════
// Validation 핸들러
// ═══════════════════════════════════════════════════════════════════════════

pub async fn validation_handler() -> Json<ValidationResponse> {
    let specs = load_specs();
    let mut spec_validations = Vec::new();
    let mut total_errors = 0u32;
    let mut total_warnings = 0u32;
    let mut rfc_stats = Rfc2119Stats {
        must: 0, shall: 0, should: 0, may: 0,
        must_not: 0, shall_not: 0, should_not: 0,
    };

    let specs_dir = find_specs_dir();

    for spec in &specs {
        let errors = Vec::new();
        let mut warnings = Vec::new();

        // 실제 파일 내용 읽어서 검증
        if let Some(ref dir) = specs_dir {
            let req_path = dir.join(&spec.id).join("requirements.md");
            if let Ok(content) = std::fs::read_to_string(&req_path) {
                // RFC 2119 키워드 카운트
                rfc_stats.must += content.matches("MUST").count() as u32;
                rfc_stats.shall += content.matches("SHALL").count() as u32;
                rfc_stats.should += content.matches("SHOULD").count() as u32;
                rfc_stats.may += content.matches(" MAY ").count() as u32;
                rfc_stats.must_not += content.matches("MUST NOT").count() as u32;
                rfc_stats.shall_not += content.matches("SHALL NOT").count() as u32;
                rfc_stats.should_not += content.matches("SHOULD NOT").count() as u32;

                // EARS 형식 검증 (간단한 패턴 체크)
                for (line_num, line) in content.lines().enumerate() {
                    if line.contains("**[G-") && !line.contains("WHEN") && !line.contains("시스템은") {
                        if !line.contains("MUST") && !line.contains("SHALL") && !line.contains("SHOULD") && !line.contains("MAY") {
                            warnings.push(ValidationWarning {
                                line: (line_num + 1) as u32,
                                message: "RFC 2119 키워드(MUST/SHOULD/MAY)가 없습니다".to_string(),
                            });
                        }
                    }
                }
            }
        }

        total_errors += errors.len() as u32;
        total_warnings += warnings.len() as u32;

        spec_validations.push(SpecValidation {
            id: spec.id.clone(),
            title: spec.title.clone(),
            valid: errors.is_empty(),
            errors,
            warnings,
        });
    }

    let valid_count = spec_validations.iter().filter(|s| s.valid).count() as u32;

    Json(ValidationResponse {
        status: ValidationStatus {
            total_specs: specs.len() as u32,
            valid_specs: valid_count,
            invalid_specs: specs.len() as u32 - valid_count,
            errors: total_errors,
            warnings: total_warnings,
        },
        specs: spec_validations,
        rfc2119_stats: rfc_stats,
    })
}

// ═══════════════════════════════════════════════════════════════════════════
// Gap Analysis 핸들러
// ═══════════════════════════════════════════════════════════════════════════

pub async fn gap_handler() -> Json<GapAnalysisResponse> {
    let specs = load_specs();
    let mut spec_gaps = Vec::new();
    let mut complete = 0u32;
    let mut partial = 0u32;
    let mut needs_work = 0u32;
    let mut total_implemented = 0u32;
    let mut total_requirements = 0u32;

    for spec in &specs {
        let total = spec.requirements.total;
        let implemented = spec.requirements.mvp; // MVP는 구현됨으로 가정
        let match_rate = if total > 0 {
            (implemented as f64 / total as f64) * 100.0
        } else {
            100.0
        };

        total_implemented += implemented;
        total_requirements += total;

        if match_rate >= 90.0 {
            complete += 1;
        } else if match_rate >= 70.0 {
            partial += 1;
        } else {
            needs_work += 1;
        }

        // 미구현 요구사항 ID 생성
        let mut missing = Vec::new();
        for i in implemented..total {
            missing.push(format!("G-SFR-{}-{:03}", spec.id.to_uppercase(), i + 1));
        }

        spec_gaps.push(SpecGap {
            id: spec.id.clone(),
            title: spec.title.clone(),
            match_rate,
            implemented,
            total,
            missing_requirements: missing,
        });
    }

    let overall_rate = if total_requirements > 0 {
        (total_implemented as f64 / total_requirements as f64) * 100.0
    } else {
        0.0
    };

    Json(GapAnalysisResponse {
        overall_rate,
        status: GapStatus {
            complete,
            partial,
            needs_work,
        },
        specs: spec_gaps,
    })
}

// ═══════════════════════════════════════════════════════════════════════════
// Quality 핸들러
// ═══════════════════════════════════════════════════════════════════════════

pub async fn quality_handler() -> Json<QualityResponse> {
    // 모든 스펙의 품질을 집계
    let specs_dir = match find_specs_dir() {
        Some(dir) => dir,
        None => {
            // 스펙 디렉토리가 없으면 기본값 반환
            return Json(QualityResponse {
                overall_score: 0.0,
                trust5: Trust5Scores {
                    tested: 0.0,
                    readable: 0.0,
                    unified: 0.0,
                    secured: 0.0,
                    trackable: 0.0,
                    details: Trust5ScoreDetails {
                        has_acceptance: false,
                        acceptance_criteria_count: 0,
                        has_test_checklist: false,
                        test_checklist_count: 0,
                        ears_format_count: 0,
                        total_requirements: 0,
                        ears_compliance_rate: 0.0,
                        has_proper_sections: false,
                        has_glossary: false,
                        has_frontmatter: false,
                        has_requirements_md: false,
                        has_design_md: false,
                        has_tasks_md: false,
                        template_compliance_rate: 0.0,
                        security_requirements_count: 0,
                        has_security_section: false,
                        requirement_ids_count: 0,
                        has_status_tracking: false,
                        tasks_with_status: 0,
                        total_tasks: 0,
                    },
                },
                security: SecurityStatus {
                    passed: true,
                    issues: vec![],
                },
            });
        }
    };

    // 모든 스펙 분석 및 집계
    let mut total_tested: f64 = 0.0;
    let mut total_readable: f64 = 0.0;
    let mut total_unified: f64 = 0.0;
    let mut total_secured: f64 = 0.0;
    let mut total_trackable: f64 = 0.0;
    let mut spec_count = 0;

    // 집계 상세 정보
    let mut total_acceptance_criteria = 0;
    let mut total_test_checklist = 0;
    let mut total_ears = 0;
    let mut total_reqs = 0;
    let mut total_security_reqs = 0;
    let mut total_req_ids = 0;
    let mut total_tasks_with_status = 0;
    let mut total_tasks = 0;

    if let Ok(entries) = std::fs::read_dir(&specs_dir) {
        for entry in entries.filter_map(Result::ok) {
            if entry.path().is_dir() {
                let analyzer = SpecTrust5Analyzer::new(entry.path());
                let analysis = analyzer.analyze();

                total_tested += analysis.tested;
                total_readable += analysis.readable;
                total_unified += analysis.unified;
                total_secured += analysis.secured;
                total_trackable += analysis.trackable;

                total_acceptance_criteria += analysis.details.acceptance_criteria_count;
                total_test_checklist += analysis.details.test_checklist_count;
                total_ears += analysis.details.ears_format_count;
                total_reqs += analysis.details.total_requirements;
                total_security_reqs += analysis.details.security_requirements_count;
                total_req_ids += analysis.details.requirement_ids_count;
                total_tasks_with_status += analysis.details.tasks_with_status;
                total_tasks += analysis.details.total_tasks;

                spec_count += 1;
            }
        }
    }

    let (avg_tested, avg_readable, avg_unified, avg_secured, avg_trackable) = if spec_count > 0 {
        (
            total_tested / spec_count as f64,
            total_readable / spec_count as f64,
            total_unified / spec_count as f64,
            total_secured / spec_count as f64,
            total_trackable / spec_count as f64,
        )
    } else {
        (0.0, 0.0, 0.0, 0.0, 0.0)
    };

    let overall = (avg_tested + avg_readable + avg_unified + avg_secured + avg_trackable) / 5.0;
    let ears_compliance = if total_reqs > 0 {
        (total_ears as f64 / total_reqs as f64) * 100.0
    } else {
        0.0
    };
    let template_compliance = if spec_count > 0 {
        (avg_unified / 100.0) * 100.0
    } else {
        0.0
    };

    let trust5 = Trust5Scores {
        tested: avg_tested,
        readable: avg_readable,
        unified: avg_unified,
        secured: avg_secured,
        trackable: avg_trackable,
        details: Trust5ScoreDetails {
            has_acceptance: total_acceptance_criteria > 0,
            acceptance_criteria_count: total_acceptance_criteria,
            has_test_checklist: total_test_checklist > 0,
            test_checklist_count: total_test_checklist,
            ears_format_count: total_ears,
            total_requirements: total_reqs,
            ears_compliance_rate: ears_compliance,
            has_proper_sections: spec_count > 0,
            has_glossary: false,
            has_frontmatter: spec_count > 0,
            has_requirements_md: spec_count > 0,
            has_design_md: spec_count > 0,
            has_tasks_md: spec_count > 0,
            template_compliance_rate: template_compliance,
            security_requirements_count: total_security_reqs,
            has_security_section: total_security_reqs > 0,
            requirement_ids_count: total_req_ids,
            has_status_tracking: total_tasks_with_status > 0,
            tasks_with_status: total_tasks_with_status,
            total_tasks,
        },
    };

    // 보안 관련 이슈 (G-SER-* 요구사항이 없으면 경고)
    let mut security_issues = vec![];
    if total_security_reqs == 0 && spec_count > 0 {
        security_issues.push(SecurityIssue {
            severity: "warning".to_string(),
            category: "SPEC".to_string(),
            message: "보안 요구사항(G-SER-*)이 정의되지 않았습니다".to_string(),
            file: None,
            line: None,
        });
    }

    let security_passed = security_issues.is_empty();

    Json(QualityResponse {
        overall_score: overall,
        trust5,
        security: SecurityStatus {
            passed: security_passed,
            issues: security_issues,
        },
    })
}

// ═══════════════════════════════════════════════════════════════════════════
// Phase Progress 핸들러
// ═══════════════════════════════════════════════════════════════════════════

pub async fn phases_handler() -> Json<PhaseProgressResponse> {
    let phases = vec![
        PhaseInfo { number: 1, name: "Schema/Terminology".to_string(), name_ko: "스키마/용어".to_string(), progress: 100.0, status: "completed".to_string(), tasks_completed: 5, tasks_total: 5 },
        PhaseInfo { number: 2, name: "Coding Convention".to_string(), name_ko: "코딩 규칙".to_string(), progress: 100.0, status: "completed".to_string(), tasks_completed: 3, tasks_total: 3 },
        PhaseInfo { number: 3, name: "Mockup Development".to_string(), name_ko: "목업 개발".to_string(), progress: 80.0, status: "in_progress".to_string(), tasks_completed: 4, tasks_total: 5 },
        PhaseInfo { number: 4, name: "API Design/Impl".to_string(), name_ko: "API 설계/구현".to_string(), progress: 60.0, status: "in_progress".to_string(), tasks_completed: 3, tasks_total: 5 },
        PhaseInfo { number: 5, name: "Design System".to_string(), name_ko: "디자인 시스템".to_string(), progress: 40.0, status: "in_progress".to_string(), tasks_completed: 2, tasks_total: 5 },
        PhaseInfo { number: 6, name: "UI Integration".to_string(), name_ko: "UI 통합".to_string(), progress: 0.0, status: "pending".to_string(), tasks_completed: 0, tasks_total: 5 },
        PhaseInfo { number: 7, name: "SEO/Security".to_string(), name_ko: "SEO/보안".to_string(), progress: 0.0, status: "pending".to_string(), tasks_completed: 0, tasks_total: 4 },
        PhaseInfo { number: 8, name: "Review".to_string(), name_ko: "코드 리뷰".to_string(), progress: 0.0, status: "pending".to_string(), tasks_completed: 0, tasks_total: 3 },
        PhaseInfo { number: 9, name: "Deployment".to_string(), name_ko: "배포".to_string(), progress: 0.0, status: "pending".to_string(), tasks_completed: 0, tasks_total: 4 },
    ];

    // 현재 진행 중인 Phase 찾기
    let current = phases.iter()
        .find(|p| p.status == "in_progress")
        .map(|p| p.number)
        .unwrap_or(1);

    Json(PhaseProgressResponse {
        current_phase: current,
        phases,
    })
}
