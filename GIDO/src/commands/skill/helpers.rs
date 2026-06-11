//! 스킬 유틸리티 함수

use std::fs;
use std::path::{Path, PathBuf};

use crate::commands::spec::helpers::safe_spec_dir_path;

/// 코어 명령어 정의 (내장)
pub const CORE_COMMANDS: &[(&str, &str)] = &[
    ("spec", "EARS+RFC2119 스펙 생성/검증"),
    ("plan", "티어 기반 구현 계획"),
    ("amen", "스펙 기반 코드 생성 (TDD)"),
    ("gap", "설계-구현 갭 분석"),
    ("reverse", "레거시 코드 역공학"),
    ("impact", "스펙/코드 변경 영향 분석"),
    ("watch", "파일 변경 감시"),
    ("ci", "CI/CD 통합"),
    ("lsp", "LSP 서버"),
];

pub fn safe_skill_child_path(base: &Path, name: &str) -> Result<PathBuf, String> {
    safe_spec_dir_path(base, name).map_err(|_| format!("유효하지 않은 스킬 이름입니다: {}", name))
}

/// 설치 스크립트 탐색
pub fn find_install_script(path: &str) -> Option<String> {
    let candidates = [
        "bin/install.js",
        "bin/install.sh",
        "scripts/install.js",
        "install.js",
    ];

    for candidate in candidates {
        let script_path = PathBuf::from(path).join(candidate);
        if script_path.exists() {
            return Some(candidate.to_string());
        }
    }

    // package.json이 있으면 bun으로 설치 가능
    let package_json = PathBuf::from(path).join("package.json");
    if package_json.exists() {
        return Some("bun".to_string());
    }

    None
}

/// 스킬 디렉토리에서 명령어 스캔
pub fn scan_skill_commands(path: &str) -> Vec<String> {
    let mut commands = Vec::new();

    // SKILL.md 파일에서 명령어 추출 시도
    let skill_md = PathBuf::from(path).join("SKILL.md");
    if skill_md.exists() {
        if let Ok(content) = fs::read_to_string(&skill_md) {
            // 간단한 패턴 매칭으로 명령어 추출
            for line in content.lines() {
                if line.starts_with("| `/") || line.starts_with("| `gido") {
                    if let Some(cmd) = extract_command_from_line(line) {
                        commands.push(cmd);
                    }
                }
            }
        }
    }

    // commands/ 디렉토리 스캔
    let commands_dir = PathBuf::from(path).join("commands");
    if commands_dir.exists() {
        if let Ok(entries) = fs::read_dir(&commands_dir) {
            for entry in entries.flatten() {
                if let Some(name) = entry.file_name().to_str() {
                    if name.ends_with(".md") {
                        commands.push(name.trim_end_matches(".md").to_string());
                    }
                }
            }
        }
    }

    commands
}

/// 라인에서 명령어 추출
pub fn extract_command_from_line(line: &str) -> Option<String> {
    // | `/gsd:progress` | 설명 | 형식에서 명령어 추출
    let parts: Vec<&str> = line.split('|').collect();
    if parts.len() >= 2 {
        let cmd = parts[1].trim().trim_matches('`').trim_matches('/');
        if !cmd.is_empty() {
            return Some(cmd.to_string());
        }
    }
    None
}

/// 스킬 설명 추출 (SKILL.md 또는 README.md에서)
pub fn extract_skill_description(path: &Path) -> String {
    // SKILL.md에서 추출 시도
    let skill_md = path.join("SKILL.md");
    if skill_md.exists() {
        if let Ok(content) = fs::read_to_string(&skill_md) {
            // 첫 번째 # 제목 다음 줄 또는 description 필드
            for line in content.lines() {
                let line = line.trim();
                if line.starts_with("description:") {
                    return line.trim_start_matches("description:").trim().to_string();
                }
                if !line.starts_with('#') && !line.is_empty() && line.len() < 100 {
                    return line.to_string();
                }
            }
        }
    }

    // README.md에서 추출 시도
    let readme = path.join("README.md");
    if readme.exists() {
        if let Ok(content) = fs::read_to_string(&readme) {
            for line in content.lines().skip(1) {
                let line = line.trim();
                if !line.is_empty() && !line.starts_with('#') && !line.starts_with('[') {
                    // 첫 100자만
                    let desc: String = line.chars().take(80).collect();
                    if desc.len() < line.len() {
                        return format!("{}...", desc);
                    }
                    return desc;
                }
            }
        }
    }

    // package.json에서 추출 시도
    let package_json = path.join("package.json");
    if package_json.exists() {
        if let Ok(content) = fs::read_to_string(&package_json) {
            if let Ok(json) = serde_json::from_str::<serde_json::Value>(&content) {
                if let Some(desc) = json.get("description").and_then(|v| v.as_str()) {
                    return desc.to_string();
                }
            }
        }
    }

    // 디렉토리 이름에서 생성
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("unknown");
    format!("{} 스킬", name.replace('-', " "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_skill_child_path_rejects_traversal_names() {
        let dir = tempfile::tempdir().unwrap();

        for name in ["", "../outside", "skill/../../outside", "/tmp/outside"] {
            assert!(safe_skill_child_path(dir.path(), name).is_err());
        }
    }
}
