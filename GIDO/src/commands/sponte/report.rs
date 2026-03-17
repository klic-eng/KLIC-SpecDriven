//! Sponte report command

use gido::sponte::Track;

pub fn handle_report(track: Option<Track>) -> Result<(), String> {
    println!("Sponte Report");
    if let Some(t) = track {
        println!("  Track: {:?}", t);
    }
    // TODO: Implement full report generation
    Ok(())
}
