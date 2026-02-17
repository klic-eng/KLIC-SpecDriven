//! 프로젝트 스캔 및 자동 분류

use crate::utils::{
    get_language_tier, get_pdca_level, is_code_file, LanguageTier, PdcaLevel, TaskSize,
};
use std::fs;
use std::path::Path;

/// 프로젝트 스캔 결과
pub struct ScanResult {
    pub file_count: usize,
    pub total_lines: usize,
    pub task_size: TaskSize,
    pub pdca_level: PdcaLevel,
    pub tier_breakdown: TierBreakdown,
    pub primary_tier: LanguageTier,
}

/// 언어 티어별 파일 분포
pub struct TierBreakdown {
    pub tier1: usize,
    pub tier2: usize,
    pub tier3: usize,
    pub tier4: usize,
    pub experimental: usize,
}

/// 프로젝트 스캔하여 작업 크기 분류
pub fn scan_project_for_classification(scan_path: &str) -> ScanResult {
    let path = Path::new(scan_path);

    let mut total_lines = 0usize;
    let mut file_count = 0usize;
    let mut tier_breakdown = TierBreakdown {
        tier1: 0,
        tier2: 0,
        tier3: 0,
        tier4: 0,
        experimental: 0,
    };

    // 제외 패턴
    let gido_specs_str = crate::gido_paths::specs_dir().to_string_lossy().to_string();
    let gido_dir_str = crate::gido_paths::gido_dir().to_string_lossy().to_string();
    let exclude_patterns: Vec<&str> = vec![
        "node_modules",
        ".git",
        "dist",
        "build",
        ".next",
        "__pycache__",
        ".venv",
        "venv",
        "coverage",
        ".pytest_cache",
        "target",
        ".cargo",
        "vendor",
        ".claude",
    ];
    let exclude_owned = [gido_specs_str, gido_dir_str];
    let all_excludes: Vec<&str> = exclude_patterns
        .iter()
        .copied()
        .chain(exclude_owned.iter().map(|s| s.as_str()))
        .collect();

    if path.exists() && path.is_dir() {
        scan_directory_recursive(
            path,
            &all_excludes,
            &mut total_lines,
            &mut file_count,
            &mut tier_breakdown,
        );
    } else if path.exists() && path.is_file() {
        // 단일 파일
        if let Ok(content) = fs::read_to_string(path) {
            total_lines = content.lines().count();
            file_count = 1;
            update_tier_breakdown(path.to_str().unwrap_or(""), &mut tier_breakdown);
        }
    }

    // 라인 수 기반 분류
    let task_size = classify_lines_to_task_size(total_lines);
    let pdca_level = get_pdca_level(&task_size);

    // 주요 언어 티어 결정 (가장 많은 파일 수 기준)
    let primary_tier = determine_primary_tier(&tier_breakdown);

    ScanResult {
        file_count,
        total_lines,
        task_size,
        pdca_level,
        tier_breakdown,
        primary_tier,
    }
}

/// 티어 분포에서 주요 티어 결정
fn determine_primary_tier(breakdown: &TierBreakdown) -> LanguageTier {
    let tiers = [
        (breakdown.tier1, LanguageTier::Tier1),
        (breakdown.tier2, LanguageTier::Tier2),
        (breakdown.tier3, LanguageTier::Tier3),
        (breakdown.tier4, LanguageTier::Tier4),
        (breakdown.experimental, LanguageTier::Experimental),
    ];

    tiers
        .into_iter()
        .max_by_key(|(count, _)| *count)
        .filter(|(count, _)| *count > 0)
        .map(|(_, tier)| tier)
        .unwrap_or(LanguageTier::Unknown)
}

/// 디렉토리 재귀 스캔
fn scan_directory_recursive(
    dir: &Path,
    exclude_patterns: &[&str],
    total_lines: &mut usize,
    file_count: &mut usize,
    tier_breakdown: &mut TierBreakdown,
) {
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };

    for entry in entries.filter_map(|e| e.ok()) {
        let path = entry.path();
        let path_str = path.to_string_lossy();

        // 제외 패턴 체크
        if exclude_patterns.iter().any(|p| path_str.contains(p)) {
            continue;
        }

        if path.is_dir() {
            scan_directory_recursive(
                &path,
                exclude_patterns,
                total_lines,
                file_count,
                tier_breakdown,
            );
        } else if path.is_file() {
            let file_path = path.to_str().unwrap_or("");
            if is_code_file(file_path) {
                if let Ok(content) = fs::read_to_string(&path) {
                    *total_lines += content.lines().count();
                    *file_count += 1;
                    update_tier_breakdown(file_path, tier_breakdown);
                }
            }
        }
    }
}

/// 티어 분포 업데이트
fn update_tier_breakdown(file_path: &str, breakdown: &mut TierBreakdown) {
    let tier = get_language_tier(file_path);
    match tier {
        LanguageTier::Tier1 => breakdown.tier1 += 1,
        LanguageTier::Tier2 => breakdown.tier2 += 1,
        LanguageTier::Tier3 => breakdown.tier3 += 1,
        LanguageTier::Tier4 => breakdown.tier4 += 1,
        LanguageTier::Experimental => breakdown.experimental += 1,
        _ => {}
    }
}

/// 라인 수를 TaskSize로 분류
pub fn classify_lines_to_task_size(lines: usize) -> TaskSize {
    if lines < 10 {
        TaskSize::QuickFix
    } else if lines < 50 {
        TaskSize::MinorChange
    } else if lines < 200 {
        TaskSize::Feature
    } else {
        TaskSize::MajorFeature
    }
}
