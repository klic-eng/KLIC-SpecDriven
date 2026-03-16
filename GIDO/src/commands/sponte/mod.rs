pub mod setup;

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
}

pub fn handle_sponte(action: SponteAction) -> Result<(), String> {
    match action {
        SponteAction::Setup { track } => setup::handle_setup(track),
        SponteAction::Run { track, rounds, strategy } => {
            let _ = (track, rounds, strategy);
            eprintln!("sponte run: not yet implemented");
            Ok(())
        }
        SponteAction::Strategy { track } => {
            let _ = track;
            eprintln!("sponte strategy: not yet implemented");
            Ok(())
        }
        SponteAction::Resume { track } => {
            let _ = track;
            eprintln!("sponte resume: not yet implemented");
            Ok(())
        }
        SponteAction::Status => {
            eprintln!("sponte status: not yet implemented");
            Ok(())
        }
        SponteAction::Report { track } => {
            let _ = track;
            eprintln!("sponte report: not yet implemented");
            Ok(())
        }
    }
}
