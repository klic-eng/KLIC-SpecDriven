//! Change CRUD 연산
//!
//! create, list, show 명령어 구현

use super::helpers::{list_changes, load_change, next_change_id, save_change, spec_exists};
use super::types::{ChangeProposal, ChangeStatus, ChangeSummary};
use colored::Colorize;

/// 변경 제안 생성
pub fn handle_create(
    title: &str,
    specs: &[String],
    reason: &str,
    description: Option<String>,
) -> Result<String, String> {
    // ID 생성
    let id = next_change_id()?;

    // 제안 생성
    let mut proposal = ChangeProposal::new(&id, title, reason);

    // 설명 설정
    if let Some(desc) = description {
        proposal.description = desc;
    }

    // 스펙 추가
    let mut not_found = Vec::new();
    for spec_id in specs {
        if spec_exists(spec_id) {
            proposal.add_spec(spec_id);
        } else {
            not_found.push(spec_id.clone());
        }
    }

    // 저장
    save_change(&proposal)?;

    // 출력
    println!(
        "{} 변경 제안을 생성했습니다: {}",
        "Created".green().bold(),
        id.cyan()
    );
    println!("  {} {}", "Title:".dimmed(), title);
    println!("  {} {}", "Status:".dimmed(), "draft".yellow());

    if !proposal.affected_specs.is_empty() {
        println!(
            "  {} {}",
            "Specs:".dimmed(),
            proposal.affected_specs.join(", ")
        );
    }

    if !not_found.is_empty() {
        println!();
        println!("{} 스펙을 찾을 수 없습니다:", "Warning:".yellow());
        for spec in &not_found {
            println!("    {} {}", "✗".red(), spec);
        }
    }

    println!();
    println!("  {} gido change show {}", "View:".dimmed(), id);
    println!(
        "  {} gido change status {} proposed",
        "Submit:".dimmed(),
        id
    );

    Ok(id)
}

/// 변경 제안 목록
pub fn handle_list(status_filter: Option<String>, all: bool, json: bool) -> Result<(), String> {
    let proposals = list_changes()?;

    // 필터링
    let filtered: Vec<_> = proposals
        .iter()
        .filter(|p| {
            if all {
                true
            } else if let Some(ref status) = status_filter {
                if let Some(target_status) = ChangeStatus::from_str(status) {
                    p.status == target_status
                } else {
                    true
                }
            } else {
                // 기본: archived, rejected 제외
                p.status != ChangeStatus::Archived && p.status != ChangeStatus::Rejected
            }
        })
        .collect();

    if json {
        let summaries: Vec<ChangeSummary> =
            filtered.iter().map(|p| ChangeSummary::from(*p)).collect();
        let output = serde_json::to_string_pretty(&summaries)
            .map_err(|e| format!("JSON 변환 실패: {}", e))?;
        println!("{}", output);
        return Ok(());
    }

    if filtered.is_empty() {
        let msg = if let Some(status) = status_filter {
            format!("상태가 '{}'인 변경 제안이 없습니다", status)
        } else if all {
            "변경 제안이 없습니다".to_string()
        } else {
            "활성 변경 제안이 없습니다 (--all로 전체 보기)".to_string()
        };
        println!("{} {}", "Info:".yellow(), msg);
        println!(
            "  {} gido change create \"제목\" --specs <name> --reason \"이유\"",
            "Create:".dimmed()
        );
        return Ok(());
    }

    println!(
        "{} 변경 제안 목록 ({}개)",
        "Changes".cyan().bold(),
        filtered.len()
    );
    println!();

    for proposal in filtered {
        let status_colored = proposal.status.as_str().color(proposal.status.color());

        println!(
            "  {} {} [{}] {}",
            proposal.status.icon(),
            proposal.id.bold(),
            status_colored,
            proposal.title
        );
        println!(
            "      {} {} | specs: {} | deltas: {}",
            "by".dimmed(),
            proposal.author.dimmed(),
            proposal.affected_specs.len(),
            proposal.deltas.len()
        );
    }

    Ok(())
}

/// 변경 제안 상세 정보
pub fn handle_show(id: &str, full: bool) -> Result<(), String> {
    let proposal = load_change(id)?;

    println!("{} {}", proposal.status.icon(), proposal.id.cyan().bold());
    println!();
    println!("  {} {}", "Title:".dimmed(), proposal.title.bold());
    println!(
        "  {} {}",
        "Status:".dimmed(),
        proposal.status.as_str().color(proposal.status.color())
    );
    println!("  {} {}", "Author:".dimmed(), proposal.author);
    println!("  {} {}", "Created:".dimmed(), proposal.created_at);
    println!("  {} {}", "Updated:".dimmed(), proposal.updated_at);

    println!();
    println!("  {} ", "Reason".yellow());
    println!("    {}", proposal.reason);

    if !proposal.impact.is_empty() {
        println!();
        println!("  {} ", "Impact".yellow());
        println!("    {}", proposal.impact);
    }

    println!();
    println!(
        "  {} ({}개)",
        "Affected Specs".yellow(),
        proposal.affected_specs.len()
    );
    if proposal.affected_specs.is_empty() {
        println!("    {}", "_없음_".dimmed());
    } else {
        for spec in &proposal.affected_specs {
            println!("    {} {}", "•".cyan(), spec);
        }
    }

    if !proposal.affected_domains.is_empty() {
        println!();
        println!(
            "  {} ({}개)",
            "Affected Domains".yellow(),
            proposal.affected_domains.len()
        );
        for domain in &proposal.affected_domains {
            println!("    {} {}", "◆".cyan(), domain);
        }
    }

    println!();
    println!("  {} ({}개)", "Deltas".yellow(), proposal.deltas.len());
    if proposal.deltas.is_empty() {
        println!("    {}", "_델타 없음_".dimmed());
    } else {
        for delta in &proposal.deltas {
            let type_icon = delta.delta_type.icon();
            let type_color = delta.delta_type.color();
            println!(
                "    {} {} {}",
                type_icon.color(type_color),
                delta.spec_id,
                delta.file_path.dimmed()
            );

            if full {
                if let Some(ref before) = delta.before {
                    println!("      {} {}", "Before:".red(), truncate(before, 100));
                }
                if let Some(ref after) = delta.after {
                    println!("      {} {}", "After:".green(), truncate(after, 100));
                }
            }
        }
    }

    // 상태 이력
    if full && !proposal.status_history.is_empty() {
        println!();
        println!("  {} ", "Status History".yellow());
        for change in &proposal.status_history {
            let msg = change
                .message
                .as_ref()
                .map(|m| format!(" - {}", m))
                .unwrap_or_default();
            println!(
                "    {} {} → {} ({}){}",
                "•".dimmed(),
                change.from.as_str(),
                change.to.as_str().color(change.to.color()),
                change.timestamp.dimmed(),
                msg.dimmed()
            );
        }
    }

    // 다음 액션 힌트
    println!();
    match proposal.status {
        ChangeStatus::Draft => {
            println!(
                "  {} gido change status {} proposed -m \"검토 요청\"",
                "Next:".dimmed(),
                id
            );
        }
        ChangeStatus::Proposed => {
            println!(
                "  {} gido change status {} approved -m \"승인\"",
                "Approve:".dimmed(),
                id
            );
            println!(
                "  {} gido change status {} rejected -m \"반려 사유\"",
                "Reject:".dimmed(),
                id
            );
        }
        ChangeStatus::Approved => {
            println!("  {} gido change apply {}", "Apply:".dimmed(), id);
        }
        ChangeStatus::Applied => {
            println!("  {} gido change archive {}", "Archive:".dimmed(), id);
        }
        _ => {}
    }

    Ok(())
}

/// 문자열 자르기
fn truncate(s: &str, max_len: usize) -> String {
    let s = s.lines().next().unwrap_or(s);
    if s.len() > max_len {
        format!("{}...", &s[..max_len])
    } else {
        s.to_string()
    }
}
