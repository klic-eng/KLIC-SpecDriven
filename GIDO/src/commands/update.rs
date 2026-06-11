//! 서브모듈 업데이트 및 체인지로그 관리
//! gido update, gido changelog 명령어 처리

use chrono::Local;
use clap::Subcommand;
use colored::Colorize;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::commands::spec::helpers::safe_spec_dir_path;
use crate::utils::find_gido_source;

/// 업데이트 액션 서브커맨드
#[derive(Subcommand)]
pub enum UpdateAction {
    /// 특정 카테고리의 서브모듈 업데이트
    #[command(name = "submodule")]
    Submodule {
        /// 카테고리 (workflow, tools, integrations, templates)
        category: String,
        /// 서브모듈 이름 (생략시 카테고리 전체)
        name: Option<String>,
    },
    /// 모든 서브모듈 업데이트
    All,
}

/// 체인지로그 액션 서브커맨드
#[derive(Subcommand)]
pub enum ChangelogAction {
    /// 체인지로그 보기
    Show {
        /// 표시할 항목 수 (기본: 10)
        #[arg(short, long, default_value = "10")]
        limit: usize,
    },
    /// 특정 서브모듈의 체인지로그만 보기
    Filter {
        /// 서브모듈 이름
        name: String,
    },
}

/// 서브모듈 업데이트 정보
struct UpdateInfo {
    name: String,
    category: String,
    old_version: String,
    new_version: String,
    commit_count: usize,
    summary: String,
}

fn submodule_dir_name(path: &Path) -> Option<String> {
    path.file_name()
        .map(|name| name.to_string_lossy().to_string())
}

fn safe_update_child_path(base: &Path, name: &str) -> Result<PathBuf, Box<dyn std::error::Error>> {
    safe_spec_dir_path(base, name)
        .map_err(|_| format!("유효하지 않은 경로 이름입니다: {}", name).into())
}

fn should_try_master(status: std::io::Result<std::process::ExitStatus>) -> bool {
    status.map_or(true, |status| !status.success())
}

/// 업데이트 명령어 처리
pub fn handle_update(action: UpdateAction) -> Result<(), Box<dyn std::error::Error>> {
    match action {
        UpdateAction::Submodule { category, name } => {
            if let Some(submodule_name) = name {
                update_single_submodule(&category, &submodule_name)?;
            } else {
                update_category(&category)?;
            }
        }
        UpdateAction::All => {
            update_all_submodules()?;
        }
    }
    Ok(())
}

/// 체인지로그 명령어 처리
pub fn handle_changelog(action: ChangelogAction) -> Result<(), Box<dyn std::error::Error>> {
    match action {
        ChangelogAction::Show { limit } => {
            show_changelog(limit)?;
        }
        ChangelogAction::Filter { name } => {
            filter_changelog(&name)?;
        }
    }
    Ok(())
}

/// 단일 서브모듈 업데이트
fn update_single_submodule(category: &str, name: &str) -> Result<(), Box<dyn std::error::Error>> {
    let gido_source = find_gido_source()?;
    let submodules_dir = gido_source.join("sub-modules");
    let category_path = safe_update_child_path(&submodules_dir, category)?;
    let submodule_path = safe_update_child_path(&category_path, name)?;

    if !submodule_path.exists() {
        return Err(format!("서브모듈을 찾을 수 없습니다: {}/{}", category, name).into());
    }

    println!("{}", format!("🔄 {} 업데이트 중...", name).cyan().bold());

    // 현재 버전 (커밋 해시) 가져오기
    let old_version = get_current_commit(&submodule_path)?;

    // git pull 실행
    let status = Command::new("git")
        .current_dir(&submodule_path)
        .args(["pull", "origin", "main"])
        .status();

    // main 브랜치가 없으면 master 시도
    if should_try_master(status) {
        Command::new("git")
            .current_dir(&submodule_path)
            .args(["pull", "origin", "master"])
            .status()?;
    }

    // 새 버전 가져오기
    let new_version = get_current_commit(&submodule_path)?;

    if old_version == new_version {
        println!(
            "  {} 이미 최신 버전입니다 ({})",
            "✓".green(),
            &old_version[..7]
        );
        return Ok(());
    }

    // 커밋 수 계산
    let commit_count = count_commits_between(&submodule_path, &old_version, &new_version)?;

    // 최신 커밋 메시지 가져오기
    let summary = get_latest_commit_message(&submodule_path)?;

    let info = UpdateInfo {
        name: name.to_string(),
        category: category.to_string(),
        old_version,
        new_version: new_version.clone(),
        commit_count,
        summary,
    };

    // 체인지로그에 기록
    write_changelog_entry(&info)?;

    println!(
        "  {} {} → {} ({} commits)",
        "✓".green(),
        &info.old_version[..7],
        &new_version[..7],
        commit_count
    );
    println!("  {} 체인지로그에 기록됨", "📝".cyan());

    Ok(())
}

/// 카테고리 전체 업데이트
fn update_category(category: &str) -> Result<(), Box<dyn std::error::Error>> {
    let gido_source = find_gido_source()?;
    let category_path = safe_update_child_path(&gido_source.join("sub-modules"), category)?;

    if !category_path.exists() {
        return Err(format!("카테고리를 찾을 수 없습니다: {}", category).into());
    }

    println!(
        "{}",
        format!("🔄 {} 카테고리 전체 업데이트", category)
            .cyan()
            .bold()
    );
    println!();

    for entry in fs::read_dir(&category_path)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_dir() {
            if let Some(name) = submodule_dir_name(&path) {
                if name == ".git" {
                    continue;
                }
                if let Err(e) = update_single_submodule(category, &name) {
                    println!("  {} {} 업데이트 실패: {}", "✗".red(), name, e);
                }
            }
        }
    }

    Ok(())
}

/// 모든 서브모듈 업데이트
fn update_all_submodules() -> Result<(), Box<dyn std::error::Error>> {
    println!("{}", "🔄 모든 서브모듈 업데이트".cyan().bold());
    println!();

    let categories = ["workflow", "tools", "integrations", "templates"];

    for category in categories {
        let gido_source = find_gido_source()?;
        let category_path = gido_source.join("sub-modules").join(category);

        if category_path.exists() {
            println!("{}", format!("📁 {}/", category).cyan());
            update_category(category)?;
            println!();
        }
    }

    println!("{}", "✨ 전체 업데이트 완료!".green().bold());
    Ok(())
}

/// 현재 커밋 해시 가져오기
fn get_current_commit(path: &std::path::Path) -> Result<String, Box<dyn std::error::Error>> {
    let output = Command::new("git")
        .current_dir(path)
        .args(["rev-parse", "HEAD"])
        .output()?;

    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        if stderr.contains("not a git repository") {
            Err("서브모듈이 올바르게 초기화되지 않았습니다.\n힌트: git submodule update --init 실행 필요".to_string().into())
        } else {
            Err(format!("커밋 해시를 가져올 수 없습니다: {}", stderr).into())
        }
    }
}

/// 두 커밋 사이의 커밋 수 계산
fn count_commits_between(
    path: &std::path::Path,
    old: &str,
    new: &str,
) -> Result<usize, Box<dyn std::error::Error>> {
    let output = Command::new("git")
        .current_dir(path)
        .args(["rev-list", "--count", &format!("{}..{}", old, new)])
        .output()?;

    if output.status.success() {
        let count_str = String::from_utf8_lossy(&output.stdout).trim().to_string();
        Ok(count_str.parse().unwrap_or(0))
    } else {
        Ok(0)
    }
}

/// 최신 커밋 메시지 가져오기
fn get_latest_commit_message(path: &std::path::Path) -> Result<String, Box<dyn std::error::Error>> {
    let output = Command::new("git")
        .current_dir(path)
        .args(["log", "-1", "--pretty=%s"])
        .output()?;

    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        Ok("(커밋 메시지 없음)".to_string())
    }
}

/// 체인지로그 엔트리 작성
fn write_changelog_entry(info: &UpdateInfo) -> Result<(), Box<dyn std::error::Error>> {
    let gido_source = find_gido_source()?;
    let changelog_path = gido_source.join("CHANGELOG.md");

    let now = Local::now();
    let date_str = now.format("%Y-%m-%d %H:%M").to_string();

    let entry = format!(
        "\n## [{date}] {category}/{name}\n\n- **버전**: `{old}` → `{new}`\n- **커밋 수**: {count}\n- **요약**: {summary}\n",
        date = date_str,
        category = info.category,
        name = info.name,
        old = &info.old_version[..7.min(info.old_version.len())],
        new = &info.new_version[..7.min(info.new_version.len())],
        count = info.commit_count,
        summary = info.summary,
    );

    // 파일이 없으면 헤더와 함께 생성
    if !changelog_path.exists() {
        let header = "# GIDO 서브모듈 체인지로그\n\n서브모듈 업데이트 기록입니다.\n";
        fs::write(&changelog_path, header)?;
    }

    // 기존 내용 읽기
    let existing = fs::read_to_string(&changelog_path)?;

    // 헤더 다음에 새 엔트리 삽입 (최신이 위로)
    let parts: Vec<&str> = existing.splitn(2, "\n\n").collect();
    let new_content = if parts.len() == 2 {
        format!("{}\n{}{}", parts[0], entry, parts[1])
    } else {
        format!("{}{}", existing, entry)
    };

    fs::write(&changelog_path, new_content)?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn submodule_dir_name_skips_paths_without_file_name() {
        assert_eq!(submodule_dir_name(Path::new("/")), None);
    }

    #[test]
    fn safe_update_child_path_rejects_traversal_names() {
        let dir = tempfile::tempdir().unwrap();

        for name in ["", "../outside", "module/../../outside", "/tmp/outside"] {
            assert!(safe_update_child_path(dir.path(), name).is_err());
        }
    }
}

/// 체인지로그 엔트리 구조체
struct ChangelogEntry {
    date: String,
    name: String,
    summary: String,
}

/// 개별 changelog 파일에서 엔트리 파싱
fn parse_changelog_file(content: &str) -> Vec<ChangelogEntry> {
    let mut entries = Vec::new();

    for section in content.split("\n## ").skip(1) {
        let lines: Vec<&str> = section.lines().collect();
        if lines.is_empty() {
            continue;
        }

        // 날짜 추출: [2026-01-22 08:00]
        let first_line = lines[0];
        let date = if first_line.starts_with('[') {
            if let Some(end) = first_line.find(']') {
                first_line[1..end].to_string()
            } else {
                first_line.to_string()
            }
        } else {
            first_line.to_string()
        };

        // 요약 추출
        let mut summary = String::new();
        for line in &lines {
            if line.starts_with("- **요약**:") {
                summary = line.replace("- **요약**:", "").trim().to_string();
                break;
            }
        }

        entries.push(ChangelogEntry {
            date,
            name: String::new(), // 파일명에서 가져옴
            summary,
        });
    }

    entries
}

/// 체인지로그 표시 (카테고리별 분리)
fn show_changelog(limit: usize) -> Result<(), Box<dyn std::error::Error>> {
    let gido_source = find_gido_source()?;
    let changelogs_dir = gido_source.join("changelogs");

    println!("{}", "📋 GIDO 서브모듈 체인지로그".cyan().bold());
    println!();

    if !changelogs_dir.exists() {
        println!("{}", "체인지로그가 비어있습니다.".yellow());
        println!("서브모듈을 업데이트하면 자동으로 기록됩니다.");
        return Ok(());
    }

    // 카테고리 순서 정의
    let categories = [
        ("workflow", "⚙️", "워크플로우"),
        ("tools", "🔧", "도구"),
        ("integrations", "🔗", "연동"),
        ("templates", "📄", "템플릿"),
    ];

    let mut has_entries = false;

    for (category, icon, label) in categories {
        let category_path = changelogs_dir.join(category);

        if !category_path.exists() {
            continue;
        }

        let mut category_entries: Vec<(String, Vec<ChangelogEntry>)> = Vec::new();

        // 카테고리 내 파일들 읽기
        for entry in fs::read_dir(&category_path)? {
            let entry = entry?;
            let path = entry.path();

            if path.extension().map(|e| e == "md").unwrap_or(false) {
                let Some(filename) = path.file_stem() else {
                    continue;
                };
                let filename = filename.to_string_lossy().to_string();

                // README 제외
                if filename.to_lowercase() == "readme" {
                    continue;
                }

                let content = fs::read_to_string(&path)?;

                // "업데이트 기록 없음" 체크
                if content.contains("업데이트 기록 없음") {
                    continue;
                }

                let mut entries = parse_changelog_file(&content);
                for e in &mut entries {
                    e.name = filename.clone();
                }

                if !entries.is_empty() {
                    category_entries.push((filename, entries));
                }
            }
        }

        if category_entries.is_empty() {
            continue;
        }

        has_entries = true;

        // 카테고리 헤더 출력
        println!(
            "{}",
            format!("{} {}/  ({})", icon, category, label).cyan().bold()
        );
        println!("{}", "─".repeat(50).dimmed());

        for (name, entries) in category_entries.iter().take(limit) {
            println!("  {} {}", "📦".dimmed(), name.white().bold());

            for entry in entries.iter().take(3) {
                println!("    {} {}", "📅".dimmed(), entry.date.dimmed());
                if !entry.summary.is_empty() {
                    println!("       {} {}", "→".dimmed(), entry.summary);
                }
            }
            println!();
        }
    }

    if !has_entries {
        println!("{}", "기록된 업데이트가 없습니다.".yellow());
    }

    Ok(())
}

/// 특정 서브모듈 체인지로그 필터
fn filter_changelog(name: &str) -> Result<(), Box<dyn std::error::Error>> {
    let gido_source = find_gido_source()?;
    let changelog_path = gido_source.join("CHANGELOG.md");

    if !changelog_path.exists() {
        println!("{}", "체인지로그가 비어있습니다.".yellow());
        return Ok(());
    }

    let content = fs::read_to_string(&changelog_path)?;

    println!("{}", format!("📋 {} 체인지로그", name).cyan().bold());
    println!();

    let entries: Vec<&str> = content
        .split("\n## ")
        .skip(1)
        .filter(|e| e.contains(name))
        .collect();

    if entries.is_empty() {
        println!("{}", format!("'{}'에 대한 기록이 없습니다.", name).yellow());
        return Ok(());
    }

    for entry in entries {
        println!("{} {}", "##".dimmed(), entry.trim());
        println!();
    }

    Ok(())
}
