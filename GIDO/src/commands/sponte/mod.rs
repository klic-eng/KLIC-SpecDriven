pub mod query;
pub mod report;
pub mod resume;
pub mod run;
pub mod setup;
pub mod status;
pub mod strategy;

use clap::Subcommand;
use gido::sponte::Track;

#[derive(Debug, Subcommand)]
pub enum SponteAction {
    /// 인터랙티브 인터뷰 → .gido/sponte/ 구조 생성
    Setup {
        #[arg(long)]
        track: Track,
    },
    /// 실험 사이클 시작
    Run {
        #[arg(long)]
        track: Track,
        #[arg(long)]
        rounds: Option<u32>,
        #[arg(long)]
        strategy: bool,
    },
    /// 전략 사이클 1회 실행
    Strategy {
        #[arg(long)]
        track: Track,
    },
    /// session.md 읽어 이전 세션 이어받기
    Resume {
        #[arg(long)]
        track: Track,
    },
    /// 양 트랙 현재 상태 요약
    Status,
    /// 실험 히스토리 요약
    Report {
        #[arg(long)]
        track: Option<Track>,
    },
    /// 메모리 질의 (failures/confirmed/hypotheses)
    Query {
        #[arg(long)]
        track: Track,
        #[arg(long)]
        failures: bool,
        #[arg(long)]
        confirmed: bool,
        #[arg(long)]
        hypotheses: bool,
    },
}

pub fn handle_sponte(action: SponteAction) -> Result<(), String> {
    match action {
        SponteAction::Setup { track } => setup::handle_setup(track),
        SponteAction::Run {
            track,
            rounds,
            strategy,
        } => run::handle_run(track, rounds, strategy),
        SponteAction::Strategy { track } => strategy::handle_strategy(track),
        SponteAction::Resume { track } => resume::handle_resume(track),
        SponteAction::Status => status::handle_status(),
        SponteAction::Report { track } => report::handle_report(track),
        SponteAction::Query {
            track,
            failures,
            confirmed,
            hypotheses,
        } => query::handle_query(track, failures, confirmed, hypotheses),
    }
}
