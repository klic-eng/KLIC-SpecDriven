//! 유틸리티 함수

use colored::Colorize;
use regex::Regex;
use std::fs;
use std::path::Path;
use walkdir::{DirEntry, WalkDir};

use super::types::ImpactAnalysis;

/// 제외 디렉토리 확인
pub fn is_excluded_dir(path: &Path) -> bool {
    let excluded = [
        "node_modules",
        ".git",
        "target",
        "dist",
        "build",
        "__pycache__",
        ".pytest_cache",
        "vendor",
        ".cargo",
    ];
    path.components().any(|c| {
        if let std::path::Component::Normal(name) = c {
            if let Some(name_str) = name.to_str() {
                return excluded.contains(&name_str);
            }
        }
        false
    })
}

/// 경로 정규화
pub fn normalize_path(path: &str) -> String {
    path.replace("\\", "/")
}

pub fn path_exists_no_follow(path: &Path) -> bool {
    path.symlink_metadata().is_ok()
}

pub fn is_real_file_path(path: &Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| metadata.file_type().is_file())
        .unwrap_or(false)
}

pub fn is_real_scan_path(path: &Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| {
            let file_type = metadata.file_type();
            file_type.is_file() || file_type.is_dir()
        })
        .unwrap_or(false)
}

pub fn is_real_walk_file(entry: &DirEntry) -> bool {
    entry.file_type().is_file()
}

/// 키워드로 소스 파일 스캔
pub fn scan_for_keywords(
    scan_path: &str,
    keywords: &[String],
    analysis: &mut ImpactAnalysis,
    verbose: bool,
) -> Result<(), String> {
    let path = Path::new(scan_path);
    if !is_real_scan_path(path) {
        return Ok(());
    }

    let extensions = ["rs", "ts", "tsx", "js", "jsx", "py", "go", "java"];

    for entry in WalkDir::new(path)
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
            let content_lower = content.to_lowercase();
            let mut matches = 0;

            for keyword in keywords {
                if content_lower.contains(&keyword.to_lowercase()) {
                    matches += 1;
                }
            }

            if matches > 0 {
                let path_str = file_path.display().to_string();

                if matches >= 3 {
                    analysis.direct_files.push(path_str.clone());
                } else {
                    analysis.indirect_files.push(path_str.clone());
                }

                // 함수 추출
                extract_affected_functions(&content, keywords, &path_str, analysis);

                // 테스트 파일 확인
                if path_str.contains("test") || path_str.contains("spec") {
                    analysis.affected_tests.push(path_str);
                }

                if verbose {
                    println!(
                        "    {} {} ({} 매칭)",
                        "✓".green(),
                        file_path.display(),
                        matches
                    );
                }
            }
        }
    }

    Ok(())
}

/// 영향받는 함수 추출
fn extract_affected_functions(
    content: &str,
    keywords: &[String],
    _file_path: &str,
    analysis: &mut ImpactAnalysis,
) {
    // 함수 정의 패턴
    let func_patterns = [
        r"fn\s+(\w+)\s*[<(]",     // Rust
        r"function\s+(\w+)\s*\(", // JavaScript
        r"def\s+(\w+)\s*\(",      // Python
        r"func\s+(\w+)\s*\(",     // Go
    ];

    for pattern in func_patterns {
        if let Ok(re) = Regex::new(pattern) {
            for cap in re.captures_iter(content) {
                if let Some(func_name) = cap.get(1) {
                    let name = func_name.as_str();
                    let name_lower = name.to_lowercase();
                    let name_string = name.to_string();

                    // 키워드와 매칭되는 함수
                    for keyword in keywords {
                        if name_lower.contains(&keyword.to_lowercase())
                            && !analysis.affected_functions.contains(&name_string)
                        {
                            analysis.affected_functions.push(name_string.clone());
                        }
                    }
                }
            }
        }
    }
}

/// 영향 분석 결과 출력
pub fn print_impact_analysis(analysis: &ImpactAnalysis) {
    println!(
        "\n  {} 직접 영향받는 파일: {} 개",
        "🔴".red(),
        analysis.direct_files.len()
    );
    for f in analysis.direct_files.iter().take(10) {
        println!("    {}", f);
    }
    if analysis.direct_files.len() > 10 {
        println!("    ... {} 개 더", analysis.direct_files.len() - 10);
    }

    println!(
        "\n  {} 간접 영향받는 파일: {} 개",
        "🟡".yellow(),
        analysis.indirect_files.len()
    );
    for f in analysis.indirect_files.iter().take(10) {
        println!("    {}", f);
    }
    if analysis.indirect_files.len() > 10 {
        println!("    ... {} 개 더", analysis.indirect_files.len() - 10);
    }

    println!(
        "\n  {} 영향받는 함수: {} 개",
        "🔧".cyan(),
        analysis.affected_functions.len()
    );
    for f in analysis.affected_functions.iter().take(10) {
        println!("    {}", f);
    }

    if !analysis.affected_tests.is_empty() {
        println!(
            "\n  {} 영향받는 테스트: {} 개",
            "🧪".green(),
            analysis.affected_tests.len()
        );
        for t in analysis.affected_tests.iter().take(5) {
            println!("    {}", t);
        }
    }
}

/// 권장 조치 생성
pub fn generate_recommendations(analysis: &mut ImpactAnalysis) {
    let total_files = analysis.direct_files.len() + analysis.indirect_files.len();

    // 위험도 계산
    analysis.risk_score =
        ((analysis.direct_files.len() * 10 + analysis.indirect_files.len() * 3).min(100)) as u32;

    // 권장 조치
    if analysis.direct_files.len() > 5 {
        analysis
            .recommendations
            .push("많은 파일이 직접 영향받습니다. 단계적 변경을 권장합니다.".to_string());
    }

    if !analysis.affected_tests.is_empty() {
        analysis.recommendations.push(format!(
            "{} 개 테스트 파일을 실행하세요.",
            analysis.affected_tests.len()
        ));
    } else if total_files > 0 {
        analysis
            .recommendations
            .push("관련 테스트가 없습니다. 테스트 추가를 권장합니다.".to_string());
    }

    if analysis.affected_functions.len() > 10 {
        analysis
            .recommendations
            .push("많은 함수가 영향받습니다. API 호환성을 확인하세요.".to_string());
    }

    if analysis.risk_score >= 70 {
        analysis
            .recommendations
            .push("높은 위험도: PR 리뷰 및 스테이징 테스트를 권장합니다.".to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn scan_for_keywords_skips_symlinked_source_files() {
        let root = tempfile::tempdir().expect("scan root");
        let outside = tempfile::NamedTempFile::new().expect("outside source");
        std::fs::write(
            outside.path(),
            "pub fn authenticate_user() { println!(\"auth token\"); }",
        )
        .expect("outside content");
        std::os::unix::fs::symlink(outside.path(), root.path().join("linked.rs"))
            .expect("source symlink");

        let mut analysis = ImpactAnalysis::default();
        scan_for_keywords(
            root.path().to_str().expect("root path"),
            &[String::from("auth")],
            &mut analysis,
            false,
        )
        .expect("scan succeeds");

        assert!(analysis.direct_files.is_empty());
        assert!(analysis.indirect_files.is_empty());
        assert!(analysis.affected_functions.is_empty());
    }
}
