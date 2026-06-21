//! Progress - 기도북 (스펙 진행 상황 대시보드)
//!
//! 프로젝트의 모든 스펙(기도) 상태를 한눈에 보여줍니다.

use clap::Subcommand;
use colored::Colorize;
use std::fs;
use std::path::PathBuf;

use crate::commands::spec::helpers::safe_spec_dir_path;

/// Progress 액션
#[derive(Subcommand, Clone)]
pub enum ProgressAction {
    /// 전체 현황 보기
    Show {
        /// 상세 보기
        #[arg(short, long)]
        detail: bool,
    },
    /// 특정 스펙 상세
    Spec {
        /// 스펙 이름
        name: String,
    },
}

/// 스펙 상태
#[derive(Debug, Clone, PartialEq)]
enum SpecStatus {
    Pending,    // 🙏 대기중
    InProgress, // 🔄 진행중
    Completed,  // ✅ 완료
    Blocked,    // ❌ 차단됨
}

impl SpecStatus {
    fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "pending" | "draft" => SpecStatus::Pending,
            "in_progress" | "active" | "진행중" => SpecStatus::InProgress,
            "completed" | "done" | "완료" => SpecStatus::Completed,
            "blocked" | "차단" => SpecStatus::Blocked,
            _ => SpecStatus::Pending,
        }
    }

    fn icon(&self) -> &'static str {
        match self {
            SpecStatus::Pending => "🙏",
            SpecStatus::InProgress => "🔄",
            SpecStatus::Completed => "✅",
            SpecStatus::Blocked => "❌",
        }
    }

    fn label(&self) -> &'static str {
        match self {
            SpecStatus::Pending => "대기중",
            SpecStatus::InProgress => "진행중",
            SpecStatus::Completed => "완료",
            SpecStatus::Blocked => "차단됨",
        }
    }
}

/// 스펙 정보
struct SpecInfo {
    name: String,
    status: SpecStatus,
    requirements_count: usize,
    implemented_count: usize,
    progress_pct: u8,
}

/// Progress 명령어 핸들러
pub fn handle_progress(action: ProgressAction) -> Result<(), String> {
    match action {
        ProgressAction::Show { detail } => handle_show(detail),
        ProgressAction::Spec { name } => handle_spec(&name),
    }
}

fn handle_show(detail: bool) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       📖 기도북 (Prayer Book)".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let specs = collect_specs()?;

    if specs.is_empty() {
        println!("\n  {} 등록된 스펙이 없습니다.", "📭".dimmed());
        println!("\n  {} 스펙 생성:", "→".dimmed());
        println!("    /gido:project:plan <name>       # 기획부터 시작");
        println!("    gido spec new <name>            # 직접 스펙 작성");
        return Ok(());
    }

    // 통계
    let total = specs.len();
    let pending = specs
        .iter()
        .filter(|s| s.status == SpecStatus::Pending)
        .count();
    let in_progress = specs
        .iter()
        .filter(|s| s.status == SpecStatus::InProgress)
        .count();
    let completed = specs
        .iter()
        .filter(|s| s.status == SpecStatus::Completed)
        .count();
    let blocked = specs
        .iter()
        .filter(|s| s.status == SpecStatus::Blocked)
        .count();

    // 전체 현황
    println!("\n  {}", "📊 전체 현황".yellow());
    println!("  {}", "─".repeat(40));
    println!("    총 기도: {} 개", total);
    println!("      🙏 대기중: {} 개", pending);
    println!("      🔄 진행중: {} 개", in_progress);
    println!("      ✅ 응답됨: {} 개", completed);
    if blocked > 0 {
        println!("      ❌ 차단됨: {} 개", blocked);
    }

    // 스펙 목록
    println!("\n  {}", "📁 스펙 목록".yellow());
    println!("  {}", "─".repeat(40));

    for spec in &specs {
        let progress_str = if spec.status == SpecStatus::InProgress {
            format!("진행률: {}%", spec.progress_pct)
        } else {
            spec.status.label().to_string()
        };

        println!(
            "    {:<12} {} {:<20} {}",
            spec.name,
            spec.status.icon(),
            truncate(&get_spec_title(&spec.name), 20),
            progress_str.dimmed()
        );

        if detail {
            println!(
                "               요구사항: {}/{}",
                spec.implemented_count, spec.requirements_count
            );
        }
    }

    // 추천 다음 작업
    println!("\n  {}", "💡 추천 다음 작업".yellow());
    println!("  {}", "─".repeat(40));

    if let Some(in_prog) = specs.iter().find(|s| s.status == SpecStatus::InProgress) {
        println!(
            "    gido code create {} --iterate    # 진행중인 기도 개선",
            in_prog.name
        );
    } else if let Some(pending_spec) = specs.iter().find(|s| s.status == SpecStatus::Pending) {
        println!(
            "    gido code create {}    # 새 기도 시작",
            pending_spec.name
        );
    } else {
        println!("    gido spec new <name>    # 새 스펙 생성");
    }

    Ok(())
}

fn handle_spec(name: &str) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", format!("       📜 {} 상세", name).cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let spec_dir = progress_spec_dir_path(name)?;
    if !spec_dir.exists() {
        return Err(format!("스펙이 존재하지 않습니다: {}", name));
    }

    let req_path = spec_dir.join("requirements.md");
    if !req_path.exists() {
        return Err("requirements.md 파일이 없습니다.".to_string());
    }

    let content = fs::read_to_string(&req_path).map_err(|e| format!("파일 읽기 실패: {}", e))?;

    // 메타데이터 파싱
    let status = extract_field(&content, "status").unwrap_or("draft".to_string());
    let version = extract_field(&content, "version").unwrap_or("1.0.0".to_string());

    // 요구사항 추출
    let requirements: Vec<&str> = content
        .lines()
        .filter(|line| line.starts_with("**REQ-") || line.starts_with("**NFR-"))
        .collect();

    let spec_status = SpecStatus::from_str(&status);

    println!("\n  {} {}", spec_status.icon(), name.bold());
    println!("    상태: {} ({})", spec_status.label(), status);
    println!("    버전: {}", version);
    println!("    요구사항: {} 개", requirements.len());

    // 요구사항 목록
    println!("\n  {}", "📋 요구사항 목록".yellow());
    println!("  {}", "─".repeat(40));

    for req in &requirements {
        // **REQ-001** [MUST] 형식 파싱
        let id = extract_req_id(req);
        let level = if req.contains("[MUST]") || req.contains("[SHALL]") {
            "[MUST]".red()
        } else if req.contains("[SHOULD]") {
            "[SHOULD]".yellow()
        } else if req.contains("[MAY]") {
            "[MAY]".green()
        } else {
            "[?]".dimmed()
        };

        println!("    {} {}", id, level);
    }

    // 관련 파일
    println!("\n  {}", "📁 관련 파일".yellow());
    println!("  {}", "─".repeat(40));

    let files = ["requirements.md", "design.md", "tasks.md", "planning.md"];
    for file in files {
        let path = spec_dir.join(file);
        let status_icon = if path.exists() {
            "✓".green()
        } else {
            "✗".dimmed()
        };
        println!("    {} {}", status_icon, file);
    }

    // 다음 단계
    println!("\n  {}", "💡 다음 단계".yellow());
    println!("  {}", "─".repeat(40));

    match spec_status {
        SpecStatus::Pending => {
            println!("    gido code create {}    # TDD 구현 시작", name);
        }
        SpecStatus::InProgress => {
            println!("    gido analyze gap {}    # Gap 분석", name);
            println!("    gido code create {} --iterate    # 반복 개선", name);
        }
        SpecStatus::Completed => {
            println!("    gido spec archive {}    # 완료 아카이브", name);
        }
        SpecStatus::Blocked => {
            println!("    # 차단 원인을 해결하세요");
        }
    }

    Ok(())
}

// ============================================================================
// 헬퍼 함수
// ============================================================================

fn collect_specs() -> Result<Vec<SpecInfo>, String> {
    let specs_dir = crate::gido_paths::specs_dir();
    if !specs_dir.exists() {
        return Ok(Vec::new());
    }

    let mut specs = Vec::new();

    for entry in fs::read_dir(&specs_dir).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();

        if !path.is_dir() {
            continue;
        }

        // legacy 디렉토리 스킵
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");

        if name == "legacy" || name.starts_with('.') {
            continue;
        }

        let req_path = path.join("requirements.md");
        if !req_path.exists() {
            continue;
        }

        let content = fs::read_to_string(&req_path).unwrap_or_default();
        let status_str = extract_field(&content, "status").unwrap_or("draft".to_string());
        let status = SpecStatus::from_str(&status_str);

        let requirements_count =
            content.matches("**REQ-").count() + content.matches("**NFR-").count();

        // 구현 상태 추정 (간단히)
        let implemented_count = if status == SpecStatus::Completed {
            requirements_count
        } else if status == SpecStatus::InProgress {
            requirements_count / 2
        } else {
            0
        };

        let progress_pct = (implemented_count * 100)
            .checked_div(requirements_count)
            .unwrap_or(0) as u8;

        specs.push(SpecInfo {
            name: name.to_string(),
            status,
            requirements_count,
            implemented_count,
            progress_pct,
        });
    }

    // 이름순 정렬
    specs.sort_by(|a, b| a.name.cmp(&b.name));

    Ok(specs)
}

fn extract_field(content: &str, field: &str) -> Option<String> {
    for line in content.lines() {
        if line.starts_with(&format!("{}:", field)) {
            return line.split(':').nth(1).map(|s| s.trim().to_string());
        }
    }
    None
}

fn extract_req_id(line: &str) -> String {
    let start = line.find("**").unwrap_or(0) + 2;
    let end = line[start..]
        .find("**")
        .map(|i| start + i)
        .unwrap_or(line.len());
    line[start..end].to_string()
}

fn get_spec_title(name: &str) -> String {
    let req_path = crate::gido_paths::specs_dir()
        .join(name)
        .join("requirements.md");
    if let Ok(content) = fs::read_to_string(&req_path) {
        // # Title 형식 찾기
        for line in content.lines() {
            if line.starts_with("# ") && !line.contains("Requirements") {
                return line[2..].trim().to_string();
            }
        }
    }
    name.to_string()
}

fn truncate(s: &str, max_len: usize) -> String {
    if s.chars().count() <= max_len {
        s.to_string()
    } else {
        format!("{}...", s.chars().take(max_len - 3).collect::<String>())
    }
}

fn progress_spec_dir_path(name: &str) -> Result<PathBuf, String> {
    safe_spec_dir_path(&crate::gido_paths::specs_dir(), name)
        .map_err(|_| format!("유효하지 않은 스펙 이름입니다: {}", name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_spec_dir_path_rejects_traversal_names() {
        for spec_name in ["", "../outside", "spec/../../outside", "/tmp/outside"] {
            assert!(progress_spec_dir_path(spec_name).is_err());
        }
    }
}
