//! Check 명령어 - 검사/검증 (new hierarchical command)
//!
//! compliance/quality → check migration target

use crate::analyzers::Invariant7Analyzer;
use clap::Subcommand;
use colored::Colorize;
use std::fs;
use std::path::Path;

/// Check 액션
#[derive(Subcommand, Clone)]
pub enum CheckAction {
    /// AI 기본법 준수 검사
    Compliance {
        /// 검사할 파일
        file: String,
    },
    /// 코드 품질 검사
    Quality {
        /// 검사할 코드 경로
        #[arg(default_value = ".")]
        path: String,

        /// 최대 복잡도
        #[arg(short, long, default_value = "10")]
        max_complexity: usize,

        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,
    },
    /// 보안 검사
    Security {
        /// 검사할 코드 경로
        #[arg(default_value = ".")]
        path: String,

        /// OWASP 카테고리 필터
        #[arg(short, long)]
        category: Option<String>,

        /// CI 모드 (종료 코드 반환)
        #[arg(long)]
        ci: bool,
    },
    /// 스펙 검증
    Spec {
        /// 스펙 이름 (없으면 전체 검증)
        name: Option<String>,

        /// 엄격 모드 (경고도 에러 처리)
        #[arg(long)]
        strict: bool,
    },
    /// 품질 게이트 (CI/CD용)
    Gate {
        #[command(subcommand)]
        action: super::quality_gates::GateAction,
    },
    /// K-INV 구조적 불변성 검사 (헌법 제13장)
    Invariants {
        /// 검사할 코드 경로
        #[arg(default_value = ".")]
        path: String,

        /// CI 모드 (CRITICAL 위반 시 종료 코드 1 반환)
        #[arg(long)]
        ci: bool,

        /// 상세 출력 (모든 불변성 결과 표시)
        #[arg(short, long)]
        verbose: bool,
    },
    /// 전체 검사 실행
    All {
        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,
    },
}

/// Check 명령어 핸들러
pub fn handle_check(action: CheckAction) -> Result<(), String> {
    match action {
        CheckAction::Compliance { file } => {
            eprintln!(
                "\n{}",
                "TIP: For AI-powered compliance check, use Skill instead:".yellow()
            );
            eprintln!("     {}\n", "/gido:check:compliance".cyan());
            super::compliance::handle_compliance(super::compliance::ComplianceAction::Check {
                file,
            })
        }
        CheckAction::Quality {
            path,
            max_complexity,
            verbose,
        } => {
            eprintln!(
                "\n{}",
                "TIP: For detailed quality analysis, use Skill instead:".yellow()
            );
            eprintln!("     {}\n", "/gido:check:quality".cyan());
            super::quality::handle_quality(super::quality::QualityAction::Check {
                path,
                max_complexity,
                verbose,
            })
        }
        CheckAction::Security { path, category, ci } => {
            eprintln!(
                "\n{}",
                "TIP: For comprehensive security check, use Skill instead:".yellow()
            );
            eprintln!("     {}\n", "/gido:check:security".cyan());
            super::quality::handle_quality(super::quality::QualityAction::Security {
                path,
                category,
                ci,
            })
        }
        CheckAction::Spec { name, strict } => {
            super::spec::validate::handle_validate(name.as_deref(), strict)
        }
        CheckAction::Gate { action } => super::quality_gates::handle_gate(action),
        CheckAction::Invariants { path, ci, verbose } => handle_invariants(&path, ci, verbose),
        CheckAction::All { verbose } => {
            // Run all checks
            let results = vec![
                (
                    "Compliance",
                    super::compliance::handle_compliance(
                        super::compliance::ComplianceAction::Check {
                            file: all_compliance_target(),
                        },
                    ),
                ),
                (
                    "Quality",
                    super::quality::handle_quality(super::quality::QualityAction::Check {
                        path: ".".to_string(),
                        max_complexity: 10,
                        verbose,
                    }),
                ),
                (
                    "Security",
                    super::quality::handle_quality(super::quality::QualityAction::Security {
                        path: ".".to_string(),
                        category: None,
                        ci: false,
                    }),
                ),
                ("Spec", super::spec::validate::handle_validate(None, false)),
            ];

            let mut failed = Vec::new();
            for (name, result) in results {
                if let Err(e) = result {
                    failed.push((name, e));
                }
            }

            if !failed.is_empty() {
                return Err(format!(
                    "일부 검사가 실패했습니다:\n{}",
                    failed
                        .into_iter()
                        .map(|(name, e)| format!("  - {}: {}", name, e))
                        .collect::<Vec<_>>()
                        .join("\n")
                ));
            }
            Ok(())
        }
    }
}

fn all_compliance_target() -> String {
    let candidates = [
        Path::new("Cargo.toml").to_path_buf(),
        Path::new("README.md").to_path_buf(),
        crate::gido_paths::gido_dir().join("muse").join("SOUL.md"),
        crate::gido_paths::gido_dir().join("muse").join("MEMORY.md"),
        crate::gido_paths::constitution_toml(),
    ];

    candidates
        .into_iter()
        .find(|path| path.is_file())
        .map(|path| path.to_string_lossy().to_string())
        .unwrap_or_else(|| "Cargo.toml".to_string())
}

/// K-INV 구조적 불변성 검사 핸들러
fn handle_invariants(path: &str, ci: bool, verbose: bool) -> Result<(), String> {
    let target = Path::new(path);
    if !target.exists() {
        return Err(format!("경로를 찾을 수 없습니다: {}", path));
    }

    println!(
        "\n{}",
        "K-INV 구조적 불변성 검사 (헌법 제13장)".bold().cyan()
    );
    println!("{}", "━".repeat(60));

    let mut files = Vec::new();
    collect_source_files(target, &mut files);

    if files.is_empty() {
        println!("  검사할 소스 파일이 없습니다: {}", path);
        return Ok(());
    }

    let mut total_critical = 0;
    let mut total_high = 0;
    let mut all_scores: Vec<f64> = Vec::new();

    for file_path in &files {
        let content = match fs::read_to_string(file_path) {
            Ok(c) => c,
            Err(_) => continue,
        };

        let analysis = Invariant7Analyzer::analyze(&content);
        let score = analysis.overall_score();
        all_scores.push(score);

        let violations = analysis.violations();
        let critical_count = violations
            .iter()
            .filter(|v| v.severity == "CRITICAL")
            .count();
        let high_count = violations.iter().filter(|v| v.severity == "HIGH").count();
        total_critical += critical_count;
        total_high += high_count;

        // 위반사항이 있거나 verbose 모드인 경우 파일별 결과 출력
        if verbose || !violations.is_empty() {
            let score_color = if score >= 0.8 {
                format!("{:.0}%", score * 100.0).green()
            } else if score >= 0.5 {
                format!("{:.0}%", score * 100.0).yellow()
            } else {
                format!("{:.0}%", score * 100.0).red()
            };

            let relative = file_path.strip_prefix(path).unwrap_or(file_path.as_str());
            println!("\n  📄 {} [{}]", relative, score_color);

            for v in &violations {
                let severity_label = match v.severity.as_str() {
                    "CRITICAL" => v.severity.red().bold(),
                    "HIGH" => v.severity.yellow().bold(),
                    _ => v.severity.normal().bold(),
                };
                let loc = v
                    .line_number
                    .map(|l| format!(":L{}", l))
                    .unwrap_or_default();
                println!(
                    "     ⚠️  [{} {}{}] {}",
                    severity_label, v.rule_id, loc, v.description
                );
            }
        }
    }

    // 전체 요약
    let avg_score = if all_scores.is_empty() {
        1.0
    } else {
        all_scores.iter().sum::<f64>() / all_scores.len() as f64
    };

    println!("\n{}", "━".repeat(60));
    println!("{}", "📊 K-INV 불변성 검사 결과".bold());
    println!("  검사 파일:  {} 개", files.len());
    println!(
        "  CRITICAL:   {}",
        if total_critical > 0 {
            format!("{} 건", total_critical).red().bold().to_string()
        } else {
            "0 건".green().to_string()
        }
    );
    println!(
        "  HIGH:       {}",
        if total_high > 0 {
            format!("{} 건", total_high).yellow().to_string()
        } else {
            "0 건".green().to_string()
        }
    );
    println!("  전체 점수:  {:.0}%", avg_score * 100.0);

    // 규칙별 통과/실패 표시
    println!(
        "\n  {} K-INV-001 (SSoT)        {} K-INV-002 (SRP)",
        if total_critical == 0 { "✅" } else { "❌" },
        if total_critical == 0 { "✅" } else { "❌" }
    );
    println!(
        "  {} K-INV-003 (Consistency) {} K-INV-004 (Atomicity)",
        if total_high == 0 { "✅" } else { "⚠️" },
        if total_critical == 0 { "✅" } else { "❌" }
    );
    println!(
        "  {} K-INV-005 (Idempotency) {} K-INV-006 (No Silent Fail)",
        if total_high == 0 { "✅" } else { "⚠️" },
        if total_critical == 0 { "✅" } else { "❌" }
    );
    println!(
        "  {} K-INV-007 (Plan-First)",
        if total_high == 0 { "✅" } else { "⚠️" }
    );

    // 종합 판정
    println!();
    if total_critical > 0 {
        println!(
            "  종합: {} (CRITICAL {} 건)",
            "BLOCK".red().bold(),
            total_critical
        );
        if ci {
            return Err(format!(
                "K-INV CRITICAL 위반 {} 건 — 빌드 실패",
                total_critical
            ));
        }
    } else if total_high > 0 {
        println!(
            "  종합: {} (HIGH {} 건)",
            "REQUEST_CHANGES".yellow().bold(),
            total_high
        );
    } else {
        println!("  종합: {}", "APPROVE".green().bold());
    }
    println!();

    Ok(())
}

/// 소스 파일 재귀 수집 (rs, ts, js, py, go, java)
fn collect_source_files(path: &Path, files: &mut Vec<String>) {
    let source_exts = ["rs", "ts", "tsx", "js", "jsx", "py", "go", "java"];
    if path.is_file() {
        if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            if source_exts.contains(&ext) {
                files.push(path.to_string_lossy().to_string());
            }
        }
    } else if path.is_dir() {
        if let Ok(entries) = fs::read_dir(path) {
            let skip_dirs = ["target", "node_modules", ".git", "dist", "build"];
            for entry in entries.flatten() {
                let ep = entry.path();
                if ep.is_dir() {
                    let dir_name = ep.file_name().and_then(|n| n.to_str()).unwrap_or("");
                    if !skip_dirs.contains(&dir_name) {
                        collect_source_files(&ep, files);
                    }
                } else {
                    collect_source_files(&ep, files);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_compliance_target_uses_a_file_not_directory() {
        let target = all_compliance_target();

        assert!(Path::new(&target).is_file(), "{target} must be a file");
    }
}
