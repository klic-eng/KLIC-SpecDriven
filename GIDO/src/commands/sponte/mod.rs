pub mod compare;
pub mod query;
pub mod report;
pub mod resume;
pub mod run;
pub mod setup;
pub mod status;
pub mod strategy;
pub mod worker_cmd;

use clap::Subcommand;
use gido::sponte::Track;

#[derive(Debug, Subcommand)]
pub enum SponteAction {
    /// 인터랙티브 인터뷰 → .gido/sponte/ 구조 생성
    Setup {
        #[arg(long)]
        track: Track,
        /// 프로젝트 이름 (예: agent-harness, sejong)
        #[arg(long)]
        project: String,
    },
    /// 실험 사이클 시작
    Run {
        #[arg(long)]
        track: Track,
        /// 프로젝트 이름 (예: agent-harness, sejong)
        #[arg(long)]
        project: String,
        #[arg(long)]
        rounds: Option<u32>,
        #[arg(long)]
        strategy: bool,
        /// 병렬 워커 수 (기본 1 = 단일 실행)
        #[arg(long, default_value = "1")]
        workers: u32,
        /// Quick start: 메트릭 실행 커맨드 (setup 없이 바로 실행)
        #[arg(long)]
        command: Option<String>,
        /// Quick start: 메트릭 추출 패턴
        #[arg(long)]
        pattern: Option<String>,
        /// Quick start: 메트릭 방향 (higher_is_better / lower_is_better)
        #[arg(long)]
        direction: Option<String>,
        /// Quick start: 수정 대상 파일 (쉼표 구분)
        #[arg(long)]
        targets: Option<String>,
        /// Quick start: 목표 설명
        #[arg(long)]
        goal: Option<String>,
    },
    /// 전략 사이클 1회 실행
    Strategy {
        #[arg(long)]
        track: Track,
        /// 프로젝트 이름 (예: agent-harness, sejong)
        #[arg(long)]
        project: String,
    },
    /// session.md 읽어 이전 세션 이어받기
    Resume {
        #[arg(long)]
        track: Track,
        /// 프로젝트 이름 (예: agent-harness, sejong)
        #[arg(long)]
        project: String,
    },
    /// 양 트랙 현재 상태 요약 (모든 프로젝트 스캔)
    Status,
    /// 실험 히스토리 요약
    Report {
        #[arg(long)]
        track: Option<Track>,
        /// 프로젝트 이름 (예: agent-harness, sejong)
        #[arg(long)]
        project: Option<String>,
        /// JSONL 형식으로 출력 (iterations.jsonl 호환)
        #[arg(long)]
        jsonl: bool,
    },
    /// 메모리 질의 (failures/confirmed/hypotheses)
    Query {
        #[arg(long)]
        track: Track,
        /// 프로젝트 이름 (예: agent-harness, sejong)
        #[arg(long)]
        project: String,
        #[arg(long)]
        failures: bool,
        #[arg(long)]
        confirmed: bool,
        #[arg(long)]
        hypotheses: bool,
    },
    /// 워커 폴링 루프 실행 (parallel 모드에서 오케스트레이터가 스폰)
    Worker {
        /// 워커 ID (0부터 시작)
        #[arg(long)]
        id: u32,
        #[arg(long)]
        track: Track,
        /// 프로젝트 이름 (예: agent-harness, sejong)
        #[arg(long)]
        project: String,
    },
    /// 4그룹 비교 실행 (research on/off × memory on/off)
    Compare {
        /// 최적화 대상 이름
        #[arg(long)]
        target: String,
        /// 특정 그룹만 실행 (쉼표 구분: no-research,repo-only,repo-literature,full)
        #[arg(long)]
        groups: Option<String>,
        /// 그룹당 반복 횟수
        #[arg(long, default_value = "3")]
        repetitions: usize,
    },
    /// 비교 리포트 조회
    CompareReport {
        /// 대상 이름
        #[arg(long)]
        target: String,
    },
}

pub fn handle_sponte(action: SponteAction) -> Result<(), String> {
    match action {
        SponteAction::Setup { track, project } => setup::handle_setup(track, &project),
        SponteAction::Run {
            track,
            project,
            rounds,
            strategy,
            workers,
            command,
            pattern,
            direction,
            targets,
            goal,
        } => run::handle_run(
            track,
            &project,
            rounds,
            strategy,
            workers,
            run::QuickStartArgs {
                goal,
                command,
                pattern,
                direction,
                targets,
            },
        ),
        SponteAction::Strategy { track, project } => strategy::handle_strategy(track, &project),
        SponteAction::Resume { track, project } => resume::handle_resume(track, &project),
        SponteAction::Status => status::handle_status(),
        SponteAction::Report {
            track,
            project,
            jsonl,
        } => report::handle_report(track, project.as_deref(), jsonl),
        SponteAction::Query {
            track,
            project,
            failures,
            confirmed,
            hypotheses,
        } => query::handle_query(track, &project, failures, confirmed, hypotheses),
        SponteAction::Worker { id, track, project } => {
            worker_cmd::handle_worker(track, &project, id)
        }
        SponteAction::Compare {
            target,
            groups,
            repetitions,
        } => compare::handle_compare(&target, groups.as_deref(), repetitions),
        SponteAction::CompareReport { target } => compare::handle_compare_report(&target),
    }
}
