//! Quality Analysis API handler
//!
//! TRUST+ 5 quality metrics with 10-element analysis

use crate::analyzers::SpecTrust10Analyzer;
use crate::commands::web::helpers::*;
use crate::commands::web::types::*;
use axum::response::Json;
use std::path::PathBuf;

/// Query parameters for quality endpoint
#[derive(serde::Deserialize)]
pub struct QualityQuery {
    /// Optional comma-separated spec IDs to filter
    pub specs: Option<String>,
}

/// Quality handler - aggregates TRUST+ 10 element scores across selected specs
pub async fn quality_handler(
    axum::extract::Query(query): axum::extract::Query<QualityQuery>,
) -> Json<QualityResponse> {
    let specs_dir = match find_specs_dir() {
        Some(dir) => dir,
        None => return build_default_quality_response(),
    };

    // Parse requested spec IDs
    let filter_ids: Option<Vec<String>> = query.specs.map(|s| {
        s.split(',')
            .map(|id| id.trim().to_string())
            .filter(|id| !id.is_empty())
            .collect()
    });

    // Aggregate selected specs (TRUST+ 10 elements)
    let aggregation = aggregate_spec_scores(&specs_dir, filter_ids.as_deref());

    // Calculate TRUST 5 weighted scores
    let trust10 = calculate_trust10_scores(&aggregation);

    // Build security issues
    let security_issues = build_security_issues(&aggregation);
    let security_passed = security_issues.is_empty();

    Json(QualityResponse {
        overall_score: aggregation.overall_score,
        trust10,
        security: SecurityStatus {
            passed: security_passed,
            issues: security_issues,
        },
    })
}

/// Build default quality response when no specs directory found
fn build_default_quality_response() -> Json<QualityResponse> {
    Json(QualityResponse {
        overall_score: 0.0,
        trust10: Trust10Scores {
            traceability: 0.0,
            tested: 0.0,
            rapid: 0.0,
            readable: 0.0,
            user_centric: 0.0,
            unified: 0.0,
            standard: 0.0,
            secured: 0.0,
            test_driven: 0.0,
            trackable: 0.0,
            details: Trust10ScoreDetails {
                has_rtm: false,
                rtm_entries: 0,
                requirement_to_design_link: false,
                requirement_to_task_link: false,
                has_acceptance: false,
                acceptance_criteria_count: 0,
                has_test_checklist: false,
                test_checklist_count: 0,
                has_sprint_plan: false,
                sprint_count: 0,
                has_risk_management: false,
                ears_format_count: 0,
                total_requirements: 0,
                ears_compliance_rate: 0.0,
                has_proper_sections: false,
                has_glossary: false,
                has_user_stories: false,
                user_story_count: 0,
                has_feedback_section: false,
                has_frontmatter: false,
                has_requirements_md: false,
                has_design_md: false,
                has_tasks_md: false,
                template_compliance_rate: 0.0,
                has_egovframe: false,
                follows_nia_standards: false,
                has_compliance_checklist: false,
                security_requirements_count: 0,
                has_security_section: false,
                has_tdd_section: false,
                tdd_mention_count: 0,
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
    })
}

/// Aggregated spec scores across all specs
struct ScoreAggregation {
    overall_score: f64,
    avg_traceability: f64,
    avg_tested: f64,
    avg_rapid: f64,
    avg_readable: f64,
    avg_user_centric: f64,
    avg_unified: f64,
    avg_standard: f64,
    avg_secured: f64,
    avg_test_driven: f64,
    avg_trackable: f64,
    spec_count: usize,
    total_acceptance_criteria: usize,
    total_test_checklist: usize,
    total_ears: usize,
    total_reqs: usize,
    total_security_reqs: usize,
    total_req_ids: usize,
    total_tasks_with_status: usize,
    total_tasks: usize,
    total_rtm_entries: usize,
    total_sprint_count: usize,
    total_user_stories: usize,
    total_tdd_mentions: usize,
    has_any_rtm: bool,
    has_any_sprint: bool,
    has_any_risk: bool,
    has_any_user_story: bool,
    has_any_feedback: bool,
    has_any_egov: bool,
    has_any_nia: bool,
    has_any_compliance: bool,
    has_any_tdd: bool,
    has_any_glossary: bool,
    sum_ears_compliance: f64,
}

/// Aggregate scores across filtered specs
fn aggregate_spec_scores(specs_dir: &PathBuf, filter_ids: Option<&[String]>) -> ScoreAggregation {
    let mut total_traceability = 0.0;
    let mut total_tested = 0.0;
    let mut total_rapid = 0.0;
    let mut total_readable = 0.0;
    let mut total_user_centric = 0.0;
    let mut total_unified = 0.0;
    let mut total_standard = 0.0;
    let mut total_secured = 0.0;
    let mut total_test_driven = 0.0;
    let mut total_trackable = 0.0;
    let mut spec_count = 0;

    let mut total_acceptance_criteria: usize = 0;
    let mut total_test_checklist: usize = 0;
    let mut total_ears: usize = 0;
    let mut total_reqs: usize = 0;
    let mut total_security_reqs: usize = 0;
    let mut total_req_ids: usize = 0;
    let mut total_tasks_with_status: usize = 0;
    let mut total_tasks: usize = 0;
    let mut total_rtm_entries: usize = 0;
    let mut total_sprint_count: usize = 0;
    let mut total_user_stories: usize = 0;
    let mut total_tdd_mentions: usize = 0;
    let mut has_any_rtm = false;
    let mut has_any_sprint = false;
    let mut has_any_risk = false;
    let mut has_any_user_story = false;
    let mut has_any_feedback = false;
    let mut has_any_egov = false;
    let mut has_any_nia = false;
    let mut has_any_compliance = false;
    let mut has_any_tdd = false;
    let mut has_any_glossary = false;
    let mut sum_ears_compliance: f64 = 0.0;

    if let Ok(entries) = std::fs::read_dir(specs_dir) {
        for entry in entries.filter_map(Result::ok) {
            if entry.path().is_dir() {
                // Filter by requested spec IDs
                let dir_name = entry.file_name().to_string_lossy().to_string();
                if let Some(ids) = filter_ids {
                    if !ids.contains(&dir_name) {
                        continue;
                    }
                }
                let analyzer = SpecTrust10Analyzer::new(entry.path());
                let analysis = analyzer.analyze();

                // TRUST+ 10 element aggregation
                total_traceability += analysis.traceability;
                total_tested += analysis.tested;
                total_rapid += analysis.rapid;
                total_readable += analysis.readable;
                total_user_centric += analysis.user_centric;
                total_unified += analysis.unified;
                total_standard += analysis.standard;
                total_secured += analysis.secured;
                total_test_driven += analysis.test_driven;
                total_trackable += analysis.trackable;

                // Detail aggregation
                total_acceptance_criteria += analysis.details.acceptance_criteria_count;
                total_test_checklist += analysis.details.test_checklist_count;
                total_ears += analysis.details.ears_format_count;
                total_reqs += analysis.details.total_requirements;
                total_security_reqs += analysis.details.security_requirements_count;
                total_req_ids += analysis.details.requirement_ids_count;
                total_tasks_with_status += analysis.details.tasks_with_status;
                total_tasks += analysis.details.total_tasks;

                // NIA additional fields
                total_rtm_entries += analysis.details.rtm_entries;
                total_sprint_count += analysis.details.sprint_count;
                total_user_stories += analysis.details.user_story_count;
                total_tdd_mentions += analysis.details.tdd_mention_count;
                has_any_rtm |= analysis.details.has_rtm;
                has_any_sprint |= analysis.details.has_sprint_plan;
                has_any_risk |= analysis.details.has_risk_management;
                has_any_user_story |= analysis.details.has_user_stories;
                has_any_feedback |= analysis.details.has_feedback_section;
                has_any_egov |= analysis.details.has_egovframe;
                has_any_nia |= analysis.details.follows_nia_standards;
                has_any_compliance |= analysis.details.has_compliance_checklist;
                has_any_tdd |= analysis.details.has_tdd_section;
                has_any_glossary |= analysis.details.has_glossary;
                sum_ears_compliance += analysis.details.ears_compliance_rate;

                spec_count += 1;
            }
        }
    }

    let (
        avg_traceability,
        avg_tested,
        avg_rapid,
        avg_readable,
        avg_user_centric,
        avg_unified,
        avg_standard,
        avg_secured,
        avg_test_driven,
        avg_trackable,
    ) = if spec_count > 0 {
        (
            total_traceability / spec_count as f64,
            total_tested / spec_count as f64,
            total_rapid / spec_count as f64,
            total_readable / spec_count as f64,
            total_user_centric / spec_count as f64,
            total_unified / spec_count as f64,
            total_standard / spec_count as f64,
            total_secured / spec_count as f64,
            total_test_driven / spec_count as f64,
            total_trackable / spec_count as f64,
        )
    } else {
        (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0)
    };

    // TRUST 5 weighted score calculation
    // Total Score = (T_map × 0.2) + (R_syntax × 0.2) + (U_std × 0.2) + (S_sec × 0.2) + (T_cov × 0.2)
    let t_map = (avg_traceability + avg_trackable) / 2.0;
    let r_syntax = avg_readable;
    let u_std = avg_unified;
    let s_sec = avg_secured;
    let t_cov = (avg_tested + avg_test_driven) / 2.0;

    let overall = (t_map * 0.2) + (r_syntax * 0.2) + (u_std * 0.2) + (s_sec * 0.2) + (t_cov * 0.2);

    ScoreAggregation {
        overall_score: overall,
        avg_traceability,
        avg_tested,
        avg_rapid,
        avg_readable,
        avg_user_centric,
        avg_unified,
        avg_standard,
        avg_secured,
        avg_test_driven,
        avg_trackable,
        spec_count,
        total_acceptance_criteria,
        total_test_checklist,
        total_ears,
        total_reqs,
        total_security_reqs,
        total_req_ids,
        total_tasks_with_status,
        total_tasks,
        total_rtm_entries,
        total_sprint_count,
        total_user_stories,
        total_tdd_mentions,
        has_any_rtm,
        has_any_sprint,
        has_any_risk,
        has_any_user_story,
        has_any_feedback,
        has_any_egov,
        has_any_nia,
        has_any_compliance,
        has_any_tdd,
        has_any_glossary,
        sum_ears_compliance,
    }
}

/// Calculate TRUST10 scores from aggregation
fn calculate_trust10_scores(aggregation: &ScoreAggregation) -> Trust10Scores {
    let ears_compliance = if aggregation.spec_count > 0 {
        (aggregation.sum_ears_compliance / aggregation.spec_count as f64).min(100.0)
    } else {
        0.0
    };
    let template_compliance = if aggregation.spec_count > 0 {
        (aggregation.avg_unified / 100.0) * 100.0
    } else {
        0.0
    };

    Trust10Scores {
        traceability: aggregation.avg_traceability,
        tested: aggregation.avg_tested,
        rapid: aggregation.avg_rapid,
        readable: aggregation.avg_readable,
        user_centric: aggregation.avg_user_centric,
        unified: aggregation.avg_unified,
        standard: aggregation.avg_standard,
        secured: aggregation.avg_secured,
        test_driven: aggregation.avg_test_driven,
        trackable: aggregation.avg_trackable,
        details: Trust10ScoreDetails {
            has_rtm: aggregation.has_any_rtm,
            rtm_entries: aggregation.total_rtm_entries,
            requirement_to_design_link: aggregation.spec_count > 0,
            requirement_to_task_link: aggregation.spec_count > 0,
            has_acceptance: aggregation.total_acceptance_criteria > 0,
            acceptance_criteria_count: aggregation.total_acceptance_criteria,
            has_test_checklist: aggregation.total_test_checklist > 0,
            test_checklist_count: aggregation.total_test_checklist,
            has_sprint_plan: aggregation.has_any_sprint,
            sprint_count: aggregation.total_sprint_count,
            has_risk_management: aggregation.has_any_risk,
            ears_format_count: aggregation.total_ears,
            total_requirements: aggregation.total_reqs,
            ears_compliance_rate: ears_compliance,
            has_proper_sections: aggregation.spec_count > 0,
            has_glossary: aggregation.has_any_glossary,
            has_user_stories: aggregation.has_any_user_story,
            user_story_count: aggregation.total_user_stories,
            has_feedback_section: aggregation.has_any_feedback,
            has_frontmatter: aggregation.spec_count > 0,
            has_requirements_md: aggregation.spec_count > 0,
            has_design_md: aggregation.spec_count > 0,
            has_tasks_md: aggregation.spec_count > 0,
            template_compliance_rate: template_compliance,
            has_egovframe: aggregation.has_any_egov,
            follows_nia_standards: aggregation.has_any_nia,
            has_compliance_checklist: aggregation.has_any_compliance,
            security_requirements_count: aggregation.total_security_reqs,
            has_security_section: aggregation.total_security_reqs > 0,
            has_tdd_section: aggregation.has_any_tdd,
            tdd_mention_count: aggregation.total_tdd_mentions,
            requirement_ids_count: aggregation.total_req_ids,
            has_status_tracking: aggregation.total_tasks_with_status > 0,
            tasks_with_status: aggregation.total_tasks_with_status,
            total_tasks: aggregation.total_tasks,
        },
    }
}

/// Build security issues list
fn build_security_issues(aggregation: &ScoreAggregation) -> Vec<SecurityIssue> {
    let mut issues = vec![];
    if aggregation.total_security_reqs == 0 && aggregation.spec_count > 0 {
        issues.push(SecurityIssue {
            severity: "warning".to_string(),
            category: "SPEC".to_string(),
            message: "보안 요구사항(G-SER-*)이 정의되지 않았습니다".to_string(),
            file: None,
            line: None,
        });
    }
    issues
}
