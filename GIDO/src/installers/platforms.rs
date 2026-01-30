//! 멀티 플랫폼 설치 모듈
//! Claude, Gemini, Codex 지원

use colored::Colorize;
use std::fs;
use std::path::Path;

use crate::utils::copy_dir_recursive;

/// 지원 플랫폼
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    Claude,  // .claude/
    Gemini,  // .gemini/
    Codex,   // .codex/
}

impl Platform {
    pub fn dir_name(&self) -> &'static str {
        match self {
            Platform::Claude => ".claude",
            Platform::Gemini => ".gemini",
            Platform::Codex => ".codex",
        }
    }

    /// 개발 모드 디렉토리 이름 (-dev 접미사)
    pub fn dir_name_dev(&self) -> &'static str {
        match self {
            Platform::Claude => ".claude-dev",
            Platform::Gemini => ".gemini-dev",
            Platform::Codex => ".codex-dev",
        }
    }

    /// dev 모드 여부에 따라 디렉토리 이름 반환
    pub fn get_dir_name(&self, dev_mode: bool) -> &'static str {
        if dev_mode {
            self.dir_name_dev()
        } else {
            self.dir_name()
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            Platform::Claude => "Claude (Anthropic)",
            Platform::Gemini => "Gemini CLI (Google)",
            Platform::Codex => "Codex (OpenAI)",
        }
    }
}

/// 모든 플랫폼
pub const ALL_PLATFORMS: &[Platform] = &[
    Platform::Claude,
    Platform::Gemini,
    Platform::Codex,
];

/// 프로젝트에서 존재하는 플랫폼 탐색
pub fn detect_existing_platforms(target_dir: &Path) -> Vec<Platform> {
    let mut found = Vec::new();

    for platform in ALL_PLATFORMS {
        let platform_dir = target_dir.join(platform.dir_name());
        if platform_dir.exists() {
            found.push(*platform);
        }
    }

    found
}

/// 플랫폼 탐색 결과 출력
pub fn print_detected_platforms(platforms: &[Platform]) {
    if platforms.is_empty() {
        println!("  {} 기존 플랫폼 없음 - 전체 설치", "ℹ".blue());
    } else {
        println!("  {} 탐색된 플랫폼:", "✓".green());
        for p in platforms {
            println!("    • {}", p.display_name());
        }
    }
}

/// 플랫폼별 디렉토리 구조 생성
pub fn create_platform_structure(
    target_dir: &Path,
    platform: Platform,
) -> Result<(), Box<dyn std::error::Error>> {
    create_platform_structure_with_dev(target_dir, platform, false)
}

/// 플랫폼별 디렉토리 구조 생성 (dev 모드 지원)
pub fn create_platform_structure_with_dev(
    target_dir: &Path,
    platform: Platform,
    dev_mode: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let platform_dir = target_dir.join(platform.get_dir_name(dev_mode));

    let dirs = [
        "skills",
        "agents",
        "commands",
        "rules",
        "hooks",
    ];

    for dir in dirs {
        let path = platform_dir.join(dir);
        // symlink이 있는 경우(깨진 링크 포함)도 건너뛰기
        if !path.exists() && !path.is_symlink() {
            fs::create_dir_all(&path)?;
        }
    }

    Ok(())
}

/// 모든 플랫폼에 디렉토리 구조 생성 (자동 탐색)
pub fn create_all_platform_structures(
    target_dir: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    println!("{}", "📁 플랫폼 탐색 및 설치".cyan());

    // 기존 플랫폼 탐색
    let existing = detect_existing_platforms(target_dir);
    print_detected_platforms(&existing);

    // 설치할 플랫폼 결정: 기존 플랫폼이 있으면 그것만, 없으면 전체
    let platforms_to_install: &[Platform] = if existing.is_empty() {
        ALL_PLATFORMS
    } else {
        // 기존 플랫폼만 설치 (슬라이스로 변환 불가하므로 별도 처리)
        return create_detected_platform_structures(target_dir, &existing);
    };

    println!();
    for platform in platforms_to_install {
        create_platform_structure(target_dir, *platform)?;
        println!("  {} {}/", "✓".green(), platform.dir_name());
    }

    Ok(())
}

/// 탐색된 플랫폼에만 디렉토리 구조 생성
pub fn create_detected_platform_structures(
    target_dir: &Path,
    platforms: &[Platform],
) -> Result<(), Box<dyn std::error::Error>> {
    println!();
    for platform in platforms {
        create_platform_structure(target_dir, *platform)?;
        println!("  {} {}/ (기존)", "✓".green(), platform.dir_name());
    }

    Ok(())
}

/// 지정된 플랫폼들에 디렉토리 구조 생성 (명시적)
pub fn create_specific_platform_structures(
    target_dir: &Path,
    platforms: &[Platform],
) -> Result<(), Box<dyn std::error::Error>> {
    create_specific_platform_structures_with_dev(target_dir, platforms, false)
}

/// 지정된 플랫폼들에 디렉토리 구조 생성 (dev 모드 지원)
pub fn create_specific_platform_structures_with_dev(
    target_dir: &Path,
    platforms: &[Platform],
    dev_mode: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    for platform in platforms {
        create_platform_structure_with_dev(target_dir, *platform, dev_mode)?;
        println!("  {} {}/", "✓".green(), platform.get_dir_name(dev_mode));
    }

    Ok(())
}

/// 스킬을 모든 플랫폼에 설치
pub fn install_skill_to_all_platforms(
    target_dir: &Path,
    skill_source: &Path,
    skill_name: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    for platform in ALL_PLATFORMS {
        let skill_target = target_dir
            .join(platform.dir_name())
            .join("skills")
            .join(skill_name);

        if !skill_target.exists() {
            copy_dir_recursive(skill_source, &skill_target)?;
        }
    }

    Ok(())
}

/// 에이전트를 모든 플랫폼에 설치
pub fn install_agent_to_all_platforms(
    target_dir: &Path,
    agent_source: &Path,
    namespace: &str,  // ecc, gsd, sp, moai 등
) -> Result<(), Box<dyn std::error::Error>> {
    for platform in ALL_PLATFORMS {
        let agent_target = target_dir
            .join(platform.dir_name())
            .join("agents")
            .join(namespace);

        if !agent_target.exists() {
            copy_dir_recursive(agent_source, &agent_target)?;
        }
    }

    Ok(())
}

/// 커맨드를 모든 플랫폼에 설치
pub fn install_command_to_all_platforms(
    target_dir: &Path,
    command_source: &Path,
    namespace: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    for platform in ALL_PLATFORMS {
        let command_target = target_dir
            .join(platform.dir_name())
            .join("commands")
            .join(namespace);

        if !command_target.exists() {
            copy_dir_recursive(command_source, &command_target)?;
        }
    }

    Ok(())
}

/// 규칙을 모든 플랫폼에 설치 (공유, 네임스페이스 없음)
pub fn install_rules_to_all_platforms(
    target_dir: &Path,
    rules_source: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    for platform in ALL_PLATFORMS {
        let rules_target = target_dir
            .join(platform.dir_name())
            .join("rules");

        if rules_target.exists() {
            // rules는 덮어쓰기 대신 파일별로 복사
            for entry in fs::read_dir(rules_source)? {
                let entry = entry?;
                let src_path = entry.path();
                let dst_path = rules_target.join(entry.file_name());

                if src_path.is_file() && !dst_path.exists() {
                    fs::copy(&src_path, &dst_path)?;
                }
            }
        } else {
            copy_dir_recursive(rules_source, &rules_target)?;
        }
    }

    Ok(())
}

/// 설치 요약 출력
pub fn print_platform_summary(target_dir: &Path) {
    println!();
    println!("{}", "📊 설치 요약".cyan().bold());

    for platform in ALL_PLATFORMS {
        let platform_dir = target_dir.join(platform.dir_name());
        if platform_dir.exists() {
            let skills_count = count_items(&platform_dir.join("skills"));
            let agents_count = count_items(&platform_dir.join("agents"));
            let commands_count = count_items(&platform_dir.join("commands"));

            println!(
                "  {} {}: skills={}, agents={}, commands={}",
                "•".dimmed(),
                platform.display_name(),
                skills_count,
                agents_count,
                commands_count
            );
        }
    }
}

/// 디렉토리 내 항목 수 카운트
fn count_items(dir: &Path) -> usize {
    if !dir.exists() {
        return 0;
    }

    fs::read_dir(dir)
        .map(|entries| entries.filter_map(|e| e.ok()).count())
        .unwrap_or(0)
}
