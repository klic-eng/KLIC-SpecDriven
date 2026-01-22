//! 공통 유틸리티 함수

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

/// GIDO 소스 디렉토리 찾기
pub fn find_gido_source() -> Result<PathBuf, Box<dyn std::error::Error>> {
    // 1. 환경 변수 확인
    if let Ok(path) = env::var("GIDO_HOME") {
        let p = PathBuf::from(path);
        if p.join("sub-modules").join("workflow").join("everything-claude-code").exists() {
            return Ok(p);
        }
    }

    // 2. 실행 파일 위치 기준
    if let Ok(exe_path) = env::current_exe() {
        if let Some(parent) = exe_path.parent() {
            // 개발 환경: target/debug 또는 target/release에서 실행
            let dev_path = parent.parent().and_then(|p| p.parent()).map(|p| p.join(".gido"));
            if let Some(ref p) = dev_path {
                if p.join("sub-modules").join("workflow").join("everything-claude-code").exists() {
                    return Ok(p.clone());
                }
            }

            // 설치 환경: ~/.gido
            let home_gido = dirs_home().join(".gido");
            if home_gido.join("sub-modules").join("workflow").join("everything-claude-code").exists() {
                return Ok(home_gido);
            }
        }
    }

    // 3. 현재 디렉토리의 상위에서 찾기 (개발 중)
    let mut current = env::current_dir()?;
    for _ in 0..5 {
        let gido_path = current.join(".gido");
        if gido_path.join("sub-modules").join("workflow").join("everything-claude-code").exists() {
            return Ok(gido_path);
        }
        if !current.pop() {
            break;
        }
    }

    Err("GIDO 소스를 찾을 수 없습니다. GIDO_HOME 환경변수를 설정하거나 gido를 올바르게 설치해주세요.".into())
}

/// GIDO 내장 코어 모듈 소스 디렉토리 찾기
pub fn find_gido_core_source() -> Result<PathBuf, Box<dyn std::error::Error>> {
    // 1. 실행 파일 위치 기준 (배포 환경)
    if let Ok(exe_path) = env::current_exe() {
        if let Some(parent) = exe_path.parent() {
            // 배포 환경: 실행파일 옆 main-modules/gido
            let gido_path = parent.join("main-modules").join("gido");
            if gido_path.join("commands").exists() {
                return Ok(gido_path);
            }

            // 개발 환경: target/debug 또는 target/release에서 실행
            if let Some(project_root) = parent.parent().and_then(|p| p.parent()).and_then(|p| p.parent()) {
                let dev_path = project_root.join(".gido").join("main-modules").join("gido");
                if dev_path.join("commands").exists() {
                    return Ok(dev_path);
                }
            }
        }
    }

    // 2. 현재 디렉토리의 상위에서 .gido/main-modules/gido 찾기
    let mut current = env::current_dir()?;
    for _ in 0..5 {
        let gido_path = current.join(".gido").join("main-modules").join("gido");
        if gido_path.join("commands").exists() {
            return Ok(gido_path);
        }
        if !current.pop() {
            break;
        }
    }

    Err("GIDO 코어 모듈을 찾을 수 없습니다. (.gido/main-modules/gido)".into())
}

/// 홈 디렉토리 가져오기
pub fn dirs_home() -> PathBuf {
    env::var("HOME")
        .or_else(|_| env::var("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."))
}

/// 디렉토리 재귀 복사
pub fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<(), Box<dyn std::error::Error>> {
    if !dst.exists() {
        fs::create_dir_all(dst)?;
    }

    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());

        // .git 디렉토리 건너뛰기
        if src_path.file_name().map(|n| n == ".git").unwrap_or(false) {
            continue;
        }

        if src_path.is_dir() {
            copy_dir_recursive(&src_path, &dst_path)?;
        } else {
            fs::copy(&src_path, &dst_path)?;
        }
    }

    Ok(())
}
