//! 프로젝트 초기화 명령어
//! gido init 명령어 처리

use clap::ValueEnum;
use colored::Colorize;
use std::env;
use std::fs;
use std::path::Path;

use crate::utils::{find_gido_source, copy_dir_recursive};
use crate::installers::{install_ecc, install_gido_core, install_gsd, install_superpowers, install_moai};

/// 워크플로우 타입
#[derive(Copy, Clone, PartialEq, Eq, ValueEnum)]
pub enum Workflow {
    /// GSD - 빠른 반복, Solo 개발자용
    Quick,
    /// GIDO - RFC 2119 스펙 중심 (기본값)
    Spec,
    /// Superpowers - 서브에이전트 기반 TDD
    Subagent,
    /// MoAI - 완전 자동화
    Auto,
    /// 모든 워크플로우 설치
    All,
}

/// 워크플로우 이름 반환
pub fn workflow_name(workflow: Workflow) -> &'static str {
    match workflow {
        Workflow::Quick => "GSD (빠른 반복)",
        Workflow::Spec => "GIDO (스펙 중심)",
        Workflow::Subagent => "Superpowers (서브에이전트)",
        Workflow::Auto => "MoAI (완전 자동화)",
        Workflow::All => "전체",
    }
}

/// gido init 명령어 실행
pub fn init_project(name: &str, workflow: Workflow) -> Result<(), Box<dyn std::error::Error>> {
    println!("{}", "🙏 GIDO 프로젝트 초기화 시작...".cyan().bold());
    println!();

    // 대상 디렉토리 결정
    let target_dir = if name == "." {
        env::current_dir()?
    } else {
        let path = std::path::PathBuf::from(name);
        if !path.exists() {
            fs::create_dir_all(&path)?;
            println!("  {} 디렉토리 생성: {}", "✓".green(), name);
        }
        path.canonicalize()?
    };

    // gido 실행 파일 위치에서 .gido 소스 찾기
    let gido_source = find_gido_source()?;
    println!("  {} GIDO 소스 발견: {}", "✓".green(), gido_source.display());

    // .gido 디렉토리 생성
    let gido_target = target_dir.join(".gido");
    if !gido_target.exists() {
        fs::create_dir_all(&gido_target)?;
        println!("  {} .gido 디렉토리 생성", "✓".green());
    }

    // .claude 디렉토리 생성
    let claude_target = target_dir.join(".claude");
    if !claude_target.exists() {
        fs::create_dir_all(&claude_target)?;
        println!("  {} .claude 디렉토리 생성", "✓".green());
    }

    // ========================================
    // Layer 0: 기반 설치 (ECC + GIDO 코어) - 필수
    // ========================================
    println!();
    println!("{}", "📦 Layer 0: 기반 레이어 설치".cyan().bold());
    println!("  {}", "ECC (everything-claude-code)".dimmed());
    install_ecc(&gido_source, &claude_target)?;

    println!("  {}", "GIDO 코어 (스펙 중심 개발)".dimmed());
    install_gido_core(&gido_source, &gido_target, &claude_target)?;

    // ========================================
    // Layer 1: 워크플로우 플러그인 설치 (선택적)
    // ========================================
    if workflow != Workflow::Spec {
        println!();
        println!("{}", format!("🔧 Layer 1: 워크플로우 플러그인 ({})", workflow_name(workflow)).cyan().bold());
        install_workflow_plugins(&gido_source, &gido_target, &claude_target, workflow)?;
    }

    // 기본 설정 파일 복사
    println!();
    println!("{}", "⚙️  설정 파일 복사...".cyan());
    copy_config_files(&gido_source, &gido_target)?;

    // plugins.toml 생성
    create_plugins_toml(&gido_target, workflow)?;

    // 완료 메시지
    println!();
    println!("{}", "✨ GIDO 프로젝트 초기화 완료!".green().bold());
    println!();
    println!("설치된 구성:");
    println!("  • Layer 0: everything-claude-code + GIDO 코어");
    println!("  • Layer 1: {} 워크플로우", workflow_name(workflow));
    println!();
    println!("{}", "통합 명령어 (모든 워크플로우 공통):".cyan());
    println!("  {} - 스펙 작성", "/gido:spec".cyan());
    println!("  {} - 스펙 검증", "/gido:validate".cyan());
    println!("  {} - 구현 (TDD)", "/gido:amen".cyan());
    println!("  {} - 계획 수립", "/gido:plan".cyan());
    println!("  {} - 실행", "/gido:implement".cyan());
    println!("  {} - 검증", "/gido:verify".cyan());
    println!("  {} - 코드 리뷰", "/gido:review".cyan());
    println!("  {} - 자동 실행", "/gido:auto".cyan());
    println!();
    println!("활성 워크플로우: {}", workflow_name(workflow).cyan());
    println!("설정 변경: {} 편집", ".gido/plugins.toml".yellow());

    Ok(())
}

/// Layer 1: 워크플로우 플러그인 설치 (GIDO 코어 제외)
fn install_workflow_plugins(
    source: &Path,
    gido_target: &Path,
    claude_target: &Path,
    workflow: Workflow,
) -> Result<(), Box<dyn std::error::Error>> {
    match workflow {
        Workflow::Quick => install_gsd(source, gido_target, claude_target)?,
        Workflow::Spec => {}, // GIDO 코어는 Layer 0에서 이미 설치됨
        Workflow::Subagent => install_superpowers(source, gido_target, claude_target)?,
        Workflow::Auto => install_moai(source, gido_target, claude_target)?,
        Workflow::All => {
            install_gsd(source, gido_target, claude_target)?;
            install_superpowers(source, gido_target, claude_target)?;
            install_moai(source, gido_target, claude_target)?;
        }
    }
    Ok(())
}

/// plugins.toml 생성
fn create_plugins_toml(gido_target: &Path, workflow: Workflow) -> Result<(), Box<dyn std::error::Error>> {
    let plugins_path = gido_target.join("plugins.toml");

    if plugins_path.exists() {
        println!("  {} plugins.toml 이미 존재", "⊘".yellow());
        return Ok(());
    }

    let (gsd, sp, moai, primary) = match workflow {
        Workflow::Quick => (true, false, false, "gsd"),
        Workflow::Spec => (false, false, false, "gido"),
        Workflow::Subagent => (false, true, false, "sp"),
        Workflow::Auto => (false, false, true, "moai"),
        Workflow::All => (true, true, true, "gsd"),
    };

    let content = format!(r#"# GIDO 플러그인 설정
# 모든 명령어는 /gido:* 형식으로 통합됩니다
# 활성화된 워크플로우에 따라 내부적으로 위임됩니다

[meta]
version = "1.0"
primary_workflow = "{primary}"  # 다중 활성화 시 우선순위

[workflows]
gsd = {gsd}              # 빠른 반복 개발 (GSD)
superpowers = {sp}       # 서브에이전트 TDD
moai = {moai}            # 완전 자동화 (MoAI)

# 특정 명령어 위임 오버라이드 (선택적)
[delegation]
# plan = "gsd"           # /gido:plan → 항상 GSD로 위임
# auto = "moai"          # /gido:auto → 항상 MoAI로 위임

[fallback]
none_active = "gido_core"  # 워크플로우 비활성화 시 GIDO 기본 TDD로 폴백
"#);

    fs::write(&plugins_path, content)?;
    println!("  {} plugins.toml 생성", "✓".green());

    Ok(())
}

/// 설정 파일 복사
fn copy_config_files(source: &Path, target: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let config_files = [
        "preferences.toml",
        "constitution.toml",
        "README.md",
    ];

    let config_dirs = [
        "config",
        "token-optimization",
    ];

    // 파일 복사
    for file in config_files {
        let src = source.join(file);
        let dst = target.join(file);

        if src.exists() && !dst.exists() {
            fs::copy(&src, &dst)?;
            println!("  {} {}", "✓".green(), file);
        }
    }

    // 디렉토리 복사
    for dir in config_dirs {
        let src = source.join(dir);
        let dst = target.join(dir);

        if src.exists() && !dst.exists() {
            copy_dir_recursive(&src, &dst)?;
            println!("  {} {}/", "✓".green(), dir);
        }
    }

    Ok(())
}
