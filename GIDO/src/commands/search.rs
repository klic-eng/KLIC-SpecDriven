//! Search - 스펙 검색 모듈
//!
//! 스펙 파일에서 키워드, 요구사항 ID, 태그 등을 검색합니다.
//! GIDO Style ID: G-FUN-*, G-OPS-*, G-BIZ-*, G-DAT-*
//! Legacy ID: REQ-*, NFR-*, BIZ-*, DATA-*
//!
//! 서브커맨드:
//! - query: 키워드 검색
//! - id: 요구사항 ID 검색
//! - tag: 태그 검색
//! - status: 상태별 검색

use clap::Subcommand;
use colored::Colorize;
use gido::muse::search::KoreanTokenizer;
use regex::Regex;
use std::fs;
use std::path::{Path, PathBuf};

use crate::commands::spec::helpers::safe_spec_dir_path;

const REQUIREMENT_COUNT_PATTERN: &str =
    r"\*\*(G-(FUN|OPS|BIZ|DAT)|REQ|NFR|BIZ|DATA)-[A-Z0-9-]+\*\*";

fn compile_search_regex(pattern: &str) -> Result<Regex, regex::Error> {
    Regex::new(pattern)
}

/// Search 액션
#[derive(Subcommand, Clone)]
pub enum SearchAction {
    /// 키워드 검색
    Query {
        /// 검색 키워드
        keyword: String,

        /// 대소문자 구분 안함
        #[arg(short, long)]
        ignore_case: bool,

        /// 정규식 사용
        #[arg(short, long)]
        regex: bool,

        /// 특정 스펙만 검색
        #[arg(short, long)]
        spec: Option<String>,

        /// 컨텍스트 라인 수
        #[arg(short = 'C', long, default_value = "2")]
        context: usize,

        /// 한국어 검색 (초성 + 형태소)
        #[arg(long)]
        korean: bool,
    },
    /// 요구사항 ID 검색
    Id {
        /// 요구사항 ID (예: REQ-001)
        id: String,

        /// 관련 코드도 검색
        #[arg(short, long)]
        code: bool,

        /// 코드 검색 경로
        #[arg(long, default_value = "src")]
        code_path: String,
    },
    /// 태그 검색
    Tag {
        /// 태그 (예: auth, security)
        tag: String,

        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,
    },
    /// 상태별 검색
    Status {
        /// 상태 (draft, active, completed)
        status: String,

        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,
    },
}

/// 검색 결과
#[derive(Debug)]
struct SearchResult {
    file: String,
    line: usize,
    content: String,
    context_before: Vec<String>,
    context_after: Vec<String>,
}

/// Search 명령어 핸들러
pub fn handle_search(action: SearchAction) -> Result<(), String> {
    match action {
        SearchAction::Query {
            keyword,
            ignore_case,
            regex,
            spec,
            context,
            korean,
        } => handle_query(
            &keyword,
            ignore_case,
            regex,
            spec.as_deref(),
            context,
            korean,
        ),
        SearchAction::Id {
            id,
            code,
            code_path,
        } => handle_id(&id, code, &code_path),
        SearchAction::Tag { tag, verbose } => handle_tag(&tag, verbose),
        SearchAction::Status { status, verbose } => handle_status(&status, verbose),
    }
}

fn handle_query(
    keyword: &str,
    ignore_case: bool,
    use_regex: bool,
    spec: Option<&str>,
    context: usize,
    korean: bool,
) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    if korean {
        println!(
            "{}",
            "       🔍 한국어 스펙 검색 (초성 + 형태소)".cyan().bold()
        );
    } else {
        println!("{}", "       🔍 스펙 검색".cyan().bold());
    }
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let spec_dir = crate::gido_paths::specs_dir();
    if !spec_dir.exists() {
        return Err("스펙 디렉토리가 존재하지 않습니다.".to_string());
    }

    println!("\n  {} 검색어: {}", "🔎".cyan(), keyword.bold());
    if ignore_case {
        println!("  {} 대소문자 구분 안함", "ℹ️".blue());
    }
    if use_regex {
        println!("  {} 정규식 모드", "ℹ️".blue());
    }
    if korean {
        println!("  {} 한국어 검색 (형태소 + 초성)", "🇰🇷".green());
    }

    // 한국어 검색인 경우 토크나이저로 정규화
    let search_patterns = if korean {
        let tokenizer =
            KoreanTokenizer::new().map_err(|e| format!("한국어 토크나이저 초기화 실패: {}", e))?;
        let normalized_queries = tokenizer.normalize_query(keyword);
        println!("  {} 정규화된 쿼리:", "ℹ️".blue());
        for (i, query) in normalized_queries.iter().enumerate() {
            println!("     {}. {}", i + 1, query);
        }
        normalized_queries
    } else {
        vec![keyword.to_string()]
    };

    // 검색 패턴 생성 (한국어 검색은 여러 패턴 지원)
    let patterns: Vec<Regex> = if korean {
        search_patterns
            .iter()
            .map(|query| {
                let escaped = regex::escape(query);
                Regex::new(&escaped).map_err(|e| format!("패턴 오류: {}", e))
            })
            .collect::<Result<Vec<_>, _>>()?
    } else if use_regex {
        vec![if ignore_case {
            Regex::new(&format!("(?i){}", keyword))
        } else {
            Regex::new(keyword)
        }
        .map_err(|e| format!("패턴 오류: {}", e))?]
    } else {
        let escaped = regex::escape(keyword);
        vec![if ignore_case {
            Regex::new(&format!("(?i){}", escaped))
        } else {
            Regex::new(&escaped)
        }
        .map_err(|e| format!("패턴 오류: {}", e))?]
    };

    // 스펙 디렉토리 검색
    let specs = resolve_query_specs(&spec_dir, spec)?;

    let mut total_results = 0;
    let mut seen_results = std::collections::HashSet::new();

    for (spec_name, spec_path) in &specs {
        let mut all_results = Vec::new();

        // 한국어 검색은 여러 패턴으로 검색
        for pattern in &patterns {
            let results = search_in_directory(spec_path, pattern, context)?;
            all_results.extend(results);
        }

        // 중복 제거 (같은 파일+라인 중복 방지)
        let mut unique_results = Vec::new();
        for result in all_results {
            let key = format!("{}:{}", result.file, result.line);
            if seen_results.insert(key) {
                unique_results.push(result);
            }
        }

        if !unique_results.is_empty() {
            println!("\n  {} {}", "📜".yellow(), spec_name.bold());
            println!("  {}", "─".repeat(40));

            for result in &unique_results {
                let path = PathBuf::from(&result.file);
                let file_name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or(&result.file);

                println!("\n    {} {}:{}", "📄".cyan(), file_name, result.line);

                // 컨텍스트 (before)
                for ctx in &result.context_before {
                    println!("      {}", ctx.dimmed());
                }

                // 매칭 라인 (하이라이트) - 첫 번째 패턴 사용
                let highlighted = highlight_first_pattern(&patterns, &result.content);
                println!("    → {}", highlighted);

                // 컨텍스트 (after)
                for ctx in &result.context_after {
                    println!("      {}", ctx.dimmed());
                }

                total_results += 1;
            }
        }
    }

    // 결과 요약
    println!("\n  {}", "─".repeat(40));
    if total_results == 0 {
        println!("  {} 검색 결과 없음", "ℹ️".blue());
    } else {
        println!("  {} 총 {} 건 발견", "✅".green(), total_results);
    }

    // AI 지원 안내
    println!("\n  {}", "🤖 AI 지원 검색".cyan());
    println!("  {}", "─".repeat(40));
    println!("    Claude Code에서 /gido:search \"{}\" 실행", keyword);
    println!(
        "    → CLI가 추출한 {} 건의 검색 결과를 AI가 분석",
        total_results
    );
    println!("    → 관련 요구사항 추천, 컨텍스트 설명");

    Ok(())
}

fn handle_id(id: &str, search_code: bool, code_path: &str) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       🔍 요구사항 ID 검색".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let spec_dir = crate::gido_paths::specs_dir();
    if !spec_dir.exists() {
        return Err("스펙 디렉토리가 존재하지 않습니다.".to_string());
    }

    println!("\n  {} 요구사항 ID: {}", "🔎".cyan(), id.bold());

    // ID 패턴
    let pattern = Regex::new(&regex::escape(id)).map_err(|e| format!("패턴 오류: {}", e))?;

    // 스펙에서 검색
    let specs = collect_spec_names(&spec_dir)?;
    let mut found_in_specs = Vec::new();

    for spec_name in &specs {
        let spec_path = spec_dir.join(spec_name);
        let results = search_in_directory(&spec_path, &pattern, 1)?;

        if !results.is_empty() {
            found_in_specs.push((spec_name.clone(), results));
        }
    }

    if found_in_specs.is_empty() {
        println!("\n  {} 스펙에서 발견되지 않음", "❌".red());
    } else {
        println!("\n  {}", "📜 스펙에서 발견".yellow());
        println!("  {}", "─".repeat(40));

        for (spec_name, results) in &found_in_specs {
            println!("\n    {} {}", "📁".cyan(), spec_name.bold());
            for result in results {
                let path = PathBuf::from(&result.file);
                let file_name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or(&result.file);
                println!(
                    "      {}:{} - {}",
                    file_name,
                    result.line,
                    truncate(&result.content, 60)
                );
            }
        }
    }

    // 코드에서 검색
    if search_code {
        println!("\n  {}", "💻 코드에서 검색".yellow());
        println!("  {}", "─".repeat(40));

        let code_dir = PathBuf::from(code_path);
        if code_dir.exists() {
            let code_results = search_code_for_id(&code_dir, id)?;

            if code_results.is_empty() {
                println!("    {} 코드에서 발견되지 않음", "❌".red());
            } else {
                for result in &code_results {
                    println!("    {} {}:{}", "📄".cyan(), result.file, result.line);
                    println!("      {}", truncate(&result.content, 60).dimmed());
                }
                println!("\n    {} 총 {} 건 발견", "✅".green(), code_results.len());
            }
        } else {
            println!(
                "    {} 코드 경로가 존재하지 않음: {}",
                "⚠️".yellow(),
                code_path
            );
        }
    }

    // 권장 명령어
    println!("\n  {}", "💡 권장 명령어".yellow());
    println!("  {}", "─".repeat(40));
    if !found_in_specs.is_empty() {
        let spec_name = &found_in_specs[0].0;
        println!(
            "    gido sync check {} --verbose    # 동기화 상태",
            spec_name
        );
        println!("    gido gap analyze {}             # 갭 분석", spec_name);
    }

    Ok(())
}

fn handle_tag(tag: &str, verbose: bool) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       🏷️ 태그 검색".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let spec_dir = crate::gido_paths::specs_dir();
    if !spec_dir.exists() {
        return Err("스펙 디렉토리가 존재하지 않습니다.".to_string());
    }

    println!("\n  {} 태그: {}", "🏷️".cyan(), tag.bold());

    // 태그 패턴 (여러 형식 지원)
    // #tag, [tag], @tag, tags: [tag]
    let patterns = [
        format!(r"#\b{}\b", regex::escape(tag)),
        format!(r"\[{}\]", regex::escape(tag)),
        format!(r"@{}\b", regex::escape(tag)),
        format!(r"tags:.*\b{}\b", regex::escape(tag)),
    ];

    let specs = collect_spec_names(&spec_dir)?;
    let mut found_specs: Vec<(String, Vec<SearchResult>)> = Vec::new();

    for spec_name in &specs {
        let spec_path = spec_dir.join(spec_name);
        let mut all_results = Vec::new();

        for pattern_str in &patterns {
            if let Ok(pattern) = Regex::new(pattern_str) {
                let results = search_in_directory(&spec_path, &pattern, 0)?;
                all_results.extend(results);
            }
        }

        if !all_results.is_empty() {
            found_specs.push((spec_name.clone(), all_results));
        }
    }

    if found_specs.is_empty() {
        println!("\n  {} 태그 '{}' 를 가진 스펙 없음", "ℹ️".blue(), tag);
    } else {
        println!("\n  {}", "📋 발견된 스펙".yellow());
        println!("  {}", "─".repeat(40));

        for (spec_name, results) in &found_specs {
            println!(
                "\n    {} {} ({} 건)",
                "📜".cyan(),
                spec_name.bold(),
                results.len()
            );

            if verbose {
                for result in results.iter().take(5) {
                    println!("      {} - {}", result.line, truncate(&result.content, 50));
                }
                if results.len() > 5 {
                    println!("      ... 외 {} 건", results.len() - 5);
                }
            }
        }

        println!(
            "\n  {} 총 {} 개 스펙에서 발견",
            "✅".green(),
            found_specs.len()
        );
    }

    Ok(())
}

fn handle_status(status: &str, verbose: bool) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       📊 상태별 스펙 검색".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let spec_dir = crate::gido_paths::specs_dir();
    if !spec_dir.exists() {
        return Err("스펙 디렉토리가 존재하지 않습니다.".to_string());
    }

    let status_lower = status.to_lowercase();
    let valid_statuses = ["draft", "active", "completed", "archived"];

    if !valid_statuses.contains(&status_lower.as_str()) {
        return Err(format!(
            "유효하지 않은 상태: {}. 가능한 값: {}",
            status,
            valid_statuses.join(", ")
        ));
    }

    println!("\n  {} 상태: {}", "📊".cyan(), status.bold());

    let specs = collect_spec_names(&spec_dir)?;
    let mut matching_specs = Vec::new();

    for spec_name in &specs {
        let spec_status = get_spec_status(&spec_dir, spec_name);
        if spec_status.to_lowercase() == status_lower {
            matching_specs.push(spec_name.clone());
        }
    }

    if matching_specs.is_empty() {
        println!("\n  {} '{}' 상태의 스펙 없음", "ℹ️".blue(), status);
    } else {
        println!("\n  {}", "📋 발견된 스펙".yellow());
        println!("  {}", "─".repeat(40));

        for spec_name in &matching_specs {
            let icon = match status_lower.as_str() {
                "draft" => "📝",
                "active" => "🚀",
                "completed" => "✅",
                "archived" => "📦",
                _ => "📄",
            };
            println!("    {} {}", icon, spec_name);

            if verbose {
                // 요구사항 수 표시
                if let Ok(req_count) = count_requirements(&spec_dir, spec_name) {
                    println!("      요구사항: {} 개", req_count);
                }
            }
        }

        println!("\n  {} 총 {} 개 스펙", "✅".green(), matching_specs.len());
    }

    // 전체 상태 요약
    println!("\n  {}", "📊 전체 상태 요약".yellow());
    println!("  {}", "─".repeat(40));
    for s in &valid_statuses {
        let count = specs
            .iter()
            .filter(|name| get_spec_status(&spec_dir, name).to_lowercase() == *s)
            .count();
        if count > 0 {
            let icon = match *s {
                "draft" => "📝",
                "active" => "🚀",
                "completed" => "✅",
                "archived" => "📦",
                _ => "📄",
            };
            println!("    {} {}: {} 개", icon, s, count);
        }
    }

    Ok(())
}

/// 스펙 이름 목록 수집
fn collect_spec_names(spec_dir: &Path) -> Result<Vec<String>, String> {
    let mut names = Vec::new();
    if let Ok(entries) = fs::read_dir(spec_dir) {
        for entry in entries.filter_map(|e| e.ok()) {
            if entry.path().is_dir() {
                if let Some(name) = entry.file_name().to_str() {
                    names.push(name.to_string());
                }
            }
        }
    }
    Ok(names)
}

fn resolve_query_specs(
    spec_dir: &Path,
    spec: Option<&str>,
) -> Result<Vec<(String, PathBuf)>, String> {
    if let Some(spec_name) = spec {
        let spec_path = safe_spec_dir_path(spec_dir, spec_name)
            .map_err(|_| format!("유효하지 않은 스펙 이름입니다: {}", spec_name))?;
        Ok(vec![(spec_name.to_string(), spec_path)])
    } else {
        collect_spec_names(spec_dir).map(|names| {
            names
                .into_iter()
                .map(|name| {
                    let spec_path = spec_dir.join(&name);
                    (name, spec_path)
                })
                .collect()
        })
    }
}

/// 디렉토리에서 패턴 검색
fn search_in_directory(
    dir: &Path,
    pattern: &Regex,
    context: usize,
) -> Result<Vec<SearchResult>, String> {
    let mut results = Vec::new();

    if !dir.exists() {
        return Ok(results);
    }

    let entries = fs::read_dir(dir).map_err(|e| format!("디렉토리 읽기 실패: {}", e))?;

    for entry in entries.filter_map(|e| e.ok()) {
        let path = entry.path();

        if path.is_file() {
            if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                if matches!(ext, "md" | "txt" | "toml" | "yaml" | "yml") {
                    let file_results = search_in_file(&path, pattern, context)?;
                    results.extend(file_results);
                }
            }
        }
    }

    Ok(results)
}

/// 파일에서 패턴 검색
fn search_in_file(
    path: &Path,
    pattern: &Regex,
    context: usize,
) -> Result<Vec<SearchResult>, String> {
    let content = fs::read_to_string(path).map_err(|e| format!("파일 읽기 실패: {}", e))?;

    let lines: Vec<&str> = content.lines().collect();
    let mut results = Vec::new();

    for (i, line) in lines.iter().enumerate() {
        if pattern.is_match(line) {
            let context_before: Vec<String> = lines[i.saturating_sub(context)..i]
                .iter()
                .map(|s| s.to_string())
                .collect();

            let context_after: Vec<String> = lines
                .get(i + 1..std::cmp::min(i + 1 + context, lines.len()))
                .unwrap_or(&[])
                .iter()
                .map(|s| s.to_string())
                .collect();

            results.push(SearchResult {
                file: path.to_string_lossy().to_string(),
                line: i + 1,
                content: line.to_string(),
                context_before,
                context_after,
            });
        }
    }

    Ok(results)
}

fn highlight_first_pattern(patterns: &[Regex], content: &str) -> String {
    patterns
        .first()
        .map(|pattern| {
            pattern
                .replace_all(content, |caps: &regex::Captures| {
                    format!("{}", &caps[0].yellow().bold())
                })
                .to_string()
        })
        .unwrap_or_else(|| content.to_string())
}

/// 코드에서 요구사항 ID 검색
fn search_code_for_id(dir: &Path, id: &str) -> Result<Vec<SearchResult>, String> {
    let pattern =
        compile_search_regex(&regex::escape(id)).map_err(|e| format!("패턴 오류: {}", e))?;
    search_code_recursive(dir, &pattern)
}

fn search_code_recursive(dir: &Path, pattern: &Regex) -> Result<Vec<SearchResult>, String> {
    let mut results = Vec::new();

    if !dir.is_dir() {
        return Ok(results);
    }

    let entries = fs::read_dir(dir).map_err(|e| format!("디렉토리 읽기 실패: {}", e))?;

    for entry in entries.filter_map(|e| e.ok()) {
        let path = entry.path();

        // 제외 디렉토리
        if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            if name.starts_with('.') || name == "node_modules" || name == "target" || name == "dist"
            {
                continue;
            }
        }

        if path.is_dir() {
            let sub_results = search_code_recursive(&path, pattern)?;
            results.extend(sub_results);
        } else if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            if matches!(
                ext,
                "rs" | "ts" | "tsx" | "js" | "jsx" | "py" | "go" | "java" | "kt" | "swift"
            ) {
                let file_results = search_in_file(&path, pattern, 0)?;
                results.extend(file_results);
            }
        }
    }

    Ok(results)
}

/// 스펙 상태 가져오기
fn get_spec_status(spec_dir: &Path, name: &str) -> String {
    let status_path = spec_dir.join(name).join("status.toml");
    if let Ok(content) = fs::read_to_string(&status_path) {
        for line in content.lines() {
            if line.starts_with("status") {
                if let Some(value) = line.split('=').nth(1) {
                    return value.trim().trim_matches('"').to_string();
                }
            }
        }
    }

    // 기본값: requirements.md가 있으면 draft
    let req_path = spec_dir.join(name).join("requirements.md");
    if req_path.exists() {
        "draft".to_string()
    } else {
        "unknown".to_string()
    }
}

/// 요구사항 수 카운트
/// GIDO Style + Legacy 패턴 모두 지원
fn count_requirements(spec_dir: &Path, name: &str) -> Result<usize, String> {
    let req_path = spec_dir.join(name).join("requirements.md");
    if !req_path.exists() {
        return Ok(0);
    }

    let content = fs::read_to_string(&req_path).map_err(|e| format!("파일 읽기 실패: {}", e))?;

    // GIDO Style: G-FUN-*, G-OPS-*, G-BIZ-*, G-DAT-*
    // Legacy: REQ-*, NFR-*, BIZ-*, DATA-*
    let re = compile_search_regex(REQUIREMENT_COUNT_PATTERN)
        .map_err(|e| format!("요구사항 카운트 패턴 오류: {}", e))?;
    Ok(re.find_iter(&content).count())
}

/// 문자열 자르기
fn truncate(s: &str, max_len: usize) -> String {
    if s.len() > max_len {
        format!("{}...", &s[..max_len])
    } else {
        s.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compile_search_regex_reports_invalid_patterns() {
        let err = compile_search_regex("(").unwrap_err();

        assert!(!err.to_string().is_empty());
    }

    #[test]
    fn count_requirements_counts_gido_and_legacy_ids() {
        let dir = tempfile::tempdir().unwrap();
        let spec_dir = dir.path().join("sample");
        std::fs::create_dir_all(&spec_dir).unwrap();
        std::fs::write(
            spec_dir.join("requirements.md"),
            "**G-FUN-AUTH-001**\n**REQ-002**\nplain text\n",
        )
        .unwrap();

        let count = count_requirements(dir.path(), "sample").unwrap();

        assert_eq!(count, 2);
    }

    #[test]
    fn highlight_first_pattern_handles_empty_patterns() {
        assert_eq!(highlight_first_pattern(&[], "plain text"), "plain text");
    }

    #[test]
    fn resolve_query_specs_rejects_traversal_filters() {
        let dir = tempfile::tempdir().unwrap();

        for spec_name in ["", "../outside", "spec/../../outside", "/tmp/outside"] {
            assert!(resolve_query_specs(dir.path(), Some(spec_name)).is_err());
        }
    }
}
