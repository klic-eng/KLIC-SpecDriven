//! # Auto-Fix Command
//!
//! `gido autofix` 명령어 구현
//! Evaluator-Optimizer 패턴 기반 반복 자동 수정
//! GLM API (api.z.ai) 를 사용한 EARS 형식 자동 변환

use chrono::Local;
use clap::{Subcommand, ValueEnum};
use colored::Colorize;
use std::path::{Path, PathBuf};

use crate::commands::gap::analyze_spec;
use crate::commands::spec::helpers::safe_spec_dir_path;
use crate::llm::LlmClient;

/// Evaluator 유형
#[derive(Clone, Debug, PartialEq, ValueEnum)]
pub enum EvaluatorType {
    /// EARS 형식 검증 (WHEN/IF/THE SYSTEM SHALL)
    Ears,
    /// RFC 2119 키워드 검증 (MUST/SHALL/SHOULD/MAY)
    Rfc,
    /// Gap 분석 (설계-구현 일치율)
    Gap,
    /// 모든 평가기
    All,
}

impl std::fmt::Display for EvaluatorType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EvaluatorType::Ears => write!(f, "ears"),
            EvaluatorType::Rfc => write!(f, "rfc"),
            EvaluatorType::Gap => write!(f, "gap"),
            EvaluatorType::All => write!(f, "all"),
        }
    }
}

/// Auto-Fix 액션
#[derive(Subcommand, Clone)]
pub enum AutoFixAction {
    /// 반복 자동 수정 (Evaluator-Optimizer 패턴)
    Fix {
        /// 스펙 이름 (없으면 전체)
        name: Option<String>,

        /// 목표 매치율 (예: --until 90)
        #[arg(long)]
        until: Option<u32>,

        /// 통과 임계값 (--until의 별칭)
        #[arg(long)]
        threshold: Option<u32>,

        /// 최대 반복 횟수 (기본: 5)
        #[arg(long, default_value = "5")]
        max_iterations: u32,

        /// 평가기 선택 (gap, quality, all)
        #[arg(long, value_enum, default_value = "gap")]
        evaluator: EvaluatorType,

        /// 평가기 가중치 (예: --evaluator-weights ears:0.3,rfc:0.3,gap:0.4)
        #[arg(long, value_delimiter = ',', value_name = "EVALUATOR_WEIGHTS")]
        evaluator_weights: Option<Vec<String>>,

        /// 드라이런 (수정 없이 분석만)
        #[arg(long)]
        dry_run: bool,

        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,

        /// 리포트 파일 생성
        #[arg(short, long)]
        output: Option<String>,
    },

    /// Gap 분석 요약
    Status {
        /// 스펙 이름
        name: Option<String>,
    },

    /// 반복 리포트 조회
    Report {
        /// 스펙 이름
        name: String,
    },
}

/// 반복 결과
#[derive(Debug)]
struct IterationResult {
    iteration: u32,
    gap_score: f64,
    quality_score: f64,
    issues_found: usize,
    issues_fixed: usize,
    passed: bool,
}

/// 전체 반복 요약
#[derive(Debug)]
struct IterationSummary {
    spec_name: String,
    initial_rate: f64,
    final_rate: f64,
    target_rate: u32,
    total_iterations: u32,
    success: bool,
    iterations: Vec<IterationResult>,
}

/// Auto-Fix 명령어 핸들러
pub fn handle_autofix(action: AutoFixAction) -> Result<(), String> {
    match action {
        AutoFixAction::Fix {
            name,
            until,
            threshold,
            max_iterations,
            evaluator,
            evaluator_weights,
            dry_run,
            verbose,
            output,
        } => {
            let target = until.or(threshold).unwrap_or(90);
            let weights = parse_evaluator_weights(evaluator_weights)?;
            handle_iterative_fix(
                name,
                target,
                max_iterations,
                evaluator,
                weights,
                dry_run,
                verbose,
                output,
            )
        }
        AutoFixAction::Status { name } => handle_status(name),
        AutoFixAction::Report { name } => handle_report(name),
    }
}

/// 스펙 디렉토리 경로 가져오기
fn get_specs_dir() -> PathBuf {
    crate::gido_paths::specs_dir()
}

/// 기본 가중치와 비교
fn weights_eq_default(weights: &EvaluatorWeights) -> bool {
    let default = EvaluatorWeights::default();
    (weights.ears - default.ears).abs() < 0.01
        && (weights.rfc - default.rfc).abs() < 0.01
        && (weights.gap - default.gap).abs() < 0.01
}

/// 반복 자동 수정 (Evaluator-Optimizer 패턴)
/// Evaluator 가중치
#[derive(Debug, Clone)]
pub struct EvaluatorWeights {
    pub ears: f64,
    pub rfc: f64,
    pub gap: f64,
}

impl Default for EvaluatorWeights {
    fn default() -> Self {
        Self {
            ears: 0.33,
            rfc: 0.33,
            gap: 0.34,
        }
    }
}

/// 가중치 파싱
fn parse_evaluator_weights(weights_opt: Option<Vec<String>>) -> Result<EvaluatorWeights, String> {
    let weights = match weights_opt {
        Some(w) if !w.is_empty() => {
            let mut result = EvaluatorWeights::default();
            for item in w {
                let parts: Vec<&str> = item.split(':').collect();
                if parts.len() != 2 {
                    return Err(format!(
                        "잘못된 가중치 형식: {}. 예상값: 'evaluator:weight'",
                        item
                    ));
                }
                let value: f64 = parts[1]
                    .parse()
                    .map_err(|_| format!("잘못된 가중치 값: {}", parts[1]))?;

                match parts[0].to_lowercase().as_str() {
                    "ears" => result.ears = value,
                    "rfc" => result.rfc = value,
                    "gap" => result.gap = value,
                    _ => return Err(format!("알 수 없는 평가기: {}", parts[0])),
                }
            }
            // Validate sum is approximately 1.0
            let sum = result.ears + result.rfc + result.gap;
            if (sum - 1.0).abs() > 0.1 {
                return Err(format!("가중치 합계는 1.0이어야 합니다. 현재: {}", sum));
            }
            result
        }
        _ => EvaluatorWeights::default(),
    };
    Ok(weights)
}

/// 반복 자동 수정 (Evaluator-Optimizer 패턴)
#[allow(clippy::too_many_arguments)]
fn handle_iterative_fix(
    name: Option<String>,
    target_rate: u32,
    max_iterations: u32,
    evaluator: EvaluatorType,
    weights: EvaluatorWeights,
    dry_run: bool,
    verbose: bool,
    output: Option<String>,
) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!(
        "{}",
        "       🔄 GIDO Auto-Fix (Evaluator-Optimizer)"
            .cyan()
            .bold()
    );
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("  목표 매치율: {}%", target_rate.to_string().green().bold());
    println!("  최대 반복: {} 회", max_iterations);
    println!("  평가기: {}", evaluator.to_string().yellow());
    if dry_run {
        println!("  모드: {} (수정 없음)", "드라이런".yellow().bold());
    }
    println!(
        "{}",
        "───────────────────────────────────────────────".dimmed()
    );

    let specs_dir = get_specs_dir();
    if !specs_dir.exists() {
        return Err("스펙 디렉토리가 없습니다. 먼저 gido spec new를 실행하세요.".to_string());
    }

    let target_specs: Vec<PathBuf> = if let Some(spec_name) = &name {
        vec![autofix_spec_dir_path(&specs_dir, spec_name)?]
    } else {
        std::fs::read_dir(&specs_dir)
            .map_err(|e| e.to_string())?
            .filter_map(|e| e.ok())
            .filter(|e| e.path().is_dir())
            .map(|e| e.path())
            .collect()
    };

    if target_specs.is_empty() {
        return Err("대상 스펙이 없습니다.".to_string());
    }

    let mut all_summaries: Vec<IterationSummary> = Vec::new();

    for spec_dir in &target_specs {
        let spec_name = spec_dir
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown")
            .to_string();

        println!("\n  {} {}", "📜".cyan(), spec_name.bold());

        let summary = run_iteration_cycle(
            spec_dir,
            &spec_name,
            target_rate,
            max_iterations,
            &evaluator,
            &weights,
            dry_run,
            verbose,
        )?;

        all_summaries.push(summary);
    }

    // 전체 요약 출력
    print_overall_summary(&all_summaries, target_rate);

    // 리포트 파일 생성
    if let Some(output_path) = output {
        save_iteration_report(&all_summaries, target_rate, &output_path)?;
        println!("\n  {} 리포트 저장: {}", "📄".cyan(), output_path);
    }

    Ok(())
}

/// 단일 스펙에 대한 반복 사이클 실행
#[allow(clippy::too_many_arguments)]
fn run_iteration_cycle(
    spec_dir: &Path,
    spec_name: &str,
    target_rate: u32,
    max_iterations: u32,
    evaluator: &EvaluatorType,
    weights: &EvaluatorWeights,
    dry_run: bool,
    verbose: bool,
) -> Result<IterationSummary, String> {
    // 초기 평가
    let scores = evaluate_spec(spec_dir, evaluator);

    // 주요 점수 계산 (평가기에 따라, 가중치 적용)
    let initial_rate = if *evaluator == EvaluatorType::All && !weights_eq_default(weights) {
        calculate_weighted_score(&scores, weights)
    } else {
        calculate_overall_score(&scores, evaluator)
    };
    let mut current_rate = initial_rate;
    let mut iterations: Vec<IterationResult> = Vec::new();

    // 가중치 정보 출력
    if *evaluator == EvaluatorType::All && !weights_eq_default(weights) {
        println!(
            "    평가기 가중치: EARS={:.0}%, RFC={:.0}%, Gap={:.0}%",
            weights.ears * 100.0,
            weights.rfc * 100.0,
            weights.gap * 100.0
        );
    }

    println!("    초기 점수: {}%", colorize_match_rate(current_rate));

    if current_rate >= target_rate as f64 {
        println!("    {} 이미 목표 달성!", "✅".green());
        return Ok(IterationSummary {
            spec_name: spec_name.to_string(),
            initial_rate,
            final_rate: current_rate,
            target_rate,
            total_iterations: 0,
            success: true,
            iterations: vec![],
        });
    }

    // 이슈 표시
    print_issues_list(&scores, verbose);

    // 반복 루프 - Adaptive stopping criteria
    let mut iteration = 0;
    let mut no_improvement_count = 0;
    let _total_issues = scores.ears_issues.len() + scores.rfc_issues.len();
    let mut previous_rate = current_rate;
    let convergence_threshold = 0.01; // 1% improvement threshold
    let max_no_improvement = 3; // Stop if no improvement for 3 iterations

    // Minimum iterations (ensure at least 2 attempts)
    let min_iterations = 2u32;

    while iteration < max_iterations {
        // Check if target reached
        if current_rate >= target_rate as f64 {
            println!("\n    {} 목표 도달!", "🎉".green());
            break;
        }

        // Check convergence (no significant improvement)
        if iteration >= min_iterations {
            let improvement = current_rate - previous_rate;
            if improvement < convergence_threshold {
                no_improvement_count += 1;
                if no_improvement_count >= max_no_improvement {
                    println!(
                        "\n    {} 수렴됨 (개선 없음 - {}번 반복)",
                        "📊".blue(),
                        max_no_improvement
                    );
                    break;
                }
            } else {
                no_improvement_count = 0; // Reset on improvement
            }
        }

        iteration += 1;
        previous_rate = current_rate;
        println!(
            "\n{}",
            "    ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━".dimmed()
        );
        println!(
            "    {} 반복 {} / {} (개선: {:.1}%)",
            "🔄".yellow(),
            iteration,
            max_iterations,
            (current_rate - initial_rate) * 100.0
        );
        println!("{}", "    ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━".dimmed());

        // 평가 결과 테이블
        let current_scores = evaluate_spec(spec_dir, evaluator);
        print_evaluation_table(&current_scores, target_rate, evaluator);

        // 문제 식별
        let issues_found = current_scores.ears_issues.len() + current_scores.rfc_issues.len();
        println!("\n    📋 발견된 이슈: {} 건", issues_found);

        if issues_found == 0 {
            println!("      {} 수정 가능한 이슈 없음", "ℹ️".blue());
            break;
        }

        // 드라이런 모드
        if dry_run {
            println!("\n    {} 드라이런 모드 - 수정 건너뜀", "👁️".yellow());
            iterations.push(IterationResult {
                iteration,
                gap_score: current_rate,
                quality_score: 80.0,
                issues_found,
                issues_fixed: 0,
                passed: false,
            });
            break;
        }

        // 자동 수정 실행
        println!("\n    {} 자동 수정 중...", "🔧".cyan());
        let fixed_count = apply_auto_fixes(spec_dir, evaluator)?;
        if fixed_count > 0 {
            println!("      {} {} 건 수정 완료", "✅".green(), fixed_count);
        } else {
            println!("      {} 자동 수정 불가 - 수동 검토 필요", "ℹ️".blue());
            break;
        }

        // 재평가
        println!("\n    {} 재평가 중...", "🔍".cyan());
        let new_scores = evaluate_spec(spec_dir, evaluator);

        let prev_rate = current_rate;
        current_rate = calculate_overall_score(&new_scores, evaluator);
        let delta = current_rate - prev_rate;

        // 진행 상황 기록
        iterations.push(IterationResult {
            iteration,
            gap_score: new_scores.gap_score.unwrap_or(current_rate),
            quality_score: new_scores.ears_score.unwrap_or(0.0),
            issues_found,
            issues_fixed: if delta > 0.0 {
                ((delta / 100.0) * issues_found as f64) as usize
            } else {
                0
            },
            passed: current_rate >= target_rate as f64,
        });

        // 개선 확인
        if delta.abs() < 0.01 {
            no_improvement_count += 1;
            if no_improvement_count >= 3 {
                println!("      {} 3회 연속 개선 없음, 중단", "⚠".yellow());
                break;
            }
            println!(
                "      {} 변경 없음 ({}/3)",
                "⚠".yellow(),
                no_improvement_count
            );
            break; // 현재는 자동 수정이 없으므로 바로 중단
        } else {
            no_improvement_count = 0;
            let delta_str = if delta > 0.0 {
                format!("+{:.1}%", delta).green()
            } else {
                format!("{:.1}%", delta).red()
            };
            println!(
                "      매치율: {}% ({})",
                colorize_match_rate(current_rate),
                delta_str
            );
        }
    }

    // 진행 상황 테이블 출력
    if !iterations.is_empty() {
        print_progress_table(&iterations, initial_rate);
    }

    // 최종 결과
    let success = current_rate >= target_rate as f64;
    println!(
        "\n    {}",
        "───────────────────────────────────────".dimmed()
    );

    if success {
        println!(
            "    {} 목표 달성! {}% → {}%",
            "✅".green(),
            initial_rate as u32,
            current_rate as u32
        );
    } else {
        println!(
            "    {} 목표 미달: {}% → {}% (목표: {}%)",
            "⚠".yellow(),
            initial_rate as u32,
            current_rate as u32,
            target_rate
        );
        print_next_steps(spec_name);
    }

    Ok(IterationSummary {
        spec_name: spec_name.to_string(),
        initial_rate,
        final_rate: current_rate,
        target_rate,
        total_iterations: iteration,
        success,
        iterations,
    })
}

/// 평가 결과
struct EvaluationScores {
    ears_score: Option<f64>,
    ears_issues: Vec<String>,
    rfc_score: Option<f64>,
    rfc_issues: Vec<String>,
    gap_score: Option<f64>,
}

/// 스펙 파일 평가
fn evaluate_spec(spec_dir: &Path, evaluator: &EvaluatorType) -> EvaluationScores {
    let req_path = spec_dir.join("requirements.md");
    let content = std::fs::read_to_string(&req_path).unwrap_or_default();

    let mut scores = EvaluationScores {
        ears_score: None,
        ears_issues: vec![],
        rfc_score: None,
        rfc_issues: vec![],
        gap_score: None,
    };

    // EARS 검증
    if matches!(evaluator, EvaluatorType::Ears | EvaluatorType::All) {
        let (score, issues) = validate_ears_format(&content);
        scores.ears_score = Some(score);
        scores.ears_issues = issues;
    }

    // RFC 2119 검증
    if matches!(evaluator, EvaluatorType::Rfc | EvaluatorType::All) {
        let (score, issues) = validate_rfc_keywords(&content);
        scores.rfc_score = Some(score);
        scores.rfc_issues = issues;
    }

    // Gap 분석
    if matches!(evaluator, EvaluatorType::Gap | EvaluatorType::All) {
        if let Ok(result) = analyze_spec(spec_dir) {
            scores.gap_score = Some(result.match_rate);
        }
    }

    scores
}

/// EARS 형식 검증
fn validate_ears_format(content: &str) -> (f64, Vec<String>) {
    let mut issues = Vec::new();
    let mut total_reqs = 0;
    let mut valid_reqs = 0;

    // EARS 패턴: WHEN/IF/WHERE/WHILE ... THE SYSTEM SHALL/MUST/SHOULD/MAY
    let ears_pattern = regex::Regex::new(
        r"(?i)(WHEN|IF|WHERE|WHILE)\s+.+\s+(THE\s+SYSTEM\s+)?(SHALL|MUST|SHOULD|MAY)\s+",
    )
    .ok();

    // 요구사항 패턴: ### REQ-XXX 또는 > 로 시작하는 줄
    for line in content.lines() {
        let trimmed = line.trim();

        // 요구사항 문장 찾기
        if trimmed.starts_with(">")
            || trimmed.contains("SHALL")
            || trimmed.contains("MUST")
            || trimmed.contains("SHOULD")
            || trimmed.contains("MAY")
        {
            total_reqs += 1;

            if let Some(ref pattern) = ears_pattern {
                if pattern.is_match(trimmed) {
                    valid_reqs += 1;
                } else if trimmed.contains("SHALL") || trimmed.contains("MUST") {
                    // EARS 형식 없이 키워드만 있는 경우
                    issues.push(format!("EARS 형식 누락: \"{}\"", truncate_str(trimmed, 50)));
                }
            }
        }
    }

    let score = if total_reqs > 0 {
        (valid_reqs as f64 / total_reqs as f64) * 100.0
    } else {
        100.0 // 요구사항 없으면 100%
    };

    (score, issues)
}

/// RFC 2119 키워드 검증
fn validate_rfc_keywords(content: &str) -> (f64, Vec<String>) {
    let mut issues = Vec::new();
    let mut total_keywords = 0;
    let mut valid_keywords = 0;

    // RFC 2119 올바른 키워드
    let _valid_rfc = [
        "MUST",
        "MUST NOT",
        "SHALL",
        "SHALL NOT",
        "SHOULD",
        "SHOULD NOT",
        "MAY",
        "REQUIRED",
        "RECOMMENDED",
        "OPTIONAL",
    ];

    // 잘못된 사용 패턴
    let invalid_patterns = [
        (r"(?i)\bmust\b", "must", "MUST"), // 소문자
        (r"(?i)\bshall\b", "shall", "SHALL"),
        (r"(?i)\bshould\b", "should", "SHOULD"),
        (r"(?i)\bmay\b", "may", "MAY"),
        (r"(?i)\brequired\b", "required", "REQUIRED"),
    ];

    for (pattern, wrong, correct) in &invalid_patterns {
        if let Ok(re) = regex::Regex::new(pattern) {
            for mat in re.find_iter(content) {
                let matched = mat.as_str();
                total_keywords += 1;

                // 대문자인지 확인
                if matched == *correct {
                    valid_keywords += 1;
                } else if matched.to_lowercase() == *wrong {
                    issues.push(format!(
                        "RFC 2119: \"{}\" → \"{}\"로 변경 필요",
                        matched, correct
                    ));
                }
            }
        }
    }

    // 모호한 표현 검사
    let ambiguous = ["will", "might", "can", "could", "would"];
    for word in &ambiguous {
        let pattern = format!(r"(?i)\b{}\b", word);
        if let Ok(re) = regex::Regex::new(&pattern) {
            if re.is_match(content) {
                issues.push(format!(
                    "모호한 표현: \"{}\" → RFC 2119 키워드 사용 권장",
                    word
                ));
            }
        }
    }

    let score = if total_keywords > 0 {
        (valid_keywords as f64 / total_keywords as f64) * 100.0
    } else {
        100.0
    };

    (score, issues)
}

/// 평가 결과 테이블 출력
fn print_evaluation_table(scores: &EvaluationScores, target: u32, _evaluator: &EvaluatorType) {
    println!("\n    📊 평가 결과:");
    println!("    ┌──────────────────┬─────────┬────────┬────────┐");
    println!("    │ Evaluator        │ Score   │ Target │ Status │");
    println!("    ├──────────────────┼─────────┼────────┼────────┤");

    // EARS 검증
    if let Some(ears_score) = scores.ears_score {
        let status = if ears_score >= target as f64 {
            "✅"
        } else {
            "❌"
        };
        println!(
            "    │ EARS Format      │ {:>5}%  │ {:>4}%  │ {:>6} │",
            ears_score as u32, target, status
        );
    }

    // RFC 2119 검증
    if let Some(rfc_score) = scores.rfc_score {
        let status = if rfc_score >= target as f64 {
            "✅"
        } else {
            "❌"
        };
        println!(
            "    │ RFC 2119         │ {:>5}%  │ {:>4}%  │ {:>6} │",
            rfc_score as u32, target, status
        );
    }

    // Gap 분석
    if let Some(gap_score) = scores.gap_score {
        let status = if gap_score >= target as f64 {
            "✅"
        } else {
            "❌"
        };
        println!(
            "    │ Gap Analysis     │ {:>5}%  │ {:>4}%  │ {:>6} │",
            gap_score as u32, target, status
        );
    }

    println!("    └──────────────────┴─────────┴────────┴────────┘");
}

/// 이슈 목록 출력
fn print_issues_list(scores: &EvaluationScores, verbose: bool) {
    let mut all_issues = Vec::new();
    all_issues.extend(scores.ears_issues.iter().map(|i| ("EARS", i.as_str())));
    all_issues.extend(scores.rfc_issues.iter().map(|i| ("RFC", i.as_str())));

    if all_issues.is_empty() {
        return;
    }

    println!("\n    📋 발견된 이슈: {} 건", all_issues.len());

    if verbose {
        for (category, issue) in all_issues.iter().take(10) {
            println!("      🔴 [{}] {}", category, issue);
        }
        if all_issues.len() > 10 {
            println!("      ... 외 {} 건", all_issues.len() - 10);
        }
    }
}

// ============================================================================
// GLM API 통합 (EARS 자동 수정용)
// GlmClient 모듈 사용 (src/llm/glm.rs)
// ============================================================================

/// EARS 형식이 아닌 요구사항 추출
fn extract_non_ears_requirements(content: &str) -> Vec<(usize, String)> {
    let mut non_ears = Vec::new();

    // EARS 패턴
    let ears_pattern = regex::Regex::new(
        r"(?i)(WHEN|IF|WHERE|WHILE)\s+.+\s+(THE\s+SYSTEM\s+)?(SHALL|MUST|SHOULD|MAY)\s+",
    )
    .ok();

    for (line_num, line) in content.lines().enumerate() {
        let trimmed = line.trim();

        // 요구사항 문장 찾기 (>로 시작하거나 RFC 키워드 포함)
        if (trimmed.starts_with(">")
            || trimmed.contains("SHALL")
            || trimmed.contains("MUST")
            || trimmed.contains("SHOULD")
            || trimmed.contains("MAY"))
            && !trimmed.is_empty()
        {
            if let Some(ref pattern) = ears_pattern {
                if !pattern.is_match(trimmed) {
                    // EARS 형식이 아닌 요구사항
                    non_ears.push((line_num, line.to_string()));
                }
            }
        }
    }

    non_ears
}

/// EARS 자동 수정 적용 (LLM API 사용)
fn apply_ears_fixes_with_llm(spec_dir: &Path) -> Result<usize, String> {
    let req_path = spec_dir.join("requirements.md");
    if !req_path.exists() {
        return Ok(0);
    }

    // LLM 클라이언트 생성 (사용 가능한 제공자 자동 선택)
    let client = LlmClient::from_env().map_err(|e| e.to_string())?;

    println!("      {} LLM 제공자: {}", "🤖".cyan(), client.provider());

    let content =
        std::fs::read_to_string(&req_path).map_err(|e| format!("파일 읽기 실패: {}", e))?;

    let non_ears = extract_non_ears_requirements(&content);
    if non_ears.is_empty() {
        return Ok(0);
    }

    println!(
        "      {} EARS 변환 대상: {} 건",
        "🔄".yellow(),
        non_ears.len()
    );

    let mut fixed_content = content.clone();
    let mut fix_count = 0;

    for (line_num, original_line) in non_ears.iter().take(5) {
        // 최대 5개씩 처리 (API 호출 제한)
        let trimmed = original_line.trim();

        // 인용 마크(>) 제거하고 내용만 추출
        let requirement = if let Some(stripped) = trimmed.strip_prefix('>') {
            stripped.trim()
        } else {
            trimmed
        };

        print!("      - Line {}: ", line_num + 1);

        match client.convert_to_ears(requirement) {
            Ok(ears_format) => {
                // 원래 포맷 유지 (인용 마크 등)
                let new_line = if original_line.trim().starts_with(">") {
                    format!("> {}", ears_format)
                } else {
                    ears_format
                };

                fixed_content = fixed_content.replacen(original_line, &new_line, 1);
                fix_count += 1;
                println!("{}", "✅ 변환 완료".green());
            }
            Err(e) => {
                println!("{}: {}", "❌ 실패".red(), e);
            }
        }
    }

    if fix_count > 0 && fixed_content != content {
        // 백업
        let backup_path = req_path.with_extension("md.bak");
        std::fs::copy(&req_path, &backup_path).ok();

        // 저장
        std::fs::write(&req_path, &fixed_content).map_err(|e| format!("파일 저장 실패: {}", e))?;
    }

    Ok(fix_count)
}

/// 자동 수정 적용
fn apply_auto_fixes(spec_dir: &Path, evaluator: &EvaluatorType) -> Result<usize, String> {
    let req_path = spec_dir.join("requirements.md");
    if !req_path.exists() {
        return Ok(0);
    }

    let content =
        std::fs::read_to_string(&req_path).map_err(|e| format!("파일 읽기 실패: {}", e))?;

    let mut fixed_content = content.clone();
    let mut fix_count = 0;

    // RFC 2119 키워드 수정 (소문자 → 대문자)
    if matches!(evaluator, EvaluatorType::Rfc | EvaluatorType::All) {
        let rfc_fixes = [
            (r"\bmust\b", "MUST"),
            (r"\bshall\b", "SHALL"),
            (r"\bshould\b", "SHOULD"),
            (r"\bmay\b", "MAY"),
            (r"\brequired\b", "REQUIRED"),
            (r"\brecommended\b", "RECOMMENDED"),
            (r"\boptional\b", "OPTIONAL"),
        ];

        for (pattern, replacement) in &rfc_fixes {
            if let Ok(re) = regex::Regex::new(&format!("(?i){}", pattern)) {
                let before_len = fixed_content.len();
                fixed_content = re.replace_all(&fixed_content, *replacement).to_string();
                if fixed_content.len() != before_len || re.is_match(&content) {
                    // 실제 변경이 있었는지 확인
                    let matches: Vec<_> = re.find_iter(&content).collect();
                    for m in &matches {
                        if m.as_str() != *replacement {
                            fix_count += 1;
                        }
                    }
                }
            }
        }
    }

    // EARS 형식 수정 (GLM API 사용)
    if matches!(evaluator, EvaluatorType::Ears | EvaluatorType::All) {
        match apply_ears_fixes_with_llm(spec_dir) {
            Ok(ears_fixed) => {
                fix_count += ears_fixed;
            }
            Err(e) => {
                println!("      {} EARS 자동 수정 실패: {}", "⚠".yellow(), e);
            }
        }
    }

    // 변경사항이 있으면 저장
    if fix_count > 0 && fixed_content != content {
        // 백업
        let backup_path = req_path.with_extension("md.bak");
        std::fs::copy(&req_path, &backup_path).ok();

        // 저장
        std::fs::write(&req_path, &fixed_content).map_err(|e| format!("파일 저장 실패: {}", e))?;
    }

    Ok(fix_count)
}

/// 전체 점수 계산
fn calculate_overall_score(scores: &EvaluationScores, evaluator: &EvaluatorType) -> f64 {
    let mut total = 0.0;
    let mut count = 0;

    match evaluator {
        EvaluatorType::Ears => {
            return scores.ears_score.unwrap_or(100.0);
        }
        EvaluatorType::Rfc => {
            return scores.rfc_score.unwrap_or(100.0);
        }
        EvaluatorType::Gap => {
            return scores.gap_score.unwrap_or(100.0);
        }
        EvaluatorType::All => {
            if let Some(s) = scores.ears_score {
                total += s;
                count += 1;
            }
            if let Some(s) = scores.rfc_score {
                total += s;
                count += 1;
            }
            if let Some(s) = scores.gap_score {
                total += s;
                count += 1;
            }
        }
    }

    if count > 0 {
        total / count as f64
    } else {
        100.0
    }
}

/// 가중치 적용 전체 점수 계산
fn calculate_weighted_score(scores: &EvaluationScores, weights: &EvaluatorWeights) -> f64 {
    let mut weighted_sum = 0.0;

    if let Some(s) = scores.ears_score {
        weighted_sum += s * weights.ears;
    }
    if let Some(s) = scores.rfc_score {
        weighted_sum += s * weights.rfc;
    }
    if let Some(s) = scores.gap_score {
        weighted_sum += s * weights.gap;
    }

    weighted_sum
}

/// 진행 상황 테이블 출력
fn print_progress_table(iterations: &[IterationResult], initial_rate: f64) {
    println!("\n    📈 진행 상황:");
    println!("    ┌───────────┬─────────┬─────────┬────────┐");
    println!("    │ Iteration │ Gap %   │ Quality │ Status │");
    println!("    ├───────────┼─────────┼─────────┼────────┤");
    println!(
        "    │ Initial   │ {:>5}%  │    -    │   -    │",
        initial_rate as u32
    );

    for iter in iterations {
        let status = if iter.passed { "✅" } else { "🔄" };
        println!(
            "    │ Iter {:>2}   │ {:>5}%  │    -    │ {:>6} │",
            iter.iteration, iter.gap_score as u32, status
        );
    }

    if let Some(last) = iterations.last() {
        println!("    ├───────────┼─────────┼─────────┼────────┤");
        let final_status = if last.passed { "✅" } else { "❌" };
        println!(
            "    │ Final     │ {:>5}%  │    -    │ {:>6} │",
            last.gap_score as u32, final_status
        );
    }

    println!("    └───────────┴─────────┴─────────┴────────┘");
}

/// 다음 단계 안내
fn print_next_steps(spec_name: &str) {
    println!("\n    📝 다음 단계:");
    println!("      1. 누락된 요구사항 구현");
    println!("      2. 또는 요구사항 문서 수정");
    println!("      3. gido gap analyze {} -v 로 상세 분석", spec_name);
    println!("      4. 수정 후 다시 실행: gido autofix fix {}", spec_name);
}

/// 전체 요약 출력
fn print_overall_summary(summaries: &[IterationSummary], _target_rate: u32) {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       📊 전체 요약".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    println!(
        "\n  {:<25} {:>8} {:>8} {:>8} {:>6}",
        "스펙", "초기", "최종", "목표", "결과"
    );
    println!("  {}", "─".repeat(60));

    let mut success_count = 0;
    let mut total_count = 0;

    for summary in summaries {
        if summary.total_iterations > 0 || summary.success {
            total_count += 1;
            if summary.success {
                success_count += 1;
            }
        }

        let status = if summary.success { "✅" } else { "❌" };
        println!(
            "  {:<25} {:>6}% {:>6}% {:>6}% {:>6}",
            truncate_str(&summary.spec_name, 25),
            summary.initial_rate as u32,
            summary.final_rate as u32,
            summary.target_rate,
            status
        );
    }

    println!("  {}", "─".repeat(60));

    if total_count > 0 {
        let success_rate = (success_count as f64 / total_count as f64) * 100.0;
        println!(
            "  성공률: {}/{} ({:.0}%)",
            success_count, total_count, success_rate
        );
    }

    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );
}

/// 상태 확인
fn handle_status(name: Option<String>) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       📊 GIDO Auto-Fix 상태".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let specs_dir = get_specs_dir();
    if !specs_dir.exists() {
        return Err("스펙 디렉토리가 없습니다.".to_string());
    }

    let target_specs: Vec<PathBuf> = if let Some(spec_name) = &name {
        vec![autofix_spec_dir_path(&specs_dir, spec_name)?]
    } else {
        std::fs::read_dir(&specs_dir)
            .map_err(|e| e.to_string())?
            .filter_map(|e| e.ok())
            .filter(|e| e.path().is_dir())
            .map(|e| e.path())
            .collect()
    };

    if target_specs.is_empty() {
        println!("\n  {} 스펙이 없습니다.", "ℹ️".blue());
        return Ok(());
    }

    println!("\n  {:<25} {:>10} {:>10}", "스펙", "매치율", "상태");
    println!("  {}", "─".repeat(50));

    let mut total_rate = 0.0;
    let mut count = 0;

    for spec_dir in &target_specs {
        let spec_name = spec_dir
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown");

        match analyze_spec(spec_dir) {
            Ok(result) => {
                let status_icon = if result.match_rate >= 90.0 {
                    "✅"
                } else if result.match_rate >= 70.0 {
                    "⚠️"
                } else {
                    "❌"
                };

                println!(
                    "  {:<25} {:>8}% {:>10}",
                    truncate_str(spec_name, 25),
                    result.match_rate as u32,
                    status_icon
                );

                total_rate += result.match_rate;
                count += 1;
            }
            Err(e) => {
                println!(
                    "  {:<25} {:>10} {:>10}",
                    truncate_str(spec_name, 25),
                    "ERROR",
                    format!("⚠ {}", truncate_str(&e, 10))
                );
            }
        }
    }

    if count > 0 {
        println!("  {}", "─".repeat(50));
        let avg_rate = total_rate / count as f64;
        println!("  {:<25} {:>8}%", "평균", avg_rate as u32);
    }

    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!(
        "  {} gido autofix fix --until 90  # 목표 90%까지 반복",
        "→".dimmed()
    );
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    Ok(())
}

fn autofix_spec_dir_path(specs_dir: &Path, spec_name: &str) -> Result<PathBuf, String> {
    safe_spec_dir_path(specs_dir, spec_name)
        .map_err(|_| format!("유효하지 않은 스펙 이름입니다: {}", spec_name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn autofix_spec_dir_path_rejects_traversal_names() {
        let dir = tempfile::tempdir().unwrap();

        for spec_name in ["", "../outside", "spec/../../outside", "/tmp/outside"] {
            assert!(autofix_spec_dir_path(dir.path(), spec_name).is_err());
        }
    }

    #[test]
    fn autofix_report_path_rejects_traversal_names() {
        let dir = tempfile::tempdir().unwrap();

        for report_name in ["", "../outside", "spec/../../outside", "/tmp/outside"] {
            assert!(autofix_report_path(dir.path(), report_name).is_err());
        }
    }
}

/// 반복 리포트 조회
fn handle_report(name: String) -> Result<(), String> {
    let report_path = autofix_report_path(&crate::gido_paths::reports_dir(), &name)?;

    if !report_path.exists() {
        println!("\n  {} 리포트가 없습니다: {}", "ℹ️".blue(), name);
        println!(
            "  {} gido autofix fix {} -o {}/{}.iteration-report.md",
            "→".dimmed(),
            name,
            crate::gido_paths::reports_dir().display(),
            name
        );
        return Ok(());
    }

    let content =
        std::fs::read_to_string(&report_path).map_err(|e| format!("리포트 읽기 실패: {}", e))?;

    println!("{}", content);
    Ok(())
}

fn autofix_report_path(reports_dir: &Path, name: &str) -> Result<PathBuf, String> {
    let mut path = safe_spec_dir_path(reports_dir, name)
        .map_err(|_| format!("유효하지 않은 리포트 이름입니다: {}", name))?;
    path.set_extension("iteration-report.md");
    Ok(path)
}

/// 반복 리포트 저장
fn save_iteration_report(
    summaries: &[IterationSummary],
    target_rate: u32,
    output_path: &str,
) -> Result<(), String> {
    let date = Local::now().format("%Y-%m-%d %H:%M").to_string();

    let mut report = format!(
        r#"# GIDO Auto-Fix 반복 리포트

## 개요
- 분석 일시: {}
- 목표 매치율: {}%
- 분석된 스펙: {} 개

## 스펙별 결과

| 스펙 | 초기 | 최종 | 반복 | 결과 |
|------|:----:|:----:|:----:|:----:|
"#,
        date,
        target_rate,
        summaries.len()
    );

    let mut success_count = 0;

    for summary in summaries {
        let status = if summary.success { "✅" } else { "❌" };
        if summary.success {
            success_count += 1;
        }
        report.push_str(&format!(
            "| {} | {}% | {}% | {} | {} |\n",
            summary.spec_name,
            summary.initial_rate as u32,
            summary.final_rate as u32,
            summary.total_iterations,
            status
        ));
    }

    // 요약
    report.push_str("\n## 요약\n\n");
    report.push_str(&format!(
        "- 성공: {} / {} 스펙\n",
        success_count,
        summaries.len()
    ));
    report.push_str(&format!(
        "- 성공률: {:.0}%\n",
        if summaries.is_empty() {
            0.0
        } else {
            (success_count as f64 / summaries.len() as f64) * 100.0
        }
    ));

    // 권장 조치
    let failed: Vec<_> = summaries.iter().filter(|s| !s.success).collect();
    if !failed.is_empty() {
        report.push_str("\n## 권장 조치\n\n");
        for summary in &failed {
            report.push_str(&format!("### {}\n\n", summary.spec_name));
            report.push_str(&format!("- 현재 매치율: {}%\n", summary.final_rate as u32));
            report.push_str(&format!("- 목표: {}%\n", summary.target_rate));
            report.push_str("- 조치: 누락된 요구사항 구현 또는 스펙 문서 수정\n\n");
        }
    }

    // 파일 저장
    if let Some(parent) = std::path::Path::new(output_path).parent() {
        std::fs::create_dir_all(parent).ok();
    }
    std::fs::write(output_path, report).map_err(|e| format!("리포트 저장 실패: {}", e))
}

/// 매치율 색상화
fn colorize_match_rate(rate: f64) -> colored::ColoredString {
    let rate_str = format!("{}", rate as u32);
    if rate >= 90.0 {
        rate_str.green()
    } else if rate >= 70.0 {
        rate_str.yellow()
    } else {
        rate_str.red()
    }
}

/// 문자열 자르기
fn truncate_str(s: &str, max_len: usize) -> String {
    if s.chars().count() <= max_len {
        s.to_string()
    } else {
        let truncated: String = s.chars().take(max_len.saturating_sub(3)).collect();
        format!("{}...", truncated)
    }
}
