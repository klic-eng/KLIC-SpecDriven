//! Check 명령어 - 검사/검증 (new hierarchical command)
//!
//! compliance/quality → check migration target

use clap::Subcommand;
use colored::Colorize;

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
        CheckAction::Spec { name, strict: _ } => {
            super::spec::validate::handle_validate(name.as_deref(), false)
        }
        CheckAction::Gate { action } => super::quality_gates::handle_gate(action),
        CheckAction::All { verbose } => {
            // Run all checks
            let results = vec![
                (
                    "Compliance",
                    super::compliance::handle_compliance(
                        super::compliance::ComplianceAction::Check {
                            file: ".".to_string(),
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
