//! Impact Analysis - 스펙/코드 변경 영향 범위 분석
//!
//! 스펙 또는 코드 변경 시 영향받는 파일/함수/테스트를 분석합니다.

use clap::Subcommand;
use colored::Colorize;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use walkdir::WalkDir;
use regex::Regex;

/// Impact 액션
#[derive(Subcommand, Clone)]
pub enum ImpactAction {
    /// 스펙 변경 영향 분석
    Spec {
        /// 분석할 스펙 이름
        name: String,

        /// 시뮬레이션 모드 (실제 파일 수정 없이 분석만)
        #[arg(long)]
        simulate: bool,

        /// Git 비교 대상 (기본: HEAD, 예: HEAD~1, main, commit-hash)
        #[arg(long, default_value = "HEAD")]
        compare: String,

        /// 현재 상태만 분석 (Git 비교 없이)
        #[arg(long)]
        no_diff: bool,

        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,
    },
    /// 파일 변경 영향 분석
    File {
        /// 분석할 파일 경로
        path: String,

        /// 역방향 분석 (이 파일을 사용하는 곳)
        #[arg(long)]
        reverse: bool,

        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,
    },
    /// 함수/심볼 변경 영향 분석
    Symbol {
        /// 분석할 심볼 이름 (함수, 클래스, 변수 등)
        name: String,

        /// 검색 경로 (기본: src/)
        #[arg(short, long, default_value = "src")]
        path: String,

        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,
    },
    /// 의존성 그래프 생성
    Graph {
        /// 분석 경로 (기본: src/)
        #[arg(default_value = "src")]
        path: String,

        /// 출력 형식 (mermaid, dot)
        #[arg(long, default_value = "mermaid")]
        format: String,

        /// 출력 파일
        #[arg(short, long)]
        output: Option<String>,
    },
}

/// Impact 분석 결과
#[derive(Debug, Clone, Default)]
pub struct ImpactAnalysis {
    /// 분석 대상
    pub target: String,
    /// 직접 영향받는 파일
    pub direct_files: Vec<String>,
    /// 간접 영향받는 파일 (2차 의존성)
    pub indirect_files: Vec<String>,
    /// 영향받는 함수
    pub affected_functions: Vec<String>,
    /// 영향받는 테스트
    pub affected_tests: Vec<String>,
    /// 위험도 점수 (0-100)
    pub risk_score: u32,
    /// 권장 조치
    pub recommendations: Vec<String>,
}

/// 파일 의존성 정보
#[derive(Debug, Clone, Default)]
pub struct FileDependency {
    pub path: String,
    pub imports: Vec<String>,       // 이 파일이 import하는 것
    pub imported_by: Vec<String>,   // 이 파일을 import하는 것
    pub functions: Vec<String>,     // 정의된 함수
    pub calls: Vec<String>,         // 호출하는 함수
}

/// 의존성 그래프
#[derive(Debug, Clone, Default)]
pub struct DependencyGraph {
    pub files: HashMap<String, FileDependency>,
    pub edges: Vec<(String, String)>,  // (from, to)
}

/// 스펙 변경 내역
#[derive(Debug, Clone, Default)]
pub struct SpecChange {
    /// 추가된 요구사항
    pub added: Vec<String>,
    /// 수정된 요구사항 (old, new)
    pub modified: Vec<(String, String)>,
    /// 삭제된 요구사항
    pub removed: Vec<String>,
    /// 변경에서 추출된 키워드
    pub change_keywords: Vec<String>,
}

/// Impact 명령어 핸들러
pub fn handle_impact(action: ImpactAction) -> Result<(), String> {
    match action {
        ImpactAction::Spec { name, simulate, compare, no_diff, verbose } => {
            handle_spec_impact(&name, simulate, &compare, no_diff, verbose)
        }
        ImpactAction::File { path, reverse, verbose } => {
            handle_file_impact(&path, reverse, verbose)
        }
        ImpactAction::Symbol { name, path, verbose } => {
            handle_symbol_impact(&name, &path, verbose)
        }
        ImpactAction::Graph { path, format, output } => {
            handle_dependency_graph(&path, &format, output.as_deref())
        }
    }
}

// ============================================================================
// 스펙 변경 영향 분석
// ============================================================================

fn handle_spec_impact(
    spec_name: &str,
    simulate: bool,
    compare: &str,
    no_diff: bool,
    verbose: bool,
) -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       📊 Spec Impact Analysis".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    // 스펙 경로 확인
    let spec_dir = PathBuf::from(".specs").join(spec_name);
    if !spec_dir.exists() {
        return Err(format!("스펙이 존재하지 않습니다: {}", spec_name));
    }

    println!("\n  {} 스펙: {}", "📜".cyan(), spec_name);
    if simulate {
        println!("  {} 시뮬레이션 모드 (변경 없음)", "🔍".yellow());
    }

    // requirements.md 읽기
    let req_path = spec_dir.join("requirements.md");
    if !req_path.exists() {
        return Err("requirements.md가 없습니다.".to_string());
    }

    let current_content = fs::read_to_string(&req_path)
        .map_err(|e| format!("파일 읽기 실패: {}", e))?;

    // Git 비교 모드인 경우
    let spec_change = if no_diff {
        println!("  {} Git 비교 없이 현재 상태만 분석", "📄".yellow());
        None
    } else {
        println!("  {} Git 비교 대상: {}", "🔀".cyan(), compare);
        match get_spec_changes(&req_path, compare) {
            Ok(changes) => {
                if changes.added.is_empty() && changes.modified.is_empty() && changes.removed.is_empty() {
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

/// Git에서 스펙 변경 내역 가져오기
fn get_spec_changes(req_path: &Path, compare: &str) -> Result<SpecChange, String> {
    let path_str = req_path.display().to_string();

    // Git에서 이전 버전 가져오기
    let old_content = get_git_file_content(&path_str, compare)?;

    // 현재 버전 읽기
    let new_content = fs::read_to_string(req_path)
        .map_err(|e| format!("파일 읽기 실패: {}", e))?;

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

    String::from_utf8(output.stdout)
        .map_err(|e| format!("UTF-8 변환 실패: {}", e))
}

/// 요구사항 비교
fn compare_requirements(old_content: &str, new_content: &str) -> Result<SpecChange, String> {
    let mut change = SpecChange::default();

    // EARS 형식 요구사항 추출 (번호.번호 패턴)
    // Look-ahead 미지원으로 단순화된 패턴 사용 (줄 단위 매칭)
    let req_re = Regex::new(r"(?m)^(\d+\.\d+)\s+(.+)$").unwrap();

    // 이전 버전 요구사항 맵
    let mut old_reqs: HashMap<String, String> = HashMap::new();
    for cap in req_re.captures_iter(old_content) {
        let id = cap.get(1).map(|m| m.as_str().to_string()).unwrap_or_default();
        let text = cap.get(2).map(|m| m.as_str().to_string()).unwrap_or_default();
        old_reqs.insert(id, text);
    }

    // 현재 버전 요구사항 맵
    let mut new_reqs: HashMap<String, String> = HashMap::new();
    for cap in req_re.captures_iter(new_content) {
        let id = cap.get(1).map(|m| m.as_str().to_string()).unwrap_or_default();
        let text = cap.get(2).map(|m| m.as_str().to_string()).unwrap_or_default();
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
        println!("\n    {} 추가된 요구사항: {} 개", "+".green().bold(), changes.added.len());
        if verbose {
            for req in &changes.added {
                println!("      {}", req.lines().next().unwrap_or(req));
            }
        }
    }

    if !changes.modified.is_empty() {
        println!("\n    {} 수정된 요구사항: {} 개", "~".yellow().bold(), changes.modified.len());
        if verbose {
            for (old, new) in &changes.modified {
                println!("      {} → {}",
                    old.lines().next().unwrap_or(old),
                    new.lines().next().unwrap_or(new)
                );
            }
        }
    }

    if !changes.removed.is_empty() {
        println!("\n    {} 삭제된 요구사항: {} 개", "-".red().bold(), changes.removed.len());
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
    println!("    영향받는 함수: {} 개", analysis.affected_functions.len());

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
fn extract_spec_keywords(content: &str) -> Vec<String> {
    let mut keywords = HashSet::new();

    // EARS 형식에서 동작 추출: THE SYSTEM SHALL/MUST/SHOULD [action]
    let action_re = Regex::new(r"(?i)(shall|must|should|may)\s+(\w+)").unwrap();
    for cap in action_re.captures_iter(content) {
        if let Some(action) = cap.get(2) {
            let word = action.as_str().to_lowercase();
            if word.len() >= 3 && !is_common_word(&word) {
                keywords.insert(word);
            }
        }
    }

    // 백틱 안의 코드 용어 추출
    let code_re = Regex::new(r"`([a-zA-Z_][a-zA-Z0-9_]*)`").unwrap();
    for cap in code_re.captures_iter(content) {
        if let Some(code) = cap.get(1) {
            keywords.insert(code.as_str().to_string());
        }
    }

    // CamelCase/snake_case 용어 추출
    let term_re = Regex::new(r"\b([A-Z][a-z]+[A-Z][a-zA-Z]*|[a-z]+_[a-z_]+)\b").unwrap();
    for cap in term_re.captures_iter(content) {
        if let Some(term) = cap.get(1) {
            keywords.insert(term.as_str().to_string());
        }
    }

    keywords.into_iter().collect()
}

/// 일반 단어 필터
fn is_common_word(word: &str) -> bool {
    const COMMON: &[&str] = &[
        "the", "be", "to", "of", "and", "a", "in", "that", "have", "it",
        "for", "not", "on", "with", "he", "as", "you", "do", "at", "this",
        "but", "his", "by", "from", "they", "we", "say", "her", "she", "or",
        "an", "will", "my", "one", "all", "would", "there", "their", "what",
        "return", "when", "then", "if", "else", "while", "for", "each",
        "true", "false", "null", "none", "some", "any", "every",
    ];
    COMMON.contains(&word)
}

/// 키워드로 소스 파일 스캔
fn scan_for_keywords(
    scan_path: &str,
    keywords: &[String],
    analysis: &mut ImpactAnalysis,
    verbose: bool,
) -> Result<(), String> {
    let path = Path::new(scan_path);
    if !path.exists() {
        return Ok(());
    }

    let extensions = ["rs", "ts", "tsx", "js", "jsx", "py", "go", "java"];

    for entry in WalkDir::new(path)
        .into_iter()
        .filter_entry(|e| !is_excluded_dir(e.path()))
        .filter_map(|e| e.ok())
    {
        let file_path = entry.path();
        if !file_path.is_file() {
            continue;
        }

        let ext = file_path.extension()
            .and_then(|e| e.to_str())
            .unwrap_or("");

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
                    println!("    {} {} ({} 매칭)", "✓".green(), file_path.display(), matches);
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
        r"fn\s+(\w+)\s*[<(]",           // Rust
        r"function\s+(\w+)\s*\(",        // JavaScript
        r"def\s+(\w+)\s*\(",             // Python
        r"func\s+(\w+)\s*\(",            // Go
    ];

    for pattern in func_patterns {
        if let Ok(re) = Regex::new(pattern) {
            for cap in re.captures_iter(content) {
                if let Some(func_name) = cap.get(1) {
                    let name = func_name.as_str();
                    let name_lower = name.to_lowercase();

                    // 키워드와 매칭되는 함수
                    for keyword in keywords {
                        if name_lower.contains(&keyword.to_lowercase()) {
                            if !analysis.affected_functions.contains(&name.to_string()) {
                                analysis.affected_functions.push(name.to_string());
                            }
                        }
                    }
                }
            }
        }
    }
}

// ============================================================================
// 파일 변경 영향 분석
// ============================================================================

fn handle_file_impact(file_path: &str, reverse: bool, verbose: bool) -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       📁 File Impact Analysis".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    let path = Path::new(file_path);
    if !path.exists() {
        return Err(format!("파일이 존재하지 않습니다: {}", file_path));
    }

    println!("\n  {} 파일: {}", "📄".cyan(), file_path);
    println!("  {} 모드: {}", "🔍".cyan(), if reverse { "역방향 (사용처)" } else { "순방향 (의존성)" });

    // 의존성 그래프 구축
    let graph = build_dependency_graph("src", verbose)?;

    let file_key = normalize_path(file_path);

    if reverse {
        // 이 파일을 사용하는 곳
        println!("\n  {} 이 파일을 import하는 파일:", "📥".yellow());

        if let Some(dep) = graph.files.get(&file_key) {
            if dep.imported_by.is_empty() {
                println!("    (없음)");
            } else {
                for f in &dep.imported_by {
                    println!("    {} {}", "←".green(), f);
                }
            }
        } else {
            println!("    (의존성 정보 없음)");
        }
    } else {
        // 이 파일이 의존하는 것
        println!("\n  {} 이 파일이 import하는 것:", "📤".yellow());

        if let Some(dep) = graph.files.get(&file_key) {
            if dep.imports.is_empty() {
                println!("    (없음)");
            } else {
                for f in &dep.imports {
                    println!("    {} {}", "→".green(), f);
                }
            }
        } else {
            // 직접 파일 분석
            if let Ok(content) = fs::read_to_string(path) {
                let imports = extract_imports(&content, file_path);
                if imports.is_empty() {
                    println!("    (없음)");
                } else {
                    for imp in &imports {
                        println!("    {} {}", "→".green(), imp);
                    }
                }
            }
        }
    }

    // 위험도 계산
    let risk = calculate_file_risk(&graph, &file_key);
    println!("\n  {} 변경 위험도: {}%", "⚠".yellow(), risk);

    if risk >= 70 {
        println!("    {} 높은 위험도 - 신중한 테스트 필요", "🔴".red());
    } else if risk >= 40 {
        println!("    {} 중간 위험도 - 관련 테스트 실행 권장", "🟡".yellow());
    } else {
        println!("    {} 낮은 위험도", "🟢".green());
    }

    Ok(())
}

// ============================================================================
// 심볼 변경 영향 분석
// ============================================================================

fn handle_symbol_impact(symbol_name: &str, scan_path: &str, verbose: bool) -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       🔣 Symbol Impact Analysis".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    println!("\n  {} 심볼: {}", "🔍".cyan(), symbol_name);
    println!("  {} 검색 경로: {}", "📁".cyan(), scan_path);

    let mut definitions: Vec<(String, usize)> = Vec::new();  // (파일, 라인)
    let mut usages: Vec<(String, usize)> = Vec::new();

    let extensions = ["rs", "ts", "tsx", "js", "jsx", "py", "go", "java"];

    // 정의 패턴
    let def_patterns = [
        format!(r"(?:fn|function|def|func)\s+{}\s*[<(]", regex::escape(symbol_name)),
        format!(r"(?:struct|class|interface|type)\s+{}\s*[<{{]", regex::escape(symbol_name)),
        format!(r"(?:const|let|var)\s+{}\s*[=:]", regex::escape(symbol_name)),
    ];

    // 사용 패턴
    let usage_pattern = format!(r"\b{}\b", regex::escape(symbol_name));
    let usage_re = Regex::new(&usage_pattern).unwrap();

    for entry in WalkDir::new(scan_path)
        .into_iter()
        .filter_entry(|e| !is_excluded_dir(e.path()))
        .filter_map(|e| e.ok())
    {
        let file_path = entry.path();
        if !file_path.is_file() {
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
                    let is_def = def_patterns.iter().any(|p| {
                        Regex::new(p).map(|re| re.is_match(line)).unwrap_or(false)
                    });
                    if !is_def {
                        usages.push((path_str.clone(), line_num + 1));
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

// ============================================================================
// 의존성 그래프 생성
// ============================================================================

fn handle_dependency_graph(
    scan_path: &str,
    format: &str,
    output: Option<&str>,
) -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       🕸️ Dependency Graph".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    println!("\n  {} 경로: {}", "📁".cyan(), scan_path);
    println!("  {} 형식: {}", "📊".cyan(), format);

    // 그래프 구축
    println!("\n  {}", "의존성 분석 중...".yellow());
    let graph = build_dependency_graph(scan_path, false)?;

    println!("    파일: {} 개", graph.files.len());
    println!("    의존성: {} 개", graph.edges.len());

    // 그래프 생성
    let graph_content = match format {
        "dot" => generate_dot_graph(&graph),
        _ => generate_mermaid_graph(&graph),
    };

    // 출력
    if let Some(output_path) = output {
        fs::write(output_path, &graph_content)
            .map_err(|e| format!("파일 저장 실패: {}", e))?;
        println!("\n  {} {}", "✅".green(), output_path);
    } else {
        println!("\n{}", "─".repeat(50));
        println!("{}", graph_content);
    }

    Ok(())
}

/// 의존성 그래프 구축
fn build_dependency_graph(scan_path: &str, verbose: bool) -> Result<DependencyGraph, String> {
    let mut graph = DependencyGraph::default();
    let extensions = ["rs", "ts", "tsx", "js", "jsx", "py", "go"];

    // 1단계: 모든 파일 스캔
    for entry in WalkDir::new(scan_path)
        .into_iter()
        .filter_entry(|e| !is_excluded_dir(e.path()))
        .filter_map(|e| e.ok())
    {
        let file_path = entry.path();
        if !file_path.is_file() {
            continue;
        }

        let ext = file_path.extension().and_then(|e| e.to_str()).unwrap_or("");
        if !extensions.contains(&ext) {
            continue;
        }

        if let Ok(content) = fs::read_to_string(file_path) {
            let path_str = normalize_path(&file_path.display().to_string());
            let imports = extract_imports(&content, &path_str);

            graph.files.insert(path_str.clone(), FileDependency {
                path: path_str.clone(),
                imports: imports.clone(),
                imported_by: Vec::new(),
                functions: extract_function_names(&content),
                calls: Vec::new(),
            });

            // 엣지 추가
            for imp in &imports {
                graph.edges.push((path_str.clone(), imp.clone()));
            }

            if verbose {
                println!("    {} {} ({} imports)", "✓".green(), path_str, imports.len());
            }
        }
    }

    // 2단계: 역방향 참조 구축
    for (from, to) in &graph.edges {
        if let Some(dep) = graph.files.get_mut(to) {
            dep.imported_by.push(from.clone());
        }
    }

    Ok(graph)
}

/// Import 문 추출
fn extract_imports(content: &str, file_path: &str) -> Vec<String> {
    let mut imports = Vec::new();

    // Rust: use crate::..., use super::..., mod ...
    let rust_re = Regex::new(r#"(?:use|mod)\s+((?:crate|super|self)?(?:::\w+)+)"#).unwrap();

    // JavaScript/TypeScript: import ... from '...'
    let js_re = Regex::new(r#"(?:import|from)\s+['"]([^'"]+)['"]"#).unwrap();

    // Python: from ... import ..., import ...
    let py_re = Regex::new(r#"(?:from|import)\s+([\w.]+)"#).unwrap();

    // Go: import "..."
    let go_re = Regex::new(r#"import\s+(?:\w+\s+)?["']([^"']+)["']"#).unwrap();

    let ext = Path::new(file_path).extension().and_then(|e| e.to_str()).unwrap_or("");

    let patterns: Vec<&Regex> = match ext {
        "rs" => vec![&rust_re],
        "ts" | "tsx" | "js" | "jsx" => vec![&js_re],
        "py" => vec![&py_re],
        "go" => vec![&go_re],
        _ => vec![&rust_re, &js_re, &py_re, &go_re],
    };

    for pattern in patterns {
        for cap in pattern.captures_iter(content) {
            if let Some(imp) = cap.get(1) {
                imports.push(imp.as_str().to_string());
            }
        }
    }

    imports
}

/// 함수 이름 추출
fn extract_function_names(content: &str) -> Vec<String> {
    let mut functions = Vec::new();

    let patterns = [
        r"fn\s+(\w+)\s*[<(]",
        r"function\s+(\w+)\s*\(",
        r"def\s+(\w+)\s*\(",
        r"func\s+(\w+)\s*\(",
    ];

    for pattern in patterns {
        if let Ok(re) = Regex::new(pattern) {
            for cap in re.captures_iter(content) {
                if let Some(func) = cap.get(1) {
                    functions.push(func.as_str().to_string());
                }
            }
        }
    }

    functions
}

/// Mermaid 그래프 생성
fn generate_mermaid_graph(graph: &DependencyGraph) -> String {
    let mut mmd = String::from("---\ntitle: Dependency Graph\n---\n");
    mmd.push_str("flowchart LR\n\n");

    // 노드 생성 (짧은 이름 사용)
    let mut node_ids: HashMap<String, String> = HashMap::new();
    for (i, path) in graph.files.keys().enumerate() {
        let short_name = Path::new(path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(path);
        let node_id = format!("N{}", i);
        mmd.push_str(&format!("    {}[\"{}\"]\n", node_id, short_name));
        node_ids.insert(path.clone(), node_id);
    }

    mmd.push_str("\n");

    // 엣지 생성
    for (from, to) in &graph.edges {
        if let (Some(from_id), Some(to_id)) = (node_ids.get(from), node_ids.get(to)) {
            mmd.push_str(&format!("    {} --> {}\n", from_id, to_id));
        }
    }

    mmd
}

/// DOT 그래프 생성
fn generate_dot_graph(graph: &DependencyGraph) -> String {
    let mut dot = String::from("digraph Dependencies {\n");
    dot.push_str("    rankdir=LR;\n");
    dot.push_str("    node [shape=box, fontname=\"Courier\", fontsize=10];\n\n");

    // 노드
    for path in graph.files.keys() {
        let short_name = Path::new(path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(path);
        let safe_id = path.replace("/", "_").replace(".", "_").replace("-", "_");
        dot.push_str(&format!("    {} [label=\"{}\"];\n", safe_id, short_name));
    }

    dot.push_str("\n");

    // 엣지
    for (from, to) in &graph.edges {
        let from_id = from.replace("/", "_").replace(".", "_").replace("-", "_");
        let to_id = to.replace("/", "_").replace(".", "_").replace("-", "_");
        dot.push_str(&format!("    {} -> {};\n", from_id, to_id));
    }

    dot.push_str("}\n");
    dot
}

// ============================================================================
// 유틸리티
// ============================================================================

/// 제외 디렉토리 확인
fn is_excluded_dir(path: &Path) -> bool {
    let excluded = [
        "node_modules", ".git", "target", "dist", "build",
        "__pycache__", ".pytest_cache", "vendor", ".cargo",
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
fn normalize_path(path: &str) -> String {
    path.replace("\\", "/")
}

/// 영향 분석 결과 출력
fn print_impact_analysis(analysis: &ImpactAnalysis) {
    println!("\n  {} 직접 영향받는 파일: {} 개", "🔴".red(), analysis.direct_files.len());
    for f in analysis.direct_files.iter().take(10) {
        println!("    {}", f);
    }
    if analysis.direct_files.len() > 10 {
        println!("    ... {} 개 더", analysis.direct_files.len() - 10);
    }

    println!("\n  {} 간접 영향받는 파일: {} 개", "🟡".yellow(), analysis.indirect_files.len());
    for f in analysis.indirect_files.iter().take(10) {
        println!("    {}", f);
    }
    if analysis.indirect_files.len() > 10 {
        println!("    ... {} 개 더", analysis.indirect_files.len() - 10);
    }

    println!("\n  {} 영향받는 함수: {} 개", "🔧".cyan(), analysis.affected_functions.len());
    for f in analysis.affected_functions.iter().take(10) {
        println!("    {}", f);
    }

    if !analysis.affected_tests.is_empty() {
        println!("\n  {} 영향받는 테스트: {} 개", "🧪".green(), analysis.affected_tests.len());
        for t in analysis.affected_tests.iter().take(5) {
            println!("    {}", t);
        }
    }
}

/// 권장 조치 생성
fn generate_recommendations(analysis: &mut ImpactAnalysis) {
    let total_files = analysis.direct_files.len() + analysis.indirect_files.len();

    // 위험도 계산
    analysis.risk_score = ((analysis.direct_files.len() * 10 + analysis.indirect_files.len() * 3)
        .min(100)) as u32;

    // 권장 조치
    if analysis.direct_files.len() > 5 {
        analysis.recommendations.push(
            "많은 파일이 직접 영향받습니다. 단계적 변경을 권장합니다.".to_string()
        );
    }

    if !analysis.affected_tests.is_empty() {
        analysis.recommendations.push(
            format!("{} 개 테스트 파일을 실행하세요.", analysis.affected_tests.len())
        );
    } else if total_files > 0 {
        analysis.recommendations.push(
            "관련 테스트가 없습니다. 테스트 추가를 권장합니다.".to_string()
        );
    }

    if analysis.affected_functions.len() > 10 {
        analysis.recommendations.push(
            "많은 함수가 영향받습니다. API 호환성을 확인하세요.".to_string()
        );
    }

    if analysis.risk_score >= 70 {
        analysis.recommendations.push(
            "높은 위험도: PR 리뷰 및 스테이징 테스트를 권장합니다.".to_string()
        );
    }
}

/// 파일 위험도 계산
fn calculate_file_risk(graph: &DependencyGraph, file_key: &str) -> u32 {
    let mut risk = 0u32;

    if let Some(dep) = graph.files.get(file_key) {
        // import하는 파일이 많을수록 위험
        risk += (dep.imported_by.len() * 15).min(60) as u32;

        // 함수가 많을수록 위험
        risk += (dep.functions.len() * 2).min(20) as u32;
    }

    risk.min(100)
}

/// 심볼 영향도 계산
fn calculate_symbol_impact(definitions: &[(String, usize)], usages: &[(String, usize)]) -> u32 {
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
    fn test_extract_spec_keywords() {
        let content = r#"
## Requirements
1. THE SYSTEM SHALL authenticate users
2. THE SYSTEM MUST `validate_token`
3. When UserLogin occurs
"#;
        let keywords = extract_spec_keywords(content);
        assert!(keywords.contains(&"authenticate".to_string()));
        assert!(keywords.contains(&"validate_token".to_string()));
    }

    #[test]
    fn test_is_common_word() {
        assert!(is_common_word("the"));
        assert!(is_common_word("return"));
        assert!(!is_common_word("authenticate"));
    }

    #[test]
    fn test_extract_imports() {
        let rust_code = r#"
use crate::utils::helper;
use super::parent;
mod child;
"#;
        let imports = extract_imports(rust_code, "test.rs");
        assert!(imports.len() >= 2);
    }

    #[test]
    fn test_normalize_path() {
        assert_eq!(normalize_path("src\\utils\\mod.rs"), "src/utils/mod.rs");
    }
}
