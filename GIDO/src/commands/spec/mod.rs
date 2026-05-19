//! 스펙(기도) 관리 명령어
//!
//! EARS + RFC 2119 형식의 스펙 생성, 검증, 관리

use clap::Subcommand;

// Service Layer에서 직접 접근할 수 있도록 pub으로 변경
pub mod edit;
pub mod export;
pub mod helpers;
pub mod interactive;
pub mod list;
pub mod new;
pub mod parse;
pub mod scan;
pub mod templates; // 다른 모듈에서 헌법 템플릿 사용을 위해 pub
pub mod validate;

/// 스펙 액션
#[derive(Subcommand, Clone)]
pub enum SpecAction {
    /// 새 스펙 생성
    New {
        /// 기능명 (예: user-auth, post-editor)
        name: String,
        /// 템플릿 사용 (api, ui, batch)
        #[arg(short, long)]
        template: Option<String>,
        /// 단계별 인터랙티브 모드 (각 문서별 질문)
        #[arg(long)]
        interactive: bool,
        /// 목표 티어 (mvp, core, product, rfp)
        #[arg(long, value_parser = ["mvp", "core", "product", "rfp"])]
        tier: Option<String>,
        /// 프로젝트 스캔으로 작업 크기 자동 분류
        #[arg(long)]
        auto_classify: bool,
        /// 자동 분류 대상 경로 (기본: src/)
        #[arg(long, default_value = "src")]
        scan_path: String,
    },
    /// 스펙 검증 (EARS + RFC 2119)
    Validate {
        /// 기능명 (없으면 전체 검증)
        name: Option<String>,
        /// 엄격 모드 (경고도 오류 처리)
        #[arg(long)]
        strict: bool,
    },
    /// 스펙 목록 조회
    List {
        /// 상세 정보 표시
        #[arg(short, long)]
        verbose: bool,
        /// 필터 키워드 (스펙명 검색)
        #[arg(short, long)]
        filter: Option<String>,
    },
    /// 스펙 상태 확인
    Status {
        /// 기능명
        name: String,
    },
    /// 스펙 편집 (문서 수정)
    Edit {
        /// 기능명
        name: String,
        /// 편집할 문서 (기본: requirements)
        #[arg(short, long, default_value = "requirements")]
        file: String,
        /// 사용할 에디터 (vi, nano, code, auto)
        #[arg(short, long)]
        editor: Option<String>,
        /// 편집 후 자동 검증
        #[arg(long)]
        validate: bool,
    },
    /// 스펙 파싱 (마크다운 → JSON)
    Parse {
        /// 특정 스펙만 파싱 (없으면 전체)
        name: Option<String>,
        /// 출력 디렉토리 (기본: .gido/data)
        #[arg(short, long)]
        output: Option<String>,
    },
    /// 스펙 내보내기
    Export {
        /// 내보낼 스펙 (없으면 전체)
        name: Option<String>,
        /// 출력 형식 (json, markdown, html, csv)
        #[arg(short, long, default_value = "markdown")]
        format: String,
        /// 출력 파일
        #[arg(short, long)]
        output: Option<String>,
    },
}

/// 스펙 명령어 핸들러
pub fn handle_spec(action: SpecAction) -> Result<(), String> {
    match action {
        SpecAction::New {
            name,
            template,
            interactive,
            tier,
            auto_classify,
            scan_path,
        } => {
            if interactive {
                interactive::handle_interactive_new(
                    &name,
                    tier.as_deref(),
                    auto_classify,
                    &scan_path,
                )
            } else {
                new::handle_new(&name, template, tier.as_deref(), auto_classify, &scan_path)
            }
        }
        SpecAction::Validate { name, strict } => validate::handle_validate(name.as_deref(), strict),
        SpecAction::List { verbose, filter } => list::handle_list(verbose, filter.as_deref()),
        SpecAction::Status { name } => list::handle_status(&name),
        SpecAction::Edit {
            name,
            file,
            editor,
            validate,
        } => edit::handle_edit(&name, &file, editor, validate),
        SpecAction::Parse { name, output } => {
            let output_dir = output
                .unwrap_or_else(|| crate::gido_paths::data_dir().to_string_lossy().to_string());
            parse::handle_parse(name.as_deref(), &output_dir)
        }
        SpecAction::Export {
            name,
            format,
            output,
        } => export::handle_export(name.as_deref(), &format, output.as_deref()),
    }
}

#[cfg(test)]
mod tests {
    use super::SpecAction;
    use crate::cli::{Cli, Commands};
    use clap::Parser;

    #[test]
    fn parses_spec_new_tier_option() {
        let cli = Cli::parse_from(["gido", "spec", "new", "user-auth", "--tier", "mvp"]);

        match cli.command {
            Some(Commands::Spec {
                action: SpecAction::New { name, tier, .. },
            }) => {
                assert_eq!(name, "user-auth");
                assert_eq!(tier.as_deref(), Some("mvp"));
            }
            _ => panic!("expected spec new command"),
        }
    }
}
