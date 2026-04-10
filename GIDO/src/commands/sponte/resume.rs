use colored::Colorize;
use gido::gido_paths;
use gido::sponte::mem::Memory;
use gido::sponte::memvid_beliefs::SponteStore;
use gido::sponte::session::Session;
use gido::sponte::Track;

pub fn handle_resume(track: Track, project: &str) -> Result<(), String> {
    let sponte_root = gido_paths::gido_dir().join("sponte");
    let session_path = track.session_path(&sponte_root, project);

    if !session_path.exists() {
        return Err(format!(
            "세션 파일이 없습니다: {}",
            session_path.display()
        ));
    }

    let session = Session::load(&session_path)?;

    println!(
        "\n{} sponte resume --track {} --project {}",
        "▶".cyan().bold(),
        track.as_str().green(),
        project.yellow()
    );
    println!("{}", "─".repeat(50).dimmed());

    println!(
        "  {} {}",
        "대상:".bold(),
        session.target.yellow()
    );
    println!(
        "  {} {}",
        "시작:".bold(),
        session.started_at
    );
    println!(
        "  {} {}",
        "실험 수:".bold(),
        session.experiments.len().to_string().cyan()
    );
    println!(
        "  {} {}",
        "최고 점수:".bold(),
        session
            .best_score
            .map(|s| format!("{s}"))
            .unwrap_or_else(|| "-".to_string())
            .green()
    );
    println!(
        "  {} {}",
        "전략 라운드:".bold(),
        session.current_strategy_round.to_string().cyan()
    );
    println!(
        "  {} {}",
        "현재 전략:".bold(),
        session.current_strategy
    );

    // Load mem.md stats from SponteStore if available
    let sponte_store_path = gido_paths::sponte_memvid(track.as_str())
        .map_err(|e| e.to_string())?;
    if sponte_store_path.exists() {
        if let Ok(sponte_store) = SponteStore::open(sponte_store_path) {
            if let Ok(mem) = sponte_store.load() {
                println!();
                println!("  {} memory.md 통계", "📋".bold());
                println!(
                    "    확정 사실: {}  |  활성 가설: {}  |  거부 가설: {}",
                    mem.confirmed_facts.len().to_string().green(),
                    mem.active_hypotheses.len().to_string().yellow(),
                    mem.rejected_hypotheses.len().to_string().red(),
                );
                println!(
                    "    나쁜 패턴: {}  |  유용 패턴: {}  |  미결 질문: {}",
                    mem.bad_patterns.len().to_string().red(),
                    mem.useful_patterns.len().to_string().green(),
                    mem.open_questions.len().to_string().yellow(),
                );
            }
        }
    }

    println!("{}", "─".repeat(50).dimmed());
    println!(
        "{}",
        "세션을 이어받아 실험을 계속하려면: gido sponte run --track <track>"
            .dimmed()
    );

    Ok(())
}
