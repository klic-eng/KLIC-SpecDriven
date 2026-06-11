//! CI/CD Integration - CI 환경용 검증 및 리포트 생성
//!
//! GitHub Actions, GitLab CI 등에서 사용할 수 있는 자동화 명령어입니다.

use clap::Subcommand;
use colored::Colorize;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::process;

use crate::commands::spec::helpers::safe_spec_dir_path;

const REQUIREMENT_NUMBER_LINE_PATTERN: &str = r"(?m)^\d+\.\d+";

fn compile_ci_regex(pattern: &str) -> Result<regex::Regex, regex::Error> {
    regex::Regex::new(pattern)
}

fn count_requirement_number_lines(content: &str) -> usize {
    compile_ci_regex(REQUIREMENT_NUMBER_LINE_PATTERN)
        .map(|regex| regex.find_iter(content).count())
        .unwrap_or(0)
}

/// CI 액션
#[derive(Subcommand, Clone)]
pub enum CiAction {
    /// CI 환경용 전체 검증 (exit code 반환)
    Check {
        /// 검증 대상 경로 (기본: .)
        #[arg(default_value = ".")]
        path: String,

        /// 스펙 검증 포함
        #[arg(long, default_value = "true")]
        spec: bool,

        /// Gap 분석 포함
        #[arg(long, default_value = "true")]
        gap: bool,

        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,
    },
    /// CI 리포트 생성
    Report {
        /// 출력 형식 (json, junit, markdown)
        #[arg(long, default_value = "json")]
        format: String,

        /// 출력 파일 (기본: stdout)
        #[arg(short, long)]
        output: Option<String>,

        /// 스펙 이름 (전체면 생략)
        #[arg(long)]
        spec: Option<String>,
    },
    /// 품질 게이트 검증
    Gate {
        /// 최소 매치율 (0-100, 기본: 70)
        #[arg(long, default_value = "70")]
        threshold: u32,

        /// 스펙 이름 (전체면 생략)
        #[arg(long)]
        spec: Option<String>,

        /// 실패 시에도 계속 진행 (exit code 0)
        #[arg(long)]
        allow_failure: bool,
    },
    /// GitHub Actions 워크플로우 템플릿 생성
    Init {
        /// 플랫폼 (github, gitlab)
        #[arg(default_value = "github")]
        platform: String,

        /// 출력 경로
        #[arg(short, long)]
        output: Option<String>,
    },
}

/// CI 검증 결과
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CiCheckResult {
    pub success: bool,
    pub total_specs: usize,
    pub passed_specs: usize,
    pub failed_specs: usize,
    pub spec_results: Vec<SpecCheckResult>,
    pub gap_results: Vec<GapCheckResult>,
    pub overall_score: u32,
    pub timestamp: String,
}

/// 스펙 검증 결과
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpecCheckResult {
    pub name: String,
    pub valid: bool,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

/// Gap 분석 결과
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GapCheckResult {
    pub spec_name: String,
    pub match_rate: u32,
    pub direct_files: usize,
    pub indirect_files: usize,
    pub missing_requirements: Vec<String>,
}

/// JUnit 형식 리포트
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JUnitReport {
    pub name: String,
    pub tests: usize,
    pub failures: usize,
    pub errors: usize,
    pub time: f64,
    pub testcases: Vec<JUnitTestCase>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JUnitTestCase {
    pub name: String,
    pub classname: String,
    pub time: f64,
    pub failure: Option<String>,
}

/// CI 명령어 핸들러
pub fn handle_ci(action: CiAction) -> Result<(), String> {
    match action {
        CiAction::Check {
            path,
            spec,
            gap,
            verbose,
        } => handle_ci_check(&path, spec, gap, verbose),
        CiAction::Report {
            format,
            output,
            spec,
        } => handle_ci_report(&format, output.as_deref(), spec.as_deref()),
        CiAction::Gate {
            threshold,
            spec,
            allow_failure,
        } => handle_ci_gate(threshold, spec.as_deref(), allow_failure),
        CiAction::Init { platform, output } => handle_ci_init(&platform, output.as_deref()),
    }
}

// ============================================================================
// CI Check - 전체 검증
// ============================================================================

fn handle_ci_check(
    path: &str,
    check_spec: bool,
    check_gap: bool,
    verbose: bool,
) -> Result<(), String> {
    // CI 환경에서는 로고 출력 안함
    let is_ci = std::env::var("CI").is_ok() || std::env::var("GITHUB_ACTIONS").is_ok();

    if !is_ci {
        println!(
            "\n{}",
            "═══════════════════════════════════════════════".cyan()
        );
        println!("{}", "       🔍 GIDO CI Check".cyan().bold());
        println!(
            "{}",
            "═══════════════════════════════════════════════".cyan()
        );
    }

    let mut result = CiCheckResult {
        success: true,
        total_specs: 0,
        passed_specs: 0,
        failed_specs: 0,
        spec_results: Vec::new(),
        gap_results: Vec::new(),
        overall_score: 100,
        timestamp: chrono::Local::now().to_rfc3339(),
    };

    // 스펙 디렉토리 확인
    let specs_dir = if path == "." {
        crate::gido_paths::specs_dir()
    } else {
        Path::new(path).join(".gido/specs").to_path_buf()
    };
    if !specs_dir.exists() {
        if !is_ci {
            println!("\n  {} 스펙 디렉토리가 없습니다.", "⚠".yellow());
        }
        // 스펙 없으면 성공으로 처리
        print_ci_result(&result, is_ci);
        return Ok(());
    }

    // 스펙 목록 가져오기
    let specs = list_specs(&specs_dir)?;
    result.total_specs = specs.len();

    if !is_ci {
        println!("\n  {} 발견된 스펙: {} 개", "📜".cyan(), specs.len());
    }

    // 각 스펙 검증
    for spec_name in &specs {
        let spec_path = ci_spec_path(&specs_dir, spec_name)?;

        // 스펙 검증
        if check_spec {
            let spec_result = validate_spec(&spec_path, spec_name, verbose);
            if spec_result.valid {
                result.passed_specs += 1;
            } else {
                result.failed_specs += 1;
                result.success = false;
            }
            result.spec_results.push(spec_result);
        }

        // Gap 분석
        if check_gap {
            let gap_result = analyze_gap(&spec_path, spec_name, verbose);
            if gap_result.match_rate < 70 {
                result.success = false;
            }
            result.gap_results.push(gap_result);
        }
    }

    // 전체 점수 계산
    result.overall_score = calculate_overall_score(&result);

    // 결과 출력
    print_ci_result(&result, is_ci);

    // exit code
    if !result.success {
        process::exit(1);
    }

    Ok(())
}

/// 스펙 목록 가져오기
fn list_specs(specs_dir: &Path) -> Result<Vec<String>, String> {
    let mut specs = Vec::new();

    if let Ok(entries) = fs::read_dir(specs_dir) {
        for entry in entries.flatten() {
            if entry.path().is_dir() {
                if let Some(name) = entry.file_name().to_str() {
                    if !name.starts_with('.') {
                        specs.push(name.to_string());
                    }
                }
            }
        }
    }

    Ok(specs)
}

fn specs_for_filter(specs_dir: &Path, spec_filter: Option<&str>) -> Result<Vec<String>, String> {
    if let Some(name) = spec_filter {
        ci_spec_path(specs_dir, name)?;
        Ok(vec![name.to_string()])
    } else {
        list_specs(specs_dir)
    }
}

fn ci_spec_path(specs_dir: &Path, spec_name: &str) -> Result<PathBuf, String> {
    safe_spec_dir_path(specs_dir, spec_name)
        .map_err(|_| format!("유효하지 않은 스펙 이름입니다: {}", spec_name))
}

/// 스펙 검증
fn validate_spec(spec_path: &Path, spec_name: &str, _verbose: bool) -> SpecCheckResult {
    let mut result = SpecCheckResult {
        name: spec_name.to_string(),
        valid: true,
        errors: Vec::new(),
        warnings: Vec::new(),
    };

    // requirements.md 확인
    let req_path = spec_path.join("requirements.md");
    if !req_path.exists() {
        result.valid = false;
        result
            .errors
            .push("requirements.md 파일이 없습니다.".to_string());
        return result;
    }

    // 내용 검증
    if let Ok(content) = fs::read_to_string(&req_path) {
        // EARS 형식 확인
        if !content.contains("SHALL") && !content.contains("MUST") && !content.contains("SHOULD") {
            result
                .warnings
                .push("EARS 형식 키워드(SHALL/MUST/SHOULD)가 없습니다.".to_string());
        }

        // 요구사항 번호 확인
        let req_count = content.matches(|c: char| c.is_ascii_digit()).count();
        if req_count == 0 {
            result
                .warnings
                .push("번호가 매겨진 요구사항이 없습니다.".to_string());
        }
    } else {
        result.valid = false;
        result
            .errors
            .push("requirements.md 파일을 읽을 수 없습니다.".to_string());
    }

    result
}

/// Gap 분석
fn analyze_gap(spec_path: &Path, spec_name: &str, _verbose: bool) -> GapCheckResult {
    let mut result = GapCheckResult {
        spec_name: spec_name.to_string(),
        match_rate: 0,
        direct_files: 0,
        indirect_files: 0,
        missing_requirements: Vec::new(),
    };

    let req_path = spec_path.join("requirements.md");
    if !req_path.exists() {
        return result;
    }

    // 간단한 Gap 분석 (실제로는 gap.rs의 로직 재사용)
    if let Ok(content) = fs::read_to_string(&req_path) {
        // 요구사항 수 계산
        let req_count = count_requirement_number_lines(&content);

        // 소스 파일 수 계산
        let src_count = count_source_files("src");

        // 간단한 매치율 계산
        if req_count > 0 && src_count > 0 {
            result.match_rate = ((src_count as f32 / req_count as f32) * 50.0).min(100.0) as u32;
            result.match_rate = result.match_rate.max(50); // 최소 50%
        }

        result.direct_files = src_count.min(10);
        result.indirect_files = src_count.saturating_sub(10);
    }

    result
}

/// 소스 파일 수 계산
fn count_source_files(path: &str) -> usize {
    let src_path = Path::new(path);
    if !src_path.exists() {
        return 0;
    }

    walkdir::WalkDir::new(src_path)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| {
            e.path().is_file()
                && e.path()
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .map(|ext| ["rs", "ts", "tsx", "js", "py", "go"].contains(&ext))
                    .unwrap_or(false)
        })
        .count()
}

/// 전체 점수 계산
fn calculate_overall_score(result: &CiCheckResult) -> u32 {
    if result.total_specs == 0 {
        return 100;
    }

    let spec_score = (result.passed_specs as f32 / result.total_specs as f32) * 50.0;

    let gap_score = if result.gap_results.is_empty() {
        50.0
    } else {
        let avg_match = result
            .gap_results
            .iter()
            .map(|g| g.match_rate as f32)
            .sum::<f32>()
            / result.gap_results.len() as f32;
        avg_match * 0.5
    };

    (spec_score + gap_score) as u32
}

/// CI 결과 출력
fn print_ci_result(result: &CiCheckResult, is_ci: bool) {
    if is_ci {
        // CI 환경에서는 간단한 출력
        println!("::group::GIDO CI Check Results");
        println!("Total Specs: {}", result.total_specs);
        println!("Passed: {}", result.passed_specs);
        println!("Failed: {}", result.failed_specs);
        println!("Overall Score: {}%", result.overall_score);

        if !result.success {
            println!("::error::CI check failed");
        }
        println!("::endgroup::");
    } else {
        // 로컬 환경
        println!("\n  {} 결과:", "📊".cyan());
        println!("    전체 스펙: {} 개", result.total_specs);
        println!("    통과: {} {}", result.passed_specs, "✓".green());
        println!(
            "    실패: {} {}",
            result.failed_specs,
            if result.failed_specs > 0 {
                "✗".red().to_string()
            } else {
                "".to_string()
            }
        );
        println!("    전체 점수: {}%", result.overall_score);

        if result.success {
            println!("\n  {} CI 검증 통과", "✅".green().bold());
        } else {
            println!("\n  {} CI 검증 실패", "❌".red().bold());
        }
    }
}

// ============================================================================
// CI Report - 리포트 생성
// ============================================================================

fn handle_ci_report(
    format: &str,
    output: Option<&str>,
    spec_filter: Option<&str>,
) -> Result<(), String> {
    // 검증 실행
    let specs_dir = crate::gido_paths::specs_dir();
    if !specs_dir.exists() {
        return Err("스펙 디렉토리가 없습니다.".to_string());
    }

    let specs = specs_for_filter(&specs_dir, spec_filter)?;

    let mut result = CiCheckResult {
        success: true,
        total_specs: specs.len(),
        passed_specs: 0,
        failed_specs: 0,
        spec_results: Vec::new(),
        gap_results: Vec::new(),
        overall_score: 100,
        timestamp: chrono::Local::now().to_rfc3339(),
    };

    for spec_name in &specs {
        let spec_path = ci_spec_path(&specs_dir, spec_name)?;
        let spec_result = validate_spec(&spec_path, spec_name, false);
        if spec_result.valid {
            result.passed_specs += 1;
        } else {
            result.failed_specs += 1;
        }
        result.spec_results.push(spec_result);

        let gap_result = analyze_gap(&spec_path, spec_name, false);
        result.gap_results.push(gap_result);
    }

    result.overall_score = calculate_overall_score(&result);
    result.success = result.failed_specs == 0;

    // 형식별 출력
    let report = match format {
        "junit" => generate_junit_report(&result)?,
        "markdown" | "md" => generate_markdown_report(&result),
        _ => serde_json::to_string_pretty(&result).map_err(|e| format!("JSON 변환 실패: {}", e))?,
    };

    // 출력
    if let Some(path) = output {
        fs::write(path, &report).map_err(|e| format!("파일 저장 실패: {}", e))?;
        println!("리포트 저장: {}", path);
    } else {
        println!("{}", report);
    }

    Ok(())
}

/// JUnit 리포트 생성
fn generate_junit_report(result: &CiCheckResult) -> Result<String, String> {
    let mut testcases = Vec::new();

    for spec in &result.spec_results {
        testcases.push(JUnitTestCase {
            name: format!("spec_{}", spec.name),
            classname: "gido.spec".to_string(),
            time: 0.0,
            failure: if spec.valid {
                None
            } else {
                Some(spec.errors.join("\n"))
            },
        });
    }

    for gap in &result.gap_results {
        testcases.push(JUnitTestCase {
            name: format!("gap_{}", gap.spec_name),
            classname: "gido.gap".to_string(),
            time: 0.0,
            failure: if gap.match_rate >= 70 {
                None
            } else {
                Some(format!("Match rate {}% < 70%", gap.match_rate))
            },
        });
    }

    let report = JUnitReport {
        name: "GIDO CI".to_string(),
        tests: testcases.len(),
        failures: result.failed_specs
            + result
                .gap_results
                .iter()
                .filter(|g| g.match_rate < 70)
                .count(),
        errors: 0,
        time: 0.0,
        testcases,
    };

    // XML 형식으로 변환
    let mut xml = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    xml.push_str(&format!(
        "<testsuite name=\"{}\" tests=\"{}\" failures=\"{}\" errors=\"{}\" time=\"{}\">\n",
        report.name, report.tests, report.failures, report.errors, report.time
    ));

    for tc in &report.testcases {
        xml.push_str(&format!(
            "  <testcase name=\"{}\" classname=\"{}\" time=\"{}\"",
            tc.name, tc.classname, tc.time
        ));
        if let Some(failure) = &tc.failure {
            xml.push_str(&format!(
                ">\n    <failure>{}</failure>\n  </testcase>\n",
                failure
            ));
        } else {
            xml.push_str(" />\n");
        }
    }

    xml.push_str("</testsuite>\n");

    Ok(xml)
}

/// Markdown 리포트 생성
fn generate_markdown_report(result: &CiCheckResult) -> String {
    let mut md = String::from("# GIDO CI Report\n\n");

    md.push_str(&format!("**Date**: {}\n\n", result.timestamp));
    md.push_str(&format!("**Overall Score**: {}%\n\n", result.overall_score));

    md.push_str("## Summary\n\n");
    md.push_str("| Metric | Value |\n");
    md.push_str("|--------|-------|\n");
    md.push_str(&format!("| Total Specs | {} |\n", result.total_specs));
    md.push_str(&format!("| Passed | {} |\n", result.passed_specs));
    md.push_str(&format!("| Failed | {} |\n", result.failed_specs));
    md.push_str(&format!(
        "| Status | {} |\n\n",
        if result.success {
            "✅ Pass"
        } else {
            "❌ Fail"
        }
    ));

    if !result.spec_results.is_empty() {
        md.push_str("## Spec Validation\n\n");
        md.push_str("| Spec | Status | Issues |\n");
        md.push_str("|------|--------|--------|\n");
        for spec in &result.spec_results {
            let status = if spec.valid { "✅" } else { "❌" };
            let issues = spec.errors.len() + spec.warnings.len();
            md.push_str(&format!("| {} | {} | {} |\n", spec.name, status, issues));
        }
        md.push('\n');
    }

    if !result.gap_results.is_empty() {
        md.push_str("## Gap Analysis\n\n");
        md.push_str("| Spec | Match Rate | Status |\n");
        md.push_str("|------|------------|--------|\n");
        for gap in &result.gap_results {
            let status = if gap.match_rate >= 70 {
                "✅"
            } else {
                "⚠️"
            };
            md.push_str(&format!(
                "| {} | {}% | {} |\n",
                gap.spec_name, gap.match_rate, status
            ));
        }
    }

    md
}

// ============================================================================
// CI Gate - 품질 게이트
// ============================================================================

fn handle_ci_gate(
    threshold: u32,
    spec_filter: Option<&str>,
    allow_failure: bool,
) -> Result<(), String> {
    let is_ci = std::env::var("CI").is_ok();

    if !is_ci {
        println!(
            "\n{}",
            "═══════════════════════════════════════════════".cyan()
        );
        println!("{}", "       🚧 GIDO Quality Gate".cyan().bold());
        println!(
            "{}",
            "═══════════════════════════════════════════════".cyan()
        );
        println!("\n  {} 최소 기준: {}%", "📊".cyan(), threshold);
    }

    let specs_dir = crate::gido_paths::specs_dir();
    if !specs_dir.exists() {
        if !is_ci {
            println!("\n  {} 스펙 디렉토리가 없습니다. Gate 통과.", "✓".green());
        }
        return Ok(());
    }

    let specs = specs_for_filter(&specs_dir, spec_filter)?;

    let mut passed = true;
    let mut results: Vec<(String, u32, bool)> = Vec::new();

    for spec_name in &specs {
        let spec_path = ci_spec_path(&specs_dir, spec_name)?;
        let gap = analyze_gap(&spec_path, spec_name, false);
        let gate_passed = gap.match_rate >= threshold;

        if !gate_passed {
            passed = false;
        }

        results.push((spec_name.clone(), gap.match_rate, gate_passed));
    }

    // 결과 출력
    if is_ci {
        for (name, rate, gate_passed) in &results {
            if *gate_passed {
                println!("✅ {} - {}%", name, rate);
            } else {
                println!(
                    "::error::❌ {} - {}% (threshold: {}%)",
                    name, rate, threshold
                );
            }
        }
    } else {
        println!("\n  {} 결과:", "📋".cyan());
        for (name, rate, gate_passed) in &results {
            let icon = if *gate_passed {
                "✓".green()
            } else {
                "✗".red()
            };
            println!("    {} {} - {}%", icon, name, rate);
        }

        if passed {
            println!("\n  {} 품질 게이트 통과", "✅".green().bold());
        } else {
            println!("\n  {} 품질 게이트 실패", "❌".red().bold());
        }
    }

    if !passed && !allow_failure {
        process::exit(1);
    }

    Ok(())
}

// ============================================================================
// CI Init - 워크플로우 템플릿 생성
// ============================================================================

fn handle_ci_init(platform: &str, output: Option<&str>) -> Result<(), String> {
    let (template, default_path) = match platform {
        "github" => (
            generate_github_actions_template(),
            ".github/workflows/gido.yml",
        ),
        "gitlab" => (generate_gitlab_ci_template(), ".gitlab-ci.yml"),
        _ => return Err(format!("지원하지 않는 플랫폼: {}", platform)),
    };

    let output_path = output.unwrap_or(default_path);

    // 디렉토리 생성
    if let Some(parent) = Path::new(output_path).parent() {
        fs::create_dir_all(parent).map_err(|e| format!("디렉토리 생성 실패: {}", e))?;
    }

    fs::write(output_path, &template).map_err(|e| format!("파일 저장 실패: {}", e))?;

    println!(
        "  {} {} 워크플로우 생성: {}",
        "✅".green(),
        platform,
        output_path
    );

    Ok(())
}

/// GitHub Actions 템플릿
fn generate_github_actions_template() -> String {
    r#"# GIDO CI Workflow
# https://github.com/klic-sdd/gido

name: GIDO CI

on:
  push:
    branches: [main, master]
  pull_request:
    branches: [main, master]

jobs:
  gido-check:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4

      - name: Install GIDO
        run: |
          cargo install gido || echo "Using local gido"

      - name: GIDO CI Check
        run: gido ci check

      - name: GIDO Quality Gate
        run: gido ci gate --threshold 70

      - name: Generate Report
        if: always()
        run: gido ci report --format markdown -o gido-report.md

      - name: Upload Report
        if: always()
        uses: actions/upload-artifact@v4
        with:
          name: gido-report
          path: gido-report.md

      - name: PR Comment
        if: github.event_name == 'pull_request'
        uses: actions/github-script@v7
        with:
          script: |
            const fs = require('fs');
            const report = fs.readFileSync('gido-report.md', 'utf8');
            github.rest.issues.createComment({
              issue_number: context.issue.number,
              owner: context.repo.owner,
              repo: context.repo.repo,
              body: report
            });
"#
    .to_string()
}

/// GitLab CI 템플릿
fn generate_gitlab_ci_template() -> String {
    r#"# GIDO CI Pipeline
# https://github.com/klic-sdd/gido

stages:
  - check
  - report

variables:
  GIDO_THRESHOLD: "70"

gido-check:
  stage: check
  image: rust:latest
  before_script:
    - cargo install gido || echo "Using local gido"
  script:
    - gido ci check
    - gido ci gate --threshold $GIDO_THRESHOLD
  rules:
    - if: $CI_PIPELINE_SOURCE == "merge_request_event"
    - if: $CI_COMMIT_BRANCH == $CI_DEFAULT_BRANCH

gido-report:
  stage: report
  image: rust:latest
  before_script:
    - cargo install gido || echo "Using local gido"
  script:
    - gido ci report --format markdown -o gido-report.md
  artifacts:
    paths:
      - gido-report.md
    reports:
      junit: gido-junit.xml
  rules:
    - if: $CI_PIPELINE_SOURCE == "merge_request_event"
    - if: $CI_COMMIT_BRANCH == $CI_DEFAULT_BRANCH
"#
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_overall_score() {
        let result = CiCheckResult {
            success: true,
            total_specs: 2,
            passed_specs: 2,
            failed_specs: 0,
            spec_results: Vec::new(),
            gap_results: vec![GapCheckResult {
                spec_name: "test".to_string(),
                match_rate: 80,
                direct_files: 5,
                indirect_files: 2,
                missing_requirements: Vec::new(),
            }],
            overall_score: 0,
            timestamp: String::new(),
        };

        let score = calculate_overall_score(&result);
        assert!(score > 0 && score <= 100);
    }

    #[test]
    fn ci_spec_path_rejects_traversal_names() {
        let specs_dir = Path::new("/tmp/specs");

        for spec_name in ["", "../outside", "spec/../../outside", "/tmp/outside"] {
            assert!(ci_spec_path(specs_dir, spec_name).is_err());
        }
    }

    #[test]
    fn specs_for_filter_accepts_safe_nested_names() {
        let specs_dir = Path::new("/tmp/specs");

        assert_eq!(
            specs_for_filter(specs_dir, Some("product/auth")).expect("safe spec filter"),
            vec!["product/auth".to_string()]
        );
    }

    #[test]
    fn test_generate_github_actions_template() {
        let template = generate_github_actions_template();
        assert!(template.contains("GIDO CI"));
        assert!(template.contains("gido ci check"));
    }

    #[test]
    fn test_count_requirement_number_lines() {
        let content = "1.1 First\nnot a requirement\n2.3 Second\n 3.4 Indented";

        assert_eq!(count_requirement_number_lines(content), 2);
    }

    #[test]
    fn requirement_number_line_pattern_compiles() {
        assert!(compile_ci_regex(REQUIREMENT_NUMBER_LINE_PATTERN).is_ok());
    }

    #[test]
    fn compile_ci_regex_reports_invalid_patterns() {
        let err = compile_ci_regex("(").unwrap_err();

        assert!(!err.to_string().is_empty());
    }
}
