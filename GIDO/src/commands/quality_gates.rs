//! Quality Gates 명령어
//!
//! CI/CD 파이프라인 품질 게이트 검사

use clap::Subcommand;
use colored::Colorize;

use gido::code_quality::{
    install_git_hooks, GateConfig, GitHook, QualityGate, ScanInterval, ScheduleConfig, Scheduler,
};
use gido::muse::self_correction::rules::ValidationContext;
use gido::muse::self_correction::SelfCorrectionEngine;

#[derive(Subcommand, Clone)]
pub enum GateAction {
    /// 품질 게이트 검사 실행 (CI/CD용)
    Check {
        /// 검사할 경로 (기본: 현재 디렉토리)
        #[arg(short, long, default_value = ".")]
        path: String,

        /// 엄격 모드 (CI/CD용: TRUST>=0.7, Coverage>=15%, Mapping>=0%)
        #[arg(long)]
        strict: bool,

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
    /// 주기적 스캔 스케줄 설정
    Schedule {
        /// 스캔 주기 (hourly, daily, weekly)
        interval: String,

        /// 스케줄 활성화
        #[arg(long)]
        enable: bool,

        /// 스캔할 경로
        #[arg(short, long, default_value = ".")]
        path: String,

        /// 스냅샷 보관 일수
        #[arg(long, default_value = "90")]
        retention_days: usize,
    },
    /// 수동 품질 스캔 실행 (스냅샷 저장)
    Scan {
        /// 검사할 경로 (기본: 현재 디렉토리)
        #[arg(short, long, default_value = ".")]
        path: String,
    },
    /// Git 훅 설치
    InstallHooks {
        /// pre-commit 훅 설치
        #[arg(long)]
        pre_commit: bool,

        /// pre-push 훅 설치
        #[arg(long)]
        pre_push: bool,

        /// 모든 훅 설치
        #[arg(long)]
        all: bool,
    },
    /// 품질 트렌드 조회
    Trends {
        /// 최근 N개의 스냅샷만 표시
        #[arg(short, long, default_value = "10")]
        count: usize,
    },
}

pub fn handle_gate(action: GateAction) -> Result<(), String> {
    match action {
        GateAction::Check {
            path,
            strict,
            min_trust,
            min_coverage,
            max_critical,
            max_high,
            json,
            continue_on_fail,
        } => check_quality_gate(QualityCheckOptions {
            path,
            strict,
            min_trust,
            min_coverage,
            max_critical,
            max_high,
            json_output: json,
            continue_on_fail,
        }),
        GateAction::Config => {
            show_gate_config();
            Ok(())
        }
        GateAction::Schedule {
            interval,
            enable,
            path,
            retention_days,
        } => set_schedule(interval, enable, path, retention_days),
        GateAction::Scan { path } => run_manual_scan(path),
        GateAction::InstallHooks {
            pre_commit,
            pre_push,
            all,
        } => install_hooks(pre_commit, pre_push, all),
        GateAction::Trends { count } => show_trends(count),
    }
}

/// 품질 게이트 검사 옵션
struct QualityCheckOptions {
    path: String,
    strict: bool,
    min_trust: Option<f64>,
    min_coverage: Option<f64>,
    max_critical: Option<usize>,
    max_high: Option<usize>,
    json_output: bool,
    continue_on_fail: bool,
}

fn check_quality_gate(opts: QualityCheckOptions) -> Result<(), String> {
    let QualityCheckOptions {
        path,
        strict,
        min_trust,
        min_coverage,
        max_critical,
        max_high,
        json_output,
        continue_on_fail,
    } = opts;
    // strict 모드면 엄격한 기본값, 아니면 느슨한 기본값 (시크릿만 검사)
    let mut config = if strict {
        GateConfig::strict()
    } else {
        GateConfig::default()
    };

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

    if !json_output {
        println!("{}", "🔍 Running Quality Gate...".cyan().bold());
    }

    let result = if json_output {
        gate.evaluate_for_ci(&path).map_err(|e| e.to_string())?
    } else {
        gate.print_report(&path).map_err(|e| e.to_string())?;
        gate.evaluate_project(&path).map_err(|e| e.to_string())?
    };

    // Show instructive feedback when quality gate fails
    if !json_output && !result.passed && !result.failed_checks.is_empty() {
        show_correction_guidance(&result.failed_checks, &path);
    }

    // 종료 코드 결정
    if !result.passed && !continue_on_fail {
        std::process::exit(1);
    }

    Ok(())
}

fn show_gate_config() {
    let default_config = GateConfig::default();
    let strict_config = GateConfig::strict();

    println!("{}", "📋 Quality Gate Configuration".cyan().bold());
    println!();
    println!("{}", "기본 모드 (개발용 - 시크릿만 차단):".yellow());
    println!(
        "  Min TRUST Score:     {:.2}",
        default_config.min_trust_score
    );
    println!(
        "  Min Test Coverage:   {:.1}%",
        default_config.min_test_coverage * 100.0
    );
    println!(
        "  Min Mapping Coverage:{:.1}%",
        default_config.min_mapping_coverage * 100.0
    );
    println!(
        "  Max Critical Violations: {}",
        default_config.max_critical_violations
    );
    println!(
        "  Max High Violations:     {}",
        default_config.max_high_violations
    );
    println!(
        "  Fail on Secrets:        {}",
        default_config.fail_on_secrets
    );
    println!(
        "  Allow Unmapped Files:   {}",
        default_config.allow_unmapped_files
    );
    println!();
    println!("{}", "엄격 모드 (--strict, CI/CD용):".red());
    println!(
        "  Min TRUST Score:     {:.2}",
        strict_config.min_trust_score
    );
    println!(
        "  Min Test Coverage:   {:.1}%",
        strict_config.min_test_coverage * 100.0
    );
    println!(
        "  Min Mapping Coverage:{:.1}%",
        strict_config.min_mapping_coverage * 100.0
    );
    println!(
        "  Max Critical Violations: {}",
        strict_config.max_critical_violations
    );
    println!(
        "  Max High Violations:     {}",
        strict_config.max_high_violations
    );
    println!(
        "  Fail on Secrets:        {}",
        strict_config.fail_on_secrets
    );
    println!(
        "  Allow Unmapped Files:   {}",
        strict_config.allow_unmapped_files
    );
    println!();
    println!("Usage:");
    println!("  gido check gate check                    # 기본 (시크릿만 검사)");
    println!("  gido check gate check --strict           # 엄격 모드 (CI/CD)");
    println!("  gido check gate check --min-trust 0.8    # 커스텀 임계값");
    println!("  gido check gate check --json             # JSON 출력 (CI 파싱용)");
    println!();
    println!("Exit codes:");
    println!("  0 - All checks passed");
    println!("  1 - One or more checks failed");
}

fn set_schedule(
    interval: String,
    enable: bool,
    path: String,
    retention_days: usize,
) -> Result<(), String> {
    let scan_interval = ScanInterval::parse(&interval).map_err(|e| e.to_string())?;

    let config = ScheduleConfig {
        interval: scan_interval,
        enabled: enable,
        scan_path: path,
        max_snapshot_age_days: retention_days,
    };

    Scheduler::save_config(&config).map_err(|e| e.to_string())?;

    println!("{}", "✓ Schedule configuration saved".cyan().bold());
    println!();
    println!("Current schedule:");
    println!("  Interval: {}", config.interval.as_str());
    println!("  Enabled: {}", if config.enabled { "Yes" } else { "No" });
    println!("  Scan path: {}", config.scan_path);
    println!("  Retention: {} days", config.max_snapshot_age_days);
    println!();
    println!("Note: Scheduler requires a background process. Use:");
    println!("  gido check gate scan     # Manual scan");
    println!("  Or run as a daemon/service for automatic scans");

    Ok(())
}

fn run_manual_scan(path: String) -> Result<(), String> {
    println!("{}", "🔍 Running manual quality scan...".cyan().bold());
    println!();

    let config = ScheduleConfig {
        interval: ScanInterval::Daily,
        enabled: true,
        scan_path: path,
        max_snapshot_age_days: 90,
    };

    let scheduler = Scheduler::from_config(config);
    let snapshot = scheduler.run_scan().map_err(|e| e.to_string())?;

    println!();
    println!("{}", "✓ Scan completed and snapshot saved".cyan().bold());
    println!();
    println!("Results:");
    println!("  TRUST Score:     {:.2}", snapshot.trust_score);
    println!("  Test Coverage:   {:.1}%", snapshot.test_coverage * 100.0);
    println!(
        "  Mapping Coverage:{:.1}%",
        snapshot.mapping_coverage * 100.0
    );
    println!();
    println!("Violations:");
    println!("  Critical: {}", snapshot.critical_violations);
    println!("  High:     {}", snapshot.high_violations);
    println!("  Medium:   {}", snapshot.medium_violations);
    println!("  Low:      {}", snapshot.low_violations);

    Ok(())
}

fn install_hooks(pre_commit: bool, pre_push: bool, all: bool) -> Result<(), String> {
    let mut hooks_to_install = Vec::new();

    if all || pre_commit {
        hooks_to_install.push(GitHook::PreCommit);
    }
    if all || pre_push {
        hooks_to_install.push(GitHook::PrePush);
    }

    if hooks_to_install.is_empty() {
        println!("No hooks specified. Use --all or specify hooks with --pre-commit or --pre-push");
        return Ok(());
    }

    install_git_hooks(&hooks_to_install).map_err(|e| e.to_string())?;

    println!();
    println!("{}", "✓ Git hooks installed successfully".cyan().bold());
    println!();
    println!("Installed hooks:");
    for hook in &hooks_to_install {
        println!("  - {}", hook.filename());
    }
    println!();
    println!("Note: Hooks will run before git operations.");
    println!("Use --no-verify with git command to bypass hooks temporarily.");

    Ok(())
}

fn show_trends(count: usize) -> Result<(), String> {
    let mut snapshots = Scheduler::load_snapshots().map_err(|e| e.to_string())?;

    if snapshots.is_empty() {
        println!("No quality snapshots found.");
        println!("Run 'gido check gate scan' to create the first snapshot.");
        return Ok(());
    }

    // Take the last N snapshots
    snapshots.reverse();
    snapshots.truncate(count.min(snapshots.len()));

    println!("{}", "📊 Quality Trends".cyan().bold());
    println!();

    for (idx, snapshot) in (1..).zip(snapshots.iter()) {
        // Format timestamp for display
        let datetime = snapshot.timestamp.split('T').next().unwrap_or("unknown");

        println!(
            "{}. {} | TRUST: {:.2} | Coverage: {:.1}% | Violations: C:{} H:{} M:{} L:{}",
            idx,
            datetime,
            snapshot.trust_score,
            snapshot.test_coverage * 100.0,
            snapshot.critical_violations,
            snapshot.high_violations,
            snapshot.medium_violations,
            snapshot.low_violations,
        );
    }

    println!();
    println!(
        "Total snapshots: {} (showing last {})",
        snapshots.len(),
        snapshots.len()
    );

    Ok(())
}

/// Display instructive feedback for quality gate failures
fn show_correction_guidance(failed_checks: &[gido::code_quality::FailedCheck], path: &str) {
    // Create validation context based on failed checks
    let feature_name = path.to_string();
    let mut context = ValidationContext::new(&feature_name);

    // Add test path hints based on failed checks
    if failed_checks
        .iter()
        .any(|c| c.check_name == "Test Coverage")
    {
        context = context.with_test(format!("tests/{}_test.rs", feature_name));
    }

    // Get instructive feedback from SelfCorrectionEngine
    let engine = SelfCorrectionEngine::with_gido_rules();
    let feedback_list = engine.get_feedback(&context);

    if !feedback_list.is_empty() {
        println!();
        println!("{}", "📋 Correction Guide:".green().bold());
        println!();

        for feedback in &feedback_list {
            println!("{}", feedback.format());
        }
    } else {
        // Provide generic guidance if no specific feedback available
        println!();
        println!("{}", "📋 Suggested Actions:".green().bold());
        println!();

        for check in failed_checks {
            match check.check_name.as_str() {
                "TRUST Score" => {
                    println!(
                        "  {} Improve code quality to increase TRUST score (current: {})",
                        "•".yellow(),
                        check.actual
                    );
                    println!("    - Review code for anti-patterns");
                    println!("    - Reduce cyclomatic complexity");
                    println!("    - Add documentation comments");
                }
                "Test Coverage" => {
                    println!(
                        "  {} Add more tests (current coverage: {})",
                        "•".yellow(),
                        check.actual
                    );
                    println!("    - Write unit tests for uncovered functions");
                    println!("    - Add integration tests for critical paths");
                    println!("    - Run: cargo test to verify");
                }
                "Mapping Coverage" => {
                    println!(
                        "  {} Map requirements to code (current: {})",
                        "•".yellow(),
                        check.actual
                    );
                    println!("    - Update .gido/mappings/requirements.toml");
                    println!("    - Link specs to implementation files");
                }
                "Critical Violations" | "High Violations" => {
                    println!(
                        "  {} Fix {} violations (count: {})",
                        "•".yellow(),
                        check.check_name,
                        check.actual
                    );
                    println!("    - Run: gido check quality {} --verbose", path);
                    println!("    - Address violations in order of severity");
                }
                _ => {
                    println!(
                        "  {} {}: expected {}, got {}",
                        "•".yellow(),
                        check.check_name,
                        check.expected,
                        check.actual
                    );
                }
            }
            println!();
        }
    }
}
