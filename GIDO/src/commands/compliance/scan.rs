//! 디렉토리 스캔 기능

use colored::Colorize;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use super::types::{FileIssue, ScanResult, CODE_EXTENSIONS};
use crate::compliance::pii_filter::{check_pii, PiiSeverity};

/// .gitignore 패턴 파싱 (간단한 구현)
pub fn parse_gitignore(path: &Path) -> HashSet<String> {
    let mut patterns = HashSet::new();

    // 기본 무시 패턴
    patterns.insert(".git".to_string());
    patterns.insert("node_modules".to_string());
    patterns.insert("target".to_string());
    patterns.insert("__pycache__".to_string());
    patterns.insert(".venv".to_string());
    patterns.insert("venv".to_string());
    patterns.insert("dist".to_string());
    patterns.insert("build".to_string());
    patterns.insert(".next".to_string());
    patterns.insert(".nuxt".to_string());

    let gitignore_path = path.join(".gitignore");
    if let Ok(content) = fs::read_to_string(&gitignore_path) {
        for line in content.lines() {
            let line = line.trim();
            if !line.is_empty() && !line.starts_with('#') {
                // 디렉토리 패턴 처리 (끝에 / 제거)
                let pattern = line.trim_end_matches('/').to_string();
                patterns.insert(pattern);
            }
        }
    }

    patterns
}

/// 파일이 무시 대상인지 확인
pub fn should_ignore(path: &Path, ignore_patterns: &HashSet<String>) -> bool {
    for component in path.components() {
        if let std::path::Component::Normal(name) = component {
            let name_str = name.to_string_lossy();
            if ignore_patterns.contains(name_str.as_ref()) {
                return true;
            }
            // 숨김 파일 무시 (. 시작)
            if name_str.starts_with('.') && name_str != ".env" {
                return true;
            }
        }
    }
    false
}

/// 코드 파일인지 확인
pub fn is_code_file(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| CODE_EXTENSIONS.contains(&ext.to_lowercase().as_str()))
        .unwrap_or(false)
}

/// 디렉토리 재귀 스캔
pub fn scan_directory(
    dir: &Path,
    ignore_patterns: &HashSet<String>,
    result: &mut ScanResult,
    verbose: bool,
) -> Result<(), String> {
    let entries = fs::read_dir(dir).map_err(|e| format!("디렉토리 읽기 실패: {}", e))?;

    for entry in entries {
        let entry = entry.map_err(|e| format!("항목 읽기 실패: {}", e))?;
        let path = entry.path();

        // 무시 패턴 확인
        if should_ignore(&path, ignore_patterns) {
            continue;
        }

        if path.is_dir() {
            scan_directory(&path, ignore_patterns, result, verbose)?;
        } else if path.is_file() && is_code_file(&path) {
            result.total_files += 1;

            // 파일 내용 읽기
            if let Ok(content) = fs::read_to_string(&path) {
                result.scanned_files += 1;

                // PII 검사
                let pii_result = check_pii(&content);

                if pii_result.has_pii {
                    result.files_with_issues += 1;

                    let mut pii_types = Vec::new();
                    let mut max_severity = PiiSeverity::Medium;

                    for item in &pii_result.detected_items {
                        pii_types.push(item.pii_type.as_str().to_string());

                        // 가장 높은 심각도 추적
                        match item.severity {
                            PiiSeverity::Absolute => {
                                result.absolute_violations += 1;
                                max_severity = PiiSeverity::Absolute;
                            }
                            PiiSeverity::Critical => {
                                result.critical_violations += 1;
                                if !matches!(max_severity, PiiSeverity::Absolute) {
                                    max_severity = PiiSeverity::Critical;
                                }
                            }
                            PiiSeverity::High => {
                                result.high_violations += 1;
                                if matches!(max_severity, PiiSeverity::Medium) {
                                    max_severity = PiiSeverity::High;
                                }
                            }
                            _ => {}
                        }
                    }

                    pii_types.sort();
                    pii_types.dedup();

                    if verbose {
                        let severity_str = match max_severity {
                            PiiSeverity::Absolute => "절대금지".red(),
                            PiiSeverity::Critical => "매우위험".yellow(),
                            PiiSeverity::High => "위험".yellow(),
                            PiiSeverity::Medium => "주의".cyan(),
                        };
                        println!("  {} [{}] {}", "⚠".red(), severity_str, path.display());
                        for pii_type in &pii_types {
                            println!("      • {}", pii_type);
                        }
                    }

                    result.issues.push(FileIssue {
                        path: path.clone(),
                        severity: max_severity,
                        pii_types,
                    });
                } else if verbose {
                    println!("  {} {}", "✓".green(), path.display());
                }
            }
        }
    }

    Ok(())
}

/// handle_scan: 디렉토리 스캔 실행
pub fn handle_scan(path: &str, verbose: bool) -> Result<(), String> {
    let scan_path = PathBuf::from(path);

    if !scan_path.exists() {
        return Err(format!("경로가 존재하지 않습니다: {}", path));
    }

    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       AI 기본법 준수 스캔".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!(
        "  스캔 경로: {}",
        scan_path
            .canonicalize()
            .unwrap_or(scan_path.clone())
            .display()
    );

    let ignore_patterns = parse_gitignore(&scan_path);
    let mut result = ScanResult::default();

    println!("\n{}", "스캔 중...".yellow());

    if scan_path.is_dir() {
        scan_directory(&scan_path, &ignore_patterns, &mut result, verbose)?;
    } else if scan_path.is_file() {
        result.total_files = 1;
        if let Ok(content) = fs::read_to_string(&scan_path) {
            result.scanned_files = 1;
            let pii_result = check_pii(&content);
            if pii_result.has_pii {
                result.files_with_issues = 1;
                for item in &pii_result.detected_items {
                    match item.severity {
                        PiiSeverity::Absolute => result.absolute_violations += 1,
                        PiiSeverity::Critical => result.critical_violations += 1,
                        PiiSeverity::High => result.high_violations += 1,
                        _ => {}
                    }
                }
            }
        }
    }

    // 결과 출력
    print_scan_result(&result);

    Ok(())
}

/// handle_project: .gido 설정 기반 프로젝트 스캔
pub fn handle_project(verbose: bool) -> Result<(), String> {
    let current_dir =
        std::env::current_dir().map_err(|e| format!("현재 디렉토리 확인 실패: {}", e))?;

    // .gido 디렉토리 확인
    let gido_dir = crate::gido_paths::gido_dir();

    if !gido_dir.exists() {
        return Err("GIDO 프로젝트가 아닙니다. 먼저 'gido init'을 실행하세요.".to_string());
    }

    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       GIDO 프로젝트 준수 스캔".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("  프로젝트: {}", current_dir.display());

    let ignore_patterns = parse_gitignore(&current_dir);
    let mut result = ScanResult::default();

    println!("\n{}", "스캔 중...".yellow());

    scan_directory(&current_dir, &ignore_patterns, &mut result, verbose)?;

    // 결과 출력
    print_scan_result(&result);

    // .gido/specs 디렉토리 스캔 (별도 경고)
    let specs_dir = crate::gido_paths::specs_dir();
    if specs_dir.exists() {
        println!("\n{}", "[ .gido/specs 디렉토리 검사 ]".yellow().bold());
        let mut specs_result = ScanResult::default();
        scan_directory(&specs_dir, &HashSet::new(), &mut specs_result, verbose)?;

        if specs_result.files_with_issues > 0 {
            println!(
                "  {} SPEC 파일에서 {} 건의 문제 발견",
                "⚠".red(),
                specs_result.files_with_issues
            );
        } else {
            println!("  {} SPEC 파일 검사 통과", "✓".green());
        }
    }

    Ok(())
}

/// 스캔 결과 출력
pub fn print_scan_result(result: &ScanResult) {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       스캔 결과".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    println!("\n  {} 전체 파일: {}", "📁".cyan(), result.total_files);
    println!("  {} 스캔된 파일: {}", "📄".cyan(), result.scanned_files);

    if result.files_with_issues == 0 {
        println!(
            "\n  {} 문제 없음! AI 기본법 준수 상태입니다.",
            "✓".green().bold()
        );
    } else {
        println!(
            "\n  {} 문제 발견: {} 파일",
            "⚠".red().bold(),
            result.files_with_issues
        );

        if result.absolute_violations > 0 {
            println!(
                "    {} 절대 금지 항목: {} 건",
                "🔴".red(),
                result.absolute_violations
            );
        }
        if result.critical_violations > 0 {
            println!(
                "    {} 매우 위험 항목: {} 건",
                "🟠".yellow(),
                result.critical_violations
            );
        }
        if result.high_violations > 0 {
            println!(
                "    {} 위험 항목: {} 건",
                "🟡".yellow(),
                result.high_violations
            );
        }

        // 상위 5개 문제 파일 표시
        println!("\n  {} 문제 파일 목록:", "📋".yellow());
        for (i, issue) in result.issues.iter().take(5).enumerate() {
            let severity_str = match issue.severity {
                PiiSeverity::Absolute => "절대금지".red(),
                PiiSeverity::Critical => "매우위험".yellow(),
                PiiSeverity::High => "위험".yellow(),
                PiiSeverity::Medium => "주의".cyan(),
            };
            println!("    {}. [{}] {}", i + 1, severity_str, issue.path.display());
            println!("       감지: {}", issue.pii_types.join(", "));
        }

        if result.issues.len() > 5 {
            println!("    ... 외 {} 파일", result.issues.len() - 5);
        }
    }

    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );

    // 최종 판정
    if result.absolute_violations > 0 {
        println!(
            "{}",
            "⚠ AI에 입력 불가! 절대 금지 항목을 먼저 제거하세요."
                .red()
                .bold()
        );
    } else if result.critical_violations > 0 {
        println!(
            "{}",
            "⚠ 주의 필요! 회사 기밀 정보를 확인하세요.".yellow().bold()
        );
    } else if result.high_violations > 0 {
        println!("{}", "⚠ 개인정보 확인 필요. 익명화 후 사용하세요.".yellow());
    } else {
        println!("{}", "✓ 안전! AI에 입력해도 됩니다.".green().bold());
    }

    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );
}
