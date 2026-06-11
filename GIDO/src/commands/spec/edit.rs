//! 스펙 문서 편집

use colored::Colorize;
use std::env;
use std::fs;
use std::io::IsTerminal;
use std::process::Command;

use super::helpers::{safe_spec_dir_path, safe_spec_markdown_file_name};

/// 스펙 문서 편집
pub fn handle_edit(
    name: &str,
    file: &str,
    editor: Option<String>,
    auto_validate: bool,
) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!(
        "{}",
        format!("       ✏️  스펙 편집: {}", name).cyan().bold()
    );
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    // 스펙 디렉토리 확인
    let base_dir = crate::gido_paths::specs_dir();
    let spec_dir = safe_spec_dir_path(&base_dir, name)?;

    if !spec_dir.exists() {
        return Err(format!("스펙이 존재하지 않습니다: {}", name));
    }

    // 파일명 확장자 처리
    let file_name = safe_spec_markdown_file_name(file)?;
    let file_path = spec_dir.join(&file_name);

    if !file_path.exists() {
        println!(
            "\n  {} 파일이 존재하지 않습니다: {}",
            "⚠".yellow(),
            file_name
        );
        println!();

        // 사용 가능한 파일 목록
        let available_files: Vec<_> = [
            "requirements.md",
            "design.md",
            "tasks.md",
            "acceptance.md",
            "constitution.md",
            "steering.md",
        ]
        .iter()
        .filter(|f| spec_dir.join(f).exists())
        .collect();

        if !available_files.is_empty() {
            println!("  {} 사용 가능한 파일:", "💡".yellow());
            for f in &available_files {
                println!("     • {}", f.cyan());
            }
        } else {
            println!("  {} 이 스펙에 생성된 문서가 없습니다.", "ℹ".blue());
        }
        return Err(format!("파일을 찾을 수 없습니다: {}", file_name));
    }

    // 편집기 선택
    let editor_cmd = determine_editor(editor)?;
    println!("\n  {} 에디터: {}", "🔧".cyan(), editor_cmd.cyan().bold());
    println!("  {} 파일: {}", "📄".cyan(), file_name.cyan());
    println!();

    // 현재 파일 내용 요약 표시
    if let Ok(content) = fs::read_to_string(&file_path) {
        let lines: Vec<&str> = content.lines().collect();
        let total_lines = lines.len();
        let non_empty_lines = lines.iter().filter(|l| !l.trim().is_empty()).count();
        let chars = content.chars().count();

        println!("  {} 통계:", "📊".dimmed());
        println!("     전체 라인: {}", total_lines.to_string().cyan());
        println!("     실제 라인: {}", non_empty_lines.to_string().cyan());
        println!("     문자 수: {}", chars.to_string().cyan());
        println!();
    }

    // 편집 시작
    println!(
        "{}",
        "┌─────────────────────────────────────────────────────────────┐".dimmed()
    );
    println!(
        "{}",
        "│  에디터가 열립니다. 저장 후 닫으면 계속됩니다.                       │".cyan()
    );
    println!(
        "{}",
        "└─────────────────────────────────────────────────────────────┘".dimmed()
    );
    println!();

    // 편집기 실행
    let status = Command::new(&editor_cmd)
        .arg(&file_path)
        .status()
        .map_err(|e| format!("에디터 실행 실패: {}", e))?;

    if !status.success() {
        println!(
            "\n  {} 에디터가 비정상 종료되었습니다 (exit code: {:?})",
            "⚠".yellow(),
            status.code()
        );
        return Err("에디터 실행 실패".to_string());
    }

    // 편집 후 처리
    println!();
    println!(
        "{}",
        "═══════════════════════════════════════════════".green()
    );
    println!("{}", "    ✅ 편집 완료".green().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".green()
    );

    // 자동 검증
    if auto_validate {
        println!("\n  {} 자동 검증 실행 중...", "🔍".cyan());
        match super::validate::handle_validate(Some(name), false) {
            Ok(()) => {
                println!("  {} 검증 완료", "✅".green());
            }
            Err(e) => {
                println!("  {} 검증 실패: {}", "⚠".yellow(), e);
            }
        }
    }

    // 변경사항 요약
    println!("\n  {} 다음 단계:", "💡".yellow());
    println!("     1. {} - 변경사항 확인", "git diff".cyan());
    if file == "requirements" {
        println!("     2. {} - EARS 검증", "gido spec validate".cyan());
    }
    println!("     3. {} - 스펙 목록", "gido spec list".cyan());

    Ok(())
}

/// 사용할 에디터 결정
fn determine_editor(user_preference: Option<String>) -> Result<String, String> {
    // 사용자 지정 에디터
    if let Some(pref) = user_preference {
        return validate_editor(&pref);
    }

    // 환경 변수 확인
    if let Ok(ed) = env::var("EDITOR") {
        if let Ok(valid) = validate_editor(&ed) {
            return Ok(valid);
        }
    }

    if let Ok(ed) = env::var("VISUAL") {
        if let Ok(valid) = validate_editor(&ed) {
            return Ok(valid);
        }
    }

    // 자동 감지 (우선순위)
    let editors = ["code", "nano", "vim", "vi"];

    for editor in &editors {
        if is_editor_available(editor) {
            return Ok(editor.to_string());
        }
    }

    Err("사용 가능한 에디터를 찾을 수 없습니다 (code, nano, vim, vi 중 하나)".to_string())
}

/// 에디터 유효성 검증
fn validate_editor(name: &str) -> Result<String, String> {
    let aliases = [
        ("vi", "vi"),
        ("vim", "vim"),
        ("nano", "nano"),
        ("code", "code"),
        ("vscode", "code"),
        ("cursor", "cursor"),
        ("subl", "sublime_text"),
    ];

    for (alias, actual) in &aliases {
        if name == *alias && is_editor_available(actual) {
            return Ok(actual.to_string());
        }
    }

    // 직접 에디터 이름이 유효한지 확인
    if is_editor_available(name) {
        return Ok(name.to_string());
    }

    Err(format!("에디터 '{}'를 찾을 수 없습니다", name))
}

/// 에디터 설치 확인
fn is_editor_available(name: &str) -> bool {
    // 특별 처리: GUI 에디터는 백그라운드에서 실행 불가능할 수 있음
    if name == "code" || name == "cursor" || name == "sublime_text" {
        // 터미널 확인 없으면 설치되어 있어도 사용 불가
        return std::io::stdin().is_terminal();
    }

    Command::new("which")
        .arg(name)
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}
