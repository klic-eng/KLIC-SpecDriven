//! Change 델타 계산
//!
//! diff 포맷팅, 델타 계산 로직

use super::helpers::{delta_file_path, load_change, safe_spec_dir};
use super::types::DeltaItem;
use colored::Colorize;

/// 차이 보기
pub fn handle_diff(id: &str, format: &str) -> Result<(), String> {
    let proposal = load_change(id)?;

    if proposal.deltas.is_empty() {
        println!("{} 델타가 없습니다", "Info:".yellow());
        println!(
            "  {} 스펙 파일을 직접 수정한 후 deltas가 자동으로 계산됩니다",
            "Hint:".dimmed()
        );
        return Ok(());
    }

    match format {
        "unified" => print_unified_diff(&proposal.deltas),
        "side-by-side" | "side" => print_side_by_side_diff(&proposal.deltas),
        _ => {
            return Err(format!(
                "잘못된 포맷: {} (unified, side-by-side 중 하나)",
                format
            ))
        }
    }

    Ok(())
}

/// 통합 diff 출력
fn print_unified_diff(deltas: &[DeltaItem]) {
    println!("{}", "=== Unified Diff ===".cyan().bold());
    println!();

    for delta in deltas {
        let header = match delta.delta_type {
            super::types::DeltaType::Added => format!("+++ {}", delta.file_path).green(),
            super::types::DeltaType::Modified => format!("~~~ {}", delta.file_path).yellow(),
            super::types::DeltaType::Removed => format!("--- {}", delta.file_path).red(),
        };
        println!("{}", header);

        // Before 내용
        if let Some(ref before) = delta.before {
            for line in before.lines() {
                println!("{} {}", "-".red(), line);
            }
        }

        // After 내용
        if let Some(ref after) = delta.after {
            for line in after.lines() {
                println!("{} {}", "+".green(), line);
            }
        }

        println!();
    }
}

/// Side-by-side diff 출력
fn print_side_by_side_diff(deltas: &[DeltaItem]) {
    println!("{}", "=== Side-by-Side Diff ===".cyan().bold());
    println!();

    let width = 40;

    for delta in deltas {
        println!(
            "{} {} ({})",
            delta.delta_type.icon().color(delta.delta_type.color()),
            delta.file_path.bold(),
            delta.spec_id.dimmed()
        );
        println!("{}", "─".repeat(width * 2 + 3));
        println!(
            "{:^width$} │ {:^width$}",
            "Before".red(),
            "After".green(),
            width = width
        );
        println!("{}", "─".repeat(width * 2 + 3));

        let before_lines: Vec<&str> = delta
            .before
            .as_ref()
            .map(|s| s.lines().collect())
            .unwrap_or_default();
        let after_lines: Vec<&str> = delta
            .after
            .as_ref()
            .map(|s| s.lines().collect())
            .unwrap_or_default();

        let max_lines = before_lines.len().max(after_lines.len());

        for i in 0..max_lines {
            let before_line = before_lines.get(i).unwrap_or(&"");
            let after_line = after_lines.get(i).unwrap_or(&"");

            let before_truncated = truncate_str(before_line, width);
            let after_truncated = truncate_str(after_line, width);

            println!(
                "{:<width$} │ {:<width$}",
                before_truncated.red(),
                after_truncated.green(),
                width = width
            );
        }

        println!();
    }
}

/// 문자열 자르기
fn truncate_str(s: &str, max_len: usize) -> String {
    if s.len() > max_len {
        format!("{}...", &s[..max_len - 3])
    } else {
        s.to_string()
    }
}

/// 스펙 파일에서 델타 계산 (Git diff 기반)
pub fn calculate_deltas(spec_ids: &[String]) -> Result<Vec<DeltaItem>, String> {
    let mut deltas = Vec::new();

    for spec_id in spec_ids {
        let spec_dir = match safe_spec_dir(spec_id) {
            Ok(path) => path,
            Err(_) => continue,
        };
        if !spec_dir.exists() {
            continue;
        }

        // Git diff 실행
        let output = std::process::Command::new("git")
            .args(["diff", "--name-status", "HEAD"])
            .current_dir(&spec_dir)
            .output()
            .map_err(|e| format!("git diff 실행 실패: {}", e))?;

        if !output.status.success() {
            continue;
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        for line in stdout.lines() {
            let parts: Vec<&str> = line.split('\t').collect();
            if parts.len() < 2 {
                continue;
            }

            let status = parts[0];
            let file_path = parts[1];

            let delta = match status {
                "A" => {
                    // 새 파일
                    let full_path = match delta_file_path(spec_id, file_path) {
                        Ok(path) => path,
                        Err(_) => continue,
                    };
                    let content = std::fs::read_to_string(&full_path).ok();
                    DeltaItem {
                        delta_type: super::types::DeltaType::Added,
                        spec_id: spec_id.clone(),
                        requirement_id: None,
                        file_path: file_path.to_string(),
                        before: None,
                        after: content,
                    }
                }
                "M" => {
                    // 수정된 파일
                    let full_path = match delta_file_path(spec_id, file_path) {
                        Ok(path) => path,
                        Err(_) => continue,
                    };
                    let after = std::fs::read_to_string(&full_path).ok();

                    // HEAD에서 이전 내용 가져오기
                    let before_output = std::process::Command::new("git")
                        .args(["show", &format!("HEAD:{}", file_path)])
                        .current_dir(&spec_dir)
                        .output()
                        .ok();

                    let before = before_output.and_then(|o| {
                        if o.status.success() {
                            Some(String::from_utf8_lossy(&o.stdout).to_string())
                        } else {
                            None
                        }
                    });

                    DeltaItem {
                        delta_type: super::types::DeltaType::Modified,
                        spec_id: spec_id.clone(),
                        requirement_id: None,
                        file_path: file_path.to_string(),
                        before,
                        after,
                    }
                }
                "D" => {
                    if delta_file_path(spec_id, file_path).is_err() {
                        continue;
                    }

                    // 삭제된 파일
                    let before_output = std::process::Command::new("git")
                        .args(["show", &format!("HEAD:{}", file_path)])
                        .current_dir(&spec_dir)
                        .output()
                        .ok();

                    let before = before_output.and_then(|o| {
                        if o.status.success() {
                            Some(String::from_utf8_lossy(&o.stdout).to_string())
                        } else {
                            None
                        }
                    });

                    DeltaItem {
                        delta_type: super::types::DeltaType::Removed,
                        spec_id: spec_id.clone(),
                        requirement_id: None,
                        file_path: file_path.to_string(),
                        before,
                        after: None,
                    }
                }
                _ => continue,
            };

            deltas.push(delta);
        }
    }

    Ok(deltas)
}
