use clap::Subcommand;
use colored::Colorize;

#[derive(Debug, Subcommand)]
pub enum HarnessAction {
    /// 전제조건 게이트만 실행
    Check {
        /// 설정 파일 경로
        #[arg(long)]
        config: Option<String>,
    },
    /// 파일 SHA-256 실링
    Seal {
        /// 실링할 파일 목록 (최소 1개)
        #[arg(num_args = 1..)]
        files: Vec<String>,
    },
    /// 실링된 파일 무결성 검증
    Verify,
    /// 결과 TSV 조회
    Results,
}

pub fn handle_harness(action: HarnessAction) -> Result<(), String> {
    match action {
        HarnessAction::Check { config } => {
            let config_path = config
                .map(std::path::PathBuf::from)
                .unwrap_or_else(gido::gido_paths::harness_config_file);

            if !config_path.exists() {
                return Err(format!("설정 파일 없음: {}", config_path.display()));
            }

            let config = gido::harness::HarnessConfig::load(&config_path)?;
            let project_root = gido::gido_paths::project_root();

            println!("{} Harness 전제조건 검사", "▶".cyan());
            let report =
                gido::harness::precondition::PreconditionGate::run_all(&config, &project_root);

            for check in &report.checks {
                let icon = if check.passed {
                    "✓".green()
                } else {
                    "✗".red()
                };
                println!("  {} {}: {}", icon, check.name, check.message);
            }

            if report.passed {
                println!("\n{} 모든 전제조건 통과", "✓".green());
            } else {
                println!("\n{} {}건 전제조건 실패", "✗".red(), report.blockers.len());
                return Err("전제조건 게이트 실패".to_string());
            }

            Ok(())
        }

        HarnessAction::Seal { files } => {
            if files.is_empty() {
                return Err("실링할 파일을 지정하세요".to_string());
            }

            let project_root = gido::gido_paths::project_root();
            let paths: Vec<std::path::PathBuf> =
                files.iter().map(std::path::PathBuf::from).collect();

            println!("{} 파일 실링 중...", "▶".cyan());
            let manifest = gido::harness::seal::seal_files(&paths, &project_root)?;

            let seals_path = gido::gido_paths::harness_seals_file();
            gido::harness::seal::save_manifest(&manifest, &seals_path)?;

            println!(
                "  {} {}개 파일 실링 완료 → {}",
                "✓".green(),
                manifest.entries.len(),
                seals_path.display()
            );

            for (path, hash) in &manifest.entries {
                println!("    {} {} ({})", "·".dimmed(), path, &hash[..12]);
            }

            Ok(())
        }

        HarnessAction::Verify => {
            let seals_path = gido::gido_paths::harness_seals_file();
            if !seals_path.exists() {
                return Err("실링 매니페스트 없음 — 먼저 seal을 실행하세요".to_string());
            }

            let manifest = gido::harness::seal::load_manifest(&seals_path)?;
            let project_root = gido::gido_paths::project_root();

            println!(
                "{} 실링 무결성 검증 ({}개 파일, {} 기준)",
                "▶".cyan(),
                manifest.entries.len(),
                manifest.sealed_at
            );
            let verification = gido::harness::seal::verify_seal(&manifest, &project_root);

            if verification.intact {
                println!("  {} 모든 실링 파일 무결성 확인", "✓".green());
            } else {
                println!(
                    "  {} {}건 위반 감지:",
                    "✗".red(),
                    verification.violations.len()
                );
                for v in &verification.violations {
                    let kind = match v.kind {
                        gido::harness::seal::ViolationKind::Modified => "수정됨",
                        gido::harness::seal::ViolationKind::Deleted => "삭제됨",
                        gido::harness::seal::ViolationKind::Created => "신규 생성됨",
                    };
                    println!("    {} {} — {}", "✗".red(), v.path.display(), kind);
                }
                return Err("실링 무결성 위반".to_string());
            }

            Ok(())
        }

        HarnessAction::Results => {
            let results_path = gido::gido_paths::harness_results_file();
            if !results_path.exists() {
                println!("결과 파일 없음");
                return Ok(());
            }

            let results = gido::harness::results::load_results_tsv(&results_path)?;
            if results.is_empty() {
                println!("결과 없음");
                return Ok(());
            }

            println!("{} Harness 결과 ({}건)", "▶".cyan(), results.len());
            println!(
                "{:<5} {:<10} {:<10} {:<12} Seal",
                "Iter", "SHA", "Verdict", "Metric"
            );
            println!("{}", "─".repeat(50));

            for r in &results {
                let verdict_icon = match r.verdict.as_str() {
                    "KEEP" => "KEEP".green(),
                    "DISCARD" => "DISCARD".yellow(),
                    "CRASH" => "CRASH".red(),
                    _ => r.verdict.normal(),
                };
                let seal = if r.seal_intact {
                    "✓".green()
                } else {
                    "✗".red()
                };
                println!(
                    "{:<5} {:<10} {:<10} {:<12.4} {}",
                    r.iteration, &r.commit_sha, verdict_icon, r.metric_value, seal,
                );
            }

            Ok(())
        }
    }
}
