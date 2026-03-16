use colored::Colorize;
use gido::sponte::Track;

pub fn handle_setup(track: Track) -> Result<(), String> {
    println!(
        "\n{} sponte setup --track {}",
        "▶".cyan().bold(),
        track.as_str().green()
    );
    eprintln!("setup: not yet implemented");
    Ok(())
}
