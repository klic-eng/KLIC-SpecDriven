//! 웹 대시보드 헬퍼 함수
//!
//! 스펙 로딩, 파싱, 메타데이터 처리 등의 유틸리티 함수

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use super::types::{RequirementCounts, RequirementItem, SpecSummary};
use crate::analyzers::SpecTrust10Analyzer;
use crate::requirement_ids::{extract_first_requirement_id, extract_requirement_ids_from_spec};

pub fn is_safe_spec_id(id: &str) -> bool {
    if id.is_empty() || id.starts_with('/') || id.starts_with('\\') || id.contains('\\') {
        return false;
    }

    for segment in id.split('/') {
        if segment.is_empty() || segment == "." || segment.contains("..") {
            return false;
        }
    }

    true
}

pub fn safe_spec_dir_path(specs_dir: &Path, id: &str) -> Result<PathBuf, ()> {
    if !is_safe_spec_id(id) {
        return Err(());
    }

    let mut path = specs_dir.to_path_buf();
    for segment in id.split('/') {
        path.push(segment);
    }

    Ok(path)
}

fn is_real_file(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_file())
}

fn is_real_dir(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_dir())
}

// ═══════════════════════════════════════════════════════════════════════════
// 스펙 디렉토리 관련
// ═══════════════════════════════════════════════════════════════════════════

/// 스펙 디렉토리 찾기 (crate::gido_paths 우선, 개발 환경 폴백)
pub fn find_specs_dir() -> Option<PathBuf> {
    let specs = crate::gido_paths::specs_dir();
    if specs.exists() {
        return Some(specs);
    }

    // 개발 환경: CWD 상위의 .gido/specs 확인
    let current = std::env::current_dir().ok()?;
    let dev_specs = current.join("..").join(".gido").join("specs");
    if dev_specs.exists() {
        return Some(dev_specs);
    }

    None
}

// ═══════════════════════════════════════════════════════════════════════════
// 스펙 로딩
// ═══════════════════════════════════════════════════════════════════════════

pub fn load_specs() -> Vec<SpecSummary> {
    let specs_dir = match find_specs_dir() {
        Some(d) => d,
        None => return vec![],
    };

    let mut specs = Vec::new();
    collect_specs_recursive(&specs_dir, &specs_dir, &mut specs);
    specs
}

/// 재귀적으로 서브폴더에서 스펙 검색 (requirements.md가 있는 디렉토리를 스펙으로 인식)
pub fn collect_specs_recursive(base_dir: &Path, current_dir: &Path, specs: &mut Vec<SpecSummary>) {
    if let Ok(entries) = std::fs::read_dir(current_dir) {
        for entry in entries.flatten() {
            if !entry.file_type().is_ok_and(|file_type| file_type.is_dir()) {
                continue;
            }

            let path = entry.path();
            if !is_real_dir(&path) {
                continue;
            }

            let req_path = path.join("requirements.md");

            if is_real_file(&req_path) {
                // requirements.md가 있으면 스펙으로 인식
                // ID는 base_dir 기준 상대 경로 (예: edu-homepage-platform/phase-1-auth)
                let id = path
                    .strip_prefix(base_dir)
                    .map(|p| p.to_string_lossy().to_string().replace('\\', "/"))
                    .unwrap_or_else(|_| entry.file_name().to_string_lossy().to_string());

                let content = std::fs::read_to_string(&req_path).unwrap_or_default();
                let (title, tier, status, priority, tags) = parse_spec_metadata(&content);
                let requirements = parse_requirements(&content);
                let req_counts = count_requirements(&requirements);

                // 스펙용 TRUST 5 품질 분석 수행
                let analyzer = SpecTrust10Analyzer::new(path.clone());
                let analysis = analyzer.analyze();
                let quality_score = analysis.overall_score();

                let (created_at, updated_at) = file_timestamps(&req_path);
                specs.push(SpecSummary {
                    id,
                    title,
                    title_en: None,
                    tier,
                    status,
                    priority,
                    created_at,
                    updated_at,
                    tags,
                    requirements: req_counts,
                    quality_score,
                });
            }

            // 서브폴더도 계속 탐색 (스펙 내부의 서브 스펙도 찾기)
            collect_specs_recursive(base_dir, &path, specs);
        }
    }
}

fn format_system_time(t: SystemTime) -> String {
    let secs = t
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    // YYYY-MM-DD from unix seconds (UTC, no leap-second handling needed)
    let days = secs / 86400;
    let y400 = days / 146097;
    let mut rem = days % 146097;
    let y100 = (rem / 36524).min(3);
    rem -= y100 * 36524;
    let y4 = rem / 1461;
    rem %= 1461;
    let y1 = (rem / 365).min(3);
    rem -= y1 * 365;
    let year = y400 * 400 + y100 * 100 + y4 * 4 + y1 + 1970;
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    let months = if leap {
        [31u64, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
    } else {
        [31u64, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
    };
    let mut month = 1u64;
    let mut day = rem + 1;
    for m in &months {
        if day <= *m {
            break;
        }
        day -= m;
        month += 1;
    }
    format!("{year:04}-{month:02}-{day:02}")
}

/// Returns (created_at, updated_at) as YYYY-MM-DD strings from file metadata.
/// Falls back to today's ISO date if metadata is unavailable.
fn file_timestamps(path: &Path) -> (String, String) {
    let fallback = "2026-01-01".to_string();
    let meta = match std::fs::metadata(path) {
        Ok(m) => m,
        Err(_) => return (fallback.clone(), fallback),
    };
    let modified = meta
        .modified()
        .map(format_system_time)
        .unwrap_or_else(|_| fallback.clone());
    // Most filesystems don't expose creation time portably; use modified as created_at too.
    let created = meta
        .created()
        .map(format_system_time)
        .unwrap_or_else(|_| modified.clone());
    (created, modified)
}

// ═══════════════════════════════════════════════════════════════════════════
// 메타데이터 파싱
// ═══════════════════════════════════════════════════════════════════════════

/// YAML frontmatter 추출 (--- ... --- 사이의 텍스트)
/// 파일 시작 또는 첫 번째 heading 이후에 오는 첫 번째 --- 블록만 추출
fn extract_frontmatter(content: &str) -> Option<String> {
    let lines: Vec<&str> = content.lines().collect();
    let mut start_idx = None;

    // 파일 시작부터 최대 10줄 내에서 --- 찾기
    // (heading 이후에 오는 --- 도 허용)
    for (i, line) in lines.iter().enumerate().take(10) {
        if line.trim() == "---" {
            start_idx = Some(i);
            break;
        }
    }

    let start = start_idx?;

    // 첫 번째 --- 이후에 닫는 --- 찾기
    for (i, line) in lines.iter().enumerate().skip(start + 1) {
        if line.trim() == "---" {
            // start+1 ~ i-1 사이가 frontmatter
            return Some(lines[start + 1..i].join("\n"));
        }
    }

    None
}

pub fn parse_spec_metadata(content: &str) -> (String, String, String, String, Vec<String>) {
    let mut title = "Untitled".to_string();
    let mut tier = "core".to_string();
    let mut status = "draft".to_string();
    let mut priority = "medium".to_string();
    let mut tags = Vec::new();

    // 제목 추출 (첫 번째 # 라인)
    for line in content.lines() {
        if let Some(rest) = line.strip_prefix("# ") {
            title = rest.split(" - ").next().unwrap_or(rest).trim().to_string();
            break;
        }
    }

    // YAML frontmatter 파싱 - frontmatter 구분자 --- 사이만 파싱
    let frontmatter = extract_frontmatter(content);
    if let Some(fm) = frontmatter {
        for line in fm.lines() {
            let line = line.trim();
            if line.starts_with("tier:") {
                tier = line
                    .split(':')
                    .nth(1)
                    .unwrap_or("core")
                    .trim()
                    .trim_matches('"')
                    .to_string();
            } else if line.starts_with("status:") {
                status = line
                    .split(':')
                    .nth(1)
                    .unwrap_or("draft")
                    .trim()
                    .trim_matches('"')
                    .to_string();
            } else if line.starts_with("priority:") {
                priority = line
                    .split(':')
                    .nth(1)
                    .unwrap_or("medium")
                    .trim()
                    .trim_matches('"')
                    .to_string();
            } else if line.starts_with("tags:") {
                // 간단한 태그 파싱
                if let Some(tags_str) = line.split(':').nth(1) {
                    tags = tags_str
                        .trim()
                        .trim_matches(|c| c == '[' || c == ']')
                        .split(',')
                        .map(|s| s.trim().trim_matches('"').to_string())
                        .filter(|s| !s.is_empty())
                        .collect();
                }
            }
        }
    }

    (title, tier, status, priority, tags)
}

// ═══════════════════════════════════════════════════════════════════════════
// 요구사항 파싱
// ═══════════════════════════════════════════════════════════════════════════

pub fn parse_requirements(content: &str) -> Vec<RequirementItem> {
    let mut requirements = Vec::new();
    let mut seen_ids = HashSet::new();
    let lines: Vec<&str> = content.lines().collect();

    for (idx, raw_line) in lines.iter().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }

        let is_requirement_context = line.contains("**[")
            || line.contains("id:")
            || line.starts_with("|")
            || line.starts_with("### ")
            || line.contains("🟢")
            || line.contains("🔵")
            || line.contains("🟡")
            || line.contains("🔴")
            || line.contains("✅");

        if !is_requirement_context {
            continue;
        }

        let Some(id) = extract_first_requirement_id(line) else {
            continue;
        };

        if !seen_ids.insert(id.clone()) {
            continue;
        }

        let tier = if line.contains("🟢") || line.contains("✅") || line.contains("MVP") {
            "mvp"
        } else if line.contains("🔵") || line.contains("Core") {
            "core"
        } else if line.contains("🟡") || line.contains("Product") {
            "product"
        } else if line.contains("🔴") || line.contains("RFP") {
            "rfp"
        } else {
            "core"
        };

        let mut keyword = "MAY";
        for context_line in lines.iter().skip(idx).take(4) {
            let context = context_line.trim();
            if context.contains("MUST") || context.contains("SHALL") {
                keyword = "MUST";
                break;
            }
            if context.contains("SHOULD") {
                keyword = "SHOULD";
            }
        }

        let description = line
            .replace("**[", "")
            .replace("]**", "")
            .replace(&id, "")
            .replace("🟢", "")
            .replace("🔵", "")
            .replace("🟡", "")
            .replace("🔴", "")
            .replace("✅", "")
            .trim()
            .trim_start_matches(':')
            .trim()
            .to_string();

        requirements.push(RequirementItem {
            id: id.clone(),
            tier: tier.to_string(),
            keyword: keyword.to_string(),
            description: if description.is_empty() {
                format!("Requirement {}", id)
            } else {
                description
            },
            implemented: tier == "mvp",
        });
    }

    if requirements.is_empty() {
        for id in extract_requirement_ids_from_spec(content) {
            if seen_ids.insert(id.clone()) {
                requirements.push(RequirementItem {
                    id: id.clone(),
                    tier: "core".to_string(),
                    keyword: "MAY".to_string(),
                    description: format!("Requirement {}", id),
                    implemented: false,
                });
            }
        }
    }

    requirements
}

pub fn count_requirements(requirements: &[RequirementItem]) -> RequirementCounts {
    let mut counts = RequirementCounts {
        total: requirements.len() as u32,
        mvp: 0,
        core: 0,
        product: 0,
        rfp: 0,
    };

    for req in requirements {
        match req.tier.as_str() {
            "mvp" => counts.mvp += 1,
            "core" => counts.core += 1,
            "product" => counts.product += 1,
            "rfp" => counts.rfp += 1,
            _ => {}
        }
    }

    counts
}

pub fn count_sync_status(specs: &[SpecSummary]) -> (u32, u32) {
    let mut implemented = 0u32;
    let mut missing = 0u32;

    for spec in specs {
        implemented += spec.requirements.mvp;
        missing += spec.requirements.core + spec.requirements.product + spec.requirements.rfp;
    }

    (implemented, missing)
}

// ═══════════════════════════════════════════════════════════════════════════
// YAML 파싱
// ═══════════════════════════════════════════════════════════════════════════

/// YAML 값 추출 헬퍼
pub fn extract_yaml_value(content: &str, key: &str) -> String {
    for line in content.lines() {
        let line = line.trim();
        if line.starts_with(&format!("{}:", key)) {
            let value = line.split(':').nth(1).unwrap_or("").trim();
            return value.trim_matches('"').to_string();
        }
    }
    String::new()
}

// ═══════════════════════════════════════════════════════════════════════════
// PID 관리
// ═══════════════════════════════════════════════════════════════════════════

/// PID 파일 경로
pub fn get_pid_file() -> PathBuf {
    let gido_dir = crate::gido_paths::gido_dir();
    if !gido_dir.exists() {
        let _ = std::fs::create_dir_all(&gido_dir);
    }
    crate::gido_paths::web_pid_file()
}

/// 실행 중인 서버 PID 읽기
pub fn read_pid() -> Option<u32> {
    let pid_file = get_pid_file();
    std::fs::read_to_string(&pid_file)
        .ok()
        .and_then(|s| s.trim().parse().ok())
}

/// PID 저장
pub fn write_pid(pid: u32) {
    let pid_file = get_pid_file();
    let _ = std::fs::write(&pid_file, pid.to_string());
}

/// PID 파일 삭제
pub fn remove_pid() {
    let pid_file = get_pid_file();
    let _ = std::fs::remove_file(&pid_file);
}

/// 프로세스 실행 중인지 확인
pub fn is_process_running(pid: u32) -> bool {
    #[cfg(unix)]
    {
        use std::process::Command;
        let exists = Command::new("kill")
            .args(["-0", &pid.to_string()])
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);
        if !exists {
            return false;
        }

        let command = Command::new("ps")
            .args(["-p", &pid.to_string(), "-o", "command="])
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .unwrap_or_default();
        let command = command.to_ascii_lowercase();
        command.contains("gido") && command.contains("web") && command.contains("start")
    }
    #[cfg(windows)]
    {
        use std::process::Command;
        Command::new("tasklist")
            .args(["/FI", &format!("PID eq {}", pid)])
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).contains(&pid.to_string()))
            .unwrap_or(false)
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// 프로젝트 준수율 계산
// ═══════════════════════════════════════════════════════════════════════════

/// 프로젝트 전체 준수율 요약
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ProjectCompliance {
    pub rate: f64,
    pub violations: u32,
    pub warnings: u32,
}

impl Default for ProjectCompliance {
    fn default() -> Self {
        Self {
            rate: 100.0,
            violations: 0,
            warnings: 0,
        }
    }
}

/// 모든 스펙에 대해 ConstitutionChecker를 실행하여 프로젝트 준수율 계산
pub fn calculate_project_compliance() -> ProjectCompliance {
    let specs_dir = match find_specs_dir() {
        Some(d) => d,
        None => return ProjectCompliance::default(),
    };

    calculate_project_compliance_for_specs_dir(&specs_dir)
}

pub fn calculate_project_compliance_for_specs_dir(specs_dir: &Path) -> ProjectCompliance {
    use crate::compliance::constitution::ConstitutionChecker;

    let checker = ConstitutionChecker::new();
    let mut total_passed = 0usize;
    let mut total_rules = 0usize;
    let mut total_violations = 0u32;
    let mut total_warnings = 0u32;

    for entry in walkdir::WalkDir::new(specs_dir)
        .follow_links(false)
        .max_depth(3)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        if !entry.file_type().is_file() {
            continue;
        }
        let path = entry.path();
        if path.file_name().and_then(|n| n.to_str()) != Some("requirements.md") {
            continue;
        }

        let content = match std::fs::read_to_string(path) {
            Ok(c) if !c.is_empty() => c,
            _ => continue,
        };

        let result = checker.check_spec(&content);
        total_passed += result.passed_count;
        total_rules += result.total_count;

        for v in &result.violations {
            match v.severity {
                crate::compliance::Severity::Critical | crate::compliance::Severity::High => {
                    total_violations += 1;
                }
                _ => total_warnings += 1,
            }
        }
    }

    let rate = if total_rules > 0 {
        (total_passed as f64 / total_rules as f64) * 100.0
    } else {
        100.0
    };

    ProjectCompliance {
        rate,
        violations: total_violations,
        warnings: total_warnings,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_spec_dir_path_rejects_path_traversal_segments() {
        let base = Path::new("/tmp/specs");

        assert!(!is_safe_spec_id("../outside"));
        assert!(!is_safe_spec_id("spec/../../outside"));
        assert!(!is_safe_spec_id("/absolute"));
        assert!(!is_safe_spec_id(r"spec\phase"));
        assert!(!is_safe_spec_id("spec//phase"));
        assert!(safe_spec_dir_path(base, "../outside").is_err());
        assert!(safe_spec_dir_path(base, "spec/../../outside").is_err());
        assert!(safe_spec_dir_path(base, "/absolute").is_err());
        assert!(safe_spec_dir_path(base, r"spec\phase").is_err());
        assert!(safe_spec_dir_path(base, "spec//phase").is_err());
    }

    #[test]
    fn safe_spec_dir_path_accepts_single_and_phase_ids() {
        let base = Path::new("/tmp/specs");

        assert!(is_safe_spec_id("spec-a"));
        assert!(is_safe_spec_id("spec-a/phase-b"));
        assert_eq!(
            safe_spec_dir_path(base, "spec-a").expect("single id should be accepted"),
            base.join("spec-a")
        );
        assert_eq!(
            safe_spec_dir_path(base, "spec-a/phase-b").expect("phase id should be accepted"),
            base.join("spec-a").join("phase-b")
        );
    }

    #[cfg(unix)]
    #[test]
    fn collect_specs_recursive_skips_symlinked_spec_dirs() {
        let specs_dir = tempfile::tempdir().expect("specs dir");
        let outside = tempfile::tempdir().expect("outside spec");
        std::fs::write(
            outside.path().join("requirements.md"),
            "---\ntitle: \"Outside\"\n---\n\n## Requirements\n",
        )
        .expect("outside requirements");
        std::os::unix::fs::symlink(outside.path(), specs_dir.path().join("outside"))
            .expect("spec dir symlink");

        let mut specs = Vec::new();
        collect_specs_recursive(specs_dir.path(), specs_dir.path(), &mut specs);

        assert!(specs.is_empty(), "symlinked spec dirs must not be loaded");
    }

    #[cfg(unix)]
    #[test]
    fn is_real_file_rejects_symlinked_files() {
        let dir = tempfile::tempdir().expect("dir");
        let outside = tempfile::NamedTempFile::new().expect("outside file");
        let link = dir.path().join("requirements.md");
        std::os::unix::fs::symlink(outside.path(), &link).expect("file symlink");

        assert!(!is_real_file(&link));
    }
}
