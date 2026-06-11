//! Dev - 개발 도구 모듈
//!
//! TDD 기반 개발 워크플로우를 제공합니다.
//! - tdd: TDD 사이클 관리 (RED → GREEN → REFACTOR)
//! - review: 2단계 코드 리뷰
//! - verify: 최종 검증
//! - worktree: Git Worktree 격리 개발

use clap::Subcommand;
use colored::Colorize;
use std::path::PathBuf;
use std::process::Command;

use crate::commands::spec::helpers::safe_spec_dir_path;

/// Dev 액션
#[derive(Subcommand, Clone)]
pub enum DevAction {
    /// TDD 사이클 관리
    Tdd {
        /// 스펙 이름
        spec: String,

        /// 테스트 파일 경로 (자동 감지)
        #[arg(short, long)]
        test: Option<String>,

        /// 현재 단계 (red/green/refactor)
        #[arg(long)]
        phase: Option<String>,
    },
    /// 2단계 코드 리뷰
    Review {
        /// 리뷰 대상 (파일/디렉토리)
        target: Option<String>,

        /// 리뷰 타입 (quick/full)
        #[arg(short, long, default_value = "quick")]
        level: String,

        /// 보안 리뷰 포함
        #[arg(long)]
        security: bool,
    },
    /// 최종 검증 (TRUST 5)
    Verify {
        /// 검증 대상 스펙
        spec: Option<String>,

        /// 모든 스펙 검증
        #[arg(long)]
        all: bool,
    },
    /// Git Worktree 격리 개발
    Worktree {
        /// Worktree 액션
        #[command(subcommand)]
        action: WorktreeAction,
    },
}

/// Worktree 서브 액션
#[derive(Subcommand, Clone)]
pub enum WorktreeAction {
    /// 새 worktree 생성
    Create {
        /// 브랜치 이름
        branch: String,

        /// 스펙 이름 (선택)
        #[arg(short, long)]
        spec: Option<String>,
    },
    /// worktree 목록
    List,
    /// worktree 삭제
    Remove {
        /// 브랜치 이름
        branch: String,

        /// 강제 삭제
        #[arg(short, long)]
        force: bool,
    },
    /// worktree 전환
    Switch {
        /// 브랜치 이름
        branch: String,
    },
}

/// TDD 단계
#[derive(Debug, Clone, PartialEq)]
enum TddPhase {
    Red,      // 실패하는 테스트 작성
    Green,    // 테스트 통과하는 최소 코드
    Refactor, // 리팩토링
}

impl TddPhase {
    fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "red" => TddPhase::Red,
            "green" => TddPhase::Green,
            "refactor" => TddPhase::Refactor,
            _ => TddPhase::Red,
        }
    }

    fn icon(&self) -> &'static str {
        match self {
            TddPhase::Red => "🔴",
            TddPhase::Green => "🟢",
            TddPhase::Refactor => "🔄",
        }
    }

    fn label(&self) -> &'static str {
        match self {
            TddPhase::Red => "RED - 실패하는 테스트 작성",
            TddPhase::Green => "GREEN - 테스트 통과 코드 작성",
            TddPhase::Refactor => "REFACTOR - 코드 개선",
        }
    }

    fn next(&self) -> Self {
        match self {
            TddPhase::Red => TddPhase::Green,
            TddPhase::Green => TddPhase::Refactor,
            TddPhase::Refactor => TddPhase::Red,
        }
    }
}

/// Dev 명령어 핸들러
pub fn handle_dev(action: DevAction) -> Result<(), String> {
    match action {
        DevAction::Tdd { spec, test, phase } => {
            handle_tdd(&spec, test.as_deref(), phase.as_deref())
        }
        DevAction::Review {
            target,
            level,
            security,
        } => handle_review(target.as_deref(), &level, security),
        DevAction::Verify { spec, all } => handle_verify(spec.as_deref(), all),
        DevAction::Worktree { action } => handle_worktree(action),
    }
}

fn handle_tdd(spec: &str, test: Option<&str>, phase: Option<&str>) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       🔄 TDD 사이클".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let spec_dir = dev_spec_dir_path(spec)?;
    if !spec_dir.exists() {
        return Err(format!("스펙이 존재하지 않습니다: {}", spec));
    }

    let current_phase = phase.map(TddPhase::from_str).unwrap_or(TddPhase::Red);

    println!("\n  {} 스펙: {}", "📜".cyan(), spec.bold());
    println!(
        "  {} 현재 단계: {} {}",
        "🎯".cyan(),
        current_phase.icon(),
        current_phase.label()
    );

    // TDD 가이드 출력
    println!("\n  {}", "📋 TDD 가이드".yellow());
    println!("  {}", "─".repeat(40));

    match current_phase {
        TddPhase::Red => {
            println!("    1. 요구사항 확인:");
            println!("       cat .gido/specs/{}/requirements.md", spec);
            println!("    2. 실패하는 테스트 작성:");
            println!("       - 테스트가 실패하는지 확인 (필수)");
            println!("       - 하나의 요구사항에 집중");
            println!("    3. 다음 단계:");
            println!("       gido dev tdd {} --phase green", spec);
        }
        TddPhase::Green => {
            println!("    1. 테스트 통과하는 최소 코드 작성:");
            println!("       - 테스트만 통과하면 됨");
            println!("       - 완벽한 코드 X, 동작하는 코드 O");
            println!("    2. 테스트 실행:");
            if let Some(t) = test {
                println!("       {}", t);
            } else {
                println!("       npm test / cargo test / pytest");
            }
            println!("    3. 다음 단계:");
            println!("       gido dev tdd {} --phase refactor", spec);
        }
        TddPhase::Refactor => {
            println!("    1. 코드 품질 개선:");
            println!("       - 중복 제거");
            println!("       - 네이밍 개선");
            println!("       - 구조 개선");
            println!("    2. 테스트 여전히 통과하는지 확인");
            println!("    3. 다음 사이클:");
            println!("       gido dev tdd {} --phase red", spec);
        }
    }

    // 다음 단계 표시
    let next = current_phase.next();
    println!("\n  {}", "💡 다음 단계".yellow());
    println!("  {}", "─".repeat(40));
    println!(
        "    {} {} → {} {}",
        current_phase.icon(),
        current_phase.label().split(" - ").next().unwrap_or(""),
        next.icon(),
        next.label().split(" - ").next().unwrap_or("")
    );

    // AI 지원 안내
    println!("\n  {}", "🤖 AI 지원 TDD".cyan());
    println!("  {}", "─".repeat(40));
    println!("    Claude Code에서 /gido:dev tdd {} 실행", spec);
    println!("    → AI가 TDD 사이클 (RED→GREEN→REFACTOR) 자동 진행");
    println!("    → 테스트 작성, 구현, 리팩토링 지원");

    Ok(())
}

fn handle_review(target: Option<&str>, level: &str, security: bool) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       👀 코드 리뷰".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let review_target = target.unwrap_or(".");
    let is_full = level == "full";

    println!("\n  {} 대상: {}", "📁".cyan(), review_target);
    println!(
        "  {} 레벨: {}",
        "🎯".cyan(),
        if is_full {
            "전체 리뷰"
        } else {
            "빠른 리뷰"
        }
    );
    if security {
        println!("  {} 보안 리뷰 포함", "🔒".cyan());
    }

    // 2단계 리뷰 프로세스
    println!("\n  {}", "📋 2단계 리뷰 프로세스".yellow());
    println!("  {}", "─".repeat(40));

    println!("\n  {} 1단계: 정적 분석", "1️⃣".bold());
    println!("    - 코드 스타일 검사");
    println!("    - 타입 검사");
    println!("    - 린트 오류 확인");

    if is_full {
        println!("\n  {} 2단계: 심층 리뷰", "2️⃣".bold());
        println!("    - 로직 검증");
        println!("    - 엣지 케이스 확인");
        println!("    - 성능 분석");
    }

    if security {
        println!("\n  {} 보안 리뷰", "🔒".bold());
        println!("    - OWASP Top 10 검사");
        println!("    - 인젝션 취약점");
        println!("    - 인증/인가 검증");
    }

    // 실행 명령어 제안
    println!("\n  {}", "💡 실행 명령어".yellow());
    println!("  {}", "─".repeat(40));
    println!("    eslint {} / cargo clippy / ruff check", review_target);

    // AI 지원 안내
    println!("\n  {}", "🤖 AI 지원 코드 리뷰".cyan());
    println!("  {}", "─".repeat(40));
    println!("    Claude Code에서 /gido:dev review 실행");
    println!("    → AI가 2단계 심층 코드 리뷰 수행");
    println!("    → 로직 검증, 버그 탐지, 개선안 제시");

    Ok(())
}

fn handle_verify(spec: Option<&str>, all: bool) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       ✅ TRUST 5 검증".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    println!("\n  {}", "📋 TRUST 5 체크리스트".yellow());
    println!("  {}", "─".repeat(40));

    let checks = [
        ("T", "Tested", "모든 요구사항에 대한 테스트 존재"),
        ("R", "Readable", "코드 가독성 및 문서화"),
        ("U", "Unified", "일관된 코드 스타일"),
        ("S", "Secured", "보안 취약점 없음"),
        ("T", "Trackable", "변경 이력 추적 가능"),
    ];

    for (initial, name, desc) in checks {
        println!("    {} {} - {}", initial.cyan().bold(), name.bold(), desc);
    }

    if let Some(s) = spec {
        println!("\n  {} 대상 스펙: {}", "📜".cyan(), s.bold());
    } else if all {
        println!("\n  {} 전체 스펙 검증", "📜".cyan());
    }

    // 검증 명령어
    println!("\n  {}", "💡 검증 명령어".yellow());
    println!("  {}", "─".repeat(40));
    println!("    gido validate all --strict    # 스펙 검증");
    println!("    npm test / cargo test         # 테스트 실행");
    println!("    gido dev review --security    # 보안 리뷰");

    // AI 지원 안내
    println!("\n  {}", "🤖 AI 지원 검증".cyan());
    println!("  {}", "─".repeat(40));
    println!("    Claude Code에서 /gido:dev verify 실행");
    println!("    → AI가 TRUST 5 기준으로 전체 검증 수행");
    println!("    → 테스트, 가독성, 보안 종합 분석");

    Ok(())
}

fn handle_worktree(action: WorktreeAction) -> Result<(), String> {
    match action {
        WorktreeAction::Create { branch, spec } => {
            println!(
                "\n{}",
                "═══════════════════════════════════════════════".cyan()
            );
            println!("{}", "       🌳 Worktree 생성".cyan().bold());
            println!(
                "{}",
                "═══════════════════════════════════════════════".cyan()
            );

            let worktree_path = format!(".gido/worktree/{}", branch);

            println!("\n  {} 브랜치: {}", "🔀".cyan(), branch.bold());
            println!("  {} 경로: {}", "📁".cyan(), worktree_path);
            if let Some(s) = &spec {
                println!("  {} 연결 스펙: {}", "📜".cyan(), s);
            }

            println!("\n  {}", "💡 실행 명령어".yellow());
            println!("  {}", "─".repeat(40));
            println!("    mkdir -p .gido/worktree");
            println!("    git worktree add {} -b feat/{}", worktree_path, branch);

            Ok(())
        }
        WorktreeAction::List => {
            println!(
                "\n{}",
                "═══════════════════════════════════════════════".cyan()
            );
            println!("{}", "       🌳 Worktree 목록".cyan().bold());
            println!(
                "{}",
                "═══════════════════════════════════════════════".cyan()
            );

            // git worktree list 실행
            match Command::new("git").args(["worktree", "list"]).output() {
                Ok(output) => {
                    let stdout = String::from_utf8_lossy(&output.stdout);
                    println!("\n{}", stdout);
                }
                Err(_) => {
                    println!("\n  {} git worktree list 실행 실패", "❌".red());
                }
            }

            Ok(())
        }
        WorktreeAction::Remove { branch, force } => {
            println!("\n  {} Worktree 삭제: {}", "🗑️".cyan(), branch);

            let worktree_path = format!(".gido/worktree/{}", branch);
            let cmd = if force {
                format!("git worktree remove {} --force", worktree_path)
            } else {
                format!("git worktree remove {}", worktree_path)
            };

            println!("\n  {}", "💡 실행 명령어".yellow());
            println!("    {}", cmd);

            Ok(())
        }
        WorktreeAction::Switch { branch } => {
            println!("\n  {} Worktree 전환: {}", "🔀".cyan(), branch);
            println!("\n  {}", "💡 실행 명령어".yellow());
            println!("    cd .gido/worktree/{}", branch);

            Ok(())
        }
    }
}

fn dev_spec_dir_path(spec: &str) -> Result<PathBuf, String> {
    safe_spec_dir_path(&crate::gido_paths::specs_dir(), spec)
        .map_err(|_| format!("유효하지 않은 스펙 이름입니다: {}", spec))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dev_spec_dir_path_rejects_traversal_names() {
        for spec_name in ["", "../outside", "spec/../../outside", "/tmp/outside"] {
            assert!(dev_spec_dir_path(spec_name).is_err());
        }
    }
}
