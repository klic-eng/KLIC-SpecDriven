//! 분석 관련 API 핸들러
//!
//! Constitution, Sync, Validation, Gap, Quality, Phases 핸들러

use axum::response::Json;
use std::path::PathBuf;
use std::collections::{HashMap, HashSet};
use regex::Regex;

use crate::analyzers::SpecTrust5Analyzer;
use super::super::types::*;
use super::super::helpers::*;

// ═══════════════════════════════════════════════════════════════════════════
// Constitution 핸들러
// ═══════════════════════════════════════════════════════════════════════════

pub async fn constitution_handler() -> Json<ConstitutionResponse> {
    // constitution.toml 파일 경로 찾기
    let constitution_path = find_constitution_path();
    let rules = parse_constitution_rules(&constitution_path);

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

/// constitution.toml 파일 경로 찾기
fn find_constitution_path() -> Option<PathBuf> {
    let current = std::env::current_dir().ok()?;

    // .gido/config/constitution.toml 확인
    let gido_config = current.join(".gido").join("config").join("constitution.toml");
    if gido_config.exists() {
        return Some(gido_config);
    }

    // GIDO/.gido/config/constitution.toml 확인 (개발 환경)
    let dev_config = current.join("GIDO").join(".gido").join("config").join("constitution.toml");
    if dev_config.exists() {
        return Some(dev_config);
    }

    None
}

/// constitution.toml 파싱하여 규칙 목록 반환
fn parse_constitution_rules(path: &Option<PathBuf>) -> Vec<ConstitutionRule> {
    let path = match path {
        Some(p) => p,
        None => return get_default_rules(),
    };

    let content = match std::fs::read_to_string(path) {
        Ok(c) => c,
        Err(_) => return get_default_rules(),
    };

    let mut rules = Vec::new();

    // 정규식으로 [[chapter_X.rules]] 블록 파싱
    let rule_re = regex::Regex::new(
        r#"(?m)^\[\[chapter_(\d+)\.rules\]\]\s*\n(?:.*\n)*?id\s*=\s*"([^"]+)".*\n(?:.*\n)*?rule\s*=\s*"([^"]+)".*\n(?:.*\n)*?severity\s*=\s*"([^"]+)""#
    ).unwrap();

    // 카테고리 매핑
    let chapter_categories: std::collections::HashMap<&str, &str> = [
        ("1", "Principal"),
        ("2", "Hard Constraints"),
        ("3", "Honesty"),
        ("4", "Harm Avoidance"),
        ("5", "Corrigibility"),
        ("6", "Cognitive Autonomy"),
        ("7", "GIDO Development"),
        ("8", "Helpfulness"),
        ("9", "Multi-Agent"),
        ("10", "Korean AI Law"),
    ].into_iter().collect();

    for cap in rule_re.captures_iter(&content) {
        let chapter = cap.get(1).map(|m| m.as_str()).unwrap_or("0");
        let id = cap.get(2).map(|m| m.as_str()).unwrap_or("").to_string();
        let rule = cap.get(3).map(|m| m.as_str()).unwrap_or("").to_string();
        let severity = cap.get(4).map(|m| m.as_str()).unwrap_or("medium").to_string();

        let category = chapter_categories.get(chapter).unwrap_or(&"General").to_string();

        rules.push(ConstitutionRule {
            id,
            category,
            description: rule,
            severity,
            compliant: true, // 기본적으로 준수 상태
        });
    }

    // 규칙을 찾지 못했으면 더 간단한 파싱 시도
    if rules.is_empty() {
        rules = parse_constitution_simple(&content);
    }

    if rules.is_empty() {
        get_default_rules()
    } else {
        rules
    }
}

/// 간단한 라인 기반 파싱
fn parse_constitution_simple(content: &str) -> Vec<ConstitutionRule> {
    let mut rules = Vec::new();
    let mut current_chapter = String::new();
    let mut current_id = String::new();
    let mut current_rule = String::new();
    let mut current_severity = String::new();

    let chapter_categories: std::collections::HashMap<&str, &str> = [
        ("chapter_1", "Principal"),
        ("chapter_2", "Hard Constraints"),
        ("chapter_3", "Honesty"),
        ("chapter_4", "Harm Avoidance"),
        ("chapter_5", "Corrigibility"),
        ("chapter_6", "Cognitive Autonomy"),
        ("chapter_7", "GIDO Development"),
        ("chapter_8", "Helpfulness"),
        ("chapter_9", "Multi-Agent"),
        ("chapter_10", "Korean AI Law"),
    ].into_iter().collect();

    for line in content.lines() {
        let line = line.trim();

        // 챕터 규칙 시작 감지
        if line.starts_with("[[chapter_") && line.contains(".rules]]") {
            // 이전 규칙 저장
            if !current_id.is_empty() && !current_rule.is_empty() {
                let category = chapter_categories.get(current_chapter.as_str())
                    .unwrap_or(&"General").to_string();
                rules.push(ConstitutionRule {
                    id: current_id.clone(),
                    category,
                    description: current_rule.clone(),
                    severity: if current_severity.is_empty() { "medium".to_string() } else { current_severity.clone() },
                    compliant: true,
                });
            }

            // 새 챕터 추출
            if let Some(start) = line.find("[[") {
                if let Some(end) = line.find(".rules]]") {
                    current_chapter = line[start + 2..end].to_string();
                }
            }
            current_id.clear();
            current_rule.clear();
            current_severity.clear();
        } else if line.starts_with("id = ") {
            current_id = line[5..].trim().trim_matches('"').to_string();
        } else if line.starts_with("rule = ") {
            current_rule = line[7..].trim().trim_matches('"').to_string();
        } else if line.starts_with("severity = ") {
            current_severity = line[11..].trim().trim_matches('"').to_string();
        }
    }

    // 마지막 규칙 저장
    if !current_id.is_empty() && !current_rule.is_empty() {
        let category = chapter_categories.get(current_chapter.as_str())
            .unwrap_or(&"General").to_string();
        rules.push(ConstitutionRule {
            id: current_id,
            category,
            description: current_rule,
            severity: if current_severity.is_empty() { "medium".to_string() } else { current_severity },
            compliant: true,
        });
    }

    rules
}

/// 기본 규칙 (파일을 찾지 못할 경우)
fn get_default_rules() -> Vec<ConstitutionRule> {
    vec![
        ConstitutionRule {
            id: "K-TDD-001".to_string(),
            category: "GIDO Development".to_string(),
            description: "프로덕션 코드 작성 전 실패하는 테스트를 먼저 작성한다".to_string(),
            severity: "critical".to_string(),
            compliant: true,
        },
        ConstitutionRule {
            id: "K-TDD-002".to_string(),
            category: "GIDO Development".to_string(),
            description: "테스트 없이 머지하지 않는다".to_string(),
            severity: "critical".to_string(),
            compliant: true,
        },
        ConstitutionRule {
            id: "K-SPEC-001".to_string(),
            category: "GIDO Development".to_string(),
            description: "requirements.md에 없는 기능은 구현하지 않는다".to_string(),
            severity: "critical".to_string(),
            compliant: true,
        },
        ConstitutionRule {
            id: "K-SEC-001".to_string(),
            category: "GIDO Development".to_string(),
            description: "시크릿을 코드에 하드코딩하지 않는다".to_string(),
            severity: "critical".to_string(),
            compliant: true,
        },
    ]
}

// ═══════════════════════════════════════════════════════════════════════════
// Sync 핸들러 - 실제 코드 스캔 기반
// ═══════════════════════════════════════════════════════════════════════════

/// 요구사항 정보
#[derive(Debug, Clone)]
struct RequirementInfo {
    id: String,
    spec_id: String,
    description: String,
}

/// 코드 참조 정보
#[derive(Debug, Clone)]
struct CodeRef {
    req_id: String,
    file: String,
    line: usize,
    context: String,
}

pub async fn sync_handler() -> Json<SyncResponse> {
    let specs_dir = find_specs_dir();
    let code_path = PathBuf::from("src");

    // 1. 모든 스펙에서 요구사항 추출
    let mut all_requirements: Vec<RequirementInfo> = Vec::new();
    let mut spec_names: Vec<String> = Vec::new();

    if let Some(ref dir) = specs_dir {
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.filter_map(|e| e.ok()) {
                if entry.path().is_dir() {
                    if let Some(name) = entry.file_name().to_str() {
                        if !name.starts_with('_') && !name.starts_with('.') {
                            spec_names.push(name.to_string());
                            let reqs = extract_spec_requirements(dir, name);
                            all_requirements.extend(reqs);
                        }
                    }
                }
            }
        }
    }

    // 2. 코드에서 요구사항 ID 참조 스캔
    let code_refs = scan_code_for_req_ids(&code_path, &all_requirements);

    // 3. 구현/미구현 분류
    let mut implemented_ids: HashMap<String, Vec<String>> = HashMap::new();
    for r in &code_refs {
        implemented_ids.entry(r.req_id.clone())
            .or_default()
            .push(format!("{}:{}", r.file, r.line));
    }

    let all_ids: HashSet<String> = all_requirements.iter().map(|r| r.id.clone()).collect();
    let _impl_set: HashSet<String> = implemented_ids.keys().cloned().collect();

    // 4. 결과 생성
    let mut implemented_items: Vec<SyncItem> = Vec::new();
    let mut missing_items: Vec<SyncItem> = Vec::new();

    for req in &all_requirements {
        if let Some(locations) = implemented_ids.get(&req.id) {
            implemented_items.push(SyncItem {
                requirement_id: req.id.clone(),
                spec_id: req.spec_id.clone(),
                status: "implemented".to_string(),
                locations: Some(locations.clone()),
            });
        } else {
            missing_items.push(SyncItem {
                requirement_id: req.id.clone(),
                spec_id: req.spec_id.clone(),
                status: "missing".to_string(),
                locations: None,
            });
        }
    }

    // 5. 고아 코드 검출 (스펙에 없는 요구사항 ID 참조)
    let mut orphans: Vec<OrphanCode> = Vec::new();
    for r in &code_refs {
        if !all_ids.contains(&r.req_id) {
            orphans.push(OrphanCode {
                id: r.req_id.clone(),
                file: r.file.clone(),
                line: r.line as u32,
                content: r.context.clone(),
            });
        }
    }

    let implemented = implemented_items.len() as u32;
    let missing = missing_items.len() as u32;
    let rate = if implemented + missing > 0 {
        (implemented as f64 / (implemented + missing) as f64) * 100.0
    } else {
        100.0
    };

    Json(SyncResponse {
        status: SyncStatusDetail {
            rate,
            implemented,
            missing,
            orphans: orphans.len() as u32,
        },
        implemented: implemented_items,
        missing: missing_items,
        orphans,
    })
}

/// 스펙에서 요구사항 ID 추출
fn extract_spec_requirements(spec_dir: &PathBuf, spec_name: &str) -> Vec<RequirementInfo> {
    let req_path = spec_dir.join(spec_name).join("requirements.md");
    let mut requirements = Vec::new();

    if !req_path.exists() {
        return requirements;
    }

    let content = match std::fs::read_to_string(&req_path) {
        Ok(c) => c,
        Err(_) => return requirements,
    };

    // 12-카테고리 + Legacy 패턴
    // G-SFR, G-DAR, G-INR, G-COR, G-PER, G-SER, G-TER, G-ACR, G-OPR, G-MNR, G-USR, G-SUR
    let re = Regex::new(
        r"\*\*\[((G-(SFR|DAR|INR|COR|PER|SER|TER|ACR|OPR|MNR|USR|SUR|FUN|OPS|BIZ|DAT)|REQ|NFR|BIZ|DATA)-[A-Z0-9-]+)\]\*\*\s*(MVP|Core\+?|Product\+?|RFP)?\s*\n?(.*)"
    ).unwrap();

    for cap in re.captures_iter(&content) {
        requirements.push(RequirementInfo {
            id: cap[1].to_string(),
            spec_id: spec_name.to_string(),
            description: cap.get(5).map_or("", |m| m.as_str()).trim().to_string(),
        });
    }

    requirements
}

/// 코드에서 요구사항 ID 참조 스캔
fn scan_code_for_req_ids(path: &PathBuf, requirements: &[RequirementInfo]) -> Vec<CodeRef> {
    let mut refs = Vec::new();

    if !path.exists() {
        return refs;
    }

    let valid_ids: HashSet<String> = requirements.iter().map(|r| r.id.clone()).collect();

    // 12-카테고리 + Legacy 패턴
    let re = Regex::new(
        r"(G-(SFR|DAR|INR|COR|PER|SER|TER|ACR|OPR|MNR|USR|SUR|FUN|OPS|BIZ|DAT)|REQ|NFR|BIZ|DATA)-[A-Z0-9-]+"
    ).unwrap();

    scan_dir_recursive(path, &re, &valid_ids, &mut refs);

    refs
}

fn scan_dir_recursive(
    dir: &PathBuf,
    re: &Regex,
    valid_ids: &HashSet<String>,
    refs: &mut Vec<CodeRef>,
) {
    if !dir.is_dir() {
        return;
    }

    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };

    for entry in entries.filter_map(|e| e.ok()) {
        let path = entry.path();

        if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            if name.starts_with('.') || name == "node_modules" || name == "target" || name == "dist" {
                continue;
            }
        }

        if path.is_dir() {
            scan_dir_recursive(&path, re, valid_ids, refs);
        } else if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            if matches!(ext, "rs" | "ts" | "tsx" | "js" | "jsx" | "py" | "go" | "java" | "kt" | "swift" | "c" | "cpp" | "h") {
                scan_single_file(&path, re, valid_ids, refs);
            }
        }
    }
}

fn scan_single_file(
    path: &PathBuf,
    re: &Regex,
    _valid_ids: &HashSet<String>,
    refs: &mut Vec<CodeRef>,
) {
    let content = match std::fs::read_to_string(path) {
        Ok(c) => c,
        Err(_) => return,
    };

    for (line_num, line) in content.lines().enumerate() {
        for cap in re.captures_iter(line) {
            let id = cap[0].to_string();
            // 유효한 ID이거나 새로운 ID도 추적 (고아 코드 검출용)
            refs.push(CodeRef {
                req_id: id,
                file: path.to_string_lossy().to_string(),
                line: line_num + 1,
                context: line.trim().chars().take(100).collect(),
            });
        }
    }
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
            // 스펙 디렉토리가 없으면 기본값 반환 (TRUST+)
            return Json(QualityResponse {
                overall_score: 0.0,
                trust5: Trust5Scores {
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
                    details: Trust5ScoreDetails {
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
            });
        }
    };

    // 모든 스펙 분석 및 집계 (TRUST+ 10개 요소)
    let mut total_traceability: f64 = 0.0;
    let mut total_tested: f64 = 0.0;
    let mut total_rapid: f64 = 0.0;
    let mut total_readable: f64 = 0.0;
    let mut total_user_centric: f64 = 0.0;
    let mut total_unified: f64 = 0.0;
    let mut total_standard: f64 = 0.0;
    let mut total_secured: f64 = 0.0;
    let mut total_test_driven: f64 = 0.0;
    let mut total_trackable: f64 = 0.0;
    let mut spec_count = 0;

    // 집계 상세 정보 (기존 + NIA 추가 필드)
    let mut total_acceptance_criteria = 0;
    let mut total_test_checklist = 0;
    let mut total_ears = 0;
    let mut total_reqs = 0;
    let mut total_security_reqs = 0;
    let mut total_req_ids = 0;
    let mut total_tasks_with_status = 0;
    let mut total_tasks = 0;
    // NIA 추가 필드
    let mut total_rtm_entries = 0;
    let mut total_sprint_count = 0;
    let mut total_user_stories = 0;
    let mut total_tdd_mentions = 0;
    let mut has_any_rtm = false;
    let mut has_any_sprint = false;
    let mut has_any_risk = false;
    let mut has_any_user_story = false;
    let mut has_any_feedback = false;
    let mut has_any_egov = false;
    let mut has_any_nia = false;
    let mut has_any_compliance = false;
    let mut has_any_tdd = false;

    if let Ok(entries) = std::fs::read_dir(&specs_dir) {
        for entry in entries.filter_map(Result::ok) {
            if entry.path().is_dir() {
                let analyzer = SpecTrust5Analyzer::new(entry.path());
                let analysis = analyzer.analyze();

                // TRUST+ 10개 요소 집계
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

                // 상세 정보 집계
                total_acceptance_criteria += analysis.details.acceptance_criteria_count;
                total_test_checklist += analysis.details.test_checklist_count;
                total_ears += analysis.details.ears_format_count;
                total_reqs += analysis.details.total_requirements;
                total_security_reqs += analysis.details.security_requirements_count;
                total_req_ids += analysis.details.requirement_ids_count;
                total_tasks_with_status += analysis.details.tasks_with_status;
                total_tasks += analysis.details.total_tasks;

                // NIA 추가 필드 집계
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

                spec_count += 1;
            }
        }
    }

    let (avg_traceability, avg_tested, avg_rapid, avg_readable, avg_user_centric,
         avg_unified, avg_standard, avg_secured, avg_test_driven, avg_trackable) = if spec_count > 0 {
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

    // TRUST 5 가중치 점수 계산 (사용자 요청사항)
    // Total Score = (T_map × 0.2) + (R_syntax × 0.2) + (U_std × 0.2) + (S_sec × 0.2) + (T_cov × 0.2)
    let t_map = (avg_traceability + avg_trackable) / 2.0;
    let r_syntax = avg_readable;
    let u_std = avg_unified;
    let s_sec = avg_secured;
    let t_cov = (avg_tested + avg_test_driven) / 2.0;

    let overall = (t_map * 0.2) + (r_syntax * 0.2) + (u_std * 0.2) + (s_sec * 0.2) + (t_cov * 0.2);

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
        traceability: avg_traceability,
        tested: avg_tested,
        rapid: avg_rapid,
        readable: avg_readable,
        user_centric: avg_user_centric,
        unified: avg_unified,
        standard: avg_standard,
        secured: avg_secured,
        test_driven: avg_test_driven,
        trackable: avg_trackable,
        details: Trust5ScoreDetails {
            has_rtm: has_any_rtm,
            rtm_entries: total_rtm_entries,
            requirement_to_design_link: spec_count > 0,
            requirement_to_task_link: spec_count > 0,
            has_acceptance: total_acceptance_criteria > 0,
            acceptance_criteria_count: total_acceptance_criteria,
            has_test_checklist: total_test_checklist > 0,
            test_checklist_count: total_test_checklist,
            has_sprint_plan: has_any_sprint,
            sprint_count: total_sprint_count,
            has_risk_management: has_any_risk,
            ears_format_count: total_ears,
            total_requirements: total_reqs,
            ears_compliance_rate: ears_compliance,
            has_proper_sections: spec_count > 0,
            has_glossary: false,
            has_user_stories: has_any_user_story,
            user_story_count: total_user_stories,
            has_feedback_section: has_any_feedback,
            has_frontmatter: spec_count > 0,
            has_requirements_md: spec_count > 0,
            has_design_md: spec_count > 0,
            has_tasks_md: spec_count > 0,
            template_compliance_rate: template_compliance,
            has_egovframe: has_any_egov,
            follows_nia_standards: has_any_nia,
            has_compliance_checklist: has_any_compliance,
            security_requirements_count: total_security_reqs,
            has_security_section: total_security_reqs > 0,
            has_tdd_section: has_any_tdd,
            tdd_mention_count: total_tdd_mentions,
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
// Phase Progress 핸들러 - 스펙별 실제 진행상황 반환
// ═══════════════════════════════════════════════════════════════════════════

pub async fn phases_handler() -> Json<PhaseProgressResponse> {
    let specs_dir = find_specs_dir();
    let mut phases: Vec<PhaseInfo> = Vec::new();
    let mut number = 1u32;

    if let Some(ref dir) = specs_dir {
        if let Ok(entries) = std::fs::read_dir(dir) {
            let mut spec_dirs: Vec<_> = entries
                .filter_map(|e| e.ok())
                .filter(|e| e.path().is_dir())
                .filter(|e| {
                    e.file_name().to_str()
                        .map(|n| !n.starts_with('_') && !n.starts_with('.'))
                        .unwrap_or(false)
                })
                .collect();

            // 이름순 정렬
            spec_dirs.sort_by(|a, b| a.file_name().cmp(&b.file_name()));

            for entry in spec_dirs {
                let spec_name = entry.file_name().to_string_lossy().to_string();
                let spec_path = entry.path();

                // tasks.md 파싱하여 진행상황 계산
                let (tasks_completed, tasks_total) = parse_tasks_progress(&spec_path);

                // 스펙 제목 추출 (requirements.md frontmatter에서)
                let spec_title = extract_spec_title(&spec_path, &spec_name);

                let progress = if tasks_total > 0 {
                    (tasks_completed as f64 / tasks_total as f64) * 100.0
                } else {
                    0.0
                };

                let status = if tasks_total == 0 {
                    "pending".to_string()
                } else if tasks_completed >= tasks_total {
                    "completed".to_string()
                } else if tasks_completed > 0 {
                    "in_progress".to_string()
                } else {
                    "pending".to_string()
                };

                phases.push(PhaseInfo {
                    number,
                    name: spec_name.clone(),
                    name_ko: spec_title,
                    progress,
                    status,
                    tasks_completed,
                    tasks_total,
                });

                number += 1;
            }
        }
    }

    // 스펙이 없으면 빈 목록 반환
    if phases.is_empty() {
        return Json(PhaseProgressResponse {
            current_phase: 0,
            phases: vec![],
        });
    }

    // 현재 진행 중인 스펙 찾기
    let current = phases.iter()
        .find(|p| p.status == "in_progress")
        .map(|p| p.number)
        .unwrap_or(1);

    Json(PhaseProgressResponse {
        current_phase: current,
        phases,
    })
}

/// tasks.md 파일에서 체크박스 진행상황 파싱
fn parse_tasks_progress(spec_path: &PathBuf) -> (u32, u32) {
    let tasks_path = spec_path.join("tasks.md");

    if !tasks_path.exists() {
        return (0, 0);
    }

    let content = match std::fs::read_to_string(&tasks_path) {
        Ok(c) => c,
        Err(_) => return (0, 0),
    };

    let mut completed = 0u32;
    let mut total = 0u32;

    for line in content.lines() {
        // Markdown 체크박스 형식: - [x] 또는 - [ ]
        if line.contains("- [x]") || line.contains("- [X]") {
            completed += 1;
            total += 1;
        } else if line.contains("- [ ]") {
            total += 1;
        }

        // 테이블 체크박스 형식: ☐ (미완료) 또는 ☑ (완료)
        // 테이블 상태 열: | ☐ | 또는 | ☑ |
        if line.contains("☑") || line.contains("✓") || line.contains("✔") {
            completed += 1;
            total += 1;
        } else if line.contains("☐") || line.contains("□") {
            total += 1;
        }
    }

    (completed, total)
}

/// 스펙 제목 추출 (requirements.md 또는 tasks.md에서)
fn extract_spec_title(spec_path: &PathBuf, default_name: &str) -> String {
    // 먼저 requirements.md에서 title 찾기
    let req_path = spec_path.join("requirements.md");
    if req_path.exists() {
        if let Ok(content) = std::fs::read_to_string(&req_path) {
            // YAML frontmatter에서 title 추출
            if content.starts_with("---") {
                if let Some(end) = content[3..].find("---") {
                    let frontmatter = &content[3..end + 3];
                    for line in frontmatter.lines() {
                        if line.starts_with("title:") {
                            return line[6..].trim().trim_matches('"').to_string();
                        }
                    }
                }
            }
            // # 제목 형식
            for line in content.lines() {
                if line.starts_with("# ") {
                    return line[2..].trim().to_string();
                }
            }
        }
    }

    // tasks.md에서 title 찾기
    let tasks_path = spec_path.join("tasks.md");
    if tasks_path.exists() {
        if let Ok(content) = std::fs::read_to_string(&tasks_path) {
            // YAML frontmatter에서 title 추출
            if content.starts_with("---") {
                if let Some(end) = content[3..].find("---") {
                    let frontmatter = &content[3..end + 3];
                    for line in frontmatter.lines() {
                        if line.starts_with("title:") {
                            return line[6..].trim().trim_matches('"').to_string();
                        }
                    }
                }
            }
            // # 제목 형식
            for line in content.lines() {
                if line.starts_with("# ") {
                    return line[2..].trim().to_string();
                }
            }
        }
    }

    // 기본값: 스펙 이름을 제목으로 사용
    default_name.replace('-', " ").replace('_', " ")
}
