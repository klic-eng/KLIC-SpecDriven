//! 도구 설치 모듈
//! agent-browser 등 외부 도구 설치

#![allow(dead_code)] // 향후 사용될 공개 API 함수들

use colored::Colorize;
use std::fs;
use std::path::Path;
use std::process::Command;

use crate::utils::find_gido_source;

/// 도구 목록 정의
pub struct ToolInfo {
    pub name: &'static str,
    pub description: &'static str,
    pub category: &'static str,
    pub repo: &'static str,
}

/// 사용 가능한 도구 목록
pub fn available_tools() -> Vec<ToolInfo> {
    vec![
        ToolInfo {
            name: "agent-browser",
            description: "AI 에이전트용 헤드리스 브라우저 자동화 CLI",
            category: "tools",
            repo: "https://github.com/vercel-labs/agent-browser",
        },
        // 추후 도구 추가 시 여기에 등록
        // ToolInfo {
        //     name: "example-tool",
        //     description: "예시 도구",
        //     category: "tools",
        //     repo: "https://github.com/example/tool",
        // },
    ]
}

/// 도구 설치 여부 확인
pub fn is_tool_installed(name: &str) -> bool {
    let tool_path = crate::gido_paths::submodules_dir().join("tools").join(name);
    tool_path.exists()
}

/// 도구 경로 가져오기
pub fn get_tool_path(name: &str) -> Option<std::path::PathBuf> {
    let tool_path = crate::gido_paths::submodules_dir().join("tools").join(name);
    if tool_path.exists() {
        return Some(tool_path);
    }
    None
}

fn installed_tool_name(path: &Path) -> Option<String> {
    path.file_name()
        .map(|name| name.to_string_lossy().to_string())
}

fn gido_repo_root(gido_source: &Path) -> Result<&Path, Box<dyn std::error::Error>> {
    match gido_source.parent() {
        Some(parent) => Ok(parent),
        None => Err(format!("GIDO source has no parent: {}", gido_source.display()).into()),
    }
}

/// 설치된 도구 목록 조회
pub fn list_installed_tools() -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let tools_dir = crate::gido_paths::submodules_dir().join("tools");

    let mut tools = Vec::new();

    if tools_dir.exists() {
        for entry in fs::read_dir(&tools_dir)? {
            let entry = entry?;
            let path = entry.path();

            if path.is_dir() {
                if let Some(name) = installed_tool_name(&path) {
                    if name != ".git" && name != "README.md" {
                        tools.push(name);
                    }
                }
            }
        }
    }

    Ok(tools)
}

/// 도구 설치 (git submodule add)
pub fn install_tool(name: &str) -> Result<(), Box<dyn std::error::Error>> {
    let tool = available_tools()
        .into_iter()
        .find(|t| t.name == name)
        .ok_or_else(|| format!("알 수 없는 도구: {}", name))?;

    let gido_source = find_gido_source()?;
    let repo_root = gido_repo_root(&gido_source)?;
    let target_path = format!(".gido/sub-modules/{}/{}", tool.category, tool.name);

    println!("{}", format!("📦 {} 설치 중...", tool.name).cyan().bold());
    println!("  {} {}", "레포지토리:".dimmed(), tool.repo);

    // git submodule add 실행
    let status = Command::new("git")
        .current_dir(repo_root)
        .args(["submodule", "add", tool.repo, &target_path])
        .status()?;

    if status.success() {
        println!("  {} {} 설치 완료", "✓".green(), tool.name);
        Ok(())
    } else {
        Err(format!("{} 설치 실패", tool.name).into())
    }
}

/// 도구가 설치된 카테고리 찾기
fn find_tool_category(name: &str) -> Result<Option<String>, Box<dyn std::error::Error>> {
    let submod_base = crate::gido_paths::submodules_dir();
    let categories = ["tools", "workflow", "integrations", "templates"];

    for category in categories {
        let tool_path = submod_base.join(category).join(name);
        if tool_path.exists() {
            return Ok(Some(category.to_string()));
        }
    }

    Ok(None)
}

/// 도구 제거
pub fn uninstall_tool(name: &str) -> Result<(), Box<dyn std::error::Error>> {
    let gido_source = find_gido_source()?;
    let repo_root = gido_repo_root(&gido_source)?;

    // 모든 카테고리에서 도구 찾기
    let category = find_tool_category(name)?
        .ok_or_else(|| format!("도구가 설치되어 있지 않습니다: {}", name))?;

    let submodule_path = format!(".gido/sub-modules/{}/{}", category, name);

    println!("{}", format!("🗑️  {} 제거 중...", name).cyan().bold());
    println!("  {} {}", "위치:".dimmed(), submodule_path);

    // git submodule deinit
    let _ = Command::new("git")
        .current_dir(repo_root)
        .args(["submodule", "deinit", "-f", &submodule_path])
        .status();

    // .git/modules에서 제거
    let git_modules = repo_root
        .join(".git")
        .join("modules")
        .join(".gido")
        .join("sub-modules")
        .join(&category)
        .join(name);
    if git_modules.exists() {
        fs::remove_dir_all(&git_modules)?;
    }

    // git rm
    let _ = Command::new("git")
        .current_dir(repo_root)
        .args(["rm", "-f", &submodule_path])
        .status();

    println!("  {} {} 제거 완료", "✓".green(), name);
    Ok(())
}

/// 사용 가능한 카테고리 목록
pub fn available_categories() -> Vec<(&'static str, &'static str)> {
    vec![
        ("tools", "CLI 도구, 유틸리티"),
        ("workflow", "개발 워크플로우 (GSD, MoAI 등)"),
        ("integrations", "외부 서비스 연동"),
        ("templates", "프로젝트 템플릿"),
    ]
}

/// URL에서 도구 직접 설치 (대화형 카테고리 선택)
pub fn install_tool_from_url(name: &str, repo_url: &str) -> Result<(), Box<dyn std::error::Error>> {
    use std::io::{self, Write};

    let gido_source = find_gido_source()?;
    let repo_root = gido_repo_root(&gido_source)?;
    let categories = available_categories();

    println!("{}", format!("📦 {} 설치", name).cyan().bold());
    println!("  {} {}", "레포지토리:".dimmed(), repo_url);
    println!();

    // 카테고리 선택 프롬프트
    println!("{}", "설치할 카테고리를 선택하세요:".cyan());
    for (i, (cat, desc)) in categories.iter().enumerate() {
        println!(
            "  {} {} - {}",
            format!("[{}]", i + 1).cyan(),
            cat,
            desc.dimmed()
        );
    }
    println!();

    print!("{}", "선택 (1-4): ".cyan());
    io::stdout().flush()?;

    let mut input = String::new();
    io::stdin().read_line(&mut input)?;

    let choice: usize = input.trim().parse().map_err(|_| "잘못된 입력")?;
    if choice < 1 || choice > categories.len() {
        return Err("잘못된 선택입니다.".into());
    }

    let (category, _) = categories[choice - 1];
    let target_path = format!(".gido/sub-modules/{}/{}", category, name);

    println!();
    println!(
        "{}",
        format!("📥 {}/{} 에 설치 중...", category, name).cyan()
    );

    // git submodule add 실행
    let status = Command::new("git")
        .current_dir(repo_root)
        .args(["submodule", "add", repo_url, &target_path])
        .status()?;

    if status.success() {
        println!(
            "  {} {} → sub-modules/{}/{}",
            "✓".green(),
            name,
            category,
            name
        );
        println!();
        println!("{}", "설치 완료!".green().bold());
        Ok(())
    } else {
        Err(format!("{} 설치 실패", name).into())
    }
}

/// URL에서 도구 직접 설치 (카테고리 지정)
pub fn install_tool_from_url_with_category(
    name: &str,
    repo_url: &str,
    category: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let gido_source = find_gido_source()?;
    let repo_root = gido_repo_root(&gido_source)?;
    let valid_categories: Vec<&str> = available_categories().iter().map(|(c, _)| *c).collect();

    if !valid_categories.contains(&category) {
        return Err(format!(
            "잘못된 카테고리: {}. 사용 가능: {}",
            category,
            valid_categories.join(", ")
        )
        .into());
    }

    let target_path = format!(".gido/sub-modules/{}/{}", category, name);

    println!("{}", format!("📦 {} 설치", name).cyan().bold());
    println!("  {} {}", "레포지토리:".dimmed(), repo_url);
    println!("  {} {}", "카테고리:".dimmed(), category);
    println!();

    // git submodule add 실행
    let status = Command::new("git")
        .current_dir(repo_root)
        .args(["submodule", "add", repo_url, &target_path])
        .status()?;

    if status.success() {
        println!(
            "  {} {} → sub-modules/{}/{}",
            "✓".green(),
            name,
            category,
            name
        );
        println!();
        println!("{}", "설치 완료!".green().bold());
        Ok(())
    } else {
        Err(format!("{} 설치 실패", name).into())
    }
}

/// 도구 상태 출력
pub fn print_tools_status() -> Result<(), Box<dyn std::error::Error>> {
    println!("{}", "🔧 GIDO 도구 현황".cyan().bold());
    println!();

    let installed = list_installed_tools()?;
    let available = available_tools();

    println!("{}", "설치된 도구:".cyan());
    if installed.is_empty() {
        println!("  {} 없음", "⊘".yellow());
    } else {
        for name in &installed {
            let desc = available
                .iter()
                .find(|t| t.name == name)
                .map(|t| t.description)
                .unwrap_or("설명 없음");
            println!("  {} {} - {}", "✓".green(), name, desc.dimmed());
        }
    }

    println!();
    println!("{}", "설치 가능한 도구:".cyan());
    for tool in &available {
        let status = if installed.contains(&tool.name.to_string()) {
            "✓".green()
        } else {
            "○".dimmed()
        };
        println!("  {} {} - {}", status, tool.name, tool.description.dimmed());
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn gido_repo_root_returns_parent_for_nested_gido_source() {
        let gido_source = Path::new("/workspace/GIDO");

        let root = gido_repo_root(gido_source).expect("nested source should have a parent");

        assert_eq!(root, Path::new("/workspace"));
    }

    #[test]
    fn gido_repo_root_errors_when_source_has_no_parent() {
        let err = gido_repo_root(Path::new("/")).expect_err("root path should not have a parent");

        assert!(err.to_string().contains("GIDO source has no parent"));
    }

    #[test]
    fn installed_tool_name_skips_paths_without_file_name() {
        assert_eq!(installed_tool_name(Path::new("/")), None);
    }
}
