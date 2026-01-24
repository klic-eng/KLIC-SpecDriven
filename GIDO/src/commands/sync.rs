//! Sync - 스펙-코드 동기화 검증 모듈
//!
//! 코드에서 GIDO Style 요구사항 ID를 스캔하고 동기화율을 계산합니다.
//! - G-FUN-*: 기능 요구사항 (Functional)
//! - G-OPS-*: 비기능/운영 요구사항 (Operational/Quality)
//! - G-BIZ-*: 비즈니스 로직 (Business Logic)
//! - G-DAT-*: 데이터 스키마 (Data Schema)
//!
//! 서브커맨드:
//! - check: 동기화 상태 검사
//! - report: 상세 동기화 리포트

use clap::Subcommand;
use colored::Colorize;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::PathBuf;
use regex::Regex;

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
}

/// 요구사항 정보
#[derive(Debug, Clone)]
struct Requirement {
    id: String,
    description: String,
    source_file: String,
}

/// 코드 참조 정보
#[derive(Debug, Clone)]
struct CodeReference {
    req_id: String,
    file: String,
    line: usize,
    context: String,
}

/// Sync 명령어 핸들러
pub fn handle_sync(action: SyncAction) -> Result<(), String> {
    match action {
        SyncAction::Check { name, path, verbose } => handle_check(name.as_deref(), &path, verbose),
        SyncAction::Report { name, path, output } => handle_report(&name, &path, output.as_deref()),
    }
}

fn handle_check(name: Option<&str>, code_path: &str, verbose: bool) -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       🔄 스펙-코드 동기화 검사".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    let spec_dir = PathBuf::from(".specs");
    if !spec_dir.exists() {
        return Err(".specs 디렉토리가 존재하지 않습니다. gido spec new 로 스펙을 먼저 생성하세요.".to_string());
    }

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
        "✅"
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
    println!("    구현됨: {} / {} 요구사항", implemented_ids.len(), all_ids.len());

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
    if sync_rate < 90.0 {
        println!("    gido sync report {} --path {}", specs[0], code_path);
        println!("    gido gap analyze {}             # 갭 분석", specs[0]);
    }
    println!("    gido amen {} --iterate           # 자동 구현", specs[0]);

    // AI 지원 안내
    println!("\n  {}", "🤖 AI 지원 동기화".cyan());
    println!("  {}", "─".repeat(40));
    println!("    Claude Code에서 /gido:sync 실행");
    println!("    → CLI가 추출한 {} 요구사항, {} 참조 데이터를 AI가 분석", all_requirements.len(), code_refs.len());
    println!("    → 미구현 요구사항 자동 구현 제안");

    Ok(())
}

fn handle_report(name: &str, code_path: &str, output: Option<&str>) -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       📊 동기화 리포트".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    let spec_dir = PathBuf::from(".specs");
    let spec_path = spec_dir.join(name);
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
        let status = if refs.is_some() { "✅" } else { "❌" };
        report.push_str(&format!("### {} {}\n\n", status, req.id));
        report.push_str(&format!("> {}\n\n", req.description));

        if let Some(refs) = refs {
            report.push_str("**코드 참조:**\n");
            for r in refs {
                report.push_str(&format!("- `{}:{}`\n", r.file, r.line));
            }
            report.push_str("\n");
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
    println!("  {} 구현됨: {} 개", "✅".green(), implemented_count);
    println!("  {} 미구현: {} 개", "❌".red(), requirements.len() - implemented_count);
    println!("  {} 동기화율: {:.1}%", "📊".cyan(), sync_rate);

    Ok(())
}

/// 스펙 디렉토리에서 스펙 이름 목록 수집
fn collect_spec_names(spec_dir: &PathBuf) -> Result<Vec<String>, String> {
    let mut names = Vec::new();
    if let Ok(entries) = fs::read_dir(spec_dir) {
        for entry in entries.filter_map(|e| e.ok()) {
            if entry.path().is_dir() {
                if let Some(name) = entry.file_name().to_str() {
                    names.push(name.to_string());
                }
            }
        }
    }
    Ok(names)
}

/// requirements.md에서 요구사항 ID 추출
/// GIDO Style: G-FUN-*, G-OPS-*, G-BIZ-*, G-DAT-*
/// Legacy: REQ-*, NFR-*, BIZ-*, DATA-*
fn extract_requirements(spec_dir: &PathBuf, name: &str) -> Result<Vec<Requirement>, String> {
    let req_path = spec_dir.join(name).join("requirements.md");
    if !req_path.exists() {
        return Ok(Vec::new());
    }

    let content = fs::read_to_string(&req_path)
        .map_err(|e| format!("파일 읽기 실패: {}", e))?;

    // GIDO Style + Legacy 패턴 지원
    // GIDO: G-FUN-001, G-OPS-PERF-001, G-BIZ-AUTH-001, G-DAT-USER-001
    // Legacy: REQ-001, NFR-001, BIZ-001, DATA-001
    let re = Regex::new(r"\*\*((G-(FUN|OPS|BIZ|DAT)|REQ|NFR|BIZ|DATA)-[A-Z0-9-]+)\*\*[:\s]*(.*)").unwrap();
    let mut requirements = Vec::new();

    for cap in re.captures_iter(&content) {
        requirements.push(Requirement {
            id: cap[1].to_string(),
            description: cap.get(4).map_or("", |m| m.as_str()).to_string(),
            source_file: req_path.to_string_lossy().to_string(),
        });
    }

    Ok(requirements)
}

/// 코드에서 요구사항 ID 참조 검색
/// GIDO Style + Legacy 패턴 모두 지원
fn scan_code_for_requirements(path: &str, requirements: &[Requirement]) -> Result<Vec<CodeReference>, String> {
    let mut refs = Vec::new();
    let path = PathBuf::from(path);

    if !path.exists() {
        return Ok(refs);
    }

    // 요구사항 ID 패턴
    // GIDO Style: G-FUN-xxx, G-OPS-xxx, G-BIZ-xxx, G-DAT-xxx
    // Legacy: REQ-xxx, NFR-xxx, BIZ-xxx, DATA-xxx
    let id_pattern: HashSet<String> = requirements.iter().map(|r| r.id.clone()).collect();
    let re = Regex::new(r"(G-(FUN|OPS|BIZ|DAT)|REQ|NFR|BIZ|DATA)-[A-Z0-9-]+").unwrap();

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

        // 숨김 폴더, node_modules, target 등 제외
        if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            if name.starts_with('.') || name == "node_modules" || name == "target" || name == "dist" {
                continue;
            }
        }

        if path.is_dir() {
            scan_directory_recursive(&path, re, valid_ids, refs)?;
        } else if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            // 코드 파일만 검색
            if matches!(ext, "rs" | "ts" | "tsx" | "js" | "jsx" | "py" | "go" | "java" | "kt" | "swift" | "c" | "cpp" | "h") {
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
        Err(_) => return Ok(()), // 바이너리 파일 등 무시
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

/// 간단한 타임스탬프 (외부 crate 없이)
fn chrono_lite() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let secs = duration.as_secs();
    // 간단히 Unix timestamp만 출력
    format!("{}", secs)
}
