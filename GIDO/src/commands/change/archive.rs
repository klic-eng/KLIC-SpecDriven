//! Change 아카이브 관리
//!
//! archive, apply 명령어 구현

use super::helpers::{
    delta_file_path, existing_change_dir, load_change, monthly_archive_dir, safe_delta_apply_path,
    save_change,
};
use super::types::ChangeStatus;
use colored::Colorize;

/// 변경 적용
pub fn handle_apply(id: &str, dry_run: bool, force: bool) -> Result<(), String> {
    let mut proposal = load_change(id)?;

    // 상태 확인
    if proposal.status != ChangeStatus::Approved && !force {
        return Err(format!(
            "approved 상태에서만 적용할 수 있습니다 (현재: {}). --force로 강제 적용 가능",
            proposal.status.as_str()
        ));
    }

    if dry_run {
        println!("{} 드라이런 모드 - 실제 변경 없음", "Info:".cyan().bold());
        println!();
    }

    println!("{} {} 적용 중...", "Applying".cyan().bold(), id);
    println!();

    // 델타 적용
    if proposal.deltas.is_empty() {
        println!("  {} 적용할 델타가 없습니다", "Info:".yellow());
    } else {
        for delta in &proposal.deltas {
            let action = match delta.delta_type {
                super::types::DeltaType::Added => "추가",
                super::types::DeltaType::Modified => "수정",
                super::types::DeltaType::Removed => "삭제",
            };

            let file_path = if dry_run {
                delta_file_path(&delta.spec_id, &delta.file_path)?
            } else {
                safe_delta_apply_path(&delta.spec_id, &delta.file_path)?
            };

            if dry_run {
                println!(
                    "  {} {} {}",
                    delta.delta_type.icon().color(delta.delta_type.color()),
                    action,
                    delta.file_path
                );
            } else {
                // 실제 파일 변경
                match delta.delta_type {
                    super::types::DeltaType::Added | super::types::DeltaType::Modified => {
                        if let Some(ref content) = delta.after {
                            // 디렉토리 생성
                            if let Some(parent) = file_path.parent() {
                                let _ = std::fs::create_dir_all(parent);
                            }
                            std::fs::write(&file_path, content)
                                .map_err(|e| format!("파일 쓰기 실패: {}", e))?;
                            println!(
                                "  {} {} {}",
                                delta.delta_type.icon().color(delta.delta_type.color()),
                                action,
                                delta.file_path.green()
                            );
                        }
                    }
                    super::types::DeltaType::Removed => {
                        if file_path.exists() {
                            std::fs::remove_file(&file_path)
                                .map_err(|e| format!("파일 삭제 실패: {}", e))?;
                            println!(
                                "  {} {} {}",
                                delta.delta_type.icon().color(delta.delta_type.color()),
                                action,
                                delta.file_path.red()
                            );
                        }
                    }
                }
            }
        }
    }

    if !dry_run {
        // 상태 변경
        proposal.set_status(ChangeStatus::Applied, Some("변경 적용됨".to_string()))?;
        save_change(&proposal)?;

        println!();
        println!("{} 변경을 적용했습니다: {}", "Applied".green().bold(), id);
        println!();
        println!("  {} gido change archive {}", "Archive:".dimmed(), id);
    }

    Ok(())
}

/// 아카이브
pub fn handle_archive(id: &str) -> Result<(), String> {
    let mut proposal = load_change(id)?;

    // 상태 확인
    let allowed_statuses = [
        ChangeStatus::Applied,
        ChangeStatus::Rejected,
        ChangeStatus::Approved,
    ];

    if !allowed_statuses.contains(&proposal.status) {
        return Err(format!(
            "applied, rejected, approved 상태에서만 아카이브할 수 있습니다 (현재: {})",
            proposal.status.as_str()
        ));
    }

    // 상태 변경
    proposal.set_status(ChangeStatus::Archived, Some("아카이브됨".to_string()))?;
    save_change(&proposal)?;

    // 아카이브 디렉토리로 이동
    let archive_dir = monthly_archive_dir();
    std::fs::create_dir_all(&archive_dir)
        .map_err(|e| format!("아카이브 디렉토리 생성 실패: {}", e))?;

    let src_dir = existing_change_dir(id)?;
    let timestamp = chrono::Utc::now().format("%Y-%m-%d");
    let dest_name = format!("{}-{}", timestamp, id);
    let dest_dir = archive_dir.join(&dest_name);

    // 디렉토리 복사
    copy_dir_all(&src_dir, &dest_dir)?;

    // 원본 삭제
    std::fs::remove_dir_all(&src_dir).map_err(|e| format!("원본 삭제 실패: {}", e))?;

    println!(
        "{} 변경을 아카이브했습니다: {}",
        "Archived".green().bold(),
        id
    );
    println!("  {} {}", "Location:".dimmed(), dest_dir.display());

    Ok(())
}

/// 디렉토리 복사
fn copy_dir_all(src: &std::path::Path, dst: &std::path::Path) -> Result<(), String> {
    std::fs::create_dir_all(dst).map_err(|e| format!("디렉토리 생성 실패: {}", e))?;

    let entries = std::fs::read_dir(src).map_err(|e| format!("디렉토리 읽기 실패: {}", e))?;

    for entry in entries.flatten() {
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());
        let file_type = entry
            .file_type()
            .map_err(|e| format!("파일 타입 확인 실패: {}", e))?;

        if file_type.is_dir() {
            copy_dir_all(&src_path, &dst_path)?;
        } else if file_type.is_file() {
            std::fs::copy(&src_path, &dst_path).map_err(|e| format!("파일 복사 실패: {}", e))?;
        } else {
            return Err(format!(
                "안전하지 않은 아카이브 항목: {}",
                src_path.display()
            ));
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::copy_dir_all;

    #[cfg(unix)]
    #[test]
    fn copy_dir_all_rejects_symlinked_entries() {
        let src = tempfile::tempdir().expect("src dir");
        let dst = tempfile::tempdir().expect("dst dir");
        let outside = tempfile::NamedTempFile::new().expect("outside file");
        std::os::unix::fs::symlink(outside.path(), src.path().join("proposal.json"))
            .expect("proposal symlink");

        let err = copy_dir_all(src.path(), dst.path())
            .expect_err("symlinked archive entry must be rejected");

        assert!(err.contains("안전하지 않은 아카이브 항목"));
    }
}

/// 변경 검증
pub fn handle_validate(id: &str) -> Result<(), String> {
    let proposal = load_change(id)?;

    println!("{} {} 검증", "Validating".cyan().bold(), id);
    println!();

    let mut is_valid = true;

    // 1. 필수 필드 확인
    if proposal.title.is_empty() {
        println!("  {} 제목이 비어있습니다", "✗".red());
        is_valid = false;
    } else {
        println!("  {} 제목 설정됨", "✓".green());
    }

    if proposal.reason.is_empty() {
        println!("  {} 변경 이유가 비어있습니다", "✗".red());
        is_valid = false;
    } else {
        println!("  {} 변경 이유 설정됨", "✓".green());
    }

    // 2. 영향 스펙 확인
    if proposal.affected_specs.is_empty() {
        println!("  {} 영향받는 스펙이 없습니다", "!".yellow());
    } else {
        let mut missing = Vec::new();
        for spec_id in &proposal.affected_specs {
            if !super::helpers::spec_exists(spec_id) {
                missing.push(spec_id.clone());
            }
        }

        if missing.is_empty() {
            println!(
                "  {} 모든 스펙이 존재함 ({}개)",
                "✓".green(),
                proposal.affected_specs.len()
            );
        } else {
            println!("  {} 존재하지 않는 스펙: {}", "✗".red(), missing.join(", "));
            is_valid = false;
        }
    }

    // 3. 델타 확인
    if proposal.deltas.is_empty() {
        println!("  {} 델타가 없습니다", "!".yellow());
    } else {
        println!("  {} 델타 {}개", "✓".green(), proposal.deltas.len());
    }

    println!();
    if is_valid {
        println!("{} 검증 통과", "Valid".green().bold());
    } else {
        println!("{} 검증 실패", "Invalid".red().bold());
    }

    Ok(())
}
