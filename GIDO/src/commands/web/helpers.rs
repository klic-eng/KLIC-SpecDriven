//! 웹 대시보드 헬퍼 함수
//!
//! 스펙 로딩, 파싱, 메타데이터 처리 등의 유틸리티 함수

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use crate::analyzers::SpecTrust5Analyzer;
use super::types::{RequirementCounts, RequirementItem, SpecSummary};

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
            let path = entry.path();
            if path.is_dir() {
                let req_path = path.join("requirements.md");

                if req_path.exists() {
                    // requirements.md가 있으면 스펙으로 인식
                    // ID는 base_dir 기준 상대 경로 (예: edu-homepage-platform/phase-1-auth)
                    let id = path.strip_prefix(base_dir)
                        .map(|p| p.to_string_lossy().to_string().replace('\\', "/"))
                        .unwrap_or_else(|_| entry.file_name().to_string_lossy().to_string());

                    let content = std::fs::read_to_string(&req_path).unwrap_or_default();
                    let (title, tier, status, priority, tags) = parse_spec_metadata(&content);
                    let requirements = parse_requirements(&content);
                    let req_counts = count_requirements(&requirements);

                    // 스펙용 TRUST 5 품질 분석 수행
                    let analyzer = SpecTrust5Analyzer::new(path.clone());
                    let analysis = analyzer.analyze();
                    let quality_score = analysis.overall_score();

                    specs.push(SpecSummary {
                        id,
                        title,
                        title_en: None,
                        tier,
                        status,
                        priority,
                        created_at: "2026-01-25".to_string(),
                        updated_at: "2026-01-25".to_string(),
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
        if line.starts_with("# ") {
            title = line[2..].split(" - ").next().unwrap_or(&line[2..]).trim().to_string();
            break;
        }
    }

    // YAML frontmatter 파싱 - frontmatter 구분자 --- 사이만 파싱
    let frontmatter = extract_frontmatter(content);
    if let Some(fm) = frontmatter {
        for line in fm.lines() {
            let line = line.trim();
            if line.starts_with("tier:") {
                tier = line.split(':').nth(1).unwrap_or("core").trim().trim_matches('"').to_string();
            } else if line.starts_with("status:") {
                status = line.split(':').nth(1).unwrap_or("draft").trim().trim_matches('"').to_string();
            } else if line.starts_with("priority:") {
                priority = line.split(':').nth(1).unwrap_or("medium").trim().trim_matches('"').to_string();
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

    // 1. YAML frontmatter 형식 파싱
    // 형식 1: { id: G-SFR-301, tier: MVP, priority: MUST, ... }
    // 형식 2: { id: G-SFR-CAM-001, tier: MVP, priority: MUST, ... }
    let yaml_re = regex::Regex::new(r#"\{\s*id:\s*([A-Z]+-[A-Z]+-\d+(?:-\d+)?)[^}]*tier:\s*(\w+)[^}]*priority:\s*(\w+)"#).unwrap();
    for cap in yaml_re.captures_iter(content) {
        let id = cap[1].to_string();
        if seen_ids.contains(&id) { continue; }
        seen_ids.insert(id.clone());

        let tier = cap[2].to_lowercase();
        let keyword = cap[3].to_uppercase();

        requirements.push(RequirementItem {
            id: id.clone(),
            tier: tier.clone(),
            keyword: keyword.clone(),
            description: format!("Requirement {}", id),
            implemented: tier == "mvp",
        });
    }

    // 2. 테이블 형식 파싱: | G-SFR-301 | 🟢 MVP | MUST |
    let table_re = regex::Regex::new(r"\|\s*([A-Z]+-[A-Z]+-\d+(?:-\d+)?)\s*\|\s*(🟢|🔵|🟡|🔴)?\s*(\w+)?\s*\|\s*(MUST|SHOULD|MAY)\s*\|").unwrap();
    for cap in table_re.captures_iter(content) {
        let id = cap[1].to_string();
        if seen_ids.contains(&id) { continue; }
        seen_ids.insert(id.clone());

        // 티어 판단 (이모지 또는 텍스트)
        let tier = match cap.get(2).map(|m| m.as_str()) {
            Some("🟢") => "mvp",
            Some("🔵") => "core",
            Some("🟡") => "product",
            Some("🔴") => "rfp",
            _ => match cap.get(3).map(|m| m.as_str().to_lowercase()).as_deref() {
                Some("mvp") => "mvp",
                Some("core") => "core",
                Some("product") => "product",
                Some("rfp") => "rfp",
                _ => "mvp",
            }
        };

        let keyword = cap.get(4).map(|m| m.as_str()).unwrap_or("MUST");

        requirements.push(RequirementItem {
            id: id.clone(),
            tier: tier.to_string(),
            keyword: keyword.to_string(),
            description: format!("Requirement {}", id),
            implemented: tier == "mvp",
        });
    }

    // 3. 본문 형식 파싱: 🟢 **[G-SFR-301]** MVP
    let body_re = regex::Regex::new(r"(🟢|🔵|🟡|🔴|✅)\s*\*\*\[([A-Z]+-[A-Z]+-\d+(?:-\d+)?)\]\*\*").unwrap();
    for cap in body_re.captures_iter(content) {
        let emoji = cap[1].to_string();
        let id = cap[2].to_string();
        if seen_ids.contains(&id) { continue; }
        seen_ids.insert(id.clone());

        let tier = match emoji.as_str() {
            "🟢" | "✅" => "mvp",
            "🔵" => "core",
            "🟡" => "product",
            "🔴" => "rfp",
            _ => "mvp",
        };

        // 해당 라인에서 MUST/SHOULD/MAY 찾기
        let keyword = if content.contains(&format!("[{}]** MVP", id)) && content.contains("MUST") {
            "MUST"
        } else if content.contains("SHOULD") {
            "SHOULD"
        } else {
            "MAY"
        };

        requirements.push(RequirementItem {
            id: id.clone(),
            tier: tier.to_string(),
            keyword: keyword.to_string(),
            description: format!("Requirement {}", id),
            implemented: tier == "mvp",
        });
    }

    // 4. 레거시 형식 파싱: **[G-SFR-CAM-001]** (이모지 없음)
    let legacy_re = regex::Regex::new(r"\*\*\[([A-Z]+-[A-Z]+-(?:[A-Z]+-)?(?:\d+))\]\*\*").unwrap();
    for cap in legacy_re.captures_iter(content) {
        let id = cap[1].to_string();
        if seen_ids.contains(&id) { continue; }
        seen_ids.insert(id.clone());

        // 티어 판단 (이모지 기반)
        let tier = if content.contains(&format!("✅ **[{}]**", id)) || content.contains(&format!("🟢 **[{}]**", id)) {
            "mvp"
        } else if content.contains(&format!("🔵 **[{}]**", id)) {
            "core"
        } else if content.contains(&format!("🟡 **[{}]**", id)) {
            "product"
        } else if content.contains(&format!("🔴 **[{}]**", id)) {
            "rfp"
        } else {
            "mvp"
        };

        let keyword = if content.contains("MUST") {
            "MUST"
        } else if content.contains("SHOULD") {
            "SHOULD"
        } else {
            "MAY"
        };

        requirements.push(RequirementItem {
            id: id.clone(),
            tier: tier.to_string(),
            keyword: keyword.to_string(),
            description: format!("Requirement {}", id),
            implemented: tier == "mvp",
        });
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
        Command::new("kill")
            .args(["-0", &pid.to_string()])
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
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
