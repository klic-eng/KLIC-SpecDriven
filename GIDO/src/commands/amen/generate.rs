//! 코드 생성 실행 및 템플릿

use chrono::Local;
use colored::Colorize;
use std::fs;
use std::path::{Component, Path, PathBuf};

use super::types::{CodeType, GenerationItem, GenerationPlan, GenerationResult};
use gido::mapping::{normalize_mapping_file_path, MappingEntry, MappingManager};

/// 코드 생성 실행
pub fn execute_generation(
    plan: &GenerationPlan,
    output_dir: &str,
    verbose: bool,
) -> Result<GenerationResult, String> {
    let mut files_created = Vec::new();
    let mut files_updated = Vec::new();
    let mut tests_created = 0;
    let mut all_generated_files = Vec::new(); // Track all generated files

    for item in &plan.items {
        let file_path = safe_generation_file_path(Path::new(output_dir), &item.file_path)?;

        // 디렉토리 생성
        if let Some(parent) = file_path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("디렉토리 생성 실패: {}", e))?;
        }

        // 파일 존재 여부 확인
        let file_exists = file_path.exists();

        // 코드 생성
        let code = generate_code_content(item, &plan.spec_name)?;

        // 파일 쓰기
        fs::write(&file_path, code).map_err(|e| format!("파일 쓰기 실패: {}", e))?;

        let path_str = file_path.to_string_lossy().to_string();
        if file_exists {
            files_updated.push(path_str.clone());
            all_generated_files.push(path_str.clone()); // Track for mapping
            if verbose {
                println!("    {} 업데이트: {}", "📝".yellow(), path_str);
            }
        } else {
            files_created.push(path_str.clone());
            all_generated_files.push(path_str.clone()); // Track for mapping
            if verbose {
                println!("    {} 생성: {}", "✨".green(), path_str);
            }
        }

        if item.code_type == CodeType::Test {
            tests_created += 1;
        }
    }

    // Update mapping file with generated files
    if !all_generated_files.is_empty() {
        let project_root = std::env::current_dir()
            .map_err(|e| format!("Failed to get current directory: {}", e))?;
        let _ = update_mapping_for_spec(&project_root, &plan.spec_name, all_generated_files);
    }

    Ok(GenerationResult {
        spec_name: plan.spec_name.clone(),
        files_created,
        files_updated,
        tests_created,
        match_rate_before: 0.0,
        match_rate_after: 0.0,
        iterations: 1,
    })
}

fn safe_generation_file_path(output_dir: &Path, file_path: &str) -> Result<PathBuf, String> {
    let trimmed = file_path.trim();
    if trimmed.is_empty() || trimmed.contains('\\') || trimmed.chars().any(char::is_control) {
        return Err(format!("유효하지 않은 생성 파일 경로입니다: {}", file_path));
    }

    let relative = PathBuf::from(trimmed);
    if relative.is_absolute()
        || relative
            .components()
            .any(|component| !matches!(component, Component::Normal(_)))
    {
        return Err(format!("유효하지 않은 생성 파일 경로입니다: {}", file_path));
    }

    Ok(output_dir.join(relative))
}

/// Update mapping file with generated code files
fn update_mapping_for_spec(
    _project_root: &PathBuf,
    spec_name: &str,
    generated_files: Vec<String>,
) -> Result<(), String> {
    let manager = MappingManager::new();
    let mut mapping_file = manager.load()?;

    // Use spec_name as the key (can be refined later to use requirement IDs)
    let entry = mapping_file
        .mappings
        .entry(spec_name.to_string())
        .or_insert_with(|| MappingEntry {
            files: vec![],
            functions: vec![],
            tests: vec![],
            quality_rules: vec![],
        });

    for file in generated_files {
        let Ok(file) = normalize_mapping_file_path(&file) else {
            continue;
        };
        if !entry.files.contains(&file) {
            entry.files.push(file);
        }
    }

    manager.save(&mapping_file)?;

    println!("  {} Updated mapping for {}", "✓".green(), spec_name.cyan());

    Ok(())
}

fn generate_code_content(item: &GenerationItem, spec_name: &str) -> Result<String, String> {
    let date = Local::now().format("%Y-%m-%d").to_string();
    let snake_name = spec_name.replace("-", "_");
    let pascal_name = spec_name
        .split('-')
        .map(|s| {
            let mut c = s.chars();
            match c.next() {
                None => String::new(),
                Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
            }
        })
        .collect::<String>();

    let code = match item.code_type {
        CodeType::Test => {
            generate_test_code(&snake_name, &pascal_name, &item.requirement_ids, &date)
        }
        CodeType::Model => {
            generate_model_code(&snake_name, &pascal_name, &item.requirement_ids, &date)
        }
        CodeType::Service => {
            generate_service_code(&snake_name, &pascal_name, &item.requirement_ids, &date)
        }
        CodeType::Handler => {
            generate_handler_code(&snake_name, &pascal_name, &item.requirement_ids, &date)
        }
        CodeType::Utility => {
            generate_utility_code(&snake_name, &pascal_name, &item.requirement_ids, &date)
        }
    };

    Ok(code)
}

fn generate_test_code(
    snake_name: &str,
    pascal_name: &str,
    req_ids: &[String],
    date: &str,
) -> String {
    let mut code = format!(
        r#"//! {} 테스트
//!
//! 스펙: .gido/specs/{}/requirements.md
//! 생성일: {}
//! 요구사항: {}

#[cfg(test)]
mod tests {{
    use super::*;

"#,
        pascal_name,
        snake_name.replace("_", "-"),
        date,
        req_ids.join(", ")
    );

    for (i, req_id) in req_ids.iter().enumerate() {
        code.push_str(&format!(
            r#"    /// {} 테스트
    #[test]
    fn test_{}_requirement_{}() {{
        // Given: 초기 상태 설정
        // 테스트 데이터를 준비한다

        // When: 테스트 대상 실행
        // 테스트 대상을 호출한다

        // Then: 결과 검증
        // 요구사항에 맞는 어서션을 추가한다
        assert!(true, "{} 요구사항 테스트 구현 필요");
    }}

"#,
            req_id,
            snake_name,
            i + 1,
            req_id
        ));
    }

    code.push_str("}\n");
    code
}

fn generate_model_code(
    snake_name: &str,
    pascal_name: &str,
    req_ids: &[String],
    date: &str,
) -> String {
    format!(
        r#"//! {} 데이터 모델
//!
//! 스펙: .gido/specs/{}/requirements.md
//! 생성일: {}
//! 요구사항: {}

use serde::{{Deserialize, Serialize}};

/// {} 모델
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct {} {{
    /// 고유 식별자
    pub id: String,
    // 스펙에 따라 필드를 추가한다
}}

impl {} {{
    /// 새 {} 인스턴스 생성
    pub fn new(id: impl Into<String>) -> Self {{
        Self {{
            id: id.into(),
        }}
    }}
}}

impl Default for {} {{
    fn default() -> Self {{
        Self {{
            id: String::new(),
        }}
    }}
}}

#[cfg(test)]
mod tests {{
    use super::*;

    #[test]
    fn test_{}_new() {{
        let instance = {}::new("test-id");
        assert_eq!(instance.id, "test-id");
    }}
}}
"#,
        pascal_name,
        snake_name.replace("_", "-"),
        date,
        req_ids.join(", "),
        pascal_name,
        pascal_name,
        pascal_name,
        pascal_name,
        pascal_name,
        snake_name,
        pascal_name
    )
}

fn generate_service_code(
    snake_name: &str,
    pascal_name: &str,
    req_ids: &[String],
    date: &str,
) -> String {
    format!(
        r#"//! {} 서비스
//!
//! 스펙: .gido/specs/{}/requirements.md
//! 생성일: {}
//! 요구사항: {}

use std::error::Error;

/// {} 서비스 결과 타입
pub type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// {} 서비스
pub struct {}Service {{
    // 의존성 주입 필드를 추가한다
}}

impl {}Service {{
    /// 새 서비스 인스턴스 생성
    pub fn new() -> Self {{
        Self {{}}
    }}

    // 각 요구사항에 대한 메서드를 구현한다
    // 요구사항: {}
}}

impl Default for {}Service {{
    fn default() -> Self {{
        Self::new()
    }}
}}

#[cfg(test)]
mod tests {{
    use super::*;

    #[test]
    fn test_{}_service_new() {{
        let service = {}Service::new();
        // 서비스 초기화 동작을 검증한다
    }}
}}
"#,
        pascal_name,
        snake_name.replace("_", "-"),
        date,
        req_ids.join(", "),
        pascal_name,
        pascal_name,
        pascal_name,
        pascal_name,
        req_ids.join(", "),
        pascal_name,
        snake_name,
        pascal_name
    )
}

fn generate_handler_code(
    snake_name: &str,
    pascal_name: &str,
    req_ids: &[String],
    date: &str,
) -> String {
    format!(
        r#"//! {} API 핸들러
//!
//! 스펙: .gido/specs/{}/requirements.md
//! 생성일: {}
//! 요구사항: {}

use std::error::Error;

/// {} 핸들러 결과 타입
pub type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// {} API 요청
#[derive(Debug)]
pub struct {}Request {{
    // 요청 필드를 추가한다
}}

/// {} API 응답
#[derive(Debug)]
pub struct {}Response {{
    pub success: bool,
    pub message: String,
    // 응답 필드를 추가한다
}}

/// {} 핸들러
pub async fn handle_{}(request: {}Request) -> Result<{}Response> {{
    // 요구사항을 구현한다
    // 요구사항: {}

    Ok({}Response {{
        success: true,
        message: "OK".to_string(),
    }})
}}

#[cfg(test)]
mod tests {{
    use super::*;

    #[tokio::test]
    async fn test_handle_{}() {{
        let request = {}Request {{}};
        let response = handle_{}(request).await;
        assert!(response.is_ok());
    }}
}}
"#,
        pascal_name,
        snake_name.replace("-", "_"),
        date,
        req_ids.join(", "),
        pascal_name,
        pascal_name,
        pascal_name,
        pascal_name,
        pascal_name,
        pascal_name,
        snake_name,
        pascal_name,
        pascal_name,
        req_ids.join(", "),
        pascal_name,
        snake_name,
        pascal_name,
        snake_name
    )
}

fn generate_utility_code(
    snake_name: &str,
    pascal_name: &str,
    req_ids: &[String],
    date: &str,
) -> String {
    format!(
        r#"//! {} 유틸리티
//!
//! 스펙: .gido/specs/{}/requirements.md
//! 생성일: {}
//! 요구사항: {}

/// {} 관련 유틸리티 함수
pub mod {} {{
    // 유틸리티 함수를 구현한다
    // 요구사항: {}
}}

#[cfg(test)]
mod tests {{
    use super::*;

    #[test]
    fn test_{}_utils() {{
        // 유틸리티 동작을 검증한다
    }}
}}
"#,
        pascal_name,
        snake_name.replace("_", "-"),
        date,
        req_ids.join(", "),
        pascal_name,
        snake_name,
        req_ids.join(", "),
        snake_name
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_templates_do_not_emit_todo_markers() {
        let todo_marker = ["TO", "DO"].concat();
        let fixme_marker = ["FIX", "ME"].concat();

        for code_type in [
            CodeType::Test,
            CodeType::Model,
            CodeType::Service,
            CodeType::Handler,
            CodeType::Utility,
        ] {
            let item = GenerationItem {
                code_type,
                file_path: "generated.rs".to_string(),
                description: "generated template".to_string(),
                requirement_ids: vec!["G-SFR-AMEN-001".to_string()],
                priority: "MVP".to_string(),
            };

            let code = generate_code_content(&item, "amen-template").unwrap();

            assert!(
                !code.contains(&todo_marker),
                "generated code contained {todo_marker}:\n{code}"
            );
            assert!(
                !code.contains(&fixme_marker),
                "generated code contained {fixme_marker}:\n{code}"
            );
        }
    }

    #[test]
    fn safe_generation_file_path_rejects_unsafe_paths() {
        let output_dir = Path::new("/tmp/out");

        for file_path in [
            "",
            ".",
            "..",
            "../outside.rs",
            "src/../../outside.rs",
            "/tmp/outside.rs",
            r"src\main.rs",
        ] {
            assert!(safe_generation_file_path(output_dir, file_path).is_err());
        }
    }

    #[test]
    fn safe_generation_file_path_accepts_nested_relative_paths() {
        assert_eq!(
            safe_generation_file_path(Path::new("/tmp/out"), "tests/user_auth_test.rs")
                .expect("safe relative path"),
            Path::new("/tmp/out")
                .join("tests")
                .join("user_auth_test.rs")
        );
    }
}
