//! 심볼 변경 영향 분석

use colored::Colorize;
use regex::Regex;
use std::fs;
use std::path::Path;
use walkdir::WalkDir;

use super::helpers::{is_excluded_dir, is_real_scan_path, is_real_walk_file};

fn compile_symbol_usage_regex(symbol_name: &str) -> Result<Regex, regex::Error> {
    let usage_pattern = format!(r"\b{}\b", regex::escape(symbol_name));
    Regex::new(&usage_pattern)
}

/// 심볼 변경 영향 분석 핸들러
pub fn handle_symbol_impact(
    symbol_name: &str,
    scan_path: &str,
    verbose: bool,
) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       🔣 Symbol Impact Analysis".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    println!("\n  {} 심볼: {}", "🔍".cyan(), symbol_name);
    println!("  {} 검색 경로: {}", "📁".cyan(), scan_path);

    let mut definitions: Vec<(String, usize)> = Vec::new(); // (파일, 라인)
    let mut usages: Vec<(String, usize)> = Vec::new();

    let extensions = ["rs", "ts", "tsx", "js", "jsx", "py", "go", "java"];
    let scan_root = Path::new(scan_path);

    // 정의 패턴
    let def_patterns = [
        format!(
            r"(?:fn|function|def|func)\s+{}\s*[<(]",
            regex::escape(symbol_name)
        ),
        format!(
            r"(?:struct|class|interface|type)\s+{}\s*[<{{]",
            regex::escape(symbol_name)
        ),
        format!(r"(?:const|let|var)\s+{}\s*[=:]", regex::escape(symbol_name)),
    ];

    // 사용 패턴
    let usage_re = compile_symbol_usage_regex(symbol_name)
        .map_err(|e| format!("심볼 검색 정규식 생성 실패: {}", e))?;

    if is_real_scan_path(scan_root) {
        for entry in WalkDir::new(scan_root)
            .into_iter()
            .filter_entry(|e| !is_excluded_dir(e.path()))
            .filter_map(|e| e.ok())
        {
            let file_path = entry.path();
            if !is_real_walk_file(&entry) {
                continue;
            }

            let ext = file_path.extension().and_then(|e| e.to_str()).unwrap_or("");
            if !extensions.contains(&ext) {
                continue;
            }

            if let Ok(content) = fs::read_to_string(file_path) {
                let path_str = file_path.display().to_string();

                // 정의 검색
                for pattern in &def_patterns {
                    if let Ok(re) = Regex::new(pattern) {
                        for (line_num, line) in content.lines().enumerate() {
                            if re.is_match(line) {
                                definitions.push((path_str.clone(), line_num + 1));
                            }
                        }
                    }
                }

                // 사용 검색
                for (line_num, line) in content.lines().enumerate() {
                    if usage_re.is_match(line) {
                        // 정의가 아닌 경우만
                        let is_def = def_patterns
                            .iter()
                            .any(|p| Regex::new(p).map(|re| re.is_match(line)).unwrap_or(false));
                        if !is_def {
                            usages.push((path_str.clone(), line_num + 1));
                        }
                    }
                }
            }
        }
    }

    // 결과 출력
    println!("\n  {} 정의 위치:", "📍".yellow());
    if definitions.is_empty() {
        println!("    (찾을 수 없음)");
    } else {
        for (file, line) in &definitions {
            println!("    {}:{}", file, line);
        }
    }

    println!("\n  {} 사용 위치: {} 곳", "📌".yellow(), usages.len());
    if verbose || usages.len() <= 20 {
        for (file, line) in usages.iter().take(20) {
            println!("    {}:{}", file, line);
        }
        if usages.len() > 20 {
            println!("    ... {} 개 더", usages.len() - 20);
        }
    }

    // 영향도 계산
    let impact_score = calculate_symbol_impact(&definitions, &usages);
    println!("\n  {} 변경 영향도: {}%", "⚠".yellow(), impact_score);

    if impact_score >= 70 {
        println!("    {} 광범위 사용 - 변경 시 주의 필요", "🔴".red());
    } else if impact_score >= 40 {
        println!("    {} 중간 사용 - 관련 코드 검토 필요", "🟡".yellow());
    } else {
        println!("    {} 제한적 사용", "🟢".green());
    }

    Ok(())
}

/// 심볼 영향도 계산
pub fn calculate_symbol_impact(definitions: &[(String, usize)], usages: &[(String, usize)]) -> u32 {
    let def_count = definitions.len();
    let usage_count = usages.len();

    if def_count == 0 {
        return 0;
    }

    // 사용 횟수 기반 점수
    let usage_score = match usage_count {
        0 => 0,
        1..=5 => 20,
        6..=15 => 40,
        16..=30 => 60,
        _ => 80,
    };

    // 다중 정의 패널티
    let def_penalty = if def_count > 1 { 10 } else { 0 };

    (usage_score + def_penalty).min(100)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compile_symbol_usage_regex_matches_escaped_symbols() {
        let regex = compile_symbol_usage_regex("foo.bar").unwrap();

        assert!(regex.is_match("foo.bar"));
        assert!(!regex.is_match("foo-bar"));
    }
}
