//! 프로젝트 초기화 명령어
//! gido init 명령어 처리

use chrono::Local;
use clap::ValueEnum;
use colored::Colorize;
use dialoguer::{Select, MultiSelect, theme::ColorfulTheme};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use crate::utils::{
    find_gido_source, copy_dir_recursive,
    setup_path_auto, install_gido_binary, get_reload_instruction,
};
use crate::installers::{
    install_ecc, install_gido_core, install_gsd, install_superpowers, install_moai,
    create_gido_dev_structure, create_gido_dev_structure_at,
    install_workflow_submodules, install_workflow_submodules_at,
    install_tools_submodules, install_tools_submodules_at,
    list_available_tools, TOOLS_SUBMODULES,
    init_all_submodules,
    create_specific_platform_structures_with_dev, print_platform_summary,
    detect_existing_platforms,
    Platform,
    extract_main_modules,
    needs_install, install_submodule_deps, print_deps_summary,
};

/// 초기화 모드
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum InitMode {
    /// 누락된 파일만 추가 (스마트 머지)
    Merge,
    /// 백업 후 덮어쓰기
    Force,
    /// 기존 삭제 후 새로 설치
    Clean,
}

/// 설치 범위
#[derive(Copy, Clone, PartialEq, Eq, ValueEnum, Debug)]
pub enum InstallScope {
    /// 프로젝트 로컬 설치 (.gido-dev/)
    Project,
    /// 글로벌 설치 (~/.gido/)
    Global,
    /// 둘 다 설치
    Both,
}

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

/// 플랫폼 문자열을 Platform으로 변환
fn parse_platforms(platform_strs: &[String], target_dir: &std::path::Path) -> Vec<Platform> {
    let mut platforms = Vec::new();

    for p in platform_strs {
        match p.to_lowercase().as_str() {
            "claude" => platforms.push(Platform::Claude),
            "gemini" => platforms.push(Platform::Gemini),
            "codex" => platforms.push(Platform::Codex),
            "auto" => {
                // 기존 폴더 자동 탐색
                let detected = detect_existing_platforms(target_dir);
                if detected.is_empty() {
                    // 아무것도 없으면 대화형 선택
                    platforms.extend(prompt_platform_selection());
                } else {
                    platforms.extend(detected);
                }
            }
            "all" => {
                platforms.push(Platform::Claude);
                platforms.push(Platform::Gemini);
                platforms.push(Platform::Codex);
            }
            _ => {
                println!("  {} 알 수 없는 플랫폼: {} (무시됨)", "⚠".yellow(), p);
            }
        }
    }

    // 중복 제거
    platforms.sort_by_key(|p| p.dir_name());
    platforms.dedup_by_key(|p| p.dir_name());

    // 비어있으면 Claude 기본
    if platforms.is_empty() {
        platforms.push(Platform::Claude);
    }

    platforms
}

/// 대화형 플랫폼 선택 (방향키)
fn prompt_platform_selection() -> Vec<Platform> {
    use std::io::IsTerminal;

    // 비대화형 터미널이면 Claude 기본 반환
    if !std::io::stdin().is_terminal() {
        println!("  {} 비대화형 모드 - Claude 기본 설치", "ℹ".blue());
        return vec![Platform::Claude];
    }

    println!();
    println!("{}", "🎯 설치할 AI 코딩 어시스턴트를 선택하세요".cyan().bold());
    println!("  {}", "(↑↓ 이동, Space 선택, Enter 확인)".dimmed());
    println!();

    let items = vec![
        "Claude Code (Anthropic) - 추천",
        "Gemini CLI (Google)",
        "Codex (OpenAI)",
    ];

    let defaults = vec![true, false, false]; // Claude 기본 선택

    let selections = MultiSelect::with_theme(&ColorfulTheme::default())
        .items(&items)
        .defaults(&defaults)
        .interact();

    let selections = match selections {
        Ok(s) => s,
        Err(_) => {
            println!("  {} 선택 취소 - Claude 기본 설치", "ℹ".blue());
            return vec![Platform::Claude];
        }
    };

    let mut platforms = Vec::new();
    for idx in selections {
        match idx {
            0 => platforms.push(Platform::Claude),
            1 => platforms.push(Platform::Gemini),
            2 => platforms.push(Platform::Codex),
            _ => {}
        }
    }

    // 아무것도 선택 안 하면 Claude 기본
    if platforms.is_empty() {
        println!("  {} 선택 없음 - Claude 기본 설치", "ℹ".blue());
        platforms.push(Platform::Claude);
    }

    println!();
    platforms
}

/// gido init 명령어 실행
pub fn init_project(name: &str, workflow: Workflow, mode: InitMode, scope: InstallScope, platform_strs: &[String], install_deps: Option<bool>, install_tools: Option<Vec<String>>, dev_mode: bool) -> Result<(), Box<dyn std::error::Error>> {
    println!("{}", "🙏 GIDO 프로젝트 초기화 시작...".cyan().bold());

    // 개발 모드 (모든 플랫폼에 -dev 접미사)
    let is_dev_mode = dev_mode;
    if is_dev_mode {
        println!("  {} 개발 모드: 모든 플랫폼에 -dev 접미사 적용", "⚙".yellow());
        println!("    {} .claude-dev, .gemini-dev, .codex-dev", "→".dimmed());
    }

    let scope_str = match scope {
        InstallScope::Project => "프로젝트 로컬 (.gido-dev/)",
        InstallScope::Global => "글로벌 (~/.gido/)",
        InstallScope::Both => "글로벌 + 프로젝트",
    };
    println!("  {} 설치 범위: {}", "→".dimmed(), scope_str.cyan());
    println!();

    // 대상 디렉토리 결정
    let target_dir = if name == "." {
        env::current_dir()?
    } else {
        let path = PathBuf::from(name);
        if !path.exists() {
            fs::create_dir_all(&path)?;
            println!("  {} 디렉토리 생성: {}", "✓".green(), name);
        }
        path.canonicalize()?
    };

    // gido 실행 파일 위치에서 .gido 소스 찾기
    let gido_source = find_gido_source()?;
    println!("  {} GIDO 소스 발견: {}", "✓".green(), gido_source.display());

    // .gido 디렉토리 처리
    let gido_target = target_dir.join(".gido");
    // Claude 디렉토리는 첫 번째 플랫폼 기준으로 결정 (보통 Claude)
    let claude_dir_name = if is_dev_mode { ".claude-dev" } else { ".claude" };
    let claude_target = target_dir.join(claude_dir_name);

    // 기존 디렉토리 존재 시 모드별 처리
    if gido_target.exists() || claude_target.exists() {
        match mode {
            InitMode::Merge => {
                println!("  {} 기존 설정 발견 - 스마트 머지 모드", "ℹ".blue());
                println!("    {}", "(누락된 파일만 추가, 기존 파일 유지)".dimmed());
            }
            InitMode::Force => {
                println!("  {} 기존 설정 발견 - 백업 후 덮어쓰기", "⚠".yellow());
                backup_existing(&target_dir, &gido_target, &claude_target)?;
                // 기존 디렉토리 삭제
                if gido_target.exists() {
                    fs::remove_dir_all(&gido_target)?;
                }
                if claude_target.exists() {
                    fs::remove_dir_all(&claude_target)?;
                }
            }
            InitMode::Clean => {
                println!("  {} 기존 설정 발견 - 삭제 후 새로 설치", "⚠".yellow());
                if gido_target.exists() {
                    fs::remove_dir_all(&gido_target)?;
                    println!("    {} .gido 삭제됨", "✗".red());
                }
                if claude_target.exists() {
                    fs::remove_dir_all(&claude_target)?;
                    println!("    {} .claude 삭제됨", "✗".red());
                }
            }
        }
    }

    // .gido 디렉토리 생성
    if !gido_target.exists() {
        fs::create_dir_all(&gido_target)?;
        println!("  {} .gido 디렉토리 생성", "✓".green());
    }

    // 플랫폼 파싱 및 디렉토리 생성
    let platforms = parse_platforms(platform_strs, &target_dir);
    println!("{}", "📁 플랫폼 설치".cyan());
    for p in &platforms {
        println!("  {} {}", "→".dimmed(), p.display_name());
    }
    create_specific_platform_structures_with_dev(&target_dir, &platforms, is_dev_mode)?;

    // ========================================
    // Step 0: 서브모듈 설치 (scope에 따라 분기)
    // ========================================
    println!();
    println!("{}", "📦 Step 0: 서브모듈 설치 (git submodule)".cyan().bold());

    let workflow_name_str = match workflow {
        Workflow::Quick => "quick",
        Workflow::Spec => "spec",
        Workflow::Subagent => "subagent",
        Workflow::Auto => "auto",
        Workflow::All => "all",
    };

    // 홈 디렉토리
    let home_dir = crate::utils::dirs_home();
    let global_gido = home_dir.join(".gido");

    // scope에 따른 설치
    let gido_source = match scope {
        InstallScope::Global => {
            // 글로벌만 설치 (git clone 사용)
            println!("  {} 글로벌 설치: ~/.gido/", "→".dimmed());
            create_gido_dev_structure_at(&global_gido)?;
            install_workflow_submodules_at(&global_gido, workflow_name_str, false)?;
            global_gido.clone()
        }
        InstallScope::Project => {
            // 프로젝트만 설치 (git submodule 사용)
            println!("  {} 프로젝트 설치: .gido-dev/", "→".dimmed());
            create_gido_dev_structure(&target_dir)?;
            install_workflow_submodules(&target_dir, workflow_name_str)?;
            init_all_submodules(&target_dir)?;
            target_dir.join(".gido-dev")
        }
        InstallScope::Both => {
            // 글로벌 먼저 설치 (git clone)
            println!("  {} 글로벌 설치: ~/.gido/", "→".dimmed());
            create_gido_dev_structure_at(&global_gido)?;
            install_workflow_submodules_at(&global_gido, workflow_name_str, false)?;

            // 프로젝트는 심볼릭 링크로 연결
            println!("  {} 프로젝트 링크: .gido-dev/ → ~/.gido/", "→".dimmed());
            let gido_dev_path = target_dir.join(".gido-dev");
            if !gido_dev_path.exists() {
                #[cfg(unix)]
                std::os::unix::fs::symlink(&global_gido, &gido_dev_path)?;
                #[cfg(windows)]
                std::os::windows::fs::symlink_dir(&global_gido, &gido_dev_path)?;
                println!("  {} 심볼릭 링크 생성", "✓".green());
            }
            global_gido.clone()
        }
    };

    // ========================================
    // Step 0.5: 도구 서브모듈 설치 (선택적)
    // ========================================
    let tools_to_install = match install_tools {
        Some(ref tools) if tools.is_empty() => {
            // --no-tools: 설치 안함
            vec![]
        }
        Some(ref tools) => {
            // --tools 옵션으로 지정됨
            tools.iter().map(|s| s.as_str()).collect()
        }
        None => {
            // 대화형 선택
            prompt_tools_install()
        }
    };

    if !tools_to_install.is_empty() {
        println!();
        println!("{}", "🔧 도구 서브모듈 설치".cyan().bold());
        match scope {
            InstallScope::Global => {
                install_tools_submodules_at(&gido_source, &tools_to_install, false)?;
            }
            _ => {
                install_tools_submodules(&target_dir, &tools_to_install)?;
                init_all_submodules(&target_dir)?;
            }
        }
    }

    // ========================================
    // main-modules 추출 (crates.io 배포용 임베디드)
    // ========================================
    println!();
    println!("{}", "📦 main-modules 설치 (임베디드)".cyan().bold());
    extract_main_modules(&gido_source)?;

    // ========================================
    // Layer 0: 기반 설치 (ECC + GIDO 코어) - 필수
    // ========================================
    println!();
    println!("{}", "📦 Layer 1: 기반 레이어 설치".cyan().bold());
    println!("  {}", "ECC (everything-claude-code)".dimmed());

    // 선택된 플랫폼들에 ECC 설치
    for platform in &platforms {
        let platform_target = target_dir.join(platform.get_dir_name(is_dev_mode));
        install_ecc(&gido_source, &platform_target)?;
    }

    println!("  {}", "GIDO 코어 (스펙 중심 개발)".dimmed());
    // 선택된 플랫폼들에 GIDO 코어 설치
    for platform in &platforms {
        let platform_target = target_dir.join(platform.get_dir_name(is_dev_mode));
        install_gido_core(&gido_source, &gido_target, &platform_target)?;
    }

    // ========================================
    // Layer 1: 워크플로우 플러그인 설치 (선택적)
    // ========================================
    if workflow != Workflow::Spec {
        println!();
        println!("{}", format!("🔧 Layer 1: 워크플로우 플러그인 ({})", workflow_name(workflow)).cyan().bold());
        // 선택된 플랫폼들에 워크플로우 플러그인 설치
        for platform in &platforms {
            let platform_target = target_dir.join(platform.get_dir_name(is_dev_mode));
            install_workflow_plugins(&gido_source, &gido_target, &platform_target, workflow)?;
        }
    }

    // 기본 설정 파일 복사
    println!();
    println!("{}", "⚙️  설정 파일 복사...".cyan());
    copy_config_files(&gido_source, &gido_target)?;

    // ========================================
    // 통합 네임스페이스 스킬 링크 (.claude/skills/gido/)
    // ========================================
    println!();
    println!("{}", format!("🔗 통합 네임스페이스 설정 ({}/skills/gido/)", claude_dir_name).cyan().bold());
    setup_unified_skill_links(&target_dir, &gido_source, claude_dir_name)?;

    // plugins.toml 생성
    create_plugins_toml(&gido_target, workflow)?;

    // ========================================
    // 서브모듈 의존성 설치 (선택적)
    // ========================================
    let should_install_deps = match install_deps {
        Some(true) => true,
        Some(false) => false,
        None => prompt_deps_install(&gido_source, workflow),
    };

    if should_install_deps {
        println!();
        println!("{}", "📦 서브모듈 의존성 설치".cyan().bold());
        install_workflow_deps(&gido_source, workflow, scope == InstallScope::Global)?;
    }

    // ========================================
    // PATH 환경변수 설정 (글로벌 설치 시)
    // ========================================
    if matches!(scope, InstallScope::Global | InstallScope::Both) {
        println!();
        println!("{}", "🔧 PATH 환경변수 설정".cyan().bold());

        // gido 바이너리를 ~/.gido/bin에 복사
        match install_gido_binary() {
            Ok(_) => println!("  {} gido 바이너리 설치 완료", "✓".green()),
            Err(e) => println!("  {} 바이너리 설치 실패: {}", "⚠".yellow(), e),
        }

        // PATH 자동 설정
        let path_result = setup_path_auto();

        if path_result.success {
            println!("  {} {}", "✓".green(), path_result.message);

            if path_result.needs_reload {
                if let Some(ref config_path) = path_result.config_path {
                    let reload_cmd = get_reload_instruction(path_result.shell, config_path);
                    println!();
                    println!("  {} 셸 재로드 필요:", "ℹ".blue());
                    println!("    {}", reload_cmd.yellow());
                }
            }
        } else {
            println!("  {} {}", "⚠".yellow(), path_result.message);
        }
    }

    // 플랫폼별 설치 요약
    print_platform_summary(&target_dir);

    // 완료 메시지
    println!();
    println!("{}", "✨ GIDO 프로젝트 초기화 완료!".green().bold());
    println!();
    println!("설치된 플랫폼:");
    for p in &platforms {
        println!("  • {} {}  ({})", "✓".green(), p.get_dir_name(is_dev_mode), p.display_name());
    }
    println!();
    println!("설치된 구성:");
    println!("  • Layer 0: everything-claude-code + GIDO 코어");
    println!("  • Layer 1: {} 워크플로우", workflow_name(workflow));
    println!();
    println!("{}", "통합 네임스페이스 명령어:".cyan());
    println!("  {} - 스펙 작성", "/gido:core:spec".cyan());
    println!("  {} - 스펙 검증", "/gido:core:validate".cyan());
    println!("  {} - 구현 (TDD)", "/gido:core:amen".cyan());
    println!("  {} - 갭 분석", "/gido:core:gap".cyan());
    println!("  {} - 역공학", "/gido:core:reverse".cyan());
    println!("  {} - GSD 진행", "/gido:gsd:progress".cyan());
    println!("  {} - MoAI 상태", "/gido:moai:status".cyan());
    println!();
    println!("활성 워크플로우: {}", workflow_name(workflow).cyan());
    println!("설정 변경: {} 편집", ".gido/plugins.toml".yellow());

    // PATH 설정 안내 (프로젝트 로컬 설치 시)
    if scope == InstallScope::Project {
        println!();
        println!("{}", "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━".dimmed());
        println!("{}", "💡 gido CLI를 어디서든 사용하려면:".yellow().bold());
        println!();
        println!("  {} 글로벌 설치 (권장):", "방법 1.".cyan());
        println!("    {}", "gido init . --global".yellow());
        println!("    → ~/.gido/bin에 설치 + PATH 자동 설정");
        println!();
        println!("  {} 수동 PATH 설정:", "방법 2.".cyan());
        print_path_instructions();
        println!("{}", "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━".dimmed());
    }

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

    // 워크플로우별 우선순위 리스트 생성
    let priority_list = match workflow {
        Workflow::Quick => r#"priority = [
    "gsd",           # 1순위: 빠른 반복 개발 (Get Shit Done)
    # "superpowers", # 2순위: 서브에이전트 TDD (비활성화)
    # "moai",        # 3순위: 완전 자동화 (비활성화)
]"#,
        Workflow::Spec => r#"priority = [
    # "gsd",         # 빠른 반복 개발 (비활성화)
    # "superpowers", # 서브에이전트 TDD (비활성화)
    # "moai",        # 완전 자동화 (비활성화)
]
# → 리스트가 비어있으면 GIDO 기본 TDD 사용"#,
        Workflow::Subagent => r#"priority = [
    "superpowers",   # 1순위: 서브에이전트 TDD
    # "gsd",         # 2순위: 빠른 반복 개발 (비활성화)
    # "moai",        # 3순위: 완전 자동화 (비활성화)
]"#,
        Workflow::Auto => r#"priority = [
    "moai",          # 1순위: 완전 자동화 (MoAI)
    # "gsd",         # 2순위: 빠른 반복 개발 (비활성화)
    # "superpowers", # 3순위: 서브에이전트 TDD (비활성화)
]"#,
        Workflow::All => r#"priority = [
    "gsd",           # 1순위: 빠른 반복 개발 (Get Shit Done)
    "superpowers",   # 2순위: 서브에이전트 TDD
    "moai",          # 3순위: 완전 자동화 (MoAI)
]"#,
    };

    let content = format!(r#"# ═══════════════════════════════════════════════════════════════════
# GIDO 워크플로우 설정 (plugins.toml)
# ═══════════════════════════════════════════════════════════════════
#
# 📌 사용법:
#   - 위에 있을수록 높은 우선순위 (1순위 → 2순위 → 3순위)
#   - 사용하지 않으려면 # 으로 주석 처리하세요
#   - 순서를 바꾸려면 줄 순서를 바꾸세요
#
# 📖 워크플로우 설명:
#   gsd         - 빠른 반복 개발 (Solo 개발자용, 최소 문서화)
#   superpowers - 서브에이전트 기반 TDD (병렬 처리, 복잡한 작업)
#   moai        - 완전 자동화 (멀티에이전트, 대규모 프로젝트)
#
# 💡 예시:
#   GSD만 사용:        priority = ["gsd"]
#   GSD 우선, SP 대기: priority = ["gsd", "superpowers"]
#   기본 TDD만:        priority = []
#
# ═══════════════════════════════════════════════════════════════════

[meta]
version = "2.0"

[workflows]
{priority_list}

# ───────────────────────────────────────────────────────────────────
# 고급 설정 (선택사항)
# ───────────────────────────────────────────────────────────────────

# 특정 명령어를 항상 특정 워크플로우로 고정
# [delegation]
# plan = "gsd"    # /gido:plan → 항상 GSD로 처리
# auto = "moai"   # /gido:auto → 항상 MoAI로 처리

# 모든 워크플로우 비활성화 시 사용할 기본 동작
[fallback]
default = "gido_core"  # GIDO 기본 TDD 워크플로우
"#);

    fs::write(&plugins_path, content)?;
    println!("  {} plugins.toml 생성", "✓".green());

    Ok(())
}

/// 통합 네임스페이스 스킬 링크 생성 (.claude/skills/gido/)
fn setup_unified_skill_links(
    target_dir: &Path,
    gido_source: &Path,
    claude_dir: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let claude_skills = target_dir.join(claude_dir).join("skills");
    let gido_skills = claude_skills.join("gido");

    // .claude/skills 디렉토리가 심볼릭 링크면 제거
    if claude_skills.is_symlink() {
        fs::remove_file(&claude_skills)?;
    }

    // 디렉토리 생성
    fs::create_dir_all(&gido_skills)?;

    // 기존 링크 정리
    let links = ["core", "gsd", "moai", "sp", "ecc"];
    for link in links {
        let link_path = gido_skills.join(link);
        if link_path.exists() || link_path.is_symlink() {
            if link_path.is_dir() && !link_path.is_symlink() {
                fs::remove_dir_all(&link_path)?;
            } else {
                fs::remove_file(&link_path)?;
            }
        }
    }

    // 상대 경로로 심볼릭 링크 생성
    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;

        // core → .gido/main-modules/gido
        symlink("../../../.gido/main-modules/gido", gido_skills.join("core"))?;
        println!("  {} core → main-modules/gido", "✓".green());

        // gsd → .gido/sub-modules/workflow/get-shit-done (존재하면)
        let gsd_src = gido_source.join("sub-modules").join("workflow").join("get-shit-done");
        if gsd_src.exists() {
            symlink("../../../.gido/sub-modules/workflow/get-shit-done", gido_skills.join("gsd"))?;
            println!("  {} gsd → sub-modules/workflow/get-shit-done", "✓".green());
        }

        // moai → .gido/sub-modules/workflow/moai-adk (존재하면)
        let moai_src = gido_source.join("sub-modules").join("workflow").join("moai-adk");
        if moai_src.exists() {
            symlink("../../../.gido/sub-modules/workflow/moai-adk", gido_skills.join("moai"))?;
            println!("  {} moai → sub-modules/workflow/moai-adk", "✓".green());
        }

        // sp → .gido/sub-modules/workflow/superpowers (존재하면)
        let sp_src = gido_source.join("sub-modules").join("workflow").join("superpowers");
        if sp_src.exists() {
            symlink("../../../.gido/sub-modules/workflow/superpowers", gido_skills.join("sp"))?;
            println!("  {} sp → sub-modules/workflow/superpowers", "✓".green());
        }

        // ecc → .gido/sub-modules/workflow/everything-claude-code (존재하면)
        let ecc_src = gido_source.join("sub-modules").join("workflow").join("everything-claude-code");
        if ecc_src.exists() {
            symlink("../../../.gido/sub-modules/workflow/everything-claude-code", gido_skills.join("ecc"))?;
            println!("  {} ecc → sub-modules/workflow/everything-claude-code", "✓".green());
        }
    }

    #[cfg(windows)]
    {
        use std::os::windows::fs::symlink_dir;

        // Windows에서는 절대 경로 사용
        let main_modules = gido_source.join("main-modules").join("gido");
        if main_modules.exists() {
            symlink_dir(&main_modules, gido_skills.join("core"))?;
            println!("  {} core → main-modules/gido", "✓".green());
        }

        let gsd_src = gido_source.join("sub-modules").join("workflow").join("get-shit-done");
        if gsd_src.exists() {
            symlink_dir(&gsd_src, gido_skills.join("gsd"))?;
            println!("  {} gsd → sub-modules/workflow/get-shit-done", "✓".green());
        }

        let moai_src = gido_source.join("sub-modules").join("workflow").join("moai-adk");
        if moai_src.exists() {
            symlink_dir(&moai_src, gido_skills.join("moai"))?;
            println!("  {} moai → sub-modules/workflow/moai-adk", "✓".green());
        }

        let sp_src = gido_source.join("sub-modules").join("workflow").join("superpowers");
        if sp_src.exists() {
            symlink_dir(&sp_src, gido_skills.join("sp"))?;
            println!("  {} sp → sub-modules/workflow/superpowers", "✓".green());
        }

        let ecc_src = gido_source.join("sub-modules").join("workflow").join("everything-claude-code");
        if ecc_src.exists() {
            symlink_dir(&ecc_src, gido_skills.join("ecc"))?;
            println!("  {} ecc → sub-modules/workflow/everything-claude-code", "✓".green());
        }
    }

    // 라우터 SKILL.md 복사
    let router_skill_src = gido_source.join("scripts").join("SKILL.md");
    let router_skill_dst = gido_skills.join("SKILL.md");
    if router_skill_src.exists() && !router_skill_dst.exists() {
        fs::copy(&router_skill_src, &router_skill_dst)?;
        println!("  {} SKILL.md (라우터)", "✓".green());
    }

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

/// 기존 설정 백업 (--force 모드)
fn backup_existing(
    target_dir: &Path,
    gido_target: &Path,
    claude_target: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let timestamp = Local::now().format("%Y%m%d_%H%M%S");
    let backup_dir = target_dir.join(format!(".gido-backup-{}", timestamp));

    fs::create_dir_all(&backup_dir)?;

    // .gido 백업
    if gido_target.exists() {
        let backup_gido = backup_dir.join(".gido");
        copy_dir_recursive(gido_target, &backup_gido)?;
        println!("    {} .gido → {}", "↪".blue(), backup_gido.display());
    }

    // .claude 백업
    if claude_target.exists() {
        let backup_claude = backup_dir.join(".claude");
        copy_dir_recursive(claude_target, &backup_claude)?;
        println!("    {} .claude → {}", "↪".blue(), backup_claude.display());
    }

    println!("  {} 백업 완료: {}", "✓".green(), backup_dir.display());

    Ok(())
}

/// 의존성 설치 여부 프롬프트
fn prompt_deps_install(gido_source: &Path, workflow: Workflow) -> bool {
    use std::io::IsTerminal;

    // 설치가 필요한 서브모듈 확인
    let needs = match workflow {
        Workflow::Quick => needs_install("get-shit-done"),
        Workflow::Auto => needs_install("moai-adk"),
        Workflow::All => true,
        _ => false,
    };

    if !needs {
        return false;
    }

    // 비대화형 터미널이면 스킵
    if !std::io::stdin().is_terminal() {
        println!("  {} 비대화형 모드 - 의존성 설치 건너뜀", "ℹ".blue());
        println!("    나중에 실행: {} 또는 {}", "gido deps install".yellow(), "--deps".yellow());
        return false;
    }

    println!();
    println!("{}", "📦 서브모듈 의존성 설치가 필요합니다".cyan().bold());
    print_deps_summary();
    println!();

    let items = vec![
        "지금 설치 (npm/pip 사용)",
        "나중에 설치 (gido deps install)",
    ];

    let selection = dialoguer::Select::with_theme(&ColorfulTheme::default())
        .with_prompt("의존성을 지금 설치하시겠습니까?")
        .items(&items)
        .default(0)
        .interact();

    match selection {
        Ok(0) => true,
        _ => false,
    }
}

/// 워크플로우별 의존성 설치
fn install_workflow_deps(
    gido_source: &Path,
    workflow: Workflow,
    global: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let submodules_to_check = match workflow {
        Workflow::Quick => vec!["get-shit-done"],
        Workflow::Subagent => vec!["superpowers"],
        Workflow::Auto => vec!["moai-adk"],
        Workflow::All => vec!["get-shit-done", "superpowers", "moai-adk"],
        Workflow::Spec => vec![],
    };

    for name in submodules_to_check {
        if needs_install(name) {
            let submodule_path = gido_source
                .join("sub-modules")
                .join("workflow")
                .join(name);

            if submodule_path.exists() {
                install_submodule_deps(&submodule_path, name, global)?;
            }
        }
    }

    Ok(())
}

/// 도구 설치 여부 프롬프트
fn prompt_tools_install() -> Vec<&'static str> {
    use std::io::IsTerminal;

    // 비대화형 터미널이면 기본 스킬만 설치
    if !std::io::stdin().is_terminal() {
        println!("  {} 비대화형 모드 - 기본 스킬 설치", "ℹ".blue());
        return vec!["agent-skills"];
    }

    println!();
    println!("{}", "🔧 설치할 도구를 선택하세요".cyan().bold());
    println!("  {}", "(↑↓ 이동, Space 선택, Enter 확인)".dimmed());
    println!();

    let items = vec![
        "agent-skills       - React/Web 디자인 가이드라인 (추천)",
        "ui-ux-pro-max-skill - UI/UX 디자인 인텔리전스",
        "svelte-claude-skills - Svelte 5/SvelteKit 스킬",
        "agent-browser      - AI 브라우저 자동화 (npm+playwright 필요)",
    ];

    let defaults = vec![true, false, false, false]; // agent-skills 기본 선택

    let selections = MultiSelect::with_theme(&ColorfulTheme::default())
        .items(&items)
        .defaults(&defaults)
        .interact();

    let selections = match selections {
        Ok(s) => s,
        Err(_) => {
            println!("  {} 선택 취소 - 도구 설치 건너뜀", "ℹ".blue());
            return vec![];
        }
    };

    let mut tools = Vec::new();
    for idx in selections {
        match idx {
            0 => tools.push("agent-skills"),
            1 => tools.push("ui-ux-pro-max-skill"),
            2 => tools.push("svelte-claude-skills"),
            3 => tools.push("agent-browser"),
            _ => {}
        }
    }

    println!();
    tools
}

/// PATH 설정 안내 출력
fn print_path_instructions() {
    let home = crate::utils::dirs_home();
    let bin_path = home.join(".gido").join("bin");
    let bin_str = bin_path.display();

    // 현재 OS 감지
    #[cfg(target_os = "macos")]
    {
        println!("    # macOS (zsh):");
        println!("    echo 'export PATH=\"{}:$PATH\"' >> ~/.zshrc", bin_str);
        println!("    source ~/.zshrc");
    }

    #[cfg(target_os = "linux")]
    {
        println!("    # Linux (bash):");
        println!("    echo 'export PATH=\"{}:$PATH\"' >> ~/.bashrc", bin_str);
        println!("    source ~/.bashrc");
    }

    #[cfg(target_os = "windows")]
    {
        println!("    # Windows (PowerShell):");
        println!("    Add-Content $PROFILE '$env:PATH = \"{}\\bin;$env:PATH\"'",
                 home.display().to_string().replace('/', "\\"));
        println!("    . $PROFILE");
    }

    println!();
}
