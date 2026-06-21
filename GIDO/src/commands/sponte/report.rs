//! Sponte report command — experiment history summary
//!
//! --jsonl 옵션: GOAL.md iterations.jsonl 호환 형식으로 출력
//! 기본: 마크다운 요약 보고서

use gido::gido_paths;
use gido::sponte::memvid_beliefs::SponteStore;
use gido::sponte::results::{load_results, ExperimentResult};
use gido::sponte::track::Track;
use gido::sponte::veritas::Verdict;

fn sponte_root() -> std::path::PathBuf {
    gido_paths::gido_dir().join("sponte")
}

pub fn handle_report(
    track: Option<Track>,
    project: Option<&str>,
    jsonl: bool,
) -> Result<(), String> {
    let root = sponte_root();

    // If both track and project are specified, report on that single combination
    // If only track, scan for all projects with that track
    // If neither, scan all directories
    let entries = scan_sponte_entries(&root, track, project);

    if entries.is_empty() {
        if !jsonl {
            println!("결과 없음: 실험 기록이 없습니다.");
        }
        return Ok(());
    }

    for (t, proj) in &entries {
        let results_path = t.experiments_path(&root, proj);
        if !results_path.exists() {
            continue;
        }

        let results = load_results(&results_path)?;
        if results.is_empty() {
            continue;
        }

        if jsonl {
            print_jsonl(&results);
        } else {
            print_markdown_report(t, proj, &results, &root)?;
        }
    }

    Ok(())
}

/// Scan .gido/sponte/ for directories matching {track}-{project} pattern.
fn scan_sponte_entries(
    root: &std::path::Path,
    track_filter: Option<Track>,
    project_filter: Option<&str>,
) -> Vec<(Track, String)> {
    let mut entries = vec![];
    let read_dir = match std::fs::read_dir(root) {
        Ok(rd) => rd,
        Err(_) => return entries,
    };

    for entry in read_dir.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if !entry.path().is_dir() {
            continue;
        }

        let (track, project) = if let Some(proj) = name.strip_prefix("code-") {
            (Track::Code, proj.to_string())
        } else if let Some(proj) = name.strip_prefix("spec-") {
            (Track::Spec, proj.to_string())
        } else {
            continue;
        };

        if let Some(tf) = track_filter {
            if tf != track {
                continue;
            }
        }
        if let Some(pf) = project_filter {
            if pf != project {
                continue;
            }
        }

        entries.push((track, project));
    }

    entries.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.as_str().cmp(b.0.as_str())));
    entries
}

/// GOAL.md iterations.jsonl 호환 JSONL 출력
/// 형식: {"iteration":N,"before":X,"after":Y,"action":"...","result":"kept|reverted","note":"..."}
fn print_jsonl(results: &[ExperimentResult]) {
    // track 필드는 ExperimentResult.track에서 가져옴 (양 트랙 혼합 출력 시 구분용)
    let mut prev_value: Option<f64> = None;

    for (i, r) in results.iter().enumerate() {
        let iteration = i + 1;
        let before = prev_value.unwrap_or(0.0);
        let after = r.metric_value;
        let result_str = match r.status {
            Verdict::Keep => "kept",
            Verdict::Discard => "reverted",
            Verdict::Crash => "crashed",
        };

        let action = r
            .description
            .lines()
            .next()
            .unwrap_or(&r.description)
            .trim();

        let note = format!(
            "metric {before:.1}→{after:.1}, rq={:.2}, wasted={}, beliefs={}",
            r.reasoning_quality, r.wasted_attempts, r.belief_changes
        );

        println!(
            "{}",
            serde_json::json!({
                "iteration": iteration,
                "track": r.track,
                "before": before,
                "after": after,
                "action": action,
                "result": result_str,
                "note": note,
                "experiment_id": r.experiment_id,
                "timestamp": r.timestamp,
                "commit_hash": r.commit_hash,
            })
        );

        // before = 마지막 KEEP의 값 (GOAL.md iterations.jsonl 호환).
        // DISCARD/CRASH는 되돌려지므로 실효 baseline이 변하지 않음.
        if r.status == Verdict::Keep {
            prev_value = Some(after);
        }
    }
}

/// 마크다운 요약 보고서
fn print_markdown_report(
    track: &Track,
    project: &str,
    results: &[ExperimentResult],
    _root: &std::path::Path,
) -> Result<(), String> {
    let total = results.len();
    let kept = results.iter().filter(|r| r.status == Verdict::Keep).count();
    let discarded = results
        .iter()
        .filter(|r| r.status == Verdict::Discard)
        .count();
    let crashed = results
        .iter()
        .filter(|r| r.status == Verdict::Crash)
        .count();

    let best = results
        .iter()
        .map(|r| r.metric_value)
        .fold(f64::NEG_INFINITY, f64::max);
    let first = results.first().map(|r| r.metric_value).unwrap_or(0.0);
    let last_kept = results
        .iter()
        .rev()
        .find(|r| r.status == Verdict::Keep)
        .map(|r| r.metric_value);

    let avg_rq: f64 = if total > 0 {
        results.iter().map(|r| r.reasoning_quality).sum::<f64>() / total as f64
    } else {
        0.0
    };

    let (confirmed, rejected) = match gido_paths::sponte_memvid(track.as_str()) {
        Ok(store_path) => match SponteStore::open_or_create(store_path) {
            Ok(store) => match store.load() {
                Ok(mem) => (mem.confirmed_facts.len(), mem.rejected_hypotheses.len()),
                Err(_) => (0, 0),
            },
            Err(_) => (0, 0),
        },
        Err(_) => (0, 0),
    };

    println!("# Sponte Report — {:?} Track, Project: {}", track, project);
    println!();
    println!("## Summary");
    println!("- Total experiments: {total}");
    println!("- Kept: {kept} | Discarded: {discarded} | Crashed: {crashed}");
    println!("- First metric: {first:.2}");
    println!("- Best metric: {best:.2}");
    if let Some(lk) = last_kept {
        println!("- Last kept metric: {lk:.2}");
    }
    println!("- Avg reasoning quality: {avg_rq:.2}");
    println!("- Confirmed facts: {confirmed}");
    println!("- Rejected hypotheses: {rejected}");
    println!();
    println!("## Experiment Timeline");
    println!();
    println!("| # | Verdict | Metric | Description |");
    println!("|---|---------|--------|-------------|");

    for (i, r) in results.iter().enumerate() {
        let icon = match r.status {
            Verdict::Keep => "✓ KEEP",
            Verdict::Discard => "✗ DISC",
            Verdict::Crash => "💥 CRASH",
        };
        let desc = r
            .description
            .lines()
            .next()
            .unwrap_or(&r.description)
            .trim();
        let desc_clean = desc.replace('|', "∣"); // 마크다운 테이블 구분자 이스케이프
        let desc_short = if desc_clean.chars().count() > 60 {
            let truncated: String = desc_clean.chars().take(57).collect();
            format!("{truncated}...")
        } else {
            desc_clean
        };
        println!(
            "| {} | {} | {:.1} | {} |",
            i + 1,
            icon,
            r.metric_value,
            desc_short
        );
    }

    println!();

    Ok(())
}
