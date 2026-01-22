//! 임베디드 main-modules 관리
//! crates.io 배포 시 바이너리에 포함된 파일 추출

use colored::Colorize;
use include_dir::{include_dir, Dir};
use std::fs;
use std::path::Path;

/// 컴파일 시 main-modules/gido 디렉토리 임베드
static MAIN_MODULES: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/main-modules/gido");

/// 임베디드 main-modules를 대상 디렉토리에 추출
pub fn extract_main_modules(target_dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let gido_modules = target_dir.join("main-modules").join("gido");

    if gido_modules.exists() {
        println!("  {} main-modules/gido (이미 존재)", "⊘".yellow());
        return Ok(());
    }

    fs::create_dir_all(&gido_modules)?;
    extract_dir(&MAIN_MODULES, &gido_modules)?;

    println!("  {} main-modules/gido 추출 완료", "✓".green());
    Ok(())
}

/// 재귀적으로 디렉토리 추출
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

/// main-modules 존재 여부 확인
pub fn has_embedded_modules() -> bool {
    !MAIN_MODULES.files().collect::<Vec<_>>().is_empty()
}

/// 임베디드 파일 목록 출력 (디버그용)
pub fn list_embedded_files() {
    println!("{}", "📦 임베디드 main-modules:".cyan());
    list_dir_contents(&MAIN_MODULES, 0);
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
