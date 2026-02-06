//! Analyze 명령어 - 분석 (new hierarchical command)
//!
//! gap/impact → analyze migration target

use clap::Subcommand;
use colored::Colorize;

/// Analyze 액션
#[derive(Subcommand, Clone)]
pub enum AnalyzeAction {
    /// 갭 분석
    Gap {
        /// 스펙 이름
        spec: String,

        /// 분석 결과 파일 저장 경로
        #[arg(short, long)]
        output: Option<String>,

        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,
    },
    /// 영향 분석
    Impact {
        /// 스펙 이름
        spec: String,

        /// 시뮬레이션 모드 (실제 파일 수정 없이 분석만)
        #[arg(long)]
        simulate: bool,

        /// Git 비교 대상 (기본: HEAD)
        #[arg(long, default_value = "HEAD")]
        compare: String,

        /// 현재 상태만 분석 (Git 비교 없이)
        #[arg(long)]
        no_diff: bool,

        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,
    },
    /// 동기화 상태 분석
    Sync {
        /// 스펙 이름
        spec: String,
    },
    /// diff 비교
    Diff {
        /// 스펙 이름
        spec: String,

        /// 비교 대상 (기본: HEAD)
        #[arg(short, long, default_value = "HEAD")]
        base: String,

        /// 컬러 출력 (기본: true)
        #[arg(long, default_value = "true")]
        color: bool,
    },
    /// 매핑 조회
    Mapping {
        /// 특정 스펙만 조회
        spec: Option<String>,

        /// 상세 정보 표시
        #[arg(short, long)]
        verbose: bool,
    },
    /// 리버스 엔지니어링
    Reverse {
        /// 스캔할 경로
        #[arg(default_value = "src")]
        path: String,
    },
}

/// Analyze 명령어 핸들러
pub fn handle_analyze(action: AnalyzeAction) -> Result<(), String> {
    match action {
        AnalyzeAction::Gap { spec, output, verbose } => {
            super::gap::handle_gap(super::gap::GapAction::Analyze {
                name: Some(spec),
                output,
                verbose,
            })
        }
        AnalyzeAction::Impact { spec, simulate, compare, no_diff, verbose } => {
            super::impact::handle_impact(super::impact::ImpactAction::Spec {
                name: spec,
                simulate,
                compare,
                no_diff,
                verbose,
            })
        }
        AnalyzeAction::Sync { spec } => {
            println!("  {} 동기화 분석: {}", "🔄".cyan(), spec);
            println!("  {} 이 기능은 추후 구현 예정입니다.", "ℹ".blue());
            Ok(())
        }
        AnalyzeAction::Diff { spec, base, color } => {
            super::diff::handle_diff(super::diff::DiffAction::Show {
                name: spec,
                base,
                color,
            })
        }
        AnalyzeAction::Mapping { spec, verbose: _ } => {
            // Use Show if spec provided, otherwise List
            if let Some(spec_id) = spec {
                super::mapping::handle_mapping(super::mapping::MappingAction::Show {
                    spec_id,
                })
            } else {
                super::mapping::handle_mapping(super::mapping::MappingAction::List)
            }
        }
        AnalyzeAction::Reverse { path } => {
            super::reverse::handle_reverse(super::reverse::ReverseAction::Scan {
                path,
                name: None,
                output: None,
                min_confidence: 0.5,
                english: false,
                verbose: false,
                extract_only: false,
                merge: false,
                show_domains: false,
                detailed_confidence: false,
            })
        }
    }
}
