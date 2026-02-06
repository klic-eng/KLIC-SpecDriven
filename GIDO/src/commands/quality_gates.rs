//! Quality Gates 명령어
//!
//! CI/CD 파이프라인 품질 게이트 검사

use clap::Subcommand;
use colored::Colorize;
use std::path::PathBuf;

use gido::code_quality::{QualityGate, GateConfig};

#[derive(Subcommand, Clone)]
pub enum GateAction {
    /// 품질 게이트 검사 실행 (CI/CD용)
    Check {
        /// 검사할 경로 (기본: 현재 디렉토리)
        #[arg(short, long, default_value = ".")]
        path: String,

        /// 최소 TRUST 점수 (0.0 - 1.0)
        #[arg(long)]
        min_trust: Option<f64>,

        /// 최소 테스트 커버리지 (0.0 - 1.0)
        #[arg(long)]
        min_coverage: Option<f64>,

        /// 최대 Critical 위반 수
        #[arg(long)]
        max_critical: Option<usize>,

        /// 최대 High 위반 수
        #[arg(long)]
        max_high: Option<usize>,

        /// JSON 출력 (CI 파싱용)
        #[arg(long)]
        json: bool,

        /// 실패해도 계속 진행
        #[arg(long)]
        continue_on_fail: bool,
    },
    /// 품질 게이트 설정 표시
    Config,
}

pub fn handle_gate(action: GateAction) -> Result<(), String> {
    match action {
        GateAction::Check { path, min_trust, min_coverage, max_critical, max_high, json, continue_on_fail } => {
            check_quality_gate(path, min_trust, min_coverage, max_critical, max_high, json, continue_on_fail)
        }
        GateAction::Config => {
            show_gate_config();
            Ok(())
        }
    }
}

fn check_quality_gate(
    path: String,
    min_trust: Option<f64>,
    min_coverage: Option<f64>,
    max_critical: Option<usize>,
    max_high: Option<usize>,
    json_output: bool,
    continue_on_fail: bool,
) -> Result<(), String> {
    // 기본 설정 로드
    let mut config = GateConfig::default();

    // CLI 옵션으로 설정 오버라이드
    if let Some(trust) = min_trust {
        config.min_trust_score = trust;
    }
    if let Some(coverage) = min_coverage {
        config.min_test_coverage = coverage;
    }
    if let Some(critical) = max_critical {
        config.max_critical_violations = critical;
    }
    if let Some(high) = max_high {
        config.max_high_violations = high;
    }

    let gate = QualityGate::new(config);

    println!("{}", "🔍 Running Quality Gate...".cyan().bold());

    let result = if json_output {
        gate.evaluate_for_ci(&path).map_err(|e| e.to_string())?
    } else {
        gate.print_report(&path).map_err(|e| e.to_string())?;
        gate.evaluate_project(&path).map_err(|e| e.to_string())?
    };

    // 종료 코드 결정
    if !result.passed && !continue_on_fail {
        std::process::exit(1);
    }

    Ok(())
}

fn show_gate_config() {
    let config = GateConfig::default();

    println!("{}", "📋 Quality Gate Configuration".cyan().bold());
    println!();
    println!("Default thresholds:");
    println!("  Min TRUST Score:     {:.2}", config.min_trust_score);
    println!("  Min Test Coverage:   {:.1}%", config.min_test_coverage * 100.0);
    println!("  Min Mapping Coverage:{:.1}%", config.min_mapping_coverage * 100.0);
    println!("  Max Critical Violations: {}", config.max_critical_violations);
    println!("  Max High Violations:     {}", config.max_high_violations);
    println!("  Fail on Secrets:        {}", config.fail_on_secrets);
    println!("  Allow Unmapped Files:   {}", config.allow_unmapped_files);
    println!();
    println!("Usage:");
    println!("  gido check gate check                    # Run with defaults");
    println!("  gido check gate check --min-trust 0.8    # Custom threshold");
    println!("  gido check gate check --json             # JSON output for CI");
    println!();
    println!("Exit codes:");
    println!("  0 - All checks passed");
    println!("  1 - One or more checks failed");
}
