//! Check 명령어 - 검사/검증 (new hierarchical command)
//!
//! compliance/quality → check migration target

use clap::Subcommand;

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
            super::compliance::handle_compliance(super::compliance::ComplianceAction::Check {
                file,
            })
        }
        CheckAction::Quality { path, max_complexity, verbose } => {
            super::quality::handle_quality(super::quality::QualityAction::Check {
                path,
                max_complexity,
                verbose,
            })
        }
        CheckAction::Security { path, category, ci } => {
            super::quality::handle_quality(super::quality::QualityAction::Security {
                path,
                category,
                ci,
            })
        }
        CheckAction::Spec { name, strict } => {
            super::spec::validate::handle_validate(name.as_deref(), strict)
        }
        CheckAction::All { verbose: _ } => {
            println!("  전체 검사 실행");
            println!("  이 기능은 추후 구현 예정입니다.");
            Ok(())
        }
    }
}
