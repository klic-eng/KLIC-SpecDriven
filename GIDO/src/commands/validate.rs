//! Validate - 스펙 검증 (EARS + RFC 2119)
//!
//! requirements.md 파일의 EARS 형식 및 RFC 2119 키워드 준수 여부를 검증합니다.

use clap::Subcommand;
use colored::Colorize;
use std::fs;
use std::path::PathBuf;

use crate::commands::spec::helpers::safe_spec_dir_path;

/// Validate 액션
#[derive(Subcommand, Clone)]
pub enum ValidateAction {
    /// 특정 스펙 검증
    Spec {
        /// 검증할 스펙 이름
        name: String,

        /// 엄격 모드 (경고도 에러 처리)
        #[arg(long)]
        strict: bool,
    },
    /// 전체 스펙 검증
    All {
        /// 엄격 모드
        #[arg(long)]
        strict: bool,
    },
    /// CI 모드 (종료 코드 반환)
    Ci {
        /// 검증할 스펙 이름 (없으면 전체)
        #[arg(short, long)]
        spec: Option<String>,
    },
}

/// EARS 패턴 키워드
const EARS_PATTERNS: &[&str] = &["WHEN", "WHILE", "WHERE", "IF", "THEN", "THE SYSTEM"];

/// RFC 2119 키워드
const RFC_KEYWORDS: &[&str] = &[
    "MUST",
    "SHALL",
    "SHOULD",
    "MAY",
    "MUST NOT",
    "SHALL NOT",
    "SHOULD NOT",
];

/// 검증 결과
#[derive(Default)]
struct ValidationResult {
    errors: Vec<String>,
    warnings: Vec<String>,
    info: Vec<String>,
    requirements_count: usize,
    ears_valid: usize,
    rfc_valid: usize,
}

/// Validate 명령어 핸들러
pub fn handle_validate(action: ValidateAction) -> Result<(), String> {
    match action {
        ValidateAction::Spec { name, strict } => handle_validate_spec(&name, strict),
        ValidateAction::All { strict } => handle_validate_all(strict),
        ValidateAction::Ci { spec } => handle_validate_ci(spec.as_deref()),
    }
}

fn handle_validate_spec(name: &str, strict: bool) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       🔍 스펙 검증 (EARS + RFC 2119)".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let specs_dir = crate::gido_paths::specs_dir();
    let spec_path = safe_spec_dir_path(&specs_dir, name)?.join("requirements.md");
    if !spec_path.exists() {
        return Err(format!("스펙 파일이 없습니다: {}", spec_path.display()));
    }

    println!("\n  {} 검증 대상: {}", "📄".cyan(), spec_path.display());

    let result = validate_spec_file(&spec_path)?;
    print_validation_result(&result, name, strict);

    if strict && !result.warnings.is_empty() {
        return Err("엄격 모드: 경고가 있습니다.".to_string());
    }

    if !result.errors.is_empty() {
        return Err("검증 실패: 에러가 있습니다.".to_string());
    }

    Ok(())
}

fn handle_validate_all(strict: bool) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       🔍 전체 스펙 검증".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let specs_dir = crate::gido_paths::specs_dir();
    if !specs_dir.exists() {
        return Err(format!("{} 디렉토리가 없습니다.", specs_dir.display()));
    }

    let entries: Vec<_> = fs::read_dir(&specs_dir)
        .map_err(|e| e.to_string())?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .filter(|e| e.path().join("requirements.md").exists())
        .collect();

    if entries.is_empty() {
        println!("\n  {} 검증할 스펙이 없습니다.", "📭".dimmed());
        return Ok(());
    }

    let mut total_errors = 0;
    let mut total_warnings = 0;
    let mut passed = 0;

    println!(
        "\n  {:<20} {:>8} {:>8} {:>8}",
        "스펙", "요구사항", "에러", "경고"
    );
    println!("  {}", "─".repeat(50));

    for entry in &entries {
        let name = entry.file_name();
        let name_str = name.to_str().unwrap_or("unknown");
        let spec_path = entry.path().join("requirements.md");

        match validate_spec_file(&spec_path) {
            Ok(result) => {
                let status = if result.errors.is_empty() && (!strict || result.warnings.is_empty())
                {
                    passed += 1;
                    "✅"
                } else {
                    "❌"
                };

                total_errors += result.errors.len();
                total_warnings += result.warnings.len();

                println!(
                    "  {:<20} {:>8} {:>8} {:>8} {}",
                    name_str,
                    result.requirements_count,
                    result.errors.len(),
                    result.warnings.len(),
                    status
                );
            }
            Err(_e) => {
                println!("  {:<20} {:>8} {:>8} {:>8} ❌", name_str, "-", "-", "-");
                total_errors += 1;
            }
        }
    }

    println!("  {}", "─".repeat(50));
    println!(
        "\n  {} 결과: {}/{} 통과",
        if passed == entries.len() {
            "✅".green()
        } else {
            "⚠".yellow()
        },
        passed,
        entries.len()
    );

    if total_errors > 0 {
        println!("  {} 총 에러: {} 개", "❌".red(), total_errors);
    }
    if total_warnings > 0 {
        println!("  {} 총 경고: {} 개", "⚠".yellow(), total_warnings);
    }

    if strict && total_warnings > 0 {
        return Err("엄격 모드: 경고가 있습니다.".to_string());
    }

    if total_errors > 0 {
        return Err("검증 실패".to_string());
    }

    Ok(())
}

fn handle_validate_ci(spec: Option<&str>) -> Result<(), String> {
    // CI 모드: 조용한 출력, 종료 코드로 결과 반환
    let specs_dir = crate::gido_paths::specs_dir();

    let specs_to_check: Vec<PathBuf> = if let Some(name) = spec {
        let path = safe_spec_dir_path(&specs_dir, name)?.join("requirements.md");
        if path.exists() {
            vec![path]
        } else {
            eprintln!("오류: 스펙을 찾을 수 없습니다: {}", name);
            std::process::exit(1);
        }
    } else {
        fs::read_dir(&specs_dir)
            .map_err(|e| e.to_string())?
            .filter_map(|e| e.ok())
            .filter(|e| e.path().is_dir())
            .map(|e| e.path().join("requirements.md"))
            .filter(|p| p.exists())
            .collect()
    };

    let mut has_errors = false;

    for spec_path in specs_to_check {
        match validate_spec_file(&spec_path) {
            Ok(result) => {
                if !result.errors.is_empty() {
                    has_errors = true;
                    for err in &result.errors {
                        eprintln!("ERROR: {} - {}", spec_path.display(), err);
                    }
                }
            }
            Err(e) => {
                has_errors = true;
                eprintln!("ERROR: {} - {}", spec_path.display(), e);
            }
        }
    }

    if has_errors {
        std::process::exit(1);
    }

    println!("확인");
    Ok(())
}

// ============================================================================
// 검증 로직
// ============================================================================

fn validate_spec_file(path: &PathBuf) -> Result<ValidationResult, String> {
    let content = fs::read_to_string(path).map_err(|e| format!("파일 읽기 실패: {}", e))?;

    let mut result = ValidationResult::default();

    // 요구사항 추출
    let requirements: Vec<&str> = content
        .lines()
        .filter(|line| line.starts_with("**REQ-") || line.starts_with("**NFR-"))
        .collect();

    result.requirements_count = requirements.len();

    if requirements.is_empty() {
        result.warnings.push("요구사항이 없습니다.".to_string());
        return Ok(result);
    }

    // 각 요구사항 검증
    let lines: Vec<&str> = content.lines().collect();
    let mut i = 0;

    while i < lines.len() {
        let line = lines[i];

        if line.starts_with("**REQ-") || line.starts_with("**NFR-") {
            // 요구사항 ID 추출
            let req_id = extract_req_id(line);

            // RFC 2119 키워드 확인
            let has_rfc = RFC_KEYWORDS.iter().any(|kw| line.contains(kw));
            if has_rfc {
                result.rfc_valid += 1;
            } else {
                result
                    .warnings
                    .push(format!("{}: RFC 2119 키워드 없음", req_id));
            }

            // 다음 줄들에서 EARS 패턴 확인
            let mut ears_found = false;
            let mut j = i + 1;
            while j < lines.len()
                && !lines[j].starts_with("**REQ-")
                && !lines[j].starts_with("**NFR-")
                && !lines[j].starts_with("## ")
            {
                let check_line = lines[j].to_uppercase();
                if EARS_PATTERNS.iter().any(|p| check_line.contains(p)) {
                    ears_found = true;
                    break;
                }
                j += 1;
            }

            if ears_found {
                result.ears_valid += 1;
            } else {
                result.warnings.push(format!(
                    "{}: EARS 패턴 없음 (WHEN/WHILE/WHERE/IF-THEN)",
                    req_id
                ));
            }
        }

        i += 1;
    }

    // 중복 ID 검사
    let mut seen_ids: Vec<String> = Vec::new();
    for line in &lines {
        if line.starts_with("**REQ-") || line.starts_with("**NFR-") {
            let id = extract_req_id(line);
            if seen_ids.contains(&id) {
                result.errors.push(format!("중복 ID: {}", id));
            } else {
                seen_ids.push(id);
            }
        }
    }

    // 정보 추가
    result.info.push(format!(
        "EARS 패턴 사용: {}/{}",
        result.ears_valid, result.requirements_count
    ));
    result.info.push(format!(
        "RFC 2119 사용: {}/{}",
        result.rfc_valid, result.requirements_count
    ));

    Ok(result)
}

fn extract_req_id(line: &str) -> String {
    // **REQ-001** 또는 **NFR-001** 형식에서 ID 추출
    let start = line.find("**").unwrap_or(0) + 2;
    let end = line[start..]
        .find("**")
        .map(|i| start + i)
        .unwrap_or(line.len());
    line[start..end].to_string()
}

fn print_validation_result(result: &ValidationResult, name: &str, strict: bool) {
    println!("\n  {} {}", "📜".cyan(), name.bold());
    println!("    요구사항: {} 개", result.requirements_count);

    // EARS 검증
    let ears_pct = if result.requirements_count > 0 {
        result.ears_valid * 100 / result.requirements_count
    } else {
        0
    };
    let ears_status = if ears_pct == 100 {
        "✅".green()
    } else if ears_pct >= 80 {
        "⚠".yellow()
    } else {
        "❌".red()
    };
    println!("    EARS 형식: {}% {}", ears_pct, ears_status);

    // RFC 2119 검증
    let rfc_pct = if result.requirements_count > 0 {
        result.rfc_valid * 100 / result.requirements_count
    } else {
        0
    };
    let rfc_status = if rfc_pct == 100 {
        "✅".green()
    } else if rfc_pct >= 80 {
        "⚠".yellow()
    } else {
        "❌".red()
    };
    println!("    RFC 2119: {}% {}", rfc_pct, rfc_status);

    // 에러 출력
    if !result.errors.is_empty() {
        println!("\n  {} 에러:", "❌".red());
        for err in &result.errors {
            println!("    - {}", err);
        }
    }

    // 경고 출력
    if !result.warnings.is_empty() {
        println!("\n  {} 경고:", "⚠".yellow());
        for warn in &result.warnings {
            println!("    - {}", warn);
        }
    }

    // 최종 결과
    let passed = result.errors.is_empty() && (!strict || result.warnings.is_empty());
    if passed {
        println!("\n  {} 검증 통과!", "✅".green());
    } else {
        println!("\n  {} 검증 실패", "❌".red());
    }
}
