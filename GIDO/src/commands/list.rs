//! List - 스펙 목록 모듈
//!
//! 프로젝트의 모든 스펙을 목록으로 표시합니다.
//! GIDO Style ID: G-FUN-*, G-OPS-*, G-BIZ-*, G-DAT-*
//!
//! 서브커맨드:
//! - all: 전체 목록
//! - recent: 최근 수정된 스펙
//! - stats: 통계 정보

use clap::Subcommand;
use colored::Colorize;
use regex::Regex;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

const FUNCTIONAL_REQUIREMENT_PATTERN: &str =
    r"\*\*\[?(G-SFR|G-FUN|G-BIZ|G-SIR|G-DAR|G-ECR|REQ|BIZ)-[A-Z0-9-]+\]?\*\*";
const NON_FUNCTIONAL_REQUIREMENT_PATTERN: &str = r"\*\*\[?(G-PER|G-SER|G-QUR|G-STR|G-COR|G-UIR|G-TER|G-PMR|G-PSR|G-SNR|G-BIR|G-OPS|G-DAT|NFR|DATA)-[A-Z0-9-]+\]?\*\*";

fn compile_list_regex(pattern: &str) -> Result<Regex, regex::Error> {
    Regex::new(pattern)
}

/// List 액션
#[derive(Subcommand, Clone)]
pub enum ListAction {
    /// 전체 스펙 목록
    All {
        /// 상세 정보 포함
        #[arg(short, long)]
        verbose: bool,

        /// JSON 출력
        #[arg(long)]
        json: bool,

        /// 상태 필터 (draft, active, completed)
        #[arg(short, long)]
        status: Option<String>,
    },
    /// 최근 수정된 스펙
    Recent {
        /// 최대 개수
        #[arg(short, long, default_value = "5")]
        limit: usize,
    },
    /// 통계 정보
    Stats {
        /// 상세 통계
        #[arg(short, long)]
        detailed: bool,
    },
}

/// 스펙 정보
#[derive(Debug, Clone)]
struct SpecInfo {
    name: String,
    status: String,
    requirements_count: usize,
    nfr_count: usize,
    has_design: bool,
    has_tasks: bool,
    modified_time: Option<u64>,
}

/// List 명령어 핸들러
pub fn handle_list(action: ListAction) -> Result<(), String> {
    match action {
        ListAction::All {
            verbose,
            json,
            status,
        } => handle_all(verbose, json, status.as_deref()),
        ListAction::Recent { limit } => handle_recent(limit),
        ListAction::Stats { detailed } => handle_stats(detailed),
    }
}

fn handle_all(verbose: bool, json: bool, status_filter: Option<&str>) -> Result<(), String> {
    let spec_dir = crate::gido_paths::specs_dir();
    if !spec_dir.exists() {
        if json {
            println!("{{\"specs\": [], \"count\": 0}}");
        } else {
            println!("\n  {} 스펙 디렉토리가 존재하지 않습니다.", "ℹ️".blue());
        }
        return Ok(());
    }

    let specs = collect_spec_info(&spec_dir)?;

    // 상태 필터 적용
    let filtered_specs: Vec<_> = if let Some(filter) = status_filter {
        specs
            .iter()
            .filter(|s| s.status.to_lowercase() == filter.to_lowercase())
            .cloned()
            .collect()
    } else {
        specs.clone()
    };

    if json {
        print_json(&filtered_specs);
        return Ok(());
    }

    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       📋 스펙 목록".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    if filtered_specs.is_empty() {
        if status_filter.is_some() {
            println!("\n  {} 해당 상태의 스펙이 없습니다.", "ℹ️".blue());
        } else {
            println!("\n  {} 등록된 스펙이 없습니다.", "ℹ️".blue());
            println!(
                "  {} gido spec new <name> 으로 새 스펙을 생성하세요.",
                "💡".yellow()
            );
        }
        return Ok(());
    }

    if verbose {
        print_verbose_list(&filtered_specs);
    } else {
        print_compact_list(&filtered_specs);
    }

    // 요약
    println!("\n  {}", "─".repeat(40));
    println!("  {} 총 {} 개 스펙", "📊".cyan(), filtered_specs.len());

    // 상태별 카운트
    let status_counts = count_by_status(&filtered_specs);
    if !status_counts.is_empty() {
        print!("  ");
        for (status, count) in status_counts {
            let icon = status_icon(&status);
            print!(" {} {}: {} ", icon, status, count);
        }
        println!();
    }

    Ok(())
}

fn handle_recent(limit: usize) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       🕐 최근 수정된 스펙".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let spec_dir = crate::gido_paths::specs_dir();
    if !spec_dir.exists() {
        println!("\n  {} 스펙 디렉토리가 존재하지 않습니다.", "ℹ️".blue());
        return Ok(());
    }

    let mut specs = collect_spec_info(&spec_dir)?;

    // 수정 시간으로 정렬 (최신 먼저)
    specs.sort_by_key(|spec| std::cmp::Reverse(spec.modified_time));

    let recent: Vec<_> = specs.into_iter().take(limit).collect();

    if recent.is_empty() {
        println!("\n  {} 등록된 스펙이 없습니다.", "ℹ️".blue());
        return Ok(());
    }

    println!("\n  {}", "📋 최근 수정".yellow());
    println!("  {}", "─".repeat(50));
    println!(
        "    {:<20} {:<10} {:>10}",
        "스펙".dimmed(),
        "상태".dimmed(),
        "요구사항".dimmed()
    );
    println!("  {}", "─".repeat(50));

    for spec in &recent {
        let status_icon = status_icon(&spec.status);
        let status_colored = status_colored(&spec.status);
        let req_count = spec.requirements_count + spec.nfr_count;

        println!(
            "    {} {:<18} {:<10} {:>10}",
            status_icon, spec.name, status_colored, req_count
        );
    }

    println!(
        "\n  {} 총 {} 개 표시 (전체 {} 개 중)",
        "ℹ️".blue(),
        recent.len(),
        limit
    );

    Ok(())
}

fn handle_stats(detailed: bool) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       📊 스펙 통계".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let spec_dir = crate::gido_paths::specs_dir();
    if !spec_dir.exists() {
        println!("\n  {} 스펙 디렉토리가 존재하지 않습니다.", "ℹ️".blue());
        return Ok(());
    }

    let specs = collect_spec_info(&spec_dir)?;

    if specs.is_empty() {
        println!("\n  {} 등록된 스펙이 없습니다.", "ℹ️".blue());
        return Ok(());
    }

    // 기본 통계
    let total_specs = specs.len();
    let total_reqs: usize = specs.iter().map(|s| s.requirements_count).sum();
    let total_nfrs: usize = specs.iter().map(|s| s.nfr_count).sum();
    let specs_with_design = specs.iter().filter(|s| s.has_design).count();
    let specs_with_tasks = specs.iter().filter(|s| s.has_tasks).count();

    println!("\n  {}", "📈 전체 현황".yellow());
    println!("  {}", "─".repeat(40));
    println!("    {} 스펙 수:      {} 개", "📜".cyan(), total_specs);
    println!("    {} G-FUN/G-BIZ:  {} 개", "📋".cyan(), total_reqs); // 기능/비즈니스
    println!("    {} G-OPS/G-DAT:  {} 개", "📋".cyan(), total_nfrs); // 운영/데이터
    println!(
        "    {} 설계 문서:    {}/{} 개",
        "📐".cyan(),
        specs_with_design,
        total_specs
    );
    println!(
        "    {} 태스크 문서:  {}/{} 개",
        "✅".cyan(),
        specs_with_tasks,
        total_specs
    );

    // 상태별 통계
    let status_counts = count_by_status(&specs);
    if !status_counts.is_empty() {
        println!("\n  {}", "📊 상태별 분포".yellow());
        println!("  {}", "─".repeat(40));
        for (status, count) in &status_counts {
            let icon = status_icon(status);
            let percentage = (*count as f64 / total_specs as f64) * 100.0;
            let bar = progress_bar(percentage, 20);
            println!(
                "    {} {:<12} {:>3} ({:>5.1}%) {}",
                icon, status, count, percentage, bar
            );
        }
    }

    // 상세 통계
    if detailed {
        println!("\n  {}", "📋 스펙별 상세".yellow());
        println!("  {}", "─".repeat(60));
        println!(
            "    {:<20} {:<8} {:>6} {:>6} {:>8} {:>8}",
            "스펙".dimmed(),
            "상태".dimmed(),
            "FUN".dimmed(),
            "OPS".dimmed(),
            "설계".dimmed(),
            "태스크".dimmed()
        );
        println!("  {}", "─".repeat(60));

        for spec in &specs {
            let status_colored = status_colored(&spec.status);
            let design = if spec.has_design { "✅" } else { "❌" };
            let tasks = if spec.has_tasks { "✅" } else { "❌" };

            println!(
                "    {:<20} {:<8} {:>6} {:>6} {:>8} {:>8}",
                truncate(&spec.name, 20),
                status_colored,
                spec.requirements_count,
                spec.nfr_count,
                design,
                tasks
            );
        }
    }

    // 완성도 지표
    let completeness = calculate_completeness(&specs);
    println!("\n  {}", "🎯 완성도 지표".yellow());
    println!("  {}", "─".repeat(40));
    println!(
        "    {} 요구사항 정의: {:>5.1}%",
        "📋".cyan(),
        completeness.requirements
    );
    println!(
        "    {} 설계 문서화:   {:>5.1}%",
        "📐".cyan(),
        completeness.design
    );
    println!(
        "    {} 태스크 분해:   {:>5.1}%",
        "✅".cyan(),
        completeness.tasks
    );
    println!(
        "    {} 전체 완성도:   {:>5.1}% {}",
        "📊".cyan(),
        completeness.overall,
        progress_bar(completeness.overall, 15)
    );

    // AI 지원 안내
    println!("\n  {}", "🤖 AI 지원".cyan());
    println!("  {}", "─".repeat(40));
    println!("    Claude Code에서 /gido:list stats 실행");
    println!(
        "    → CLI가 추출한 {} 스펙, {} 요구사항 데이터를 AI가 분석",
        total_specs,
        total_reqs + total_nfrs
    );
    println!("    → 품질 개선 제안, 우선순위 추천");

    Ok(())
}

/// 스펙 정보 수집
fn collect_spec_info(spec_dir: &PathBuf) -> Result<Vec<SpecInfo>, String> {
    let mut specs = Vec::new();

    let entries = fs::read_dir(spec_dir).map_err(|e| format!("디렉토리 읽기 실패: {}", e))?;

    for entry in entries.filter_map(|e| e.ok()) {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }

        let name = entry.file_name().to_string_lossy().to_string();

        // 상태
        let status = get_spec_status(&path);

        // 요구사항 수
        let (req_count, nfr_count) = count_requirements(&path);

        // 설계/태스크 문서 존재 여부
        let has_design = path.join("design.md").exists();
        let has_tasks = path.join("tasks.md").exists();

        // 수정 시간
        let modified_time = get_modified_time(&path);

        specs.push(SpecInfo {
            name,
            status,
            requirements_count: req_count,
            nfr_count,
            has_design,
            has_tasks,
            modified_time,
        });
    }

    Ok(specs)
}

/// 스펙 상태 가져오기
fn get_spec_status(spec_path: &Path) -> String {
    let status_path = spec_path.join("status.toml");
    if let Ok(content) = fs::read_to_string(&status_path) {
        for line in content.lines() {
            if line.starts_with("status") {
                if let Some(value) = line.split('=').nth(1) {
                    // TOML 주석 제거 후 값 추출
                    let value = value.split('#').next().unwrap_or(value);
                    return value.trim().trim_matches('"').to_string();
                }
            }
        }
    }

    // 기본값
    if spec_path.join("requirements.md").exists() {
        "draft".to_string()
    } else {
        "unknown".to_string()
    }
}

/// 요구사항 수 카운트
/// GIDO Standard ID 체계:
///   기능: G-SFR-*, G-FUN-*, G-BIZ-*, G-SIR-*, G-DAR-*, G-ECR-*, REQ-*, BIZ-*
///   비기능: G-PER-*, G-SER-*, G-QUR-*, G-STR-*, G-COR-*, G-UIR-*, G-TER-*,
///           G-PMR-*, G-PSR-*, G-SNR-*, G-BIR-*, G-OPS-*, G-DAT-*, NFR-*, DATA-*
fn count_requirements(spec_path: &Path) -> (usize, usize) {
    let req_path = spec_path.join("requirements.md");
    if !req_path.exists() {
        return (0, 0);
    }

    let content = fs::read_to_string(&req_path).unwrap_or_default();

    // 기능 요구사항: G-SFR, G-FUN, G-BIZ, G-SIR, G-DAR, G-ECR, REQ, BIZ
    let Ok(func_re) = compile_list_regex(FUNCTIONAL_REQUIREMENT_PATTERN) else {
        return (0, 0);
    };
    // 비기능 요구사항: G-PER, G-SER, G-QUR, G-STR, G-COR, G-UIR, G-TER,
    //                  G-PMR, G-PSR, G-SNR, G-BIR, G-OPS, G-DAT, NFR, DATA
    let Ok(nfr_re) = compile_list_regex(NON_FUNCTIONAL_REQUIREMENT_PATTERN) else {
        return (0, 0);
    };

    let req_count = func_re.find_iter(&content).count();
    let nfr_count = nfr_re.find_iter(&content).count();

    (req_count, nfr_count)
}

/// 수정 시간 가져오기
fn get_modified_time(spec_path: &Path) -> Option<u64> {
    let req_path = spec_path.join("requirements.md");
    if let Ok(metadata) = fs::metadata(&req_path) {
        if let Ok(modified) = metadata.modified() {
            if let Ok(duration) = modified.duration_since(std::time::UNIX_EPOCH) {
                return Some(duration.as_secs());
            }
        }
    }
    None
}

/// 컴팩트 목록 출력
fn print_compact_list(specs: &[SpecInfo]) {
    println!("\n  {}", "📋 스펙 목록".yellow());
    println!("  {}", "─".repeat(45));
    println!(
        "    {:<20} {:<10} {:>10}",
        "스펙".dimmed(),
        "상태".dimmed(),
        "요구사항".dimmed()
    );
    println!("  {}", "─".repeat(45));

    for spec in specs {
        let icon = status_icon(&spec.status);
        let status_colored = status_colored(&spec.status);
        let req_count = spec.requirements_count + spec.nfr_count;

        println!(
            "    {} {:<18} {:<10} {:>10}",
            icon,
            truncate(&spec.name, 18),
            status_colored,
            req_count
        );
    }
}

/// 상세 목록 출력
fn print_verbose_list(specs: &[SpecInfo]) {
    println!("\n  {}", "📋 스펙 목록 (상세)".yellow());

    for spec in specs {
        println!("\n  {}", "─".repeat(45));
        let icon = status_icon(&spec.status);
        println!(
            "  {} {} ({})",
            icon,
            spec.name.bold(),
            status_colored(&spec.status)
        );
        println!(
            "    {} 기능 요구사항: {} 개",
            "📋".cyan(),
            spec.requirements_count
        );
        println!("    {} 비기능 요구:  {} 개", "📋".cyan(), spec.nfr_count);
        println!(
            "    {} 설계 문서:    {}",
            "📐".cyan(),
            if spec.has_design { "✅" } else { "❌" }
        );
        println!(
            "    {} 태스크 문서:  {}",
            "✅".cyan(),
            if spec.has_tasks { "✅" } else { "❌" }
        );
    }
}

/// JSON 출력
fn print_json(specs: &[SpecInfo]) {
    print!("{{\"specs\": [");
    for (i, spec) in specs.iter().enumerate() {
        if i > 0 {
            print!(", ");
        }
        print!(
            "{{\"name\": \"{}\", \"status\": \"{}\", \"requirements\": {}, \"nfr\": {}, \"hasDesign\": {}, \"hasTasks\": {}}}",
            spec.name, spec.status, spec.requirements_count, spec.nfr_count, spec.has_design, spec.has_tasks
        );
    }
    println!("], \"count\": {}}}", specs.len());
}

/// 상태별 카운트
fn count_by_status(specs: &[SpecInfo]) -> Vec<(String, usize)> {
    let mut counts: HashMap<String, usize> = HashMap::new();
    for spec in specs {
        *counts.entry(spec.status.clone()).or_insert(0) += 1;
    }
    let mut result: Vec<_> = counts.into_iter().collect();
    result.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
    result
}

/// 상태 아이콘
fn status_icon(status: &str) -> &'static str {
    match status.to_lowercase().as_str() {
        "draft" => "📝",
        "active" => "🚀",
        "completed" => "✅",
        "archived" => "📦",
        _ => "📄",
    }
}

/// 상태 컬러
fn status_colored(status: &str) -> colored::ColoredString {
    match status.to_lowercase().as_str() {
        "draft" => status.yellow(),
        "active" => status.cyan(),
        "completed" => status.green(),
        "archived" => status.dimmed(),
        _ => status.normal(),
    }
}

/// 프로그레스 바
fn progress_bar(percentage: f64, width: usize) -> String {
    let filled = ((percentage / 100.0) * width as f64).round() as usize;
    let empty = width.saturating_sub(filled);
    format!("[{}{}]", "█".repeat(filled), "░".repeat(empty))
}

/// 문자열 자르기
fn truncate(s: &str, max_len: usize) -> String {
    if s.len() > max_len {
        format!("{}...", &s[..max_len - 3])
    } else {
        s.to_string()
    }
}

/// 완성도 계산
struct Completeness {
    requirements: f64,
    design: f64,
    tasks: f64,
    overall: f64,
}

fn calculate_completeness(specs: &[SpecInfo]) -> Completeness {
    if specs.is_empty() {
        return Completeness {
            requirements: 0.0,
            design: 0.0,
            tasks: 0.0,
            overall: 0.0,
        };
    }

    let total = specs.len() as f64;

    let has_requirements = specs
        .iter()
        .filter(|s| s.requirements_count > 0 || s.nfr_count > 0)
        .count() as f64;

    let has_design = specs.iter().filter(|s| s.has_design).count() as f64;

    let has_tasks = specs.iter().filter(|s| s.has_tasks).count() as f64;

    let requirements = (has_requirements / total) * 100.0;
    let design = (has_design / total) * 100.0;
    let tasks = (has_tasks / total) * 100.0;
    let overall = (requirements + design + tasks) / 3.0;

    Completeness {
        requirements,
        design,
        tasks,
        overall,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_requirement_patterns_compile() {
        assert!(compile_list_regex(FUNCTIONAL_REQUIREMENT_PATTERN).is_ok());
        assert!(compile_list_regex(NON_FUNCTIONAL_REQUIREMENT_PATTERN).is_ok());
    }

    #[test]
    fn compile_list_regex_reports_invalid_patterns() {
        let err = compile_list_regex("(").unwrap_err();

        assert!(!err.to_string().is_empty());
    }

    #[test]
    fn count_requirements_counts_functional_and_nonfunctional_ids() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("requirements.md"),
            "**[G-SFR-AUTH-001]**\n**G-SER-AUTH-001**\n",
        )
        .unwrap();

        assert_eq!(count_requirements(dir.path()), (1, 1));
    }
}
