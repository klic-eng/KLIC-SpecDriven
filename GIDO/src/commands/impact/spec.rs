//! 스펙 변경 영향 분석

use colored::Colorize;
use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;
use std::process::Command;

use super::helpers::{
    generate_recommendations, is_real_file_path, path_exists_no_follow, print_impact_analysis,
    scan_for_keywords,
};
use super::types::{ImpactAnalysis, SpecChange};
use crate::commands::spec::helpers::safe_spec_dir_path;

const REQUIREMENT_LINE_PATTERN: &str = r"(?m)^(\d+\.\d+)\s+(.+)$";
const ACTION_KEYWORD_PATTERN: &str = r"(?i)(shall|must|should|may)\s+(\w+)";
const CODE_TERM_PATTERN: &str = r"`([a-zA-Z_][a-zA-Z0-9_]*)`";
const NAMED_TERM_PATTERN: &str = r"\b([A-Z][a-z]+[A-Z][a-zA-Z]*|[a-z]+_[a-z_]+)\b";

fn compile_regex(pattern: &str) -> Result<Regex, regex::Error> {
    Regex::new(pattern)
}

/// 스펙 변경 영향 분석 핸들러
pub fn handle_spec_impact(
    spec_name: &str,
    simulate: bool,
    compare: &str,
    no_diff: bool,
    verbose: bool,
) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       📊 Spec Impact Analysis".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    // 스펙 경로 확인
    let spec_dir = impact_spec_dir(spec_name)?;

    println!("\n  {} 스펙: {}", "📜".cyan(), spec_name);
    if simulate {
        println!("  {} 시뮬레이션 모드 (변경 없음)", "🔍".yellow());
    }

    // requirements.md 읽기
    let req_path = impact_requirements_path(&spec_dir)?;
    let current_content =
        fs::read_to_string(&req_path).map_err(|e| format!("파일 읽기 실패: {}", e))?;

    // Git 비교 모드인 경우
    let spec_change = if no_diff {
        println!("  {} Git 비교 없이 현재 상태만 분석", "📄".yellow());
        None
    } else {
        println!("  {} Git 비교 대상: {}", "🔀".cyan(), compare);
        match get_spec_changes(&req_path, compare) {
            Ok(changes) => {
                if changes.added.is_empty()
                    && changes.modified.is_empty()
                    && changes.removed.is_empty()
                {
                    println!("  {} {} 대비 변경사항 없음", "✓".green(), compare);
                    None
                } else {
                    Some(changes)
                }
            }
            Err(e) => {
                println!("  {} Git 비교 실패: {}", "⚠".yellow(), e);
                println!("  {} 현재 상태만 분석합니다", "→".yellow());
                None
            }
        }
    };

    // 키워드 추출 (변경사항 기반 또는 전체)
    let keywords = if let Some(ref changes) = spec_change {
        // 변경사항 출력
        print_spec_changes(changes, verbose);

        // 변경된 부분에서만 키워드 추출
        changes.change_keywords.clone()
    } else {
        // 전체 스펙에서 키워드 추출
        extract_spec_keywords(&current_content)
    };

    println!("\n  {} 분석 키워드: {} 개", "🔑".cyan(), keywords.len());

    if verbose {
        for kw in &keywords {
            println!("    - {}", kw);
        }
    }

    // 소스 코드에서 관련 파일 찾기
    println!("\n  {}", "소스 코드 스캔 중...".yellow());

    let mut analysis = ImpactAnalysis {
        target: spec_name.to_string(),
        ..Default::default()
    };

    scan_for_keywords("src", &keywords, &mut analysis, verbose)?;

    // 결과 출력
    print_impact_analysis(&analysis);

    // 변경 영향 요약 (Git 비교인 경우)
    if let Some(ref changes) = spec_change {
        print_change_impact_summary(changes, &analysis);
    }

    // 권장 조치
    generate_recommendations(&mut analysis);

    println!("\n  {} 권장 조치:", "💡".cyan());
    for (i, rec) in analysis.recommendations.iter().enumerate() {
        println!("    {}. {}", i + 1, rec);
    }

    Ok(())
}

fn impact_spec_dir(spec_name: &str) -> Result<std::path::PathBuf, String> {
    safe_spec_dir_path(&crate::gido_paths::specs_dir(), spec_name)
        .map_err(|_| format!("유효하지 않은 스펙 이름입니다: {}", spec_name))
}

fn is_real_dir_path(path: &Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| metadata.file_type().is_dir())
        .unwrap_or(false)
}

fn impact_requirements_path(spec_dir: &Path) -> Result<std::path::PathBuf, String> {
    if !path_exists_no_follow(spec_dir) {
        return Err("스펙이 존재하지 않습니다.".to_string());
    }
    if !is_real_dir_path(spec_dir) {
        return Err(format!(
            "스펙 경로가 실제 디렉토리가 아닙니다: {}",
            spec_dir.display()
        ));
    }

    let req_path = spec_dir.join("requirements.md");
    if !path_exists_no_follow(&req_path) {
        return Err("requirements.md가 없습니다.".to_string());
    }
    if !is_real_file_path(&req_path) {
        return Err(format!(
            "requirements.md가 실제 파일이 아닙니다: {}",
            req_path.display()
        ));
    }

    Ok(req_path)
}

/// Git에서 스펙 변경 내역 가져오기
fn get_spec_changes(req_path: &Path, compare: &str) -> Result<SpecChange, String> {
    if !is_real_file_path(req_path) {
        return Err(format!(
            "requirements.md가 실제 파일이 아닙니다: {}",
            req_path.display()
        ));
    }

    let path_str = req_path.display().to_string();

    // Git에서 이전 버전 가져오기
    let old_content = get_git_file_content(&path_str, compare)?;

    // 현재 버전 읽기
    let new_content = fs::read_to_string(req_path).map_err(|e| format!("파일 읽기 실패: {}", e))?;

    // 요구사항 비교
    compare_requirements(&old_content, &new_content)
}

/// Git에서 특정 버전의 파일 내용 가져오기
fn get_git_file_content(file_path: &str, revision: &str) -> Result<String, String> {
    let output = Command::new("git")
        .args(["show", &format!("{}:{}", revision, file_path)])
        .output()
        .map_err(|e| format!("Git 실행 실패: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        if stderr.contains("does not exist") || stderr.contains("fatal:") {
            return Err(format!("{}에 파일이 없음 (신규 파일)", revision));
        }
        return Err(format!("Git show 실패: {}", stderr));
    }

    String::from_utf8(output.stdout).map_err(|e| format!("UTF-8 변환 실패: {}", e))
}

/// 요구사항 비교
fn compare_requirements(old_content: &str, new_content: &str) -> Result<SpecChange, String> {
    let mut change = SpecChange::default();

    // EARS 형식 요구사항 추출 (번호.번호 패턴)
    let req_re = compile_regex(REQUIREMENT_LINE_PATTERN)
        .map_err(|e| format!("요구사항 비교 정규식 생성 실패: {}", e))?;

    // 이전 버전 요구사항 맵
    let mut old_reqs: HashMap<String, String> = HashMap::new();
    for cap in req_re.captures_iter(old_content) {
        let id = cap
            .get(1)
            .map(|m| m.as_str().to_string())
            .unwrap_or_default();
        let text = cap
            .get(2)
            .map(|m| m.as_str().to_string())
            .unwrap_or_default();
        old_reqs.insert(id, text);
    }

    // 현재 버전 요구사항 맵
    let mut new_reqs: HashMap<String, String> = HashMap::new();
    for cap in req_re.captures_iter(new_content) {
        let id = cap
            .get(1)
            .map(|m| m.as_str().to_string())
            .unwrap_or_default();
        let text = cap
            .get(2)
            .map(|m| m.as_str().to_string())
            .unwrap_or_default();
        new_reqs.insert(id, text);
    }

    // 추가된 요구사항
    for (id, text) in &new_reqs {
        if !old_reqs.contains_key(id) {
            change.added.push(format!("{} {}", id, text));
            // 키워드 추출
            for kw in extract_spec_keywords(text) {
                if !change.change_keywords.contains(&kw) {
                    change.change_keywords.push(kw);
                }
            }
        }
    }

    // 수정된 요구사항
    for (id, new_text) in &new_reqs {
        if let Some(old_text) = old_reqs.get(id) {
            if old_text != new_text {
                change.modified.push((
                    format!("{} {}", id, old_text),
                    format!("{} {}", id, new_text),
                ));
                // 키워드 추출 (신규 텍스트에서)
                for kw in extract_spec_keywords(new_text) {
                    if !change.change_keywords.contains(&kw) {
                        change.change_keywords.push(kw);
                    }
                }
            }
        }
    }

    // 삭제된 요구사항
    for (id, text) in &old_reqs {
        if !new_reqs.contains_key(id) {
            change.removed.push(format!("{} {}", id, text));
            // 삭제된 것도 키워드 추출 (영향받는 코드 찾기용)
            for kw in extract_spec_keywords(text) {
                if !change.change_keywords.contains(&kw) {
                    change.change_keywords.push(kw);
                }
            }
        }
    }

    Ok(change)
}

/// 스펙 변경사항 출력
fn print_spec_changes(changes: &SpecChange, verbose: bool) {
    let total = changes.added.len() + changes.modified.len() + changes.removed.len();
    println!("\n  {} 스펙 변경사항: {} 개", "📝".cyan(), total);

    if !changes.added.is_empty() {
        println!(
            "\n    {} 추가된 요구사항: {} 개",
            "+".green().bold(),
            changes.added.len()
        );
        if verbose {
            for req in &changes.added {
                println!("      {}", req.lines().next().unwrap_or(req));
            }
        }
    }

    if !changes.modified.is_empty() {
        println!(
            "\n    {} 수정된 요구사항: {} 개",
            "~".yellow().bold(),
            changes.modified.len()
        );
        if verbose {
            for (old, new) in &changes.modified {
                println!(
                    "      {} → {}",
                    old.lines().next().unwrap_or(old),
                    new.lines().next().unwrap_or(new)
                );
            }
        }
    }

    if !changes.removed.is_empty() {
        println!(
            "\n    {} 삭제된 요구사항: {} 개",
            "-".red().bold(),
            changes.removed.len()
        );
        if verbose {
            for req in &changes.removed {
                println!("      {}", req.lines().next().unwrap_or(req));
            }
        }
    }
}

/// 변경 영향 요약 출력
fn print_change_impact_summary(changes: &SpecChange, analysis: &ImpactAnalysis) {
    println!("\n  {} 변경 영향 요약:", "📊".cyan().bold());

    let total_changes = changes.added.len() + changes.modified.len() + changes.removed.len();
    let total_files = analysis.direct_files.len() + analysis.indirect_files.len();

    println!("    변경된 요구사항: {} 개", total_changes);
    println!("    영향받는 파일: {} 개", total_files);
    println!(
        "    영향받는 함수: {} 개",
        analysis.affected_functions.len()
    );

    // 영향 범위 판정
    let impact_level = if total_files > 10 || analysis.affected_functions.len() > 20 {
        "🔴 대규모"
    } else if total_files > 3 || analysis.affected_functions.len() > 5 {
        "🟡 중규모"
    } else {
        "🟢 소규모"
    };

    println!("\n    영향 범위: {}", impact_level);
}

/// 스펙에서 키워드 추출
pub fn extract_spec_keywords(content: &str) -> Vec<String> {
    let mut keywords = HashSet::new();

    // EARS 형식에서 동작 추출: THE SYSTEM SHALL/MUST/SHOULD [action]
    if let Ok(action_re) = compile_regex(ACTION_KEYWORD_PATTERN) {
        for cap in action_re.captures_iter(content) {
            if let Some(action) = cap.get(2) {
                let word = action.as_str().to_lowercase();
                if word.len() >= 3 && !is_common_word(&word) {
                    keywords.insert(word);
                }
            }
        }
    }

    // 백틱 안의 코드 용어 추출
    if let Ok(code_re) = compile_regex(CODE_TERM_PATTERN) {
        for cap in code_re.captures_iter(content) {
            if let Some(code) = cap.get(1) {
                keywords.insert(code.as_str().to_string());
            }
        }
    }

    // CamelCase/snake_case 용어 추출
    if let Ok(term_re) = compile_regex(NAMED_TERM_PATTERN) {
        for cap in term_re.captures_iter(content) {
            if let Some(term) = cap.get(1) {
                keywords.insert(term.as_str().to_string());
            }
        }
    }

    keywords.into_iter().collect()
}

/// 일반 단어 필터
pub fn is_common_word(word: &str) -> bool {
    const COMMON: &[&str] = &[
        "the", "be", "to", "of", "and", "a", "in", "that", "have", "it", "for", "not", "on",
        "with", "he", "as", "you", "do", "at", "this", "but", "his", "by", "from", "they", "we",
        "say", "her", "she", "or", "an", "will", "my", "one", "all", "would", "there", "their",
        "what", "return", "when", "then", "if", "else", "while", "for", "each", "true", "false",
        "null", "none", "some", "any", "every",
    ];
    COMMON.contains(&word)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compile_regex_reports_invalid_patterns() {
        let err = compile_regex("(").unwrap_err();

        assert!(!err.to_string().is_empty());
    }

    #[test]
    fn impact_spec_dir_rejects_traversal_names() {
        for spec_name in ["", "../outside", "spec/../../outside", "/tmp/outside"] {
            assert!(impact_spec_dir(spec_name).is_err());
        }
    }

    #[cfg(unix)]
    #[test]
    fn impact_requirements_path_rejects_symlinked_spec_dir() {
        let root = tempfile::tempdir().expect("root dir");
        let outside = tempfile::tempdir().expect("outside spec");
        std::fs::write(
            outside.path().join("requirements.md"),
            "1.1 THE SYSTEM MUST run",
        )
        .expect("outside requirements");
        let spec_dir = root.path().join("auth");
        std::os::unix::fs::symlink(outside.path(), &spec_dir).expect("spec dir symlink");

        assert!(impact_requirements_path(&spec_dir).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn impact_requirements_path_rejects_symlinked_requirements_file() {
        let root = tempfile::tempdir().expect("root dir");
        let spec_dir = root.path().join("auth");
        std::fs::create_dir_all(&spec_dir).expect("spec dir");
        let outside = tempfile::NamedTempFile::new().expect("outside requirements");
        std::fs::write(outside.path(), "1.1 THE SYSTEM MUST run").expect("outside content");
        std::os::unix::fs::symlink(outside.path(), spec_dir.join("requirements.md"))
            .expect("requirements symlink");

        assert!(impact_requirements_path(&spec_dir).is_err());
    }

    #[test]
    fn compare_requirements_tracks_added_modified_removed_keywords() {
        let old_content = r#"
1.1 THE SYSTEM MUST authenticate users
1.2 THE SYSTEM SHOULD `cache_token`
"#;
        let new_content = r#"
1.1 THE SYSTEM MUST authorize users
1.3 THE SYSTEM MUST persist AuditLog
"#;

        let change = compare_requirements(old_content, new_content).unwrap();

        assert_eq!(change.added.len(), 1);
        assert_eq!(change.modified.len(), 1);
        assert_eq!(change.removed.len(), 1);
        assert!(change.change_keywords.contains(&"authorize".to_string()));
        assert!(change.change_keywords.contains(&"persist".to_string()));
        assert!(change.change_keywords.contains(&"cache_token".to_string()));
    }
}
