//! Sync - 스펙-코드 동기화 검증 모듈
//!
//! 코드에서 GIDO Style 요구사항 ID를 스캔하고 동기화율을 계산합니다.
//!
//! 12-카테고리 시스템:
//! - G-SFR-*: 기능 (Functional)
//! - G-DAR-*: 데이터 (Data)
//! - G-INR-*: 인터페이스 (Interface)
//! - G-COR-*: 제약 (Constraint)
//! - G-PER-*: 성능 (Performance)
//! - G-SER-*: 보안 (Security)
//! - G-TER-*: 테스트 (Test)
//! - G-ACR-*: 접근성 (Accessibility)
//! - G-OPR-*: 운영 (Operations)
//! - G-MNR-*: 유지보수 (Maintenance)
//! - G-USR-*: 사용자경험 (User Experience)
//! - G-SUR-*: 지속가능성 (Sustainability)
//!
//! 서브커맨드:
//! - check: 동기화 상태 검사
//! - report: 상세 동기화 리포트
//! - constitution: 헌법 준수 검증

use clap::Subcommand;
use colored::Colorize;
use regex::Regex;
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::commands::spec::helpers::safe_spec_dir_path;

const SYNC_REQUIREMENT_LINE_PATTERN: &str = r"\*\*\[((G-(SFR|DAR|INR|COR|PER|SER|TER|ACR|OPR|MNR|USR|SUR|FUN|OPS|BIZ|DAT)|REQ|NFR|BIZ|DATA)-[A-Z0-9-]+)\]\*\*\s*(MVP|Core\+?|Product\+?|RFP)?\s*\n?(.*)";
const SYNC_REQUIREMENT_ID_PATTERN: &str = r"(G-(SFR|DAR|INR|COR|PER|SER|TER|ACR|OPR|MNR|USR|SUR|FUN|OPS|BIZ|DAT)|REQ|NFR|BIZ|DATA)-[A-Z0-9-]+";

fn sync_regex(pattern: &str, label: &str) -> Result<Regex, String> {
    Regex::new(pattern).map_err(|e| format!("{label} 정규식 컴파일 실패: {e}"))
}

fn requirement_line_regex() -> Result<Regex, String> {
    sync_regex(SYNC_REQUIREMENT_LINE_PATTERN, "요구사항")
}

fn requirement_id_regex() -> Result<Regex, String> {
    sync_regex(SYNC_REQUIREMENT_ID_PATTERN, "요구사항 ID")
}

/// Sync 액션
#[derive(Subcommand, Clone)]
pub enum SyncAction {
    /// 동기화 상태 검사
    Check {
        /// 스펙 이름 (없으면 전체)
        name: Option<String>,

        /// 코드 경로 (기본: src/)
        #[arg(short, long, default_value = "src")]
        path: String,

        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,
    },
    /// 상세 동기화 리포트
    Report {
        /// 스펙 이름 (필수)
        name: String,

        /// 코드 경로 (기본: src/)
        #[arg(short, long, default_value = "src")]
        path: String,

        /// 출력 파일
        #[arg(short, long)]
        output: Option<String>,
    },
    /// 헌법 준수 검증
    Constitution {
        /// 특정 스펙만 검증
        name: Option<String>,

        /// 누락된 필수 요구사항 자동 삽입
        #[arg(long)]
        fix: bool,

        /// JSON 형식 출력
        #[arg(long)]
        json: bool,

        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,
    },
}

/// 요구사항 정보
#[derive(Debug, Clone)]
struct Requirement {
    id: String,
    description: String,
    source_file: String,
    tier: String,
}

/// 코드 참조 정보
#[derive(Debug, Clone)]
struct CodeReference {
    req_id: String,
    file: String,
    line: usize,
    context: String,
}

/// 헌법 위반 정보
#[derive(Debug, Clone, Serialize)]
struct ConstitutionViolation {
    spec_id: String,
    spec_path: String,
    violation: ViolationType,
    severity: ViolationSeverity,
    auto_fixable: bool,
    message: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
enum ViolationType {
    MissingGCorConst,
    MissingGSerAi,
    MissingGSerPii,
    InvalidReqFormat,
    MissingRfc2119Keyword,
    InvalidTierMarker,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "lowercase")]
enum ViolationSeverity {
    Critical,
    High,
    Medium,
}

/// 헌법 검증 결과
#[derive(Debug, Serialize)]
struct ConstitutionResult {
    specs_checked: usize,
    compliance_rate: f64,
    violations: Vec<ConstitutionViolation>,
    warnings: Vec<String>,
}

fn json_pretty_string<T: Serialize>(value: &T) -> Result<String, String> {
    serde_json::to_string_pretty(value).map_err(|e| format!("JSON 직렬화 실패: {}", e))
}

/// 스펙 메타데이터
#[derive(Debug, Clone)]
struct SpecMetadata {
    spec_id: String,
    title: String,
    tier: String,
    tags: Vec<String>,
    path: PathBuf,
}

/// Sync 명령어 핸들러
pub fn handle_sync(action: SyncAction) -> Result<(), String> {
    match action {
        SyncAction::Check {
            name,
            path,
            verbose,
        } => handle_check(name.as_deref(), &path, verbose),
        SyncAction::Report { name, path, output } => handle_report(&name, &path, output.as_deref()),
        SyncAction::Constitution {
            name,
            fix,
            json,
            verbose,
        } => handle_constitution(name.as_deref(), fix, json, verbose),
    }
}

/// 스펙 디렉토리 찾기 (.gido/specs 또는 .gido/specs)
fn find_spec_dir() -> Result<PathBuf, String> {
    let specs = crate::gido_paths::specs_dir();
    if specs.exists() {
        return Ok(specs);
    }

    Err("스펙 디렉토리를 찾을 수 없습니다.".to_string())
}

fn handle_check(name: Option<&str>, code_path: &str, verbose: bool) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       🔄 스펙-코드 동기화 검사".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let spec_dir = find_spec_dir()?;
    println!("  {} 스펙 디렉토리: {}", "📁".cyan(), spec_dir.display());

    // 1. 스펙에서 요구사항 ID 수집
    let specs = if let Some(n) = name {
        vec![n.to_string()]
    } else {
        collect_spec_names(&spec_dir)?
    };

    if specs.is_empty() {
        println!("\n  {} 등록된 스펙이 없습니다.", "ℹ️".blue());
        return Ok(());
    }

    let mut all_requirements: Vec<Requirement> = Vec::new();
    for spec_name in &specs {
        let reqs = extract_requirements(&spec_dir, spec_name)?;
        all_requirements.extend(reqs);
    }

    println!("\n  {} 스펙: {} 개", "📜".cyan(), specs.len());
    println!("  {} 요구사항: {} 개", "📋".cyan(), all_requirements.len());

    // 2. 코드에서 요구사항 ID 참조 검색
    let code_refs = scan_code_for_requirements(code_path, &all_requirements)?;

    println!("  {} 코드 참조: {} 개", "💻".cyan(), code_refs.len());

    // 3. 동기화율 계산
    let implemented_ids: HashSet<String> = code_refs.iter().map(|r| r.req_id.clone()).collect();
    let all_ids: HashSet<String> = all_requirements.iter().map(|r| r.id.clone()).collect();

    let sync_rate = if all_ids.is_empty() {
        100.0
    } else {
        (implemented_ids.len() as f64 / all_ids.len() as f64) * 100.0
    };

    // 4. 결과 출력
    println!("\n  {}", "📊 동기화 현황".yellow());
    println!("  {}", "─".repeat(40));

    let status_icon = if sync_rate >= 90.0 {
        "🟢"
    } else if sync_rate >= 70.0 {
        "⚠️"
    } else {
        "❌"
    };

    let rate_color = if sync_rate >= 90.0 {
        format!("{:.1}%", sync_rate).green()
    } else if sync_rate >= 70.0 {
        format!("{:.1}%", sync_rate).yellow()
    } else {
        format!("{:.1}%", sync_rate).red()
    };

    println!("    {} 동기화율: {}", status_icon, rate_color);
    println!(
        "    구현됨: {} / {} 요구사항",
        implemented_ids.len(),
        all_ids.len()
    );

    // 미구현 요구사항
    let unimplemented: Vec<_> = all_ids.difference(&implemented_ids).collect();
    if !unimplemented.is_empty() {
        println!("\n  {}", "❌ 미구현 요구사항".yellow());
        println!("  {}", "─".repeat(40));
        for id in unimplemented.iter().take(10) {
            println!("    • {}", id.red());
        }
        if unimplemented.len() > 10 {
            println!("    ... 외 {} 개", unimplemented.len() - 10);
        }
    }

    // 상세 출력
    if verbose && !code_refs.is_empty() {
        println!("\n  {}", "📍 코드 참조 위치".yellow());
        println!("  {}", "─".repeat(40));
        for r in code_refs.iter().take(15) {
            println!("    {} @ {}:{}", r.req_id.cyan(), r.file, r.line);
            if !r.context.is_empty() {
                let ctx = if r.context.len() > 50 {
                    format!("{}...", &r.context[..50])
                } else {
                    r.context.clone()
                };
                println!("      {}", ctx.dimmed());
            }
        }
        if code_refs.len() > 15 {
            println!("    ... 외 {} 개", code_refs.len() - 15);
        }
    }

    // 권장 명령어
    println!("\n  {}", "💡 권장 명령어".yellow());
    println!("  {}", "─".repeat(40));
    println!("    gido sync constitution          # 헌법 준수 검증");
    if sync_rate < 90.0 {
        println!("    gido sync report {} --path {}", specs[0], code_path);
    }

    Ok(())
}

fn handle_report(name: &str, code_path: &str, output: Option<&str>) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       📊 동기화 리포트".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let spec_dir = find_spec_dir()?;
    let spec_path = sync_spec_dir_path(&spec_dir, name)?;
    if !spec_path.exists() {
        return Err(format!("스펙이 존재하지 않습니다: {}", name));
    }

    println!("\n  {} 스펙: {}", "📜".cyan(), name.bold());
    println!("  {} 코드 경로: {}", "📁".cyan(), code_path);

    // 요구사항 추출
    let requirements = extract_requirements(&spec_dir, name)?;

    // 코드 참조 검색
    let code_refs = scan_code_for_requirements(code_path, &requirements)?;

    // 요구사항별 참조 맵 생성
    let mut ref_map: HashMap<String, Vec<&CodeReference>> = HashMap::new();
    for r in &code_refs {
        ref_map.entry(r.req_id.clone()).or_default().push(r);
    }

    // 리포트 생성
    let mut report = String::new();
    report.push_str(&format!("# {} 동기화 리포트\n\n", name));
    report.push_str(&format!("- 생성 시간: {}\n", chrono_lite()));
    report.push_str(&format!("- 코드 경로: {}\n", code_path));
    report.push_str(&format!("- 요구사항 수: {}\n", requirements.len()));
    report.push_str(&format!("- 코드 참조 수: {}\n\n", code_refs.len()));

    let implemented_count = ref_map.len();
    let sync_rate = if requirements.is_empty() {
        100.0
    } else {
        (implemented_count as f64 / requirements.len() as f64) * 100.0
    };

    report.push_str(&format!("## 동기화율: {:.1}%\n\n", sync_rate));

    report.push_str("## 요구사항별 상세\n\n");
    for req in &requirements {
        let refs = ref_map.get(&req.id);
        let status = if refs.is_some() { "🟢" } else { "❌" };
        report.push_str(&format!("### {} {}\n\n", status, req.id));
        report.push_str(&format!("> {}\n\n", req.description));

        if let Some(refs) = refs {
            report.push_str("**코드 참조:**\n");
            for r in refs {
                report.push_str(&format!("- `{}:{}`\n", r.file, r.line));
            }
            report.push('\n');
        } else {
            report.push_str("**코드 참조:** 없음\n\n");
        }
    }

    // 출력
    if let Some(out_path) = output {
        fs::write(out_path, &report).map_err(|e| format!("파일 쓰기 실패: {}", e))?;
        println!("\n  {} 리포트 저장: {}", "📄".green(), out_path);
    } else {
        println!("\n{}", report);
    }

    // 콘솔 요약
    println!("  {}", "─".repeat(40));
    println!("  {} 요구사항: {} 개", "📋".cyan(), requirements.len());
    println!("  {} 구현됨: {} 개", "🟢".green(), implemented_count);
    println!(
        "  {} 미구현: {} 개",
        "❌".red(),
        requirements.len() - implemented_count
    );
    println!("  {} 동기화율: {:.1}%", "📊".cyan(), sync_rate);

    Ok(())
}

/// 헌법 준수 검증 핸들러
fn handle_constitution(
    name: Option<&str>,
    fix: bool,
    json: bool,
    verbose: bool,
) -> Result<(), String> {
    if !json {
        println!(
            "\n{}",
            "═══════════════════════════════════════════════".cyan()
        );
        println!("{}", "       ⚖️ 헌법 준수 검증".cyan().bold());
        println!(
            "{}",
            "═══════════════════════════════════════════════".cyan()
        );
    }

    let spec_dir = find_spec_dir()?;

    // 스펙 목록 수집
    let specs = if let Some(n) = name {
        vec![n.to_string()]
    } else {
        collect_spec_names(&spec_dir)?
    };

    if specs.is_empty() {
        if json {
            let result = ConstitutionResult {
                specs_checked: 0,
                compliance_rate: 100.0,
                violations: vec![],
                warnings: vec!["등록된 스펙이 없습니다.".to_string()],
            };
            println!("{}", json_pretty_string(&result)?);
        } else {
            println!("\n  {} 등록된 스펙이 없습니다.", "ℹ️".blue());
        }
        return Ok(());
    }

    if !json {
        println!("\n  {} 스펙 디렉토리: {}", "📁".cyan(), spec_dir.display());
        println!("  {} 검사 대상: {} 개 스펙", "📋".cyan(), specs.len());
    }

    let mut violations: Vec<ConstitutionViolation> = Vec::new();
    let mut warnings: Vec<String> = Vec::new();

    // 각 스펙 검증
    for spec_name in &specs {
        let spec_path = sync_spec_dir_path(&spec_dir, spec_name)?;
        let req_path = spec_path.join("requirements.md");

        if !req_path.exists() {
            warnings.push(format!("{}: requirements.md 파일 없음", spec_name));
            continue;
        }

        let content =
            fs::read_to_string(&req_path).map_err(|e| format!("파일 읽기 실패: {}", e))?;

        // 메타데이터 파싱
        let metadata = parse_spec_metadata(&content, spec_name, &spec_path);

        // 1. G-COR-CONST 검증
        if !content.contains("G-COR-CONST") {
            violations.push(ConstitutionViolation {
                spec_id: spec_name.clone(),
                spec_path: req_path.to_string_lossy().to_string(),
                violation: ViolationType::MissingGCorConst,
                severity: ViolationSeverity::Critical,
                auto_fixable: true,
                message: "G-COR-CONST (헌법 준수) 요구사항 누락".to_string(),
            });
        }

        // 2. AI 사용 스펙의 G-SER-AI 검증
        let ai_tags = ["ai", "llm", "prompt", "gpt", "claude", "openai"];
        let uses_ai = metadata
            .tags
            .iter()
            .any(|t| ai_tags.iter().any(|ai| t.to_lowercase().contains(ai)));

        if uses_ai && !content.contains("G-SER-AI") {
            violations.push(ConstitutionViolation {
                spec_id: spec_name.clone(),
                spec_path: req_path.to_string_lossy().to_string(),
                violation: ViolationType::MissingGSerAi,
                severity: ViolationSeverity::High,
                auto_fixable: true,
                message: format!(
                    "AI 기능 사용 (tags: {:?}) 시 G-SER-AI 요구사항 필요",
                    metadata.tags
                ),
            });
        }

        // 3. 외부 데이터 처리 스펙의 G-SER-PII 검증
        let external_tags = ["external", "api", "user-data", "pii", "personal"];
        let uses_external = metadata.tags.iter().any(|t| {
            external_tags
                .iter()
                .any(|ext| t.to_lowercase().contains(ext))
        });

        if uses_external && !content.contains("G-SER-PII") {
            violations.push(ConstitutionViolation {
                spec_id: spec_name.clone(),
                spec_path: req_path.to_string_lossy().to_string(),
                violation: ViolationType::MissingGSerPii,
                severity: ViolationSeverity::High,
                auto_fixable: true,
                message: format!(
                    "외부 데이터 처리 (tags: {:?}) 시 G-SER-PII 요구사항 필요",
                    metadata.tags
                ),
            });
        }

        // 4. RFC 2119 키워드 검증
        let has_rfc2119 = content.contains("**MUST**")
            || content.contains("**SHALL**")
            || content.contains("**SHOULD**")
            || content.contains("**MAY**");

        if !has_rfc2119 {
            violations.push(ConstitutionViolation {
                spec_id: spec_name.clone(),
                spec_path: req_path.to_string_lossy().to_string(),
                violation: ViolationType::MissingRfc2119Keyword,
                severity: ViolationSeverity::Medium,
                auto_fixable: false,
                message: "RFC 2119 키워드 (MUST/SHOULD/MAY) 미사용".to_string(),
            });
        }

        // 5. 티어 마커 검증
        let has_tier_marker = content.contains("🟢")
            || content.contains("🔵")
            || content.contains("🟡")
            || content.contains("🔴");

        if !has_tier_marker {
            violations.push(ConstitutionViolation {
                spec_id: spec_name.clone(),
                spec_path: req_path.to_string_lossy().to_string(),
                violation: ViolationType::InvalidTierMarker,
                severity: ViolationSeverity::Medium,
                auto_fixable: false,
                message: "티어 마커 (🟢MVP/🔵Core/🟡Product/🔴RFP) 미사용".to_string(),
            });
        }

        if verbose && !json {
            let status = if violations.iter().any(|v| v.spec_id == *spec_name) {
                "❌".red()
            } else {
                "🟢".green()
            };
            println!("  {} {}", status, spec_name);
        }
    }

    // 준수율 계산
    let compliant_specs = specs.len()
        - violations
            .iter()
            .filter(|v| matches!(v.severity, ViolationSeverity::Critical))
            .map(|v| v.spec_id.clone())
            .collect::<HashSet<_>>()
            .len();

    let compliance_rate = if specs.is_empty() {
        100.0
    } else {
        (compliant_specs as f64 / specs.len() as f64) * 100.0
    };

    let result = ConstitutionResult {
        specs_checked: specs.len(),
        compliance_rate,
        violations: violations.clone(),
        warnings: warnings.clone(),
    };

    // JSON 출력
    if json {
        println!("{}", json_pretty_string(&result)?);
        return Ok(());
    }

    // 결과 출력
    println!("\n  {}", "📊 헌법 준수 현황".yellow());
    println!("  {}", "─".repeat(40));

    let status_icon = if compliance_rate >= 100.0 {
        "🟢"
    } else if compliance_rate >= 80.0 {
        "⚠️"
    } else {
        "❌"
    };

    let rate_color = if compliance_rate >= 100.0 {
        format!("{:.1}%", compliance_rate).green()
    } else if compliance_rate >= 80.0 {
        format!("{:.1}%", compliance_rate).yellow()
    } else {
        format!("{:.1}%", compliance_rate).red()
    };

    println!("    {} 헌법 준수율: {}", status_icon, rate_color);
    println!("    검사됨: {} 스펙", specs.len());

    // 위반 사항 출력
    if !violations.is_empty() {
        println!("\n  {}", "❌ 위반 사항".red().bold());
        println!("  {}", "─".repeat(40));

        let critical: Vec<_> = violations
            .iter()
            .filter(|v| matches!(v.severity, ViolationSeverity::Critical))
            .collect();
        let high: Vec<_> = violations
            .iter()
            .filter(|v| matches!(v.severity, ViolationSeverity::High))
            .collect();
        let medium: Vec<_> = violations
            .iter()
            .filter(|v| matches!(v.severity, ViolationSeverity::Medium))
            .collect();

        if !critical.is_empty() {
            println!("\n    {} Critical ({} 건)", "🔴".red(), critical.len());
            for v in critical.iter().take(5) {
                println!("      • {}: {}", v.spec_id.red(), v.message);
            }
            if critical.len() > 5 {
                println!("      ... 외 {} 건", critical.len() - 5);
            }
        }

        if !high.is_empty() {
            println!("\n    {} High ({} 건)", "🟠".yellow(), high.len());
            for v in high.iter().take(5) {
                println!("      • {}: {}", v.spec_id.yellow(), v.message);
            }
            if high.len() > 5 {
                println!("      ... 외 {} 건", high.len() - 5);
            }
        }

        if !medium.is_empty() {
            println!("\n    {} Medium ({} 건)", "🟡".cyan(), medium.len());
            for v in medium.iter().take(5) {
                println!("      • {}: {}", v.spec_id.cyan(), v.message);
            }
            if medium.len() > 5 {
                println!("      ... 외 {} 건", medium.len() - 5);
            }
        }
    }

    // 자동 수정
    if fix {
        let fixable: Vec<_> = violations.iter().filter(|v| v.auto_fixable).collect();
        if fixable.is_empty() {
            println!("\n  {} 자동 수정 가능한 위반 사항 없음", "ℹ️".blue());
        } else {
            println!("\n  {}", "🔧 자동 수정 중...".yellow());
            let mut fixed_count = 0;

            for v in fixable {
                let result = apply_fix(v);
                if result.is_ok() {
                    fixed_count += 1;
                    println!("    {} {} - {:?}", "🟢".green(), v.spec_id, v.violation);
                } else {
                    println!("    {} {} - 수정 실패", "❌".red(), v.spec_id);
                }
            }

            println!(
                "\n  {} {} 개 위반 사항 수정 완료",
                "🟢".green(),
                fixed_count
            );
        }
    } else if violations.iter().any(|v| v.auto_fixable) {
        println!("\n  {}", "💡 자동 수정 가능".yellow());
        println!("  {}", "─".repeat(40));
        println!("    gido sync constitution --fix");
    }

    // 경고 출력
    if !warnings.is_empty() {
        println!("\n  {}", "⚠️ 경고".yellow());
        for w in &warnings {
            println!("    • {}", w);
        }
    }

    Ok(())
}

/// 스펙 메타데이터 파싱
fn parse_spec_metadata(content: &str, spec_id: &str, path: &Path) -> SpecMetadata {
    let mut title = spec_id.to_string();
    let mut tier = "core".to_string();
    let mut tags: Vec<String> = Vec::new();

    // YAML frontmatter 파싱 (간단한 정규식 사용)
    if let Some(start) = content.find("---") {
        if let Some(end) = content[start + 3..].find("---") {
            let yaml = &content[start + 3..start + 3 + end];

            // title 추출
            if let Some(cap) = Regex::new(r#"title:\s*"?([^"\n]+)"?"#)
                .ok()
                .and_then(|re| re.captures(yaml))
            {
                title = cap[1].trim().to_string();
            }

            // tier 추출
            if let Some(cap) = Regex::new(r#"tier:\s*"?([^"\n]+)"?"#)
                .ok()
                .and_then(|re| re.captures(yaml))
            {
                tier = cap[1].trim().to_string();
            }

            // tags 추출
            if let Some(cap) = Regex::new(r#"tags:\s*\[([^\]]+)\]"#)
                .ok()
                .and_then(|re| re.captures(yaml))
            {
                let tags_str = &cap[1];
                tags = tags_str
                    .split(',')
                    .map(|s| s.trim().trim_matches('"').to_string())
                    .collect();
            }
        }
    }

    SpecMetadata {
        spec_id: spec_id.to_string(),
        title,
        tier,
        tags,
        path: path.to_path_buf(),
    }
}

/// 위반 사항 자동 수정
fn apply_fix(violation: &ConstitutionViolation) -> Result<(), String> {
    let content =
        fs::read_to_string(&violation.spec_path).map_err(|e| format!("파일 읽기 실패: {}", e))?;

    let new_content = match violation.violation {
        ViolationType::MissingGCorConst => insert_g_cor_const(&content),
        ViolationType::MissingGSerAi => insert_g_ser_ai(&content),
        ViolationType::MissingGSerPii => insert_g_ser_pii(&content),
        _ => return Err("자동 수정 불가".to_string()),
    };

    fs::write(&violation.spec_path, new_content).map_err(|e| format!("파일 쓰기 실패: {}", e))?;

    Ok(())
}

/// G-COR-CONST 섹션 삽입
fn insert_g_cor_const(content: &str) -> String {
    let section = r#"
## 제약 요구사항 (G-COR-*)

### 헌법 준수 (필수)

🟢 **[G-COR-CONST-001]** MVP
시스템은 **MUST** GIDO 헌법 v2.3의 모든 CRITICAL 규칙을 준수해야 한다

"#;

    // "## 수락 기준" 앞에 삽입하거나, 없으면 끝에 추가
    if let Some(pos) = content.find("## 수락 기준") {
        let mut result = content[..pos].to_string();
        result.push_str(section);
        result.push_str("---\n\n");
        result.push_str(&content[pos..]);
        result
    } else if let Some(pos) = content.find("## 변경 이력") {
        let mut result = content[..pos].to_string();
        result.push_str(section);
        result.push_str("---\n\n");
        result.push_str(&content[pos..]);
        result
    } else {
        let mut result = content.to_string();
        result.push_str(section);
        result
    }
}

/// G-SER-AI 섹션 삽입
fn insert_g_ser_ai(content: &str) -> String {
    let section = r#"
### AI 투명성 (G-SER-AI-*) - 헌법 KLAW 준수

🟢 **[G-SER-AI-001]** MVP
WHEN AI가 콘텐츠를 생성하면, 시스템은 **MUST** AI 생성 표시를 포함해야 한다

🔵 **[G-SER-AI-002]** Core+
WHEN AI가 콘텐츠를 생성하면, 시스템은 **SHOULD** 투명성 메타데이터를 포함해야 한다

"#;

    // G-SER 섹션 찾아서 삽입
    if let Some(pos) = content.find("## 보안 요구사항") {
        // 다음 섹션 찾기
        let rest = &content[pos..];
        if let Some(next_section) = rest[1..].find("\n## ") {
            let insert_pos = pos + 1 + next_section;
            let mut result = content[..insert_pos].to_string();
            result.push_str(section);
            result.push_str(&content[insert_pos..]);
            return result;
        }
    }

    // G-COR 섹션 앞에 삽입
    if let Some(pos) = content.find("## 제약 요구사항") {
        let mut result = content[..pos].to_string();
        result.push_str("## 보안 요구사항 (G-SER-*)\n");
        result.push_str(section);
        result.push_str("---\n\n");
        result.push_str(&content[pos..]);
        return result;
    }

    // 끝에 추가
    let mut result = content.to_string();
    result.push_str("\n## 보안 요구사항 (G-SER-*)\n");
    result.push_str(section);
    result
}

/// G-SER-PII 섹션 삽입
fn insert_g_ser_pii(content: &str) -> String {
    let section = r#"
### 개인정보 보호 (G-SER-PII-*) - 헌법 KLAW 준수

🟢 **[G-SER-PII-001]** MVP
WHEN 외부 데이터를 처리하면, 시스템은 **MUST** PII 경고를 표시해야 한다

🔵 **[G-SER-PII-002]** Core+
시스템은 **SHOULD** 민감 정보 자동 마스킹 옵션을 제공해야 한다

"#;

    // G-SER 섹션 찾아서 삽입
    if let Some(pos) = content.find("## 보안 요구사항") {
        let rest = &content[pos..];
        if let Some(next_section) = rest[1..].find("\n## ") {
            let insert_pos = pos + 1 + next_section;
            let mut result = content[..insert_pos].to_string();
            result.push_str(section);
            result.push_str(&content[insert_pos..]);
            return result;
        }
    }

    // G-COR 섹션 앞에 삽입
    if let Some(pos) = content.find("## 제약 요구사항") {
        let mut result = content[..pos].to_string();
        result.push_str("## 보안 요구사항 (G-SER-*)\n");
        result.push_str(section);
        result.push_str("---\n\n");
        result.push_str(&content[pos..]);
        return result;
    }

    let mut result = content.to_string();
    result.push_str("\n## 보안 요구사항 (G-SER-*)\n");
    result.push_str(section);
    result
}

/// 스펙 디렉토리에서 스펙 이름 목록 수집
fn collect_spec_names(spec_dir: &PathBuf) -> Result<Vec<String>, String> {
    let mut names = Vec::new();
    if let Ok(entries) = fs::read_dir(spec_dir) {
        for entry in entries.filter_map(|e| e.ok()) {
            if entry.path().is_dir() {
                if let Some(name) = entry.file_name().to_str() {
                    // README.md, _template 등 제외
                    if !name.starts_with('_') && !name.starts_with('.') {
                        names.push(name.to_string());
                    }
                }
            }
        }
    }
    names.sort();
    Ok(names)
}

fn sync_spec_dir_path(spec_dir: &Path, name: &str) -> Result<PathBuf, String> {
    safe_spec_dir_path(spec_dir, name)
        .map_err(|_| format!("유효하지 않은 스펙 이름입니다: {}", name))
}

/// requirements.md에서 요구사항 ID 추출
/// 12-카테고리 시스템 지원
fn extract_requirements(spec_dir: &Path, name: &str) -> Result<Vec<Requirement>, String> {
    let req_path = sync_spec_dir_path(spec_dir, name)?.join("requirements.md");
    if !req_path.exists() {
        return Ok(Vec::new());
    }

    let content = fs::read_to_string(&req_path).map_err(|e| format!("파일 읽기 실패: {}", e))?;

    // 12-카테고리 + Legacy 패턴 지원
    // 12-카테고리: G-SFR, G-DAR, G-INR, G-COR, G-PER, G-SER, G-TER, G-ACR, G-OPR, G-MNR, G-USR, G-SUR
    // Legacy: G-FUN, G-OPS, G-BIZ, G-DAT, REQ, NFR, BIZ, DATA
    let re = requirement_line_regex()?;

    let mut requirements = Vec::new();

    for cap in re.captures_iter(&content) {
        requirements.push(Requirement {
            id: cap[1].to_string(),
            tier: cap.get(4).map_or("", |m| m.as_str()).to_string(),
            description: cap.get(5).map_or("", |m| m.as_str()).trim().to_string(),
            source_file: req_path.to_string_lossy().to_string(),
        });
    }

    Ok(requirements)
}

/// 코드에서 요구사항 ID 참조 검색
fn scan_code_for_requirements(
    path: &str,
    requirements: &[Requirement],
) -> Result<Vec<CodeReference>, String> {
    let mut refs = Vec::new();
    let path = PathBuf::from(path);

    if !path.exists() {
        return Ok(refs);
    }

    let id_pattern: HashSet<String> = requirements.iter().map(|r| r.id.clone()).collect();

    // 12-카테고리 + Legacy 패턴
    let re = requirement_id_regex()?;

    scan_directory_recursive(&path, &re, &id_pattern, &mut refs)?;

    Ok(refs)
}

fn scan_directory_recursive(
    dir: &PathBuf,
    re: &Regex,
    valid_ids: &HashSet<String>,
    refs: &mut Vec<CodeReference>,
) -> Result<(), String> {
    if !dir.is_dir() {
        return Ok(());
    }

    let entries = fs::read_dir(dir).map_err(|e| format!("디렉토리 읽기 실패: {}", e))?;

    for entry in entries.filter_map(|e| e.ok()) {
        let path = entry.path();

        if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            if name.starts_with('.') || name == "node_modules" || name == "target" || name == "dist"
            {
                continue;
            }
        }

        if path.is_dir() {
            scan_directory_recursive(&path, re, valid_ids, refs)?;
        } else if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            if matches!(
                ext,
                "rs" | "ts"
                    | "tsx"
                    | "js"
                    | "jsx"
                    | "py"
                    | "go"
                    | "java"
                    | "kt"
                    | "swift"
                    | "c"
                    | "cpp"
                    | "h"
            ) {
                scan_file(&path, re, valid_ids, refs)?;
            }
        }
    }

    Ok(())
}

fn scan_file(
    path: &PathBuf,
    re: &Regex,
    valid_ids: &HashSet<String>,
    refs: &mut Vec<CodeReference>,
) -> Result<(), String> {
    let content = match fs::read_to_string(path) {
        Ok(c) => c,
        Err(_) => return Ok(()),
    };

    for (line_num, line) in content.lines().enumerate() {
        for cap in re.captures_iter(line) {
            let id = cap[0].to_string();
            if valid_ids.contains(&id) {
                refs.push(CodeReference {
                    req_id: id,
                    file: path.to_string_lossy().to_string(),
                    line: line_num + 1,
                    context: line.trim().to_string(),
                });
            }
        }
    }

    Ok(())
}

fn chrono_lite() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let secs = duration.as_secs();
    format!("{}", secs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requirement_regexes_match_expected_inputs() -> Result<(), String> {
        let requirement_line = requirement_line_regex()?;
        let requirement_id = requirement_id_regex()?;

        assert!(requirement_line.is_match(
            "**[G-SFR-AUTH-001]** MVP\nWHEN 사용자가 로그인하면 시스템은 MUST 토큰을 발급한다."
        ));
        assert!(requirement_id.is_match("src/auth.rs // G-SFR-AUTH-001"));

        Ok(())
    }

    #[test]
    fn json_pretty_string_serializes_constitution_result() -> Result<(), String> {
        let result = ConstitutionResult {
            specs_checked: 1,
            compliance_rate: 100.0,
            violations: vec![],
            warnings: vec![],
        };

        let json = json_pretty_string(&result)?;

        assert!(json.contains("\"specs_checked\": 1"));
        Ok(())
    }

    #[test]
    fn sync_spec_dir_path_rejects_traversal_names() {
        let dir = tempfile::tempdir().unwrap();

        for spec_name in ["", "../outside", "spec/../../outside", "/tmp/outside"] {
            assert!(sync_spec_dir_path(dir.path(), spec_name).is_err());
        }
    }
}
