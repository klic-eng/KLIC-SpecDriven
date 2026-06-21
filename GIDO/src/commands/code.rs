//! Code 명령어 - 코드 관리 (new hierarchical command)
//!
//! amen → code create migration target

use clap::Subcommand;
use colored::Colorize;
use std::path::{Component, Path, PathBuf};

/// Code 액션
#[derive(Subcommand, Clone)]
pub enum CodeAction {
    /// 스펙에서 코드 생성 (amen → code create)
    Create {
        /// 스펙 이름
        spec: String,

        /// TDD 모드 (테스트 먼저 생성)
        #[arg(long)]
        tdd: bool,

        /// 자동 반복 개선
        #[arg(long)]
        iterate: bool,

        /// 최대 반복 횟수 (기본: 3)
        #[arg(long, default_value = "3")]
        max_iterations: u32,

        /// 목표 매치율 (기본: 90)
        #[arg(long, default_value = "90")]
        target_rate: u32,

        /// 출력 디렉토리 (기본: src/)
        #[arg(short, long, default_value = "src")]
        output: String,

        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,

        /// 드라이런 모드
        #[arg(long)]
        dry_run: bool,
    },
    /// 코드 경로 분석
    Analyze {
        /// 분석할 코드 경로
        path: String,
    },
    /// 코드 검토
    Review {
        /// 검토 대상 (None이면 전체)
        target: Option<String>,
    },
    /// 코드 수정 (autofix → code fix)
    Fix {
        /// 스펙 이름 (없으면 전체)
        #[arg(short, long)]
        name: Option<String>,

        /// 목표 매치율
        #[arg(long)]
        until: Option<u32>,
    },
    /// 코드 품질 검사
    Quality {
        /// 검사할 코드 경로
        path: String,
    },
}

/// Code 명령어 핸들러
pub fn handle_code(action: CodeAction) -> Result<(), String> {
    match action {
        CodeAction::Create { spec, .. } => {
            let req_path =
                resolve_code_create_spec_path(&crate::gido_paths::project_root(), &spec)?;
            eprintln!(
                "\n{}",
                "⚠️  DEPRECATED: This command has been moved to Claude Code Skills."
                    .yellow()
                    .bold()
            );
            eprintln!("\n  Use instead:");
            eprintln!("     {}", "/gido:code:create".cyan());
            eprintln!("\n  Benefits:");
            eprintln!("     • Full LLM context for better code generation");
            eprintln!("     • Interactive TDD workflow");
            eprintln!("     • Can ask questions during implementation");
            eprintln!("\n  Spec: {}\n", req_path.display());
            Ok(())
        }
        CodeAction::Analyze { path } => {
            println!("  코드 분석: {}", path);
            println!("  이 기능은 추후 구현 예정입니다.");
            Ok(())
        }
        CodeAction::Review { target } => {
            // TIP: Guide users to Claude Code Skills for interactive review
            eprintln!(
                "\n{}",
                "TIP: For interactive review, use Claude Code Skill instead:".yellow()
            );
            eprintln!("     {}\n", "/gido:code:review".cyan());
            match target {
                Some(t) => println!("  코드 검토: {}", t),
                None => println!("  전체 코드 검토"),
            }
            println!("  이 기능은 추후 구현 예정입니다.");
            Ok(())
        }
        CodeAction::Fix { name, .. } => {
            eprintln!(
                "\n{}",
                "⚠️  DEPRECATED: This command has been moved to Claude Code Skills."
                    .yellow()
                    .bold()
            );
            eprintln!("\n  Use instead:");
            eprintln!("     {}", "/gido:code:fix".cyan());
            eprintln!("\n  Spec: {}\n", name.as_deref().unwrap_or("all specs"));
            Ok(())
        }
        CodeAction::Quality { path } => {
            super::quality::handle_quality(super::quality::QualityAction::Check {
                path,
                max_complexity: 10,
                verbose: false,
            })
        }
    }
}

fn resolve_code_create_spec_path(project_root: &Path, spec: &str) -> Result<PathBuf, String> {
    let mut components = Path::new(spec).components();
    let Some(Component::Normal(_)) = components.next() else {
        return Err(format!("잘못된 스펙 이름: {}", spec));
    };
    if components.next().is_some() {
        return Err(format!("잘못된 스펙 이름: {}", spec));
    }

    let req_path = project_root
        .join(".gido")
        .join("specs")
        .join(spec)
        .join("requirements.md");

    if req_path.is_file() {
        Ok(req_path)
    } else {
        Err(format!(
            "스펙을 찾을 수 없습니다: {}. 먼저 `gido spec new {}`를 실행하세요.",
            spec, spec
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::resolve_code_create_spec_path;
    use std::fs;

    #[test]
    fn resolve_code_create_spec_path_requires_existing_requirements() {
        let root = tempfile::tempdir().unwrap();

        let err = resolve_code_create_spec_path(root.path(), "missing").unwrap_err();

        assert!(err.contains("스펙을 찾을 수 없습니다"));
    }

    #[test]
    fn resolve_code_create_spec_path_rejects_path_traversal() {
        let root = tempfile::tempdir().unwrap();

        let err = resolve_code_create_spec_path(root.path(), "../secret").unwrap_err();

        assert!(err.contains("잘못된 스펙 이름"));
    }

    #[test]
    fn resolve_code_create_spec_path_returns_existing_requirements() {
        let root = tempfile::tempdir().unwrap();
        let spec_dir = root.path().join(".gido/specs/demo");
        fs::create_dir_all(&spec_dir).unwrap();
        fs::write(spec_dir.join("requirements.md"), "# demo").unwrap();

        let path = resolve_code_create_spec_path(root.path(), "demo").unwrap();

        assert_eq!(path, spec_dir.join("requirements.md"));
    }
}
