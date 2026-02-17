//! 생성 계획 수립

use regex::Regex;
use std::fs;
use std::path::Path;

use super::types::{CodeType, GenerationItem, GenerationPlan};
use crate::utils::LanguageTier;

/// 요구사항 추출 (생성용)
pub struct GenerationRequirement {
    pub id: String,
    #[allow(dead_code)]
    pub title: String,
    pub priority: String,
    pub keywords: Vec<String>,
}

/// 생성 계획 수립
pub fn create_generation_plan(
    spec_name: &str,
    req_path: &Path,
    tier: LanguageTier,
    tdd: bool,
) -> Result<GenerationPlan, String> {
    let content = fs::read_to_string(req_path).map_err(|e| format!("파일 읽기 실패: {}", e))?;

    let mut items = Vec::new();
    let snake_name = spec_name.replace("-", "_");

    // 1. 요구사항에서 코드 생성 항목 추출
    let requirements = extract_requirements_for_generation(&content);

    // 2. TDD 모드: 테스트 먼저
    if tdd {
        items.push(GenerationItem {
            code_type: CodeType::Test,
            file_path: format!("tests/{}_test.rs", snake_name),
            description: format!("{} 통합 테스트", spec_name),
            requirement_ids: requirements.iter().map(|r| r.id.clone()).collect(),
            priority: "MUST".to_string(),
        });
    }

    // 3. 모델/타입 생성
    let model_reqs: Vec<_> = requirements
        .iter()
        .filter(|r| {
            r.keywords.iter().any(|k| {
                k.contains("model")
                    || k.contains("type")
                    || k.contains("struct")
                    || k.contains("데이터")
                    || k.contains("타입")
                    || k.contains("모델")
            })
        })
        .collect();

    if !model_reqs.is_empty() {
        items.push(GenerationItem {
            code_type: CodeType::Model,
            file_path: format!("models/{}.rs", snake_name),
            description: format!("{} 데이터 모델", spec_name),
            requirement_ids: model_reqs.iter().map(|r| r.id.clone()).collect(),
            priority: "MUST".to_string(),
        });
    }

    // 4. 서비스/비즈니스 로직 생성
    let service_reqs: Vec<_> = requirements
        .iter()
        .filter(|r| r.priority == "MUST" || r.priority == "SHALL")
        .collect();

    if !service_reqs.is_empty() {
        items.push(GenerationItem {
            code_type: CodeType::Service,
            file_path: format!("services/{}.rs", snake_name),
            description: format!("{} 비즈니스 로직", spec_name),
            requirement_ids: service_reqs.iter().map(|r| r.id.clone()).collect(),
            priority: "MUST".to_string(),
        });
    }

    // 5. API 핸들러 생성 (API 관련 요구사항이 있는 경우)
    let handler_reqs: Vec<_> = requirements
        .iter()
        .filter(|r| {
            r.keywords.iter().any(|k| {
                k.contains("api")
                    || k.contains("endpoint")
                    || k.contains("http")
                    || k.contains("요청")
                    || k.contains("응답")
                    || k.contains("반환")
            })
        })
        .collect();

    if !handler_reqs.is_empty() {
        items.push(GenerationItem {
            code_type: CodeType::Handler,
            file_path: format!("handlers/{}.rs", snake_name),
            description: format!("{} API 핸들러", spec_name),
            requirement_ids: handler_reqs.iter().map(|r| r.id.clone()).collect(),
            priority: "SHOULD".to_string(),
        });
    }

    // 6. 단위 테스트 (TDD 모드가 아니어도 생성)
    if !tdd && !items.is_empty() {
        items.push(GenerationItem {
            code_type: CodeType::Test,
            file_path: format!("tests/{}_test.rs", snake_name),
            description: format!("{} 단위 테스트", spec_name),
            requirement_ids: requirements
                .iter()
                .filter(|r| r.priority == "MUST" || r.priority == "SHALL")
                .map(|r| r.id.clone())
                .collect(),
            priority: "SHOULD".to_string(),
        });
    }

    Ok(GenerationPlan {
        spec_name: spec_name.to_string(),
        items,
        tier,
        tdd_mode: tdd,
    })
}

fn extract_requirements_for_generation(content: &str) -> Vec<GenerationRequirement> {
    let mut requirements = Vec::new();

    // 요구사항 ID 패턴 - 모든 형식 지원
    // G-SFR-TEST-001, GFR-001, KLAW-001, US-MENU-001 등
    let header_re = Regex::new(r"###\s+([A-Z][A-Z0-9-]+-\d{3}):\s*(.+)").ok();
    let priority_re = Regex::new(r"\(?(MUST|SHALL|SHOULD|MAY)\)?").ok();

    let lines: Vec<&str> = content.lines().collect();
    let mut i = 0;

    while i < lines.len() {
        let line = lines[i];

        if let Some(ref re) = header_re {
            if let Some(caps) = re.captures(line) {
                let id = caps.get(1).map(|m| m.as_str()).unwrap_or("").to_string();
                let title = caps.get(2).map(|m| m.as_str()).unwrap_or("").to_string();

                let mut priority = "SHOULD".to_string();
                let mut keywords = Vec::new();

                // 다음 섹션까지 읽기
                i += 1;
                while i < lines.len()
                    && !lines[i].starts_with("###")
                    && !lines[i].starts_with("---")
                {
                    let desc_line = lines[i].trim();

                    if let Some(ref pre) = priority_re {
                        if let Some(pcaps) = pre.captures(desc_line) {
                            priority = pcaps
                                .get(1)
                                .map(|m| m.as_str())
                                .unwrap_or("SHOULD")
                                .to_string();
                        }
                    }

                    // 키워드 추출
                    keywords.extend(extract_keywords_from_text(desc_line));

                    i += 1;
                }

                keywords.extend(extract_keywords_from_text(&title));

                requirements.push(GenerationRequirement {
                    id,
                    title,
                    priority,
                    keywords,
                });

                continue;
            }
        }

        i += 1;
    }

    requirements
}

fn extract_keywords_from_text(text: &str) -> Vec<String> {
    let stopwords = [
        "the", "a", "an", "is", "are", "was", "were", "be", "been", "이", "가", "을", "를", "에",
        "에서", "으로", "와", "과", "하다", "한다", "해야", "되다", "된다", "있다", "없다",
    ];

    text.split(|c: char| !c.is_alphanumeric() && c != '_')
        .filter(|w| w.len() > 2)
        .map(|w| w.to_lowercase())
        .filter(|w| !stopwords.contains(&w.as_str()))
        .collect()
}
