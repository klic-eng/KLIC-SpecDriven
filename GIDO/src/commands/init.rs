//! 프로젝트 초기화 명령어
//! gido init 명령어 처리

use chrono::Local;
use clap::ValueEnum;
use colored::Colorize;
use dialoguer::{theme::ColorfulTheme, MultiSelect, Select};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use crate::commands::web::{handle_web, WebAction};
use crate::installers::{
    create_gido_dev_structure, create_gido_dev_structure_at,
    create_specific_platform_structures_with_dev, detect_existing_platforms, extract_main_modules,
    install_gido_core, print_platform_summary, Platform,
};
use crate::utils::{
    copy_dir_recursive, find_gido_source, get_reload_instruction, install_gido_binary,
    setup_path_auto,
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
    /// 프로젝트 로컬 설치 (.gido/)
    Project,
    /// 글로벌 설치 (~/.gido/)
    Global,
    /// 둘 다 설치
    Both,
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
                let detected = detect_existing_platforms(target_dir);
                if detected.is_empty() {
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

    platforms.sort_by_key(|p| p.dir_name());
    platforms.dedup_by_key(|p| p.dir_name());

    if platforms.is_empty() {
        platforms.push(Platform::Claude);
    }

    platforms
}

/// 대화형 플랫폼 선택 (방향키)
fn prompt_platform_selection() -> Vec<Platform> {
    use std::io::IsTerminal;

    if !std::io::stdin().is_terminal() {
        println!("  {} 비대화형 모드 - Claude 기본 설치", "ℹ".blue());
        return vec![Platform::Claude];
    }

    println!();
    println!(
        "{}",
        "🎯 설치할 AI 코딩 어시스턴트를 선택하세요".cyan().bold()
    );
    println!("  {}", "(↑↓ 이동, Space 선택, Enter 확인)".dimmed());
    println!();

    let items = vec![
        "Claude Code (Anthropic) - 추천",
        "Gemini CLI (Google)",
        "Codex (OpenAI)",
    ];

    let defaults = vec![true, false, false];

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

    if platforms.is_empty() {
        println!("  {} 선택 없음 - Claude 기본 설치", "ℹ".blue());
        platforms.push(Platform::Claude);
    }

    println!();
    platforms
}

/// 대화형 설치 범위 선택
pub fn prompt_scope_selection() -> InstallScope {
    use std::io::IsTerminal;

    if !std::io::stdin().is_terminal() {
        println!("  {} 비대화형 모드 - 글로벌 설치", "ℹ".blue());
        return InstallScope::Global;
    }

    println!();
    println!("{}", "📍 설치 위치를 선택하세요".cyan().bold());
    println!("  {}", "(↑↓ 이동, Enter 선택)".dimmed());
    println!();

    let items = vec![
        "글로벌 (~/.gido/) - 모든 프로젝트에서 사용 (권장)",
        "글로벌 + 프로젝트 - ~/.gido/ + .gido/ 심볼릭 링크",
    ];

    let selection = Select::with_theme(&ColorfulTheme::default())
        .items(&items)
        .default(0)
        .interact();

    let scope = match selection {
        Ok(0) => InstallScope::Global,
        Ok(1) => InstallScope::Both,
        _ => {
            println!("  {} 선택 취소 - 글로벌 설치", "ℹ".blue());
            InstallScope::Global
        }
    };

    println!();
    scope
}

/// gido init 명령어 실행
pub fn init_project(
    name: &str,
    mode: InitMode,
    scope: InstallScope,
    platform_strs: &[String],
    dev_mode: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    // Header
    println!();
    println!(
        "{}",
        "╔══════════════════════════════════════════════════════════════╗".cyan()
    );
    println!(
        "{}",
        "║           ✨ GIDO 프로젝트 초기화 ✨                        ║".cyan()
    );
    println!(
        "{}",
        "╚══════════════════════════════════════════════════════════════╝".cyan()
    );
    println!();

    // Project scope 차단 — global 전용
    if scope == InstallScope::Project {
        println!();
        println!("  {} GIDO는 글로벌 설치만 지원합니다.", "✗".red().bold());
        println!(
            "  {} 프로젝트 로컬 설치(.gido/)는 지원하지 않습니다.",
            "ℹ".blue()
        );
        println!();
        println!("  {} 다음 명령어로 설치하세요:", "→".dimmed());
        println!("    {}", "gido init . --global".yellow());
        println!("    {}", "gido init . --both".yellow());
        println!();
        return Ok(());
    }

    let is_dev_mode = dev_mode;
    if is_dev_mode {
        println!(
            "  {} 개발 모드: 모든 플랫폼에 -dev 접미사 적용",
            "⚙".yellow()
        );
    }

    let scope_str = match scope {
        InstallScope::Global => "글로벌 (~/.gido/)",
        InstallScope::Both => "글로벌 + 프로젝트",
        InstallScope::Project => "프로젝트 로컬 (.gido/)",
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

    // gido 소스 찾기
    let gido_source = find_gido_source()?;
    println!(
        "  {} GIDO 소스 발견: {}",
        "✓".green(),
        gido_source.display()
    );

    // .gido 디렉토리 처리
    let gido_target = target_dir.join(".gido");
    let claude_dir_name = if is_dev_mode {
        ".claude-dev"
    } else {
        ".claude"
    };
    let claude_target = target_dir.join(claude_dir_name);

    // 기존 디렉토리 존재 시 모드별 처리
    if gido_target.exists() || claude_target.exists() {
        match mode {
            InitMode::Merge => {
                println!("  {} 기존 설정 발견 - 스마트 머지 모드", "ℹ".blue());
            }
            InitMode::Force => {
                println!("  {} 기존 설정 발견 - 백업 후 덮어쓰기", "⚠".yellow());
                backup_existing(&target_dir, &gido_target, &claude_target)?;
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
                }
                if claude_target.exists() {
                    fs::remove_dir_all(&claude_target)?;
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

    println!(
        "{}",
        "┌─────────────────────────────────────────────────────────────┐".dimmed()
    );
    println!(
        "{}",
        "│  📁 플랫폼 설치                                              │".cyan()
    );
    println!(
        "{}",
        "└─────────────────────────────────────────────────────────────┘".dimmed()
    );
    for p in &platforms {
        println!("  {} {}", "→".dimmed(), p.display_name());
    }
    create_specific_platform_structures_with_dev(&target_dir, &platforms, is_dev_mode)?;

    // ========================================
    // .gido 디렉토리 구조 생성 (scope에 따라)
    // ========================================
    let home_dir = crate::utils::dirs_home();
    let global_gido = home_dir.join(".gido");

    let gido_source = match scope {
        InstallScope::Global => {
            println!("  {} 글로벌 설치: ~/.gido/", "→".dimmed());
            create_gido_dev_structure_at(&global_gido)?;
            global_gido.clone()
        }
        InstallScope::Project => {
            println!("  {} 프로젝트 설치: .gido/", "→".dimmed());
            create_gido_dev_structure(&target_dir)?;
            target_dir.join(".gido")
        }
        InstallScope::Both => {
            println!("  {} 글로벌 설치: ~/.gido/", "→".dimmed());
            create_gido_dev_structure_at(&global_gido)?;

            println!("  {} 프로젝트 링크: .gido/ → ~/.gido/", "→".dimmed());
            let gido_dev_path = target_dir.join(".gido");
            if !gido_dev_path.exists() {
                #[cfg(unix)]
                std::os::unix::fs::symlink(&global_gido, &gido_dev_path)?;
                #[cfg(windows)]
                std::os::windows::fs::symlink_dir(&global_gido, &gido_dev_path)?;
                println!("  {} .gido 심볼릭 링크 생성", "✓".green());
            }

            // .claude/ 심볼릭 링크도 함께 처리 (CLI skills 연결)
            let global_claude = home_dir.join(claude_dir_name);
            let claude_dev_path = target_dir.join(claude_dir_name);
            if global_claude.exists() && !claude_dev_path.exists() {
                println!("  {} 프로젝트 링크: .claude/ → ~/.claude/", "→".dimmed());
                #[cfg(unix)]
                std::os::unix::fs::symlink(&global_claude, &claude_dev_path)?;
                #[cfg(windows)]
                std::os::windows::fs::symlink_dir(&global_claude, &claude_dev_path)?;
                println!("  {} .claude 심볼릭 링크 생성", "✓".green());
            }

            global_gido.clone()
        }
    };

    // ========================================
    // GIDO 플러그인 추출 (임베디드)
    // ========================================
    println!();
    println!(
        "{}",
        "┌─────────────────────────────────────────────────────────────┐".dimmed()
    );
    println!(
        "{}",
        "│  📦 GIDO 플러그인 설치 (임베디드)                              │".cyan()
    );
    println!(
        "{}",
        "└─────────────────────────────────────────────────────────────┘".dimmed()
    );
    extract_main_modules(&gido_source)?;

    // ========================================
    // GIDO 코어 설치
    // ========================================
    println!();
    println!(
        "{}",
        "┌─────────────────────────────────────────────────────────────┐".dimmed()
    );
    println!(
        "{}",
        "│  📦 GIDO 코어 설치                                            │".cyan()
    );
    println!(
        "{}",
        "└─────────────────────────────────────────────────────────────┘".dimmed()
    );
    for platform in &platforms {
        let platform_target = target_dir.join(platform.get_dir_name(is_dev_mode));
        install_gido_core(&gido_source, &gido_target, &platform_target)?;
    }

    // 기본 설정 파일 복사
    println!();
    println!(
        "{}",
        "┌─────────────────────────────────────────────────────────────┐".dimmed()
    );
    println!(
        "{}",
        "│  ⚙️  설정 파일 복사                                            │".cyan()
    );
    println!(
        "{}",
        "└─────────────────────────────────────────────────────────────┘".dimmed()
    );
    copy_config_files(&gido_source, &gido_target)?;

    // ========================================
    // PATH 환경변수 설정 (글로벌 설치 시)
    // ========================================
    if matches!(scope, InstallScope::Global | InstallScope::Both) {
        println!();
        println!("{}", "🔧 PATH 환경변수 설정".cyan().bold());

        match install_gido_binary() {
            Ok(_) => println!("  {} gido 바이너리 설치 완료", "✓".green()),
            Err(e) => println!("  {} 바이너리 설치 실패: {}", "⚠".yellow(), e),
        }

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

    // Claude 플랫폼 statusline 설치 (글로벌 전용, 옵션)
    if platforms.iter().any(|p| matches!(p, Platform::Claude)) {
        println!();
        if matches!(scope, InstallScope::Global | InstallScope::Both) {
            prompt_statusline_install();
        } else {
            println!(
                "  {} Claude Code Statusline은 글로벌 설치(--global) 시에만 설치할 수 있습니다.",
                "ℹ".blue()
            );
            println!(
                "  {} 설치하려면: {}",
                "→".dimmed(),
                "gido init . --global".yellow()
            );
        }
    }

    // 플랫폼별 설치 요약
    print_platform_summary(&target_dir);

    // ========================================
    // CLI Skills 연결 (.claude/skills/gido/)
    // ========================================
    println!();
    println!(
        "{}",
        "┌─────────────────────────────────────────────────────────────┐".dimmed()
    );
    println!(
        "{}",
        "│  🔗 CLI Skills 연결                                          │".cyan()
    );
    println!(
        "{}",
        "└─────────────────────────────────────────────────────────────┘".dimmed()
    );
    setup_unified_skill_links(&target_dir, &gido_source, claude_dir_name)?;

    // 완료 메시지
    println!();
    println!(
        "{}",
        "╔══════════════════════════════════════════════════════════════╗".green()
    );
    println!(
        "{}",
        "║         ✨ GIDO 프로젝트 초기화 완료! ✨                        ║".green()
    );
    println!(
        "{}",
        "╚══════════════════════════════════════════════════════════════╝".green()
    );
    println!();

    println!(
        "{}",
        "┌─────────────────────────────────────────────────────────────┐".dimmed()
    );
    println!(
        "{}",
        "│  설치된 플랫폼                                                │".cyan()
    );
    println!(
        "{}",
        "└─────────────────────────────────────────────────────────────┘".dimmed()
    );
    for p in &platforms {
        println!(
            "  • {} {}  ({})",
            "✓".green(),
            p.get_dir_name(is_dev_mode),
            p.display_name()
        );
    }
    println!();

    println!(
        "{}",
        "┌─────────────────────────────────────────────────────────────┐".dimmed()
    );
    println!(
        "{}",
        "│  사용 가능한 명령어                                           │".cyan()
    );
    println!(
        "{}",
        "└─────────────────────────────────────────────────────────────┘".dimmed()
    );
    println!(
        "  {} - 스펙 작성",
        "  /gido:spec  ".cyan().on_white().black()
    );
    println!(
        "  {} - 구현 계획",
        "/gido:project:plan".cyan().on_white().black()
    );
    println!(
        "  {} - TDD 구현",
        "   /gido:tdd   ".cyan().on_white().black()
    );
    println!("  {} - 검증", "  /gido:verify ".cyan().on_white().black());

    // PATH 설정 안내 (프로젝트 로컬 설치 시)
    if scope == InstallScope::Project {
        println!();
        println!(
            "{}",
            "┌─────────────────────────────────────────────────────────────┐".yellow()
        );
        println!(
            "{}",
            "│  💡 gido CLI를 어디서든 사용하려면:                            │"
                .yellow()
                .bold()
        );
        println!(
            "{}",
            "└─────────────────────────────────────────────────────────────┘".yellow()
        );
        println!();
        println!("  {} 글로벌 설치 (권장):", "•".cyan());
        println!("    {}", "gido init . --global".yellow());
        println!("    → ~/.gido/bin에 설치 + PATH 자동 설정");
        println!();
        println!("  {} 수동 PATH 설정:", "•".cyan());
        print_path_instructions();
    }

    // 웹 대시보드 자동 시작
    println!();
    println!(
        "{}",
        "┌─────────────────────────────────────────────────────────────┐".dimmed()
    );
    println!(
        "{}",
        "│  🌐 웹 대시보드 시작 중...                                      │".cyan()
    );
    println!(
        "{}",
        "└─────────────────────────────────────────────────────────────┘".dimmed()
    );
    match handle_web(WebAction::Start {
        port: 5555,
        host: "127.0.0.1".to_string(),
        open: true,
        background: true,
    }) {
        Ok(_) => {}
        Err(e) => {
            println!("  {} 웹 대시보드 시작 실패: {}", "⚠".yellow(), e);
            println!("  {} 수동 시작: gido web start", "ℹ".blue());
        }
    }

    Ok(())
}

/// 통합 네임스페이스 스킬 링크 생성 (.claude/skills/gido/)
///
/// GIDO CLI 명령어(/gido:*) 연결을 위해 코어 플러그인 source/skills/*.md를
/// .claude/skills/gido/ 경로에서 접근 가능하게 만듭니다.
fn setup_unified_skill_links(
    target_dir: &Path,
    gido_source: &Path,
    claude_dir: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let claude_skills = target_dir.join(claude_dir).join("skills");
    let gido_skills = claude_skills.join("gido");

    // .claude 자체가 symlink인 경우 제거 (Both scope에서 처리됨)
    if claude_skills.is_symlink() {
        // 이미 전체 .claude가 symlink로 연결된 경우, 스킬 링크 불필요
        println!("  {} .claude/ 이미 글로벌 연결됨", "ℹ".blue());
        return Ok(());
    }

    fs::create_dir_all(&gido_skills)?;

    // 기존 core 링크 정리
    let core_link = gido_skills.join("core");
    if core_link.exists() || core_link.is_symlink() {
        if core_link.is_dir() && !core_link.is_symlink() {
            fs::remove_dir_all(&core_link)?;
        } else {
            fs::remove_file(&core_link)?;
        }
    }

    if gido_source.exists() {
        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            symlink(gido_source, gido_skills.join("core"))?;
            println!("  {} core → {}", "✓".green(), gido_source.display());
        }

        #[cfg(windows)]
        {
            use std::os::windows::fs::symlink_dir;
            symlink_dir(gido_source, gido_skills.join("core"))?;
            println!("  {} core → {}", "✓".green(), gido_source.display());
        }
    } else {
        println!(
            "  {} GIDO plugins 디렉토리 없음 (임베디드 모드)",
            "ℹ".blue()
        );
    }

    // Git hooks symlink 설정
    let git_hooks_src = target_dir.join(".gido").join("hooks").join("git");
    let git_hooks_dst = target_dir.join(".git").join("hooks");

    if git_hooks_src.exists() && git_hooks_dst.exists() {
        if let Ok(entries) = fs::read_dir(&git_hooks_src) {
            for entry in entries.filter_map(|e| e.ok()) {
                let src = entry.path();
                if src.extension().is_some_and(|e| e == "sh") {
                    let Some(hook_name) = src.file_stem() else {
                        continue;
                    };
                    let hook_name = hook_name.to_string_lossy().to_string();
                    let dst = git_hooks_dst.join(&hook_name);

                    // 기존 파일/symlink 제거
                    if dst.exists() || dst.is_symlink() {
                        let _ = fs::remove_file(&dst);
                    }

                    #[cfg(unix)]
                    {
                        use std::os::unix::fs::symlink;
                        if symlink(&src, &dst).is_ok() {
                            println!("  {} {} → {}", "✓".green(), hook_name, src.display());
                        }
                    }

                    #[cfg(windows)]
                    {
                        use std::os::windows::fs::symlink_file;
                        if symlink_file(&src, &dst).is_ok() {
                            println!("  {} {} → {}", "✓".green(), hook_name, src.display());
                        }
                    }
                }
            }

            // 레거시 정리
            let legacy = git_hooks_dst.join("pre-commit-gido-sync");
            if legacy.exists() || legacy.is_symlink() {
                let _ = fs::remove_file(&legacy);
            }
        }
    }

    Ok(())
}

/// 설정 파일 복사
fn copy_config_files(source: &Path, target: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let config_files = ["preferences.toml", "constitution.toml", "README.md"];
    let config_dirs = ["config"];

    for file in config_files {
        let src = source.join(file);
        let dst = target.join(file);
        if src.exists() && !dst.exists() {
            fs::copy(&src, &dst)?;
            println!("  {} {}", "✓".green(), file);
        }
    }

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

    if gido_target.exists() {
        let backup_gido = backup_dir.join(".gido");
        copy_dir_recursive(gido_target, &backup_gido)?;
        println!("    {} .gido → {}", "↪".blue(), backup_gido.display());
    }

    if claude_target.exists() {
        let backup_claude = backup_dir.join(".claude");
        copy_dir_recursive(claude_target, &backup_claude)?;
        println!("    {} .claude → {}", "↪".blue(), backup_claude.display());
    }

    println!("  {} 백업 완료: {}", "✓".green(), backup_dir.display());
    Ok(())
}

/// Claude Code Statusline 설치 프롬프트
fn prompt_statusline_install() {
    use std::io::IsTerminal;

    println!(
        "{}",
        "┌─────────────────────────────────────────────────────────────┐".dimmed()
    );
    println!(
        "{}",
        "│  📊 Claude Code Statusline                                   │".cyan()
    );
    println!(
        "{}",
        "└─────────────────────────────────────────────────────────────┘".dimmed()
    );
    println!(
        "  {} 모델명, effort, 컨텍스트, git 브랜치, 세션 시간 표시",
        "ℹ".blue()
    );
    println!(
        "  {} 설치 위치: {}",
        "→".dimmed(),
        "~/.claude/statusline-command.sh".cyan()
    );
    println!();

    if !std::io::stdin().is_terminal() {
        println!("  {} 비대화형 모드 - statusline 설치 건너뜀", "ℹ".blue());
        return;
    }

    let install = dialoguer::Confirm::with_theme(&dialoguer::theme::ColorfulTheme::default())
        .with_prompt("  Claude Code Statusline을 설치하시겠습니까?")
        .default(true)
        .interact();

    match install {
        Ok(true) => {
            if let Err(e) = crate::installers::install_statusline() {
                println!("  {} statusline 설치 실패: {}", "⚠".yellow(), e);
            }
        }
        Ok(false) => {
            println!("  {} statusline 설치 건너뜀", "ℹ".blue());
        }
        Err(_) => {
            println!("  {} 입력 취소 - statusline 설치 건너뜀", "ℹ".blue());
        }
    }
}

/// PATH 설정 안내 출력
fn print_path_instructions() {
    let home = crate::utils::dirs_home();
    let bin_path = home.join(".gido").join("bin");
    let bin_str = bin_path.display();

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
        println!(
            "    Add-Content $PROFILE '$env:PATH = \"{}\\bin;$env:PATH\"'",
            home.display().to_string().replace('/', "\\")
        );
        println!("    . $PROFILE");
    }

    println!();
}
