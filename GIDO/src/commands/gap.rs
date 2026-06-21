//! Gap Detector - 설계-구현 갭 분석
//!
//! requirements.md와 실제 구현 코드 간의 차이를 분석하고
//! 매치율을 계산하여 보고서를 생성합니다.

use crate::commands::spec::helpers::safe_spec_dir_path;
use crate::requirement_ids::extract_first_requirement_id;
use chrono::Local;
use clap::Subcommand;
use colored::Colorize;
use gido::lacuna::analyzer::LacunaAnalyzer;
use gido::lacuna::types::LacunaAnalysis;
use gido::mapping::fuzzy::progressive_match;
use regex::Regex;
use serde::Serialize;
use std::cmp::Ordering;
use std::collections::HashSet;
use std::fs;
use std::path::Path;

/// Gap 분석 액션
#[derive(Subcommand, Clone)]
pub enum GapAction {
    /// 특정 스펙의 갭 분석
    Analyze {
        /// 스펙 이름 (없으면 전체 분석)
        name: Option<String>,
        /// 분석 결과 파일 저장 경로
        #[arg(short, long)]
        output: Option<String>,
        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,
        /// 사다리 없이 평면 리스트 출력 (레거시 호환)
        #[arg(long)]
        flat: bool,
        /// JSON 형식 출력 (CI/CD용)
        #[arg(long)]
        json: bool,
    },
    /// 전체 스펙 갭 분석
    All {
        /// 분석 결과 파일 저장 경로
        #[arg(short, long)]
        output: Option<String>,
    },
    /// 갭 분석 요약 (대시보드)
    Summary,
}

/// Gap 분석 결과
#[derive(Debug, Serialize)]
pub struct GapAnalysisResult {
    pub spec_name: String,
    pub total_requirements: usize,
    pub matched_requirements: usize,
    pub missing_requirements: Vec<RequirementGap>,
    pub extra_implementations: Vec<String>,
    pub match_rate: f64,
    pub design_match: f64,
    pub architecture_compliance: f64,
    pub convention_compliance: f64,
    pub lacuna: Option<LacunaAnalysis>,
}

fn compare_rates_nan_last(a: f64, b: f64) -> Ordering {
    match (a.is_nan(), b.is_nan()) {
        (true, true) => Ordering::Equal,
        (true, false) => Ordering::Greater,
        (false, true) => Ordering::Less,
        (false, false) => a.total_cmp(&b),
    }
}

fn lowest_match_rate_result(results: &[GapAnalysisResult]) -> Option<&GapAnalysisResult> {
    results
        .iter()
        .min_by(|a, b| compare_rates_nan_last(a.match_rate, b.match_rate))
}

/// 요구사항 갭
#[derive(Debug, Clone, Serialize)]
pub struct RequirementGap {
    pub id: String,
    pub title: String,
    pub priority: String,
    pub description: String,
    pub status: GapStatus,
}

/// 갭 상태
#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum GapStatus {
    /// 설계에 있으나 구현 없음
    Missing,
    /// 구현에 있으나 설계 없음
    Extra,
    /// 설계와 구현이 다름
    Changed,
    /// 일치
    Matched,
}

impl GapStatus {
    pub fn icon(&self) -> &'static str {
        match self {
            GapStatus::Missing => "🔴",
            GapStatus::Extra => "🟡",
            GapStatus::Changed => "🔵",
            GapStatus::Matched => "✅",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            GapStatus::Missing => "Missing",
            GapStatus::Extra => "Extra",
            GapStatus::Changed => "Changed",
            GapStatus::Matched => "Matched",
        }
    }
}

/// Gap 명령어 핸들러
pub fn handle_gap(action: GapAction) -> Result<(), String> {
    let json_output = matches!(
        &action,
        GapAction::Analyze {
            json: true,
            name: Some(_),
            ..
        }
    );
    if !json_output {
        eprintln!(
            "\n{}",
            "💡 TIP: For AI-powered gap analysis, use Skill instead:".yellow()
        );
        eprintln!("     {}\n", "/gido:analyze:gap".cyan());
    }

    match action {
        GapAction::Analyze {
            name,
            output,
            verbose,
            flat,
            json,
        } => {
            if let Some(spec_name) = name {
                handle_analyze_single(&spec_name, output, verbose, flat, json)
            } else {
                handle_analyze_all(output, verbose)
            }
        }
        GapAction::All { output } => handle_analyze_all(output, true),
        GapAction::Summary => handle_summary(),
    }
}

// ============================================================================
// 단일 스펙 분석
// ============================================================================

fn handle_analyze_single(
    spec_name: &str,
    output: Option<String>,
    verbose: bool,
    flat: bool,
    json: bool,
) -> Result<(), String> {
    let spec_dir = gap_spec_dir(spec_name)?;
    if !spec_dir.exists() {
        return Err(format!("스펙이 존재하지 않습니다: {}", spec_name));
    }

    let result = analyze_spec(&spec_dir)?;

    // JSON output mode (CI/CD)
    if json {
        let json_str = serde_json::to_string_pretty(&result)
            .map_err(|e| format!("JSON 직렬화 실패: {}", e))?;
        println!("{}", json_str);
        return Ok(());
    }

    // Header (not in flat mode for cleaner output)
    if !flat {
        println!(
            "\n{}",
            "═══════════════════════════════════════════════".cyan()
        );
        println!(
            "{}",
            format!("       🔍 Gap 분석: {}", spec_name).cyan().bold()
        );
        println!(
            "{}",
            "═══════════════════════════════════════════════".cyan()
        );
    }

    if flat {
        print_analysis_result_flat(&result, verbose);
    } else {
        print_analysis_result(&result, verbose);
    }

    // 결과 저장
    if let Some(output_path) = output {
        save_analysis_report(&result, &output_path)?;
        println!("\n  {} 분석 결과 저장: {}", "📄".cyan(), output_path);
    }

    // 후속 조치 안내 (not in flat mode)
    if !flat {
        print_recommendations(&result);
    }

    Ok(())
}

fn gap_spec_dir(spec_name: &str) -> Result<std::path::PathBuf, String> {
    safe_spec_dir_path(&crate::gido_paths::specs_dir(), spec_name)
        .map_err(|_| format!("유효하지 않은 스펙 이름입니다: {}", spec_name))
}

// ============================================================================
// 전체 스펙 분석
// ============================================================================

fn handle_analyze_all(output: Option<String>, verbose: bool) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       🔍 전체 스펙 Gap 분석".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let specs_dir = crate::gido_paths::specs_dir();
    if !specs_dir.exists() {
        return Err("스펙 디렉토리가 없습니다. 먼저 gido spec new를 실행하세요.".to_string());
    }

    let specs: Vec<_> = fs::read_dir(&specs_dir)
        .map_err(|e| e.to_string())?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .collect();

    if specs.is_empty() {
        return Err("분석할 스펙이 없습니다.".to_string());
    }

    let mut total_rate = 0.0;
    let mut results = Vec::new();

    for entry in &specs {
        let spec_dir = entry.path();
        let spec_name = spec_dir
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown");

        match analyze_spec(&spec_dir) {
            Ok(result) => {
                total_rate += result.match_rate;
                if verbose {
                    println!("\n  {} {}", "📜".cyan(), spec_name.bold());
                    println!("    매치율: {}%", colorize_rate(result.match_rate));
                    println!(
                        "    요구사항: {}/{}",
                        result.matched_requirements, result.total_requirements
                    );
                }
                results.push(result);
            }
            Err(e) => {
                println!("  {} {} - 분석 실패: {}", "⚠".yellow(), spec_name, e);
            }
        }
    }

    // 전체 요약
    if !results.is_empty() {
        let avg_rate = total_rate / results.len() as f64;
        println!(
            "\n{}",
            "═══════════════════════════════════════════════".cyan()
        );
        println!("  전체 평균 매치율: {}%", colorize_rate(avg_rate));
        println!("  분석된 스펙: {} 개", results.len());
        println!(
            "{}",
            "═══════════════════════════════════════════════".cyan()
        );

        // 가장 낮은 매치율 스펙 안내
        if let Some(lowest) = lowest_match_rate_result(&results) {
            if lowest.match_rate < 70.0 {
                println!(
                    "\n  {} 가장 낮은 매치율: {} ({}%)",
                    "⚠".yellow(),
                    lowest.spec_name.red(),
                    lowest.match_rate as u32
                );
                println!(
                    "    {} gido analyze gap {} 로 상세 분석 권장",
                    "→".dimmed(),
                    lowest.spec_name
                );
            }
        }
    }

    // 결과 저장
    if let Some(output_path) = output {
        save_all_analysis_report(&results, &output_path)?;
        println!("\n  {} 분석 결과 저장: {}", "📄".cyan(), output_path);
    }

    Ok(())
}

// ============================================================================
// 요약 (대시보드)
// ============================================================================

fn handle_summary() -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       📊 Gap 분석 대시보드".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let specs_dir = crate::gido_paths::specs_dir();
    if !specs_dir.exists() {
        return Err("스펙 디렉토리가 없습니다.".to_string());
    }

    let specs: Vec<_> = fs::read_dir(&specs_dir)
        .map_err(|e| e.to_string())?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .collect();

    if specs.is_empty() {
        println!("\n  {} 등록된 스펙이 없습니다.", "⚠".yellow());
        return Ok(());
    }

    println!(
        "\n  {:<20} {:>10} {:>10} {:>10}",
        "스펙", "매치율", "요구사항", "상태"
    );
    println!("  {}", "─".repeat(55));

    let mut total_reqs = 0;
    let mut total_matched = 0;

    for entry in &specs {
        let spec_dir = entry.path();
        let spec_name = spec_dir
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown");

        match analyze_spec(&spec_dir) {
            Ok(result) => {
                total_reqs += result.total_requirements;
                total_matched += result.matched_requirements;

                let status_icon = if result.match_rate >= 90.0 {
                    "✅"
                } else if result.match_rate >= 70.0 {
                    "⚠️"
                } else {
                    "❌"
                };

                println!(
                    "  {:<20} {:>8}% {:>6}/{:<3} {:>10}",
                    truncate_str(spec_name, 20),
                    result.match_rate as u32,
                    result.matched_requirements,
                    result.total_requirements,
                    status_icon
                );
            }
            Err(_) => {
                println!(
                    "  {:<20} {:>10} {:>10} {:>10}",
                    truncate_str(spec_name, 20),
                    "-",
                    "-",
                    "⚠️"
                );
            }
        }
    }

    println!("  {}", "─".repeat(55));

    // 전체 요약
    let overall_rate = if total_reqs > 0 {
        (total_matched as f64 / total_reqs as f64) * 100.0
    } else {
        0.0
    };

    println!(
        "  {:<20} {:>8}% {:>6}/{:<3}",
        "전체", overall_rate as u32, total_matched, total_reqs
    );

    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );

    // 권장 사항
    if overall_rate < 70.0 {
        println!("\n  {} 전체 매치율이 70% 미만입니다.", "🔴".red());
        println!(
            "    {} gido gap all --output gap-report.md 로 상세 분석 후",
            "→".dimmed()
        );
        println!("    {} 구현을 보완하거나 스펙을 수정하세요.", "→".dimmed());
    } else if overall_rate < 90.0 {
        println!("\n  {} 일부 개선이 필요합니다.", "🟡".yellow());
        println!("    {} 매치율이 낮은 스펙을 확인하세요.", "→".dimmed());
    } else {
        println!("\n  {} 설계-구현이 잘 일치합니다.", "✅".green());
    }

    Ok(())
}

// ============================================================================
// 스펙 분석 핵심 로직
// ============================================================================

pub fn analyze_spec(spec_dir: &Path) -> Result<GapAnalysisResult, String> {
    let spec_name = spec_dir
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("unknown")
        .to_string();

    let req_path = spec_dir.join("requirements.md");
    if !req_path.exists() {
        return Err(format!("requirements.md가 없습니다: {}", spec_name));
    }

    // 1. 요구사항 추출
    let req_content =
        fs::read_to_string(&req_path).map_err(|e| format!("파일 읽기 실패: {}", e))?;
    let requirements = extract_requirements(&req_content);

    // 2. 구현 코드 스캔
    let implementation_keywords = scan_implementation(&spec_name);

    // 3. 매칭 분석
    let mut matched_requirements = 0;
    let mut missing_requirements = Vec::new();

    for req in &requirements {
        let is_matched = check_requirement_match(req, &implementation_keywords);
        if is_matched {
            matched_requirements += 1;
        } else {
            missing_requirements.push(RequirementGap {
                id: req.id.clone(),
                title: req.title.clone(),
                priority: req.priority.clone(),
                description: req.description.clone(),
                status: GapStatus::Missing,
            });
        }
    }

    // 4. 매치율 계산
    let total_requirements = requirements.len();
    let match_rate = if total_requirements > 0 {
        (matched_requirements as f64 / total_requirements as f64) * 100.0
    } else {
        0.0
    };

    // 5. 추가 점수 계산 (간소화)
    let design_match = match_rate;
    let architecture_compliance = calculate_architecture_score(spec_dir);
    let convention_compliance = calculate_convention_score(spec_dir);

    // 6. 디오티마 사다리 분석
    let lacuna_reqs: Vec<(String, String, bool)> = requirements
        .iter()
        .map(|r| {
            let is_matched = check_requirement_match(r, &implementation_keywords);
            (r.id.clone(), r.priority.clone(), is_matched)
        })
        .filter(|(id, _, _)| !id.is_empty())
        .collect();

    let tier = detect_tier(spec_dir);
    let lacuna_analysis = LacunaAnalyzer::analyze(&spec_name, &tier, &lacuna_reqs);

    Ok(GapAnalysisResult {
        spec_name,
        total_requirements,
        matched_requirements,
        missing_requirements,
        extra_implementations: vec![], // 추후 확장
        match_rate,
        design_match,
        architecture_compliance,
        convention_compliance,
        lacuna: Some(lacuna_analysis),
    })
}

/// Detects the tier from a spec's requirements.md metadata
fn detect_tier(spec_dir: &Path) -> String {
    let req_path = spec_dir.join("requirements.md");
    if let Ok(content) = fs::read_to_string(&req_path) {
        // Look for tier in YAML frontmatter or body
        if content.contains("tier: \"mvp\"") || content.contains("tier: mvp") {
            return "mvp".into();
        } else if content.contains("tier: \"core\"") || content.contains("tier: core") {
            return "core".into();
        } else if content.contains("tier: \"product\"") || content.contains("tier: product") {
            return "product".into();
        } else if content.contains("tier: \"rfp\"") || content.contains("tier: rfp") {
            return "rfp".into();
        }
        // Also check emoji markers
        if content.contains('\u{1F7E2}') && !content.contains('\u{1F535}') {
            return "mvp".into();
        } else if content.contains('\u{1F535}') && !content.contains('\u{1F7E1}') {
            return "core".into();
        } else if content.contains('\u{1F7E1}') {
            return "product".into();
        }
    }
    "core".into() // default
}

/// 요구사항 구조체
#[derive(Debug, Clone)]
struct Requirement {
    id: String,
    title: String,
    priority: String,
    description: String,
    keywords: Vec<String>,
}

/// requirements.md에서 요구사항 추출
fn extract_requirements(content: &str) -> Vec<Requirement> {
    let mut requirements = Vec::new();
    let mut seen_ids = HashSet::new();

    let priority_re = Regex::new(r"\b(MUST|SHALL|SHOULD|MAY)\b").ok();
    let ears_re = Regex::new(
        r"(?i)(WHEN|IF|WHERE|WHILE)\s+.+\s+(THE\s+SYSTEM\s+)?(SHALL|MUST|SHOULD|MAY)\s+(.+)",
    )
    .ok();

    let lines: Vec<&str> = content.lines().collect();
    let mut i = 0;

    while i < lines.len() {
        let line = lines[i].trim();

        let is_requirement_line = line.contains("**[")
            || line.starts_with("### ")
            || line.starts_with("|")
            || line.contains(" id:");

        if !is_requirement_line {
            i += 1;
            continue;
        }

        let Some(id) = extract_first_requirement_id(line) else {
            i += 1;
            continue;
        };

        if !seen_ids.insert(id.clone()) {
            i += 1;
            continue;
        }

        let mut title = line
            .replace("###", "")
            .replace("**[", "")
            .replace("]**", "")
            .replace(&id, "")
            .replace("🟢", "")
            .replace("🔵", "")
            .replace("🟡", "")
            .replace("🔴", "")
            .replace("✅", "")
            .trim()
            .trim_start_matches(':')
            .trim()
            .to_string();
        if title.is_empty() {
            title = id.clone();
        }

        let mut description_parts = Vec::new();
        let mut keywords = extract_keywords(&title);
        let mut priority = priority_re
            .as_ref()
            .and_then(|re| re.captures(line))
            .and_then(|caps| caps.get(1).map(|m| m.as_str().to_string()))
            .unwrap_or_else(|| "SHOULD".to_string());

        let mut j = i + 1;
        while j < lines.len() {
            let next_line = lines[j].trim();
            let next_is_req = (next_line.contains("**[")
                || next_line.starts_with("### ")
                || next_line.starts_with("|")
                || next_line.contains("id:"))
                && extract_first_requirement_id(next_line).is_some();

            if next_is_req || next_line.starts_with("## ") {
                break;
            }

            if let Some(ref pre) = priority_re {
                if let Some(pcaps) = pre.captures(next_line) {
                    priority = pcaps
                        .get(1)
                        .map(|m| m.as_str())
                        .unwrap_or("SHOULD")
                        .to_string();
                }
            }

            if let Some(ref ere) = ears_re {
                if let Some(ecaps) = ere.captures(next_line) {
                    let action = ecaps.get(4).map(|m| m.as_str()).unwrap_or("");
                    keywords.extend(extract_keywords(action));
                }
            }

            if !next_line.is_empty() && !next_line.starts_with("---") {
                description_parts.push(next_line.to_string());
                keywords.extend(extract_keywords(next_line));
            }

            j += 1;
        }

        let description = description_parts.join(" ");
        if keywords.is_empty() {
            keywords.extend(extract_keywords(&description));
        }

        requirements.push(Requirement {
            id,
            title,
            priority,
            description,
            keywords,
        });

        i = j;
        continue;
    }

    requirements
}

#[cfg(test)]
pub(crate) fn extract_requirement_ids_for_test(content: &str) -> Vec<String> {
    extract_requirements(content)
        .into_iter()
        .map(|req| req.id)
        .collect()
}

/// 텍스트에서 키워드 추출
fn extract_keywords(text: &str) -> Vec<String> {
    let stopwords: HashSet<&str> = [
        "the", "a", "an", "is", "are", "was", "were", "be", "been", "have", "has", "had", "do",
        "does", "did", "will", "would", "could", "should", "may", "might", "must", "shall", "이",
        "가", "을", "를", "에", "에서", "으로", "와", "과", "하다", "한다", "해야", "되다", "된다",
        "있다", "없다", "system", "the", "when", "if", "then",
    ]
    .iter()
    .cloned()
    .collect();

    text.split(|c: char| !c.is_alphanumeric() && c != '_')
        .filter(|w| w.len() > 2)
        .map(|w| w.to_lowercase())
        .filter(|w| !stopwords.contains(w.as_str()))
        .collect()
}

/// 구현 코드에서 키워드 스캔
fn scan_implementation(spec_name: &str) -> HashSet<String> {
    let mut keywords = HashSet::new();

    // 스캔 대상 디렉토리
    let scan_dirs = [
        "src",
        "lib",
        "app",
        "components",
        "services",
        "api",
        "routes",
    ];

    for dir in &scan_dirs {
        let path = Path::new(dir);
        if path.exists() {
            scan_directory_for_keywords(path, &mut keywords);
        }
    }

    // 스펙 이름 관련 파일도 스캔
    let _spec_related = format!("*{}*", spec_name.replace("-", "_"));
    // (추후 glob 패턴 매칭 추가)

    keywords
}

/// 디렉토리 스캔하여 키워드 수집
fn scan_directory_for_keywords(dir: &Path, keywords: &mut HashSet<String>) {
    let exclude_patterns = [
        "node_modules",
        ".git",
        "target",
        "dist",
        "build",
        "__pycache__",
    ];

    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };

    for entry in entries.filter_map(|e| e.ok()) {
        let path = entry.path();
        let path_str = path.to_string_lossy();

        if exclude_patterns.iter().any(|p| path_str.contains(p)) {
            continue;
        }

        if path.is_dir() {
            scan_directory_for_keywords(&path, keywords);
        } else if path.is_file() {
            if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                // 코드 파일만 스캔
                if [
                    "rs", "ts", "tsx", "js", "jsx", "py", "go", "java", "kt", "swift",
                ]
                .contains(&ext)
                {
                    if let Ok(content) = fs::read_to_string(&path) {
                        // 함수명, 클래스명, 변수명 추출
                        extract_code_identifiers(&content, keywords);
                    }
                }
            }
        }
    }
}

/// 코드에서 식별자 추출
fn extract_code_identifiers(content: &str, keywords: &mut HashSet<String>) {
    // 함수 정의 패턴
    let patterns = [
        r"fn\s+(\w+)",        // Rust
        r"function\s+(\w+)",  // JS
        r"def\s+(\w+)",       // Python
        r"func\s+(\w+)",      // Go
        r"class\s+(\w+)",     // Class
        r"interface\s+(\w+)", // Interface
        r"type\s+(\w+)",      // Type
        r"const\s+(\w+)",     // Const
        r"let\s+(\w+)",       // Let
        r"var\s+(\w+)",       // Var
    ];

    for pattern in &patterns {
        if let Ok(re) = Regex::new(pattern) {
            for caps in re.captures_iter(content) {
                if let Some(m) = caps.get(1) {
                    let name = m.as_str().to_lowercase();
                    if name.len() > 2 {
                        // snake_case를 개별 단어로도 분리
                        for part in name.split('_') {
                            if part.len() > 2 {
                                keywords.insert(part.to_string());
                            }
                        }
                        keywords.insert(name);
                    }
                }
            }
        }
    }
}

/// 요구사항이 구현되었는지 확인 (multi-stage fuzzy matching)
fn check_requirement_match(req: &Requirement, impl_keywords: &HashSet<String>) -> bool {
    if req.keywords.is_empty() {
        return false;
    }

    // MUST/SHALL은 50% 이상, SHOULD/MAY는 30% 이상
    let threshold = match req.priority.as_str() {
        "MUST" | "SHALL" => 0.5,
        _ => 0.3,
    };

    let result = progressive_match(&req.keywords, impl_keywords, threshold);
    result.matched
}

/// 아키텍처 점수 계산 (간소화)
fn calculate_architecture_score(spec_dir: &Path) -> f64 {
    // design.md 존재 여부 및 내용 확인
    let design_path = spec_dir.join("design.md");
    if !design_path.exists() {
        return 50.0; // 설계 문서 없음
    }

    if let Ok(content) = fs::read_to_string(&design_path) {
        let mut score: f64 = 60.0;

        // 아키텍처 섹션 존재
        if content.contains("아키텍처") || content.contains("Architecture") {
            score += 10.0;
        }
        // 데이터 모델 섹션 존재
        if content.contains("데이터") || content.contains("Data Model") {
            score += 10.0;
        }
        // API 섹션 존재
        if content.contains("API") {
            score += 10.0;
        }
        // 다이어그램 존재
        if content.contains("```mermaid") || content.contains("```plantuml") {
            score += 10.0;
        }

        score.min(100.0)
    } else {
        50.0
    }
}

/// 컨벤션 점수 계산 (간소화)
fn calculate_convention_score(spec_dir: &Path) -> f64 {
    // tasks.md 존재 여부 및 TDD 체크리스트 확인
    let tasks_path = spec_dir.join("tasks.md");
    if !tasks_path.exists() {
        return 50.0;
    }

    if let Ok(content) = fs::read_to_string(&tasks_path) {
        let mut score = 60.0;

        // TDD 가이드라인 존재
        if content.contains("TDD") || content.contains("tdd") {
            score += 15.0;
        }
        // 체크리스트 존재
        let total_tasks = content.matches("- [ ]").count() + content.matches("- [x]").count();
        let completed_tasks = content.matches("- [x]").count();
        if total_tasks > 0 {
            score += (completed_tasks as f64 / total_tasks as f64) * 25.0;
        }

        score.min(100.0)
    } else {
        50.0
    }
}

// ============================================================================
// 출력 및 보고서
// ============================================================================

/// Flat output mode — no ladder, plain list (legacy compatible)
fn print_analysis_result_flat(result: &GapAnalysisResult, verbose: bool) {
    println!("\n  🔍 Gap 분석: {}", result.spec_name);
    println!(
        "  매치율: {}% ({}/{})",
        result.match_rate as u32, result.matched_requirements, result.total_requirements
    );

    if !result.missing_requirements.is_empty() {
        println!("\n  누락된 요구사항:");
        for gap in &result.missing_requirements {
            println!(
                "    {} [{}] {} ({})",
                gap.status.icon(),
                gap.id,
                gap.title,
                gap.priority
            );
        }
    }

    // Deficiency flat list (no ladder)
    if let Some(ref lacuna) = result.lacuna {
        if !lacuna.deficiencies.is_empty() && verbose {
            println!("\n  결핍 목록:");
            for def in &lacuna.deficiencies {
                println!(
                    "    [{:?}] {} — {} ({:?})",
                    def.severity, def.id, def.description, def.layer
                );
            }
        }
    }
}

fn print_analysis_result(result: &GapAnalysisResult, verbose: bool) {
    println!("\n  {}", "분석 결과:".yellow());
    println!("    전체 요구사항: {} 건", result.total_requirements);
    println!("    구현된 요구사항: {} 건", result.matched_requirements);
    println!(
        "    누락된 요구사항: {} 건",
        result.missing_requirements.len()
    );

    println!("\n  {}", "점수:".yellow());
    println!(
        "    {} 설계 매치율: {}%",
        score_icon(result.design_match),
        result.design_match as u32
    );
    println!(
        "    {} 아키텍처 준수: {}%",
        score_icon(result.architecture_compliance),
        result.architecture_compliance as u32
    );
    println!(
        "    {} 컨벤션 준수: {}%",
        score_icon(result.convention_compliance),
        result.convention_compliance as u32
    );
    println!(
        "    {} {}: {}%",
        overall_icon(result.match_rate),
        "전체 매치율".bold(),
        colorize_rate(result.match_rate)
    );

    // Lacuna ladder output
    if let Some(ref lacuna) = result.lacuna {
        println!("\n  {}", "디오티마 사다리:".yellow());
        for layer_result in &lacuna.layers {
            let status = if !layer_result.unlocked {
                "\u{2B1C} 잠김".to_string()
            } else if layer_result.is_empty {
                "\u{1F7E2} 100% (빈 레이어)".to_string()
            } else if layer_result.match_rate >= 90.0 {
                format!("\u{1F7E2} {:.0}%", layer_result.match_rate)
            } else if layer_result.match_rate >= 70.0 {
                format!("\u{1F7E1} {:.0}%", layer_result.match_rate)
            } else {
                format!("\u{1F534} {:.0}%", layer_result.match_rate)
            };
            println!(
                "    Layer {}: {:16} {}",
                layer_result.layer.order(),
                layer_result.layer.label_kr(),
                status
            );
        }
    }

    if verbose && !result.missing_requirements.is_empty() {
        println!("\n  {}", "누락된 요구사항:".red());
        for gap in &result.missing_requirements {
            println!(
                "    {} [{}] {} ({})",
                gap.status.icon(),
                gap.id,
                gap.title,
                gap.priority
            );
        }
    }
}

fn print_recommendations(result: &GapAnalysisResult) {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );

    if result.match_rate < 70.0 {
        println!(
            "  {} {}",
            "🔴".red(),
            "매치율 70% 미만 - 자동 반복 개선 권장".red().bold()
        );
        println!("\n  {} 권장 조치:", "📋".cyan());
        println!("    1. 누락된 요구사항 구현");
        println!("    2. 또는 요구사항 문서 수정");
        println!("\n  {} 실행:", "→".dimmed());
        println!(
            "    gido code create {} --iterate   # 자동 반복 개선",
            result.spec_name
        );
    } else if result.match_rate < 90.0 {
        println!(
            "  {} {}",
            "🟡".yellow(),
            "매치율 70-89% - 부분 개선 권장".yellow().bold()
        );
        println!("\n  {} 권장 조치:", "📋".cyan());
        println!("    1. 누락된 요구사항 확인 후 선택적 구현");
        println!("    2. 또는 의도적 차이로 문서화");
    } else {
        println!(
            "  {} {}",
            "✅".green(),
            "매치율 90% 이상 - 설계-구현 일치".green().bold()
        );
        println!("\n  {} 다음 단계:", "📋".cyan());
        println!(
            "    gido spec status {}   # 상세 상태 확인",
            result.spec_name
        );
    }

    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );
}

fn save_analysis_report(result: &GapAnalysisResult, output_path: &str) -> Result<(), String> {
    let date = Local::now().format("%Y-%m-%d %H:%M").to_string();

    let mut report = format!(
        r#"# 설계-구현 Gap 분석 보고서

## 분석 개요
- 분석 대상: {}
- 분석 일시: {}
- 전체 매치율: {}%

## 전체 점수

| 카테고리 | 점수 | 상태 |
|----------|:-----:|:------:|
| 설계 매치율 | {}% | {} |
| 아키텍처 준수 | {}% | {} |
| 컨벤션 준수 | {}% | {} |
| **전체** | **{}%** | {} |

## 요약

- 전체 요구사항: {} 건
- 구현된 요구사항: {} 건
- 누락된 요구사항: {} 건

"#,
        result.spec_name,
        date,
        result.match_rate as u32,
        result.design_match as u32,
        score_emoji(result.design_match),
        result.architecture_compliance as u32,
        score_emoji(result.architecture_compliance),
        result.convention_compliance as u32,
        score_emoji(result.convention_compliance),
        result.match_rate as u32,
        score_emoji(result.match_rate),
        result.total_requirements,
        result.matched_requirements,
        result.missing_requirements.len()
    );

    // 누락된 요구사항
    if !result.missing_requirements.is_empty() {
        report.push_str("## 🔴 누락된 요구사항 (설계 O, 구현 X)\n\n");
        report.push_str("| ID | 제목 | 우선순위 | 설명 |\n");
        report.push_str("|-----|------|----------|------|\n");

        for gap in &result.missing_requirements {
            report.push_str(&format!(
                "| {} | {} | {} | {} |\n",
                gap.id,
                gap.title,
                gap.priority,
                truncate_str(&gap.description, 50)
            ));
        }
        report.push('\n');
    }

    // 권장 조치
    report.push_str("## 권장 조치\n\n");
    if result.match_rate < 70.0 {
        report.push_str("### 즉시 조치 필요\n");
        report.push_str("1. 누락된 요구사항 구현 또는 설계 문서 수정\n");
        report.push_str("2. `gido code create <spec> --iterate` 로 자동 반복 개선 권장\n\n");
    } else if result.match_rate < 90.0 {
        report.push_str("### 개선 권장\n");
        report.push_str("1. 누락된 요구사항 검토 후 선택적 구현\n");
        report.push_str("2. 의도적 차이는 문서에 기록\n\n");
    } else {
        report.push_str("### 양호\n");
        report.push_str("설계-구현이 잘 일치합니다. 유지 관리를 계속하세요.\n\n");
    }

    fs::write(output_path, report).map_err(|e| format!("보고서 저장 실패: {}", e))
}

fn save_all_analysis_report(
    results: &[GapAnalysisResult],
    output_path: &str,
) -> Result<(), String> {
    let date = Local::now().format("%Y-%m-%d %H:%M").to_string();

    let total_reqs: usize = results.iter().map(|r| r.total_requirements).sum();
    let total_matched: usize = results.iter().map(|r| r.matched_requirements).sum();
    let avg_rate = if !results.is_empty() {
        results.iter().map(|r| r.match_rate).sum::<f64>() / results.len() as f64
    } else {
        0.0
    };

    let mut report = format!(
        r#"# 전체 Gap 분석 보고서

## 분석 개요
- 분석 일시: {}
- 분석된 스펙: {} 개
- 전체 평균 매치율: {}%

## 스펙별 요약

| 스펙 | 매치율 | 요구사항 | 상태 |
|------|:------:|:--------:|:----:|
"#,
        date,
        results.len(),
        avg_rate as u32
    );

    for result in results {
        report.push_str(&format!(
            "| {} | {}% | {}/{} | {} |\n",
            result.spec_name,
            result.match_rate as u32,
            result.matched_requirements,
            result.total_requirements,
            score_emoji(result.match_rate)
        ));
    }

    report.push_str(&format!(
        "\n| **전체** | **{}%** | **{}/{}** | {} |\n\n",
        avg_rate as u32,
        total_matched,
        total_reqs,
        score_emoji(avg_rate)
    ));

    // 개선 필요 스펙
    let needs_improvement: Vec<_> = results.iter().filter(|r| r.match_rate < 70.0).collect();

    if !needs_improvement.is_empty() {
        report.push_str("## 🔴 즉시 개선 필요 (매치율 70% 미만)\n\n");
        for result in &needs_improvement {
            report.push_str(&format!(
                "- **{}** ({}%): {} 건 누락\n",
                result.spec_name,
                result.match_rate as u32,
                result.missing_requirements.len()
            ));
        }
        report.push('\n');
    }

    fs::write(output_path, report).map_err(|e| format!("보고서 저장 실패: {}", e))
}

// ============================================================================
// 유틸리티
// ============================================================================

fn colorize_rate(rate: f64) -> colored::ColoredString {
    let rate_str = format!("{}", rate as u32);
    if rate >= 90.0 {
        rate_str.green()
    } else if rate >= 70.0 {
        rate_str.yellow()
    } else {
        rate_str.red()
    }
}

fn score_icon(score: f64) -> &'static str {
    if score >= 90.0 {
        "✅"
    } else if score >= 70.0 {
        "⚠️"
    } else {
        "❌"
    }
}

fn overall_icon(rate: f64) -> &'static str {
    if rate >= 90.0 {
        "🟢"
    } else if rate >= 70.0 {
        "🟡"
    } else {
        "🔴"
    }
}

fn score_emoji(score: f64) -> &'static str {
    if score >= 90.0 {
        "✅"
    } else if score >= 70.0 {
        "⚠️"
    } else {
        "❌"
    }
}

fn truncate_str(s: &str, max_len: usize) -> String {
    if s.len() <= max_len {
        s.to_string()
    } else {
        format!("{}...", &s[..max_len.saturating_sub(3)])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gap_result(spec_name: &str, match_rate: f64) -> GapAnalysisResult {
        GapAnalysisResult {
            spec_name: spec_name.to_string(),
            total_requirements: 1,
            matched_requirements: 0,
            missing_requirements: vec![],
            extra_implementations: vec![],
            match_rate,
            design_match: 0.0,
            architecture_compliance: 0.0,
            convention_compliance: 0.0,
            lacuna: None,
        }
    }

    #[test]
    fn lowest_match_rate_result_ignores_nan_scores() {
        let results = vec![
            gap_result("nan-score", f64::NAN),
            gap_result("low-score", 35.0),
            gap_result("high-score", 95.0),
        ];

        let lowest = lowest_match_rate_result(&results).expect("finite score should be selected");

        assert_eq!(lowest.spec_name, "low-score");
    }

    #[test]
    fn gap_spec_dir_rejects_traversal_names() {
        for spec_name in ["", "../outside", "spec/../../outside", "/tmp/outside"] {
            assert!(gap_spec_dir(spec_name).is_err());
        }
    }
}
