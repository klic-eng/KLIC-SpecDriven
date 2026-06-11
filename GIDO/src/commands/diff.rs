//! Diff - 스펙 변경 시각화 모듈
//!
//! Git을 사용하여 스펙 파일의 변경 사항을 시각화합니다.
//! GIDO Style ID: G-FUN-*, G-OPS-*, G-BIZ-*, G-DAT-*
//!
//! 서브커맨드:
//! - show: 특정 스펙 변경 보기
//! - all: 전체 스펙 변경 보기
//! - history: 변경 이력 보기

use clap::Subcommand;
use colored::Colorize;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

use crate::commands::spec::helpers::safe_spec_dir_path;

const REQUIREMENT_ID_PATTERN: &str = r"\*\*((G-(FUN|OPS|BIZ|DAT)|REQ|NFR|BIZ|DATA)-[A-Z0-9-]+)\*\*";

fn compile_diff_regex(pattern: &str) -> Result<regex::Regex, regex::Error> {
    regex::Regex::new(pattern)
}

/// Diff 액션
#[derive(Subcommand, Clone)]
pub enum DiffAction {
    /// 특정 스펙 변경 보기
    Show {
        /// 스펙 이름
        name: String,

        /// 비교 대상 (기본: HEAD)
        #[arg(short, long, default_value = "HEAD")]
        base: String,

        /// 컬러 출력 (기본: true)
        #[arg(long, default_value = "true")]
        color: bool,
    },
    /// 전체 스펙 변경 보기
    All {
        /// 비교 대상 (기본: HEAD)
        #[arg(short, long, default_value = "HEAD")]
        base: String,

        /// 요약만 출력
        #[arg(short, long)]
        summary: bool,
    },
    /// 변경 이력 보기
    History {
        /// 스펙 이름 (없으면 전체)
        name: Option<String>,

        /// 최대 커밋 수
        #[arg(short, long, default_value = "10")]
        limit: usize,
    },
}

/// Diff 명령어 핸들러
pub fn handle_diff(action: DiffAction) -> Result<(), String> {
    match action {
        DiffAction::Show { name, base, color } => handle_show(&name, &base, color),
        DiffAction::All { base, summary } => handle_all(&base, summary),
        DiffAction::History { name, limit } => handle_history(name.as_deref(), limit),
    }
}

fn handle_show(name: &str, base: &str, color: bool) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       📝 스펙 변경 사항".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let spec_dir = diff_spec_dir_path(name)?;
    if !spec_dir.exists() {
        return Err(format!("스펙이 존재하지 않습니다: {}", name));
    }

    println!("\n  {} 스펙: {}", "📜".cyan(), name.bold());
    println!("  {} 비교 대상: {}", "🔀".cyan(), base);

    // Git 사용 가능 여부 확인
    if !is_git_repo() {
        return Err("Git 저장소가 아닙니다. git init 을 먼저 실행하세요.".to_string());
    }

    // Git diff 실행
    let spec_path = spec_dir.to_string_lossy().to_string();
    let color_arg = if color {
        "--color=always"
    } else {
        "--color=never"
    };

    let output = Command::new("git")
        .args(["diff", color_arg, base, "--", &spec_path])
        .output()
        .map_err(|e| format!("Git 실행 실패: {}", e))?;

    let diff_output = String::from_utf8_lossy(&output.stdout);

    if diff_output.is_empty() {
        println!("\n  {} {} 이후 변경 사항 없음", "✅".green(), base);
    } else {
        println!("\n  {}", "📋 변경 내용".yellow());
        println!("  {}", "─".repeat(40));
        println!("{}", diff_output);

        // 변경 통계
        let stats = get_diff_stats(&spec_path, base)?;
        println!("\n  {}", "📊 변경 통계".yellow());
        println!("  {}", "─".repeat(40));
        println!("    {} 추가: {} 줄", "+".green(), stats.additions);
        println!("    {} 삭제: {} 줄", "-".red(), stats.deletions);
        println!("    {} 파일: {} 개", "📄".cyan(), stats.files_changed);
    }

    // 요구사항 변경 분석
    analyze_requirement_changes(name, base)?;

    // AI 지원 안내
    println!("\n  {}", "🤖 AI 지원 변경 분석".cyan());
    println!("  {}", "─".repeat(40));
    println!("    Claude Code에서 /gido:diff {} 실행", name);
    println!("    → CLI가 추출한 Git diff 데이터를 AI가 분석");
    println!("    → 변경 영향 범위 예측, 테스트 필요 항목 추천");

    Ok(())
}

fn handle_all(base: &str, summary: bool) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       📝 전체 스펙 변경 사항".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let spec_dir = crate::gido_paths::specs_dir();
    if !spec_dir.exists() {
        return Err("스펙 디렉토리가 존재하지 않습니다.".to_string());
    }

    if !is_git_repo() {
        return Err("Git 저장소가 아닙니다.".to_string());
    }

    println!("\n  {} 비교 대상: {}", "🔀".cyan(), base);

    // 전체 스펙 디렉토리 diff
    let specs_path_str = crate::gido_paths::specs_dir().to_string_lossy().to_string();
    let stats = get_diff_stats(&specs_path_str, base)?;

    if stats.files_changed == 0 {
        println!("\n  {} {} 이후 변경 사항 없음", "✅".green(), base);
        return Ok(());
    }

    println!("\n  {}", "📊 전체 변경 통계".yellow());
    println!("  {}", "─".repeat(40));
    println!("    {} 추가: {} 줄", "+".green(), stats.additions);
    println!("    {} 삭제: {} 줄", "-".red(), stats.deletions);
    println!("    {} 파일: {} 개", "📄".cyan(), stats.files_changed);

    // 변경된 스펙 목록
    let changed_specs = get_changed_specs(base)?;
    if !changed_specs.is_empty() {
        println!("\n  {}", "📋 변경된 스펙".yellow());
        println!("  {}", "─".repeat(40));
        for spec in &changed_specs {
            println!("    • {}", spec.cyan());
        }
    }

    if !summary {
        // 파일별 상세 변경 목록
        let output = Command::new("git")
            .args(["diff", "--stat", base, "--", &specs_path_str])
            .output()
            .map_err(|e| format!("Git 실행 실패: {}", e))?;

        let stat_output = String::from_utf8_lossy(&output.stdout);
        if !stat_output.is_empty() {
            println!("\n  {}", "📄 파일별 변경".yellow());
            println!("  {}", "─".repeat(40));
            for line in stat_output.lines() {
                println!("    {}", line);
            }
        }
    }

    // 권장 명령어
    println!("\n  {}", "💡 권장 명령어".yellow());
    println!("  {}", "─".repeat(40));
    for spec in changed_specs.iter().take(3) {
        println!("    gido diff show {}          # 상세 변경 보기", spec);
    }
    println!("    gido validate all                # 변경된 스펙 검증");

    Ok(())
}

fn handle_history(name: Option<&str>, limit: usize) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       📜 스펙 변경 이력".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    if !is_git_repo() {
        return Err("Git 저장소가 아닙니다.".to_string());
    }

    let path = if let Some(n) = name {
        println!("\n  {} 스펙: {}", "📜".cyan(), n.bold());
        diff_spec_dir_path(n)?.to_string_lossy().to_string()
    } else {
        println!("\n  {} 전체 스펙", "📜".cyan());
        crate::gido_paths::specs_dir().to_string_lossy().to_string()
    };

    // Git log 실행
    let output = Command::new("git")
        .args([
            "log",
            &format!("--max-count={}", limit),
            "--pretty=format:%h|%ad|%s|%an",
            "--date=short",
            "--",
            &path,
        ])
        .output()
        .map_err(|e| format!("Git 실행 실패: {}", e))?;

    let log_output = String::from_utf8_lossy(&output.stdout);

    if log_output.is_empty() {
        println!("\n  {} 변경 이력이 없습니다.", "ℹ️".blue());
        return Ok(());
    }

    println!("\n  {}", "📋 변경 이력".yellow());
    println!("  {}", "─".repeat(50));
    println!(
        "    {:<8} {:<12} {}",
        "커밋".dimmed(),
        "날짜".dimmed(),
        "메시지".dimmed()
    );
    println!("  {}", "─".repeat(50));

    for line in log_output.lines() {
        let parts: Vec<&str> = line.split('|').collect();
        if parts.len() >= 3 {
            let hash = parts[0];
            let date = parts[1];
            let message = parts[2];
            let truncated_msg = if message.len() > 40 {
                format!("{}...", &message[..40])
            } else {
                message.to_string()
            };
            println!("    {} {} {}", hash.yellow(), date.cyan(), truncated_msg);
        }
    }

    // 상세 커밋 보기 안내
    println!("\n  {}", "💡 상세 보기".yellow());
    println!("  {}", "─".repeat(40));
    println!(
        "    gido diff show {} --base <commit-hash>",
        name.unwrap_or("spec-name")
    );
    println!("    git show <commit-hash> -- {}", path);

    Ok(())
}

/// Git 저장소 여부 확인
fn is_git_repo() -> bool {
    PathBuf::from(".git").exists()
        || Command::new("git")
            .args(["rev-parse", "--git-dir"])
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
}

/// Diff 통계
struct DiffStats {
    additions: usize,
    deletions: usize,
    files_changed: usize,
}

/// Git diff 통계 가져오기
fn get_diff_stats(path: &str, base: &str) -> Result<DiffStats, String> {
    let output = Command::new("git")
        .args(["diff", "--stat", base, "--", path])
        .output()
        .map_err(|e| format!("Git 실행 실패: {}", e))?;

    let stat_output = String::from_utf8_lossy(&output.stdout);

    // 마지막 줄에서 통계 파싱
    // 예: " 3 files changed, 10 insertions(+), 5 deletions(-)"
    let mut stats = DiffStats {
        additions: 0,
        deletions: 0,
        files_changed: 0,
    };

    for line in stat_output.lines() {
        if line.contains("changed") {
            // 파일 수
            if let Some(files) = line.split_whitespace().next() {
                stats.files_changed = files.parse().unwrap_or(0);
            }
            // 추가
            if line.contains("insertion") {
                if let Some(idx) = line.find("insertion") {
                    let before = &line[..idx];
                    if let Some(num) = before.split_whitespace().last() {
                        stats.additions = num.parse().unwrap_or(0);
                    }
                }
            }
            // 삭제
            if line.contains("deletion") {
                if let Some(idx) = line.find("deletion") {
                    let before = &line[..idx];
                    if let Some(num) = before.split_whitespace().last() {
                        stats.deletions = num.parse().unwrap_or(0);
                    }
                }
            }
        }
    }

    Ok(stats)
}

/// 변경된 스펙 목록 가져오기
fn get_changed_specs(base: &str) -> Result<Vec<String>, String> {
    let specs_path_str = crate::gido_paths::specs_dir().to_string_lossy().to_string();
    let output = Command::new("git")
        .args(["diff", "--name-only", base, "--", &specs_path_str])
        .output()
        .map_err(|e| format!("Git 실행 실패: {}", e))?;

    let file_list = String::from_utf8_lossy(&output.stdout);

    let mut specs: std::collections::HashSet<String> = std::collections::HashSet::new();
    for line in file_list.lines() {
        // .gido/specs/spec-name/file.md → spec-name 추출
        let parts: Vec<&str> = line.split('/').collect();
        if parts.len() >= 2 && parts[0] == ".gido/specs" {
            specs.insert(parts[1].to_string());
        }
    }

    Ok(specs.into_iter().collect())
}

/// 요구사항 변경 분석
fn analyze_requirement_changes(name: &str, base: &str) -> Result<(), String> {
    let req_path = diff_spec_dir_path(name)?
        .join("requirements.md")
        .to_string_lossy()
        .to_string();

    // 현재 버전 요구사항 ID
    let current_reqs = extract_req_ids(&req_path);

    // 이전 버전 요구사항 ID
    let output = Command::new("git")
        .args(["show", &format!("{}:{}", base, req_path)])
        .output();

    let old_reqs = match output {
        Ok(o) if o.status.success() => {
            let content = String::from_utf8_lossy(&o.stdout);
            extract_req_ids_from_content(&content)
        }
        _ => Vec::new(),
    };

    if old_reqs.is_empty() && current_reqs.is_empty() {
        return Ok(());
    }

    let old_set: std::collections::HashSet<_> = old_reqs.iter().collect();
    let current_set: std::collections::HashSet<_> = current_reqs.iter().collect();

    let added: Vec<_> = current_set.difference(&old_set).collect();
    let removed: Vec<_> = old_set.difference(&current_set).collect();

    if !added.is_empty() || !removed.is_empty() {
        println!("\n  {}", "📋 요구사항 변경".yellow());
        println!("  {}", "─".repeat(40));

        if !added.is_empty() {
            println!("    {} 추가된 요구사항:", "+".green());
            for id in added {
                println!("      {}", id.green());
            }
        }

        if !removed.is_empty() {
            println!("    {} 제거된 요구사항:", "-".red());
            for id in removed {
                println!("      {}", id.red());
            }
        }
    }

    Ok(())
}

fn diff_spec_dir_path(name: &str) -> Result<PathBuf, String> {
    safe_spec_dir_path(&crate::gido_paths::specs_dir(), name)
        .map_err(|_| format!("유효하지 않은 스펙 이름입니다: {}", name))
}

/// 파일에서 요구사항 ID 추출
fn extract_req_ids(path: &str) -> Vec<String> {
    let content = fs::read_to_string(path).unwrap_or_default();
    extract_req_ids_from_content(&content)
}

/// 내용에서 요구사항 ID 추출
/// GIDO Style: G-FUN-*, G-OPS-*, G-BIZ-*, G-DAT-*
/// Legacy: REQ-*, NFR-*, BIZ-*, DATA-*
fn extract_req_ids_from_content(content: &str) -> Vec<String> {
    let Ok(re) = compile_diff_regex(REQUIREMENT_ID_PATTERN) else {
        return Vec::new();
    };
    re.captures_iter(content)
        .map(|c| c[1].to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compile_diff_regex_reports_invalid_patterns() {
        let err = compile_diff_regex("(").unwrap_err();

        assert!(!err.to_string().is_empty());
    }

    #[test]
    fn extract_req_ids_from_content_reads_gido_and_legacy_ids() {
        let ids = extract_req_ids_from_content("**G-FUN-AUTH-001**\n**REQ-002**\nplain");

        assert_eq!(ids, vec!["G-FUN-AUTH-001", "REQ-002"]);
    }

    #[test]
    fn diff_spec_dir_path_rejects_traversal_names() {
        for spec_name in ["", "../outside", "spec/../../outside", "/tmp/outside"] {
            assert!(diff_spec_dir_path(spec_name).is_err());
        }
    }
}
