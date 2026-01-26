//! 스펙 파싱 (마크다운 → JSON)

use colored::Colorize;
use std::fs;
use std::path::{Path, PathBuf};
use chrono::Local;
use serde::{Serialize, Deserialize};

/// 파싱된 스펙 메타데이터
#[derive(Debug, Serialize, Deserialize)]
pub struct ParsedSpecMeta {
    pub id: String,
    pub title: String,
    pub version: String,
    #[serde(rename = "type")]
    pub spec_type: String,
    pub status: String,
    pub priority: String,
    pub created: String,
    pub updated: String,
    pub depends: Vec<String>,
    pub tags: Vec<String>,
}

/// 파싱된 요구사항
#[derive(Debug, Serialize, Deserialize)]
pub struct ParsedRequirement {
    pub id: String,
    pub title: String,
    pub tier: String,           // mvp, core, product, rfp
    pub tier_icon: String,      // ✅, 🔵, 🟡, 🔴
    pub priority: String,       // MUST, SHALL, SHOULD, MAY
    pub description: String,
    pub ears_pattern: Option<String>,  // WHEN..., IF..., WHERE...
    pub criteria: Vec<String>,
}

/// 파싱된 스펙
#[derive(Debug, Serialize, Deserialize)]
pub struct ParsedSpec {
    pub meta: ParsedSpecMeta,
    pub requirements: Vec<ParsedRequirement>,
    pub non_functional: Vec<String>,
    pub constraints: Vec<String>,
    pub mermaid_diagrams: Vec<String>,
}

/// 스펙 인덱스
#[derive(Debug, Serialize, Deserialize)]
pub struct SpecIndex {
    pub total: usize,
    pub specs: Vec<SpecIndexEntry>,
    pub generated_at: String,
}

/// 스펙 인덱스 항목
#[derive(Debug, Serialize, Deserialize)]
pub struct SpecIndexEntry {
    pub id: String,
    pub title: String,
    pub status: String,
    pub requirements_count: usize,
    pub mvp_count: usize,
    pub core_count: usize,
    pub product_count: usize,
    pub rfp_count: usize,
}

/// 스펙 파싱 핸들러
pub fn handle_parse(name: Option<&str>, output_dir: &str) -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       📊 스펙 파싱 (마크다운 → JSON)".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    // 소스 디렉토리 확인 (.gido/specs 또는 .specs)
    let specs_dir = if PathBuf::from(".gido/specs").exists() {
        PathBuf::from(".gido/specs")
    } else if PathBuf::from(".specs").exists() {
        PathBuf::from(".specs")
    } else {
        return Err("스펙 디렉토리를 찾을 수 없습니다 (.gido/specs 또는 .specs)".to_string());
    };

    // 출력 디렉토리 생성
    let output_path = PathBuf::from(output_dir);
    fs::create_dir_all(&output_path)
        .map_err(|e| format!("출력 디렉토리 생성 실패: {}", e))?;

    // 파싱할 스펙 목록
    let specs: Vec<PathBuf> = if let Some(n) = name {
        vec![specs_dir.join(n)]
    } else {
        fs::read_dir(&specs_dir)
            .map_err(|e| e.to_string())?
            .filter_map(|e| e.ok())
            .filter(|e| e.path().is_dir())
            .map(|e| e.path())
            .collect()
    };

    if specs.is_empty() {
        return Err("파싱할 스펙이 없습니다.".to_string());
    }

    let mut index_entries: Vec<SpecIndexEntry> = Vec::new();
    let mut success_count = 0;
    let mut fail_count = 0;

    for spec_dir in &specs {
        let spec_name = spec_dir.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown");

        let req_path = spec_dir.join("requirements.md");
        if !req_path.exists() {
            println!("  {} {} - requirements.md 없음", "⚠".yellow(), spec_name);
            fail_count += 1;
            continue;
        }

        match parse_spec_file(&req_path, spec_name) {
            Ok(parsed) => {
                // JSON 파일로 저장
                let json_path = output_path.join(format!("{}.json", spec_name));
                let json_content = serde_json::to_string_pretty(&parsed)
                    .map_err(|e| format!("JSON 직렬화 실패: {}", e))?;
                fs::write(&json_path, json_content)
                    .map_err(|e| format!("JSON 파일 쓰기 실패: {}", e))?;

                // 인덱스 항목 추가
                let (mvp, core, product, rfp) = count_tiers(&parsed.requirements);
                index_entries.push(SpecIndexEntry {
                    id: parsed.meta.id.clone(),
                    title: parsed.meta.title.clone(),
                    status: parsed.meta.status.clone(),
                    requirements_count: parsed.requirements.len(),
                    mvp_count: mvp,
                    core_count: core,
                    product_count: product,
                    rfp_count: rfp,
                });

                println!("  {} {} → {}", "✓".green(), spec_name, json_path.display());
                success_count += 1;
            }
            Err(e) => {
                println!("  {} {} - {}", "✗".red(), spec_name, e);
                fail_count += 1;
            }
        }
    }

    // 인덱스 파일 생성
    let index = SpecIndex {
        total: index_entries.len(),
        specs: index_entries,
        generated_at: Local::now().format("%Y-%m-%dT%H:%M:%S").to_string(),
    };
    let index_path = output_path.join("specs.json");
    let index_content = serde_json::to_string_pretty(&index)
        .map_err(|e| format!("인덱스 JSON 직렬화 실패: {}", e))?;
    fs::write(&index_path, index_content)
        .map_err(|e| format!("인덱스 파일 쓰기 실패: {}", e))?;

    // 결과 출력
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("  파싱 완료: {} 성공, {} 실패",
        success_count.to_string().green(),
        fail_count.to_string().red()
    );
    println!("  인덱스: {}", index_path.display());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    Ok(())
}

/// 티어별 요구사항 수 카운트
fn count_tiers(requirements: &[ParsedRequirement]) -> (usize, usize, usize, usize) {
    let mut mvp = 0;
    let mut core = 0;
    let mut product = 0;
    let mut rfp = 0;

    for req in requirements {
        match req.tier.as_str() {
            "mvp" => mvp += 1,
            "core" => core += 1,
            "product" => product += 1,
            "rfp" => rfp += 1,
            _ => {}
        }
    }

    (mvp, core, product, rfp)
}

/// 스펙 파일 파싱
fn parse_spec_file(path: &Path, spec_name: &str) -> Result<ParsedSpec, String> {
    let content = fs::read_to_string(path)
        .map_err(|e| format!("파일 읽기 실패: {}", e))?;

    // Frontmatter 파싱
    let meta = parse_frontmatter(&content, spec_name)?;

    // 요구사항 파싱
    let requirements = parse_requirements(&content);

    // 비기능 요구사항 파싱
    let non_functional = parse_non_functional(&content);

    // 제약사항 파싱
    let constraints = parse_constraints(&content);

    // Mermaid 다이어그램 추출
    let mermaid_diagrams = extract_mermaid(&content);

    Ok(ParsedSpec {
        meta,
        requirements,
        non_functional,
        constraints,
        mermaid_diagrams,
    })
}

/// Frontmatter 파싱
fn parse_frontmatter(content: &str, default_id: &str) -> Result<ParsedSpecMeta, String> {
    let mut id = default_id.to_string();
    let mut title = default_id.to_string();
    let mut version = "1.0.0".to_string();
    let mut spec_type = "requirements".to_string();
    let mut status = "draft".to_string();
    let mut priority = "medium".to_string();
    let mut created = String::new();
    let mut updated = String::new();
    let mut depends: Vec<String> = Vec::new();
    let mut tags: Vec<String> = Vec::new();

    // Frontmatter 영역 추출
    if content.starts_with("---") {
        if let Some(end_idx) = content[3..].find("---") {
            let frontmatter = &content[3..end_idx + 3];

            for line in frontmatter.lines() {
                let line = line.trim();
                if let Some((key, value)) = line.split_once(':') {
                    let key = key.trim();
                    let value = value.trim().trim_matches('"').trim_matches('\'');

                    match key {
                        "id" => id = value.to_string(),
                        "title" => title = value.to_string(),
                        "version" => version = value.to_string(),
                        "type" => spec_type = value.to_string(),
                        "status" => status = value.to_string(),
                        "priority" => priority = value.to_string(),
                        "created" => created = value.to_string(),
                        "updated" => updated = value.to_string(),
                        _ => {}
                    }
                }

                // 태그 처리 (- 로 시작하는 항목)
                if line.starts_with("- ") && content[..content.find(line).unwrap_or(0)].contains("tags:") {
                    tags.push(line[2..].trim().to_string());
                }

                // depends 처리
                if line.starts_with("- ") && content[..content.find(line).unwrap_or(0)].contains("depends:") {
                    depends.push(line[2..].trim().to_string());
                }
            }
        }
    }

    Ok(ParsedSpecMeta {
        id,
        title,
        version,
        spec_type,
        status,
        priority,
        created,
        updated,
        depends,
        tags,
    })
}

/// 요구사항 파싱
fn parse_requirements(content: &str) -> Vec<ParsedRequirement> {
    let mut requirements = Vec::new();

    // 티어 아이콘 매핑
    let tier_map = [
        ("✅", "mvp"),
        ("🔵", "core"),
        ("🟡", "product"),
        ("🔴", "rfp"),
    ];

    // 요구사항 ID 패턴 (예: G-SFR-001, AUTH-001)
    let id_pattern = regex::Regex::new(r"([A-Z]+-[A-Z]*-?\d+)").ok();

    for line in content.lines() {
        let line = line.trim();

        // 티어 아이콘으로 시작하는 라인 찾기
        for (icon, tier) in &tier_map {
            if line.starts_with(icon) {
                let rest = line[icon.len()..].trim();

                // ID 추출
                let id = id_pattern.as_ref()
                    .and_then(|re| re.find(rest))
                    .map(|m| m.as_str().to_string())
                    .unwrap_or_else(|| format!("REQ-{:03}", requirements.len() + 1));

                // 제목과 설명 분리
                let (title, description) = if let Some(idx) = rest.find(':') {
                    (rest[..idx].trim().to_string(), rest[idx+1..].trim().to_string())
                } else {
                    (rest.to_string(), String::new())
                };

                // 우선순위 추출
                let priority = if rest.contains("MUST") || rest.contains("SHALL") {
                    "MUST"
                } else if rest.contains("SHOULD") {
                    "SHOULD"
                } else if rest.contains("MAY") {
                    "MAY"
                } else {
                    "SHOULD"
                }.to_string();

                // EARS 패턴 추출
                let ears_pattern = if rest.contains("WHEN") {
                    Some("event-driven".to_string())
                } else if rest.contains("IF") {
                    Some("conditional".to_string())
                } else if rest.contains("WHERE") {
                    Some("state-driven".to_string())
                } else {
                    None
                };

                requirements.push(ParsedRequirement {
                    id,
                    title,
                    tier: tier.to_string(),
                    tier_icon: icon.to_string(),
                    priority,
                    description,
                    ears_pattern,
                    criteria: Vec::new(),
                });

                break;
            }
        }
    }

    requirements
}

/// 비기능 요구사항 파싱
fn parse_non_functional(content: &str) -> Vec<String> {
    let mut non_functional = Vec::new();
    let mut in_section = false;

    for line in content.lines() {
        if line.contains("비기능 요구사항") || line.contains("Non-Functional") {
            in_section = true;
            continue;
        }

        if in_section {
            if line.starts_with("##") || line.starts_with("---") {
                break;
            }

            let trimmed = line.trim();
            if trimmed.starts_with("- ") || trimmed.starts_with("* ") {
                non_functional.push(trimmed[2..].to_string());
            }
        }
    }

    non_functional
}

/// 제약사항 파싱
fn parse_constraints(content: &str) -> Vec<String> {
    let mut constraints = Vec::new();
    let mut in_section = false;

    for line in content.lines() {
        if line.contains("제약사항") || line.contains("Constraints") {
            in_section = true;
            continue;
        }

        if in_section {
            if line.starts_with("##") || line.starts_with("---") {
                break;
            }

            let trimmed = line.trim();
            if trimmed.starts_with("- ") || trimmed.starts_with("* ") {
                constraints.push(trimmed[2..].to_string());
            }
        }
    }

    constraints
}

/// Mermaid 다이어그램 추출
fn extract_mermaid(content: &str) -> Vec<String> {
    let mut diagrams = Vec::new();
    let mut in_mermaid = false;
    let mut current = String::new();

    for line in content.lines() {
        if line.trim().starts_with("```mermaid") {
            in_mermaid = true;
            current.clear();
            continue;
        }

        if in_mermaid {
            if line.trim() == "```" {
                diagrams.push(current.trim().to_string());
                in_mermaid = false;
                current.clear();
            } else {
                current.push_str(line);
                current.push('\n');
            }
        }
    }

    diagrams
}
