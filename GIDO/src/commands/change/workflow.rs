//! Change 워크플로우
//!
//! 상태 전이, apply, edit 명령어 구현

use super::helpers::{load_change, save_change, spec_exists};
use super::types::ChangeStatus;
use colored::Colorize;

/// 상태 변경
pub fn handle_status(
    id: &str,
    new_status_str: &str,
    message: Option<String>,
) -> Result<(), String> {
    let mut proposal = load_change(id)?;

    let new_status = ChangeStatus::from_str(new_status_str).ok_or_else(|| {
        format!(
            "잘못된 상태: {} (draft, proposed, approved, rejected 중 하나)",
            new_status_str
        )
    })?;

    let old_status = proposal.status.clone();

    // 상태 전이
    proposal.set_status(new_status.clone(), message.clone())?;

    // 저장
    save_change(&proposal)?;

    println!(
        "{} 상태를 변경했습니다: {} → {}",
        "Updated".green().bold(),
        old_status.as_str().dimmed(),
        new_status.as_str().color(new_status.color())
    );

    if let Some(msg) = message {
        println!("  {} {}", "Message:".dimmed(), msg);
    }

    // 다음 액션 힌트
    match new_status {
        ChangeStatus::Proposed => {
            println!();
            println!("  {} 검토 후 승인 또는 반려하세요:", "Next:".dimmed());
            println!("    gido change status {} approved -m \"승인\"", id);
            println!("    gido change status {} rejected -m \"반려 사유\"", id);
        }
        ChangeStatus::Approved => {
            println!();
            println!("  {} gido change apply {}", "Apply:".dimmed(), id);
        }
        _ => {}
    }

    Ok(())
}

/// 변경 수정
pub fn handle_edit(
    id: &str,
    add_specs: &[String],
    remove_specs: &[String],
    description: Option<String>,
    impact: Option<String>,
) -> Result<(), String> {
    let mut proposal = load_change(id)?;

    // draft 상태에서만 수정 가능
    if proposal.status != ChangeStatus::Draft {
        return Err(format!(
            "draft 상태에서만 수정할 수 있습니다 (현재: {})",
            proposal.status.as_str()
        ));
    }

    let mut changed = false;

    // 스펙 추가
    for spec_id in add_specs {
        if spec_exists(spec_id) {
            if !proposal.affected_specs.contains(spec_id) {
                proposal.add_spec(spec_id);
                println!("  {} 스펙 추가: {}", "+".green(), spec_id);
                changed = true;
            }
        } else {
            println!("  {} 스펙을 찾을 수 없습니다: {}", "!".yellow(), spec_id);
        }
    }

    // 스펙 제거
    for spec_id in remove_specs {
        if proposal.affected_specs.contains(spec_id) {
            proposal.remove_spec(spec_id);
            println!("  {} 스펙 제거: {}", "-".red(), spec_id);
            changed = true;
        }
    }

    // 설명 업데이트
    if let Some(desc) = description {
        proposal.description = desc;
        println!("  {} 설명 업데이트", "~".yellow());
        changed = true;
    }

    // 영향도 업데이트
    if let Some(imp) = impact {
        proposal.impact = imp;
        println!("  {} 영향도 업데이트", "~".yellow());
        changed = true;
    }

    if changed {
        save_change(&proposal)?;
        println!();
        println!(
            "{} 변경 제안을 수정했습니다: {}",
            "Updated".green().bold(),
            id
        );
    } else {
        println!("{} 변경 사항이 없습니다", "Info:".yellow());
    }

    Ok(())
}
