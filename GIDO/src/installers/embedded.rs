//! 임베디드 GIDO 플러그인 관리
//! crates.io 배포 시 바이너리에 포함된 파일 추출

use colored::Colorize;
use include_dir::{include_dir, Dir};
use std::fs;
use std::path::Path;

/// 컴파일 시 marketplace/plugins/gido 디렉토리 임베드
static GIDO_PLUGIN: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/marketplace/plugins/gido");

/// 임베디드 GIDO 플러그인을 대상 디렉토리에 추출 (병합 모드)
pub fn extract_gido_plugin(target_dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let gido_plugin = target_dir.join("plugins").join("gido");

    if gido_plugin.exists() {
        // 병합 모드: 새 파일만 추가, 기존 파일 유지
        let added = merge_extract_dir(&GIDO_PLUGIN, &gido_plugin)?;
        if added > 0 {
            println!("  {} plugins/gido (+{}개 파일 추가)", "✓".green(), added);
        } else {
            println!("  {} plugins/gido (최신)", "✓".green());
        }
        return Ok(());
    }

    fs::create_dir_all(&gido_plugin)?;
    extract_dir(&GIDO_PLUGIN, &gido_plugin)?;

    println!("  {} plugins/gido 추출 완료", "✓".green());
    Ok(())
}

/// 하위 호환성을 위한 별칭
pub fn extract_main_modules(target_dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    extract_gido_plugin(target_dir)
}

/// 재귀적으로 디렉토리 추출 (덮어쓰기)
fn extract_dir(dir: &Dir<'_>, target: &Path) -> Result<(), Box<dyn std::error::Error>> {
    // 파일 추출
    for file in dir.files() {
        let file_path = target.join(file.path());
        if let Some(parent) = file_path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&file_path, file.contents())?;
    }

    // 하위 디렉토리 재귀 처리
    for subdir in dir.dirs() {
        let subdir_path = target.join(subdir.path());
        fs::create_dir_all(&subdir_path)?;
        extract_dir(subdir, target)?;
    }

    Ok(())
}

/// 재귀적으로 디렉토리 병합 추출 (새 파일만 추가, 기존 파일 유지)
fn merge_extract_dir(dir: &Dir<'_>, target: &Path) -> Result<usize, Box<dyn std::error::Error>> {
    let mut count = 0;

    // 파일 병합
    for file in dir.files() {
        let file_path = target.join(file.path());
        if !file_path.exists() {
            if let Some(parent) = file_path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(&file_path, file.contents())?;
            count += 1;
        }
    }

    // 하위 디렉토리 재귀 처리
    for subdir in dir.dirs() {
        let subdir_path = target.join(subdir.path());
        fs::create_dir_all(&subdir_path)?;
        count += merge_extract_dir(subdir, target)?;
    }

    Ok(count)
}

/// Claude Code statusline 스크립트 설치
/// ~/.claude/statusline-command.sh에 복사하고 settings.json에 등록
pub fn install_statusline() -> Result<(), Box<dyn std::error::Error>> {
    let home = crate::utils::dirs_home();
    let claude_dir = home.join(".claude");
    let script_dst = claude_dir.join("statusline-command.sh");
    let settings_path = claude_dir.join("settings.json");

    // 임베디드 스크립트 추출
    let script_file = GIDO_PLUGIN.get_file("hooks/statusline-command.sh");
    let script_content = match script_file {
        Some(f) => f.contents(),
        None => {
            println!("  {} statusline 스크립트 없음 (임베디드)", "ℹ".blue());
            return Ok(());
        }
    };

    // ~/.claude/ 디렉토리 확인
    if !claude_dir.exists() {
        fs::create_dir_all(&claude_dir)?;
    }

    // 스크립트 복사 (머지 모드: 기존 파일이 없을 때만)
    if !script_dst.exists() {
        fs::write(&script_dst, script_content)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&script_dst, fs::Permissions::from_mode(0o755))?;
        }
        println!("  {} statusline-command.sh 설치", "✓".green());
    } else {
        println!("  {} statusline-command.sh (기존 유지)", "✓".green());
    }

    // settings.json에 statusLine 등록
    if settings_path.exists() {
        let content = fs::read_to_string(&settings_path)?;
        if let Ok(mut json) = serde_json::from_str::<serde_json::Value>(&content) {
            if json.get("statusLine").is_none() {
                json["statusLine"] = serde_json::json!({
                    "type": "command",
                    "command": "bash ~/.claude/statusline-command.sh"
                });
                let pretty = serde_json::to_string_pretty(&json)?;
                fs::write(&settings_path, pretty)?;
                println!("  {} settings.json에 statusLine 등록", "✓".green());
            }
        }
    } else {
        // settings.json이 없으면 최소 설정 생성
        let json = serde_json::json!({
            "statusLine": {
                "type": "command",
                "command": "bash ~/.claude/statusline-command.sh"
            }
        });
        let pretty = serde_json::to_string_pretty(&json)?;
        fs::write(&settings_path, pretty)?;
        println!("  {} settings.json 생성 (statusLine 포함)", "✓".green());
    }

    Ok(())
}

/// GIDO 플러그인 존재 여부 확인
pub fn has_embedded_plugin() -> bool {
    !GIDO_PLUGIN.files().collect::<Vec<_>>().is_empty()
}

/// 하위 호환성을 위한 별칭
pub fn has_embedded_modules() -> bool {
    has_embedded_plugin()
}

/// 임베디드 파일 목록 출력 (디버그용)
pub fn list_embedded_files() {
    println!("{}", "📦 임베디드 GIDO 플러그인:".cyan());
    list_dir_contents(&GIDO_PLUGIN, 0);
}

fn list_dir_contents(dir: &Dir<'_>, indent: usize) {
    let prefix = "  ".repeat(indent);

    for file in dir.files() {
        println!("{}📄 {}", prefix, file.path().display());
    }

    for subdir in dir.dirs() {
        println!("{}📁 {}/", prefix, subdir.path().display());
        list_dir_contents(subdir, indent + 1);
    }
}
