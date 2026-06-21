//! 한국 AI 기본법 준수 검사 명령어
//!
//! GIDO Constitution v3.0 및 한국 AI 기본법(2026) 준수 여부를 검사합니다.
//!
//! - 제9장: GIDO 개발 원칙 (TDD, 스펙 준수, 보안, 품질, 협업)
//! - 제10장: 한국 AI 기본법 (KLAW)
//!
//! 참고: Claude 헌법은 모델에 내장되어 자동 적용됩니다 (2026-01-22 Anthropic 발표)

pub mod check;
pub mod report;
pub mod scan;
pub mod types;

pub use types::ComplianceAction;

use crate::compliance::constitution::{print_constitution_summary, ConstitutionChecker};
use crate::compliance::pii_filter::check_pii;
use check::*;
use colored::Colorize;
use report::*;
use scan::*;
use std::fs;
use std::io::{self, Read};
use std::path::PathBuf;

pub fn handle_compliance(action: ComplianceAction) -> Result<(), String> {
    match action {
        ComplianceAction::Check { file } => handle_check(&file),
        ComplianceAction::Pii { file } => handle_pii_check(&file),
        ComplianceAction::Deepfake => handle_deepfake_check(),
        ComplianceAction::Beginner => handle_beginner_check(),
        ComplianceAction::Office => handle_office_checklist(),
        ComplianceAction::Creator => handle_creator_checklist(),
        ComplianceAction::Scan { path, verbose } => handle_scan(&path, verbose),
        ComplianceAction::Project { verbose } => handle_project(verbose),
        ComplianceAction::Report { name, output } => handle_report(name, output),
        ComplianceAction::Constitution {
            path,
            chapter9,
            chapter10,
            strict,
            verbose,
        } => handle_constitution(&path, chapter9, chapter10, strict, verbose),
        ComplianceAction::CheckEdit => handle_check_edit(),
        ComplianceAction::CheckWrite => handle_check_write(),
        ComplianceAction::PostCommit => handle_post_commit(),
    }
}

/// [Hook] 코드 편집 전 스펙/보안 검사 (K-SPEC-001, K-SEC-*)
fn handle_check_edit() -> Result<(), String> {
    // stdin에서 JSON 입력 읽기 (Claude Code hook 형식)
    let mut input = String::new();
    if io::stdin().read_to_string(&mut input).is_err() {
        // stdin이 없으면 조용히 통과
        return Ok(());
    }

    // JSON 파싱 시도
    if let Ok(json) = serde_json::from_str::<serde_json::Value>(&input) {
        // Edit 도구의 new_string 또는 content 검사
        let content = json
            .get("new_string")
            .or_else(|| json.get("content"))
            .and_then(|v| v.as_str())
            .unwrap_or("");

        let file_path = json
            .get("file_path")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown");

        // 보안 검사 (K-SEC-001: 하드코딩된 시크릿)
        let checker = ConstitutionChecker::new().chapter_9_only();
        let result = checker.check_code(content, Some(&PathBuf::from(file_path)));

        if !result.passed {
            for v in &result.violations {
                if v.rule_id.starts_with("K-SEC") {
                    eprintln!("[gido] ⚠ {} 위반: {}", v.rule_id, v.description);
                }
            }
            // 보안 위반은 경고만 표시, 차단하지 않음
        }

        // PII 검사 (K-LAW_024-030)
        let pii_result = check_pii(content);
        if pii_result.has_pii && !pii_result.allow_ai_input {
            for item in &pii_result.detected_items {
                eprintln!("[gido] 🔴 PII 감지: {:?} - AI에 입력 금지", item.pii_type);
            }
            return Err("개인정보(PII)가 감지되어 편집이 차단되었습니다.".to_string());
        }
    }

    Ok(())
}

/// [Hook] 파일 생성 전 스펙 검사
fn handle_check_write() -> Result<(), String> {
    // stdin에서 JSON 입력 읽기
    let mut input = String::new();
    if io::stdin().read_to_string(&mut input).is_err() {
        return Ok(());
    }

    if let Ok(json) = serde_json::from_str::<serde_json::Value>(&input) {
        let content = json.get("content").and_then(|v| v.as_str()).unwrap_or("");

        let file_path = json
            .get("file_path")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown");

        // .env 파일이나 설정 파일에 시크릿이 있는지 확인
        if file_path.contains(".env") || file_path.contains("credentials") {
            let checker = ConstitutionChecker::new().chapter_9_only();
            let result = checker.check_code(content, Some(&PathBuf::from(file_path)));

            if !result.passed {
                for v in &result.violations {
                    if v.rule_id.starts_with("K-SEC") {
                        eprintln!("[gido] ⚠ {} 위반: {}", v.rule_id, v.description);
                    }
                }
            }
        }

        // PII 검사
        let pii_result = check_pii(content);
        if pii_result.has_pii && !pii_result.allow_ai_input {
            for item in &pii_result.detected_items {
                eprintln!("[gido] 🔴 PII 감지: {:?}", item.pii_type);
            }
            return Err("개인정보(PII)가 감지되어 파일 생성이 차단되었습니다.".to_string());
        }
    }

    Ok(())
}

/// [Hook] 커밋 후 TDD 규칙 확인 (K-TDD-002)
fn handle_post_commit() -> Result<(), String> {
    // 마지막 커밋에서 변경된 파일 목록 확인
    let output = std::process::Command::new("git")
        .args(["diff", "--name-only", "HEAD~1", "HEAD"])
        .output();

    if let Ok(output) = output {
        if output.status.success() {
            let changed_files = String::from_utf8_lossy(&output.stdout);
            let code_files: Vec<&str> = changed_files
                .lines()
                .filter(|f| {
                    let ext = f.rsplit('.').next().unwrap_or("");
                    ["rs", "py", "js", "ts", "go", "java"].contains(&ext)
                })
                .collect();

            let test_files: Vec<&str> = changed_files
                .lines()
                .filter(|f| f.contains("test") || f.contains("spec") || f.contains("_test."))
                .collect();

            // 코드 파일이 있는데 테스트 파일이 없으면 경고
            if !code_files.is_empty() && test_files.is_empty() {
                eprintln!("[gido] ⚠ K-TDD-002 경고: 테스트 없이 코드가 커밋되었습니다.");
                eprintln!("[gido]   변경된 코드 파일: {:?}", code_files);
                eprintln!("[gido]   💡 테스트를 추가하는 것을 권장합니다.");
                // 경고만 표시, 차단하지 않음
            }
        }
    }

    Ok(())
}

/// 헌법 검증 핸들러
fn handle_constitution(
    path: &str,
    chapter9: bool,
    chapter10: bool,
    strict: bool,
    verbose: bool,
) -> Result<(), String> {
    let scan_path = PathBuf::from(path);

    if !scan_path.exists() {
        return Err(format!("경로가 존재하지 않습니다: {}", path));
    }

    println!(
        "\n{}",
        "╔═══════════════════════════════════════════════════════════════╗".cyan()
    );
    println!(
        "{}",
        "║           GIDO Constitution v3.0 검증                          ║"
            .cyan()
            .bold()
    );
    println!(
        "{}",
        "╠═══════════════════════════════════════════════════════════════╣".cyan()
    );
    println!("║  경로: {}  ║", scan_path.display());

    // 챕터 선택 표시
    if chapter9 && !chapter10 {
        println!("║  범위: 제9장 (GIDO 개발 원칙)                                  ║");
    } else if chapter10 && !chapter9 {
        println!("║  범위: 제10장 (한국 AI 기본법)                                 ║");
    } else {
        println!("║  범위: 제9장 + 제10장 (전체)                                   ║");
    }

    if strict {
        println!("║  모드: 엄격 모드 (경고도 실패 처리)                            ║");
    }
    println!(
        "{}",
        "╠═══════════════════════════════════════════════════════════════╣".cyan()
    );
    println!(
        "║  {} Claude 헌법은 모델에 내장되어 자동 적용됩니다              ║",
        "ℹ".blue()
    );
    println!(
        "{}",
        "╚═══════════════════════════════════════════════════════════════╝".cyan()
    );

    // 검사기 설정
    let mut checker = ConstitutionChecker::new();

    if chapter9 && !chapter10 {
        checker = checker.chapter_9_only();
    } else if chapter10 && !chapter9 {
        checker = checker.chapter_10_only();
    }

    if strict {
        checker = checker.strict();
    }

    println!("\n{}", "검증 중...".yellow());

    // 파일 또는 디렉토리 처리
    if scan_path.is_file() {
        let content =
            fs::read_to_string(&scan_path).map_err(|e| format!("파일 읽기 실패: {}", e))?;

        let result = if scan_path
            .extension()
            .map(|ext| ext == "md" || ext == "txt")
            .unwrap_or(false)
        {
            checker.check_spec(&content)
        } else {
            // 코드 파일: spec 규칙(EARS/tier) 위양성 방지 — code_rules_only
            checker
                .clone()
                .code_rules_only()
                .check_code(&content, Some(&scan_path))
        };

        print_constitution_summary(&result);

        if !result.passed {
            println!("\n{}", "⚠ 헌법 위반이 발견되었습니다!".red().bold());
            if !result.violations.is_empty() {
                println!("\n{}", "조치 방법:".yellow());
                for v in &result.violations {
                    println!("  • [{}] {}", v.rule_id.yellow(), v.remediation);
                }
            }
        } else {
            println!("\n{}", "✓ 헌법 검증 통과!".green().bold());
        }
    } else if scan_path.is_dir() {
        // 디렉토리 스캔
        let mut total_files = 0;
        let mut passed_files = 0;
        let mut failed_files = 0;

        scan_constitution_dir(
            &scan_path,
            &checker,
            &mut total_files,
            &mut passed_files,
            &mut failed_files,
            verbose,
        )?;

        println!(
            "\n{}",
            "═══════════════════════════════════════════════".cyan()
        );
        println!("{}", "       헌법 검증 요약".cyan().bold());
        println!(
            "{}",
            "═══════════════════════════════════════════════".cyan()
        );
        println!("  전체 파일: {}", total_files);
        println!("  {} 통과: {}", "✓".green(), passed_files);
        println!("  {} 위반: {}", "✗".red(), failed_files);

        if failed_files > 0 {
            println!("\n{}", "⚠ 헌법 위반이 발견되었습니다!".red().bold());
        } else {
            println!("\n{}", "✓ 모든 파일이 헌법을 준수합니다!".green().bold());
        }
    }

    Ok(())
}

/// 디렉토리 재귀 검증
fn scan_constitution_dir(
    dir: &PathBuf,
    checker: &ConstitutionChecker,
    total: &mut usize,
    passed: &mut usize,
    failed: &mut usize,
    verbose: bool,
) -> Result<(), String> {
    let ignore_dirs = [
        ".git",
        "node_modules",
        "target",
        "__pycache__",
        ".venv",
        "dist",
        "build",
    ];

    let entries = fs::read_dir(dir).map_err(|e| format!("디렉토리 읽기 실패: {}", e))?;

    for entry in entries.flatten() {
        let path = entry.path();
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();

        // 무시 패턴 확인
        if ignore_dirs.contains(&name.as_str()) || name.starts_with('.') {
            continue;
        }

        if path.is_dir() {
            scan_constitution_dir(&path, checker, total, passed, failed, verbose)?;
        } else if path.is_file() {
            // 코드 파일만 검사
            let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");

            let code_exts = [
                "rs", "py", "js", "ts", "tsx", "go", "java", "kt", "swift", "c", "cpp",
            ];
            let spec_exts = ["md"];

            if code_exts.contains(&ext) || spec_exts.contains(&ext) {
                *total += 1;

                if let Ok(content) = fs::read_to_string(&path) {
                    let result = if spec_exts.contains(&ext) {
                        checker.check_spec(&content)
                    } else {
                        // 코드 파일: spec 규칙 위양성 방지 — code_rules_only
                        checker
                            .clone()
                            .code_rules_only()
                            .check_code(&content, Some(&path))
                    };

                    if result.passed {
                        *passed += 1;
                        if verbose {
                            println!("  {} {}", "✓".green(), path.display());
                        }
                    } else {
                        *failed += 1;
                        if verbose {
                            println!(
                                "  {} {} (점수: {:.1})",
                                "✗".red(),
                                path.display(),
                                result.score
                            );
                            for v in &result.violations {
                                println!("      • [{}] {}", v.rule_id.yellow(), v.description);
                            }
                        } else {
                            println!("  {} {}", "✗".red(), path.display());
                        }
                    }
                }
            }
        }
    }

    Ok(())
}
