use colored::Colorize;
use gido::gido_paths;
use gido::sponte::scaffold::{
    CodeTrackConfig, SpecTrackConfig, TrackConfig, create_scaffold,
};
use gido::sponte::Track;

pub fn handle_setup(track: Track) -> Result<(), String> {
    println!(
        "\n{} sponte setup --track {}",
        "▶".cyan().bold(),
        track.as_str().green()
    );

    let sponte_root = gido_paths::gido_dir().join("sponte");

    let config = match track {
        Track::Code => TrackConfig::Code(CodeTrackConfig {
            target_files: vec!["src/".to_string()],
            metric_command: "cargo test".to_string(),
            extract_pattern: r"test result: ok\. (\d+) passed".to_string(),
            direction: "higher_is_better".to_string(),
            keep_threshold: 0.0,
            experiment_seconds: 120,
            strategy_interval: 30,
            frozen_files: vec![],
            constraints: vec![],
        }),
        Track::Spec => TrackConfig::Spec(SpecTrackConfig {
            target_specs: vec![".gido/specs/".to_string()],
            weights_trust_plus: 0.40,
            weights_ears: 0.30,
            weights_completeness: 0.20,
            weights_constitution: 0.10,
            keep_threshold: 0.0,
            strategy_interval: 30,
            frozen_areas: vec![],
            constraints: vec![],
        }),
    };

    create_scaffold(&sponte_root, config)?;

    println!(
        "\n{} .gido/sponte/{} 구조를 생성했습니다.",
        "✓".green().bold(),
        track.as_str()
    );
    Ok(())
}
