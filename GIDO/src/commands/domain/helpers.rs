//! Domain 모듈 헬퍼 함수
//!
//! 파일 I/O, 경로 처리 등 유틸리티 함수

use super::types::{Domain, DomainContext, DomainRegistry};
use std::path::PathBuf;

use crate::commands::spec::helpers::safe_spec_dir_path;

/// .gido 디렉토리 경로
pub fn gido_dir() -> PathBuf {
    crate::gido_paths::gido_dir()
}

/// 도메인 레지스트리 파일 경로
pub fn registry_path() -> PathBuf {
    crate::gido_paths::config_dir().join("domains.toml")
}

/// 도메인 디렉토리 경로
pub fn domains_dir() -> PathBuf {
    crate::gido_paths::gido_dir().join("domains")
}

/// 특정 도메인 디렉토리 경로
pub fn domain_dir(id: &str) -> PathBuf {
    domains_dir().join(id)
}

/// 검증된 도메인 디렉토리 경로
pub fn safe_domain_dir_path(id: &str) -> Result<PathBuf, String> {
    validate_id(id)?;
    Ok(domains_dir().join(id))
}

/// 도메인 메타데이터 파일 경로
pub fn domain_metadata_path(id: &str) -> PathBuf {
    domain_dir(id).join("domain.md")
}

/// 검증된 도메인 메타데이터 파일 경로
pub fn safe_domain_metadata_path(id: &str) -> Result<PathBuf, String> {
    Ok(safe_domain_dir_path(id)?.join("domain.md"))
}

/// 컨텍스트 파일 경로
pub fn context_path() -> PathBuf {
    crate::gido_paths::gido_dir().join("context.toml")
}

/// 스펙 디렉토리 경로
pub fn specs_dir() -> PathBuf {
    crate::gido_paths::specs_dir()
}

/// 도메인 레지스트리 로드
pub fn load_registry() -> Result<DomainRegistry, String> {
    let path = registry_path();
    if !path.exists() {
        return Ok(DomainRegistry::new());
    }

    let content =
        std::fs::read_to_string(&path).map_err(|e| format!("레지스트리 파일 읽기 실패: {}", e))?;

    toml::from_str(&content).map_err(|e| format!("레지스트리 파싱 실패: {}", e))
}

/// 도메인 레지스트리 저장
pub fn save_registry(registry: &DomainRegistry) -> Result<(), String> {
    let path = registry_path();

    // 디렉토리 생성
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("디렉토리 생성 실패: {}", e))?;
    }

    let content =
        toml::to_string_pretty(registry).map_err(|e| format!("레지스트리 직렬화 실패: {}", e))?;

    std::fs::write(&path, content).map_err(|e| format!("레지스트리 저장 실패: {}", e))
}

/// 컨텍스트 로드
pub fn load_context() -> Result<DomainContext, String> {
    let path = context_path();
    if !path.exists() {
        return Ok(DomainContext::new());
    }

    let content =
        std::fs::read_to_string(&path).map_err(|e| format!("컨텍스트 파일 읽기 실패: {}", e))?;

    toml::from_str(&content).map_err(|e| format!("컨텍스트 파싱 실패: {}", e))
}

/// 컨텍스트 저장
pub fn save_context(context: &DomainContext) -> Result<(), String> {
    let path = context_path();

    // 디렉토리 생성
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("디렉토리 생성 실패: {}", e))?;
    }

    let content =
        toml::to_string_pretty(context).map_err(|e| format!("컨텍스트 직렬화 실패: {}", e))?;

    std::fs::write(&path, content).map_err(|e| format!("컨텍스트 저장 실패: {}", e))
}

/// 도메인 디렉토리 생성
pub fn create_domain_dir(id: &str) -> Result<PathBuf, String> {
    let dir = safe_domain_dir_path(id)?;
    std::fs::create_dir_all(&dir).map_err(|e| format!("도메인 디렉토리 생성 실패: {}", e))?;
    Ok(dir)
}

/// 도메인 디렉토리 삭제
pub fn remove_domain_dir(id: &str) -> Result<(), String> {
    let dir = safe_domain_dir_path(id)?;
    if dir.exists() {
        std::fs::remove_dir_all(&dir).map_err(|e| format!("도메인 디렉토리 삭제 실패: {}", e))?;
    }
    Ok(())
}

/// 도메인 메타데이터 파일 생성
pub fn create_domain_metadata(domain: &Domain) -> Result<(), String> {
    let path = safe_domain_metadata_path(&domain.id)?;

    // 디렉토리 생성
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("디렉토리 생성 실패: {}", e))?;
    }

    let content = format!(
        r#"---
id: "{}"
description: "{}"
created_at: "{}"
updated_at: "{}"
tags: [{}]
---

# {} 도메인

{}

## 연결된 스펙

{}

## 의존성

{}
"#,
        domain.id,
        domain.description,
        domain.created_at,
        domain.updated_at,
        domain
            .tags
            .iter()
            .map(|t| format!("\"{}\"", t))
            .collect::<Vec<_>>()
            .join(", "),
        domain.id,
        domain.description,
        if domain.specs.is_empty() {
            "_연결된 스펙 없음_".to_string()
        } else {
            domain
                .specs
                .iter()
                .map(|s| format!("- {}", s))
                .collect::<Vec<_>>()
                .join("\n")
        },
        if domain.dependencies.is_empty() {
            "_의존성 없음_".to_string()
        } else {
            domain
                .dependencies
                .iter()
                .map(|d| {
                    let desc = d
                        .description
                        .as_ref()
                        .map(|s| format!(" - {}", s))
                        .unwrap_or_default();
                    format!(
                        "- {} {} `{}`{}",
                        d.dependency_type.icon(),
                        d.dependency_type.as_str(),
                        d.target,
                        desc
                    )
                })
                .collect::<Vec<_>>()
                .join("\n")
        }
    );

    std::fs::write(&path, content).map_err(|e| format!("도메인 메타데이터 저장 실패: {}", e))
}

/// 스펙 존재 여부 확인
pub fn spec_exists(spec_id: &str) -> bool {
    domain_spec_path(spec_id).is_ok_and(|path| path.exists())
}

fn domain_spec_path(spec_id: &str) -> Result<PathBuf, String> {
    safe_spec_dir_path(&specs_dir(), spec_id)
}

/// 모든 스펙 ID 목록
pub fn list_all_specs() -> Result<Vec<String>, String> {
    let dir = specs_dir();
    if !dir.exists() {
        return Ok(Vec::new());
    }

    let mut specs = Vec::new();
    let entries = std::fs::read_dir(&dir).map_err(|e| format!("스펙 디렉토리 읽기 실패: {}", e))?;

    for entry in entries.flatten() {
        if entry.path().is_dir() {
            if let Some(name) = entry.file_name().to_str() {
                specs.push(name.to_string());
            }
        }
    }

    specs.sort();
    Ok(specs)
}

/// ID 유효성 검사 (영문, 숫자, 하이픈만 허용)
pub fn validate_id(id: &str) -> Result<(), String> {
    if id.is_empty() {
        return Err("ID가 비어있습니다".to_string());
    }

    if id.len() > 64 {
        return Err("ID는 64자를 초과할 수 없습니다".to_string());
    }

    let valid = id
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if !valid {
        return Err("ID는 영문, 숫자, 하이픈(-), 언더스코어(_)만 사용할 수 있습니다".to_string());
    }

    if id.starts_with('-') || id.starts_with('_') {
        return Err("ID는 영문 또는 숫자로 시작해야 합니다".to_string());
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn domain_spec_path_rejects_traversal_names() {
        for spec_name in ["", "../outside", "spec/../../outside", "/tmp/outside"] {
            assert!(domain_spec_path(spec_name).is_err());
        }
    }

    #[test]
    fn domain_path_helpers_reject_invalid_ids() {
        for id in [
            "",
            ".",
            "..",
            "../outside",
            "nested/domain",
            r"nested\domain",
            "-leading",
            "_leading",
        ] {
            assert!(safe_domain_dir_path(id).is_err());
            assert!(safe_domain_metadata_path(id).is_err());
        }
    }

    #[test]
    fn domain_path_helpers_accept_valid_ids() {
        assert_eq!(
            safe_domain_dir_path("billing-core").expect("safe domain dir"),
            domains_dir().join("billing-core")
        );
        assert_eq!(
            safe_domain_metadata_path("billing_core").expect("safe domain metadata"),
            domains_dir().join("billing_core").join("domain.md")
        );
    }

    #[test]
    fn domain_file_operations_reject_invalid_ids_before_io() {
        let domain = Domain::new("../outside", "unsafe domain");

        assert!(create_domain_dir("../outside").is_err());
        assert!(remove_domain_dir("../outside").is_err());
        assert!(create_domain_metadata(&domain).is_err());
    }
}
