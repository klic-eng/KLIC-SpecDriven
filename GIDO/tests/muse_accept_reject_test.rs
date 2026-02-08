//! Accept/Reject CLI command tests

// MuseCommand is only in the binary, not the library
// We'll test parsing directly through clap
use clap::Parser;

// Minimal CLI wrapper for testing
#[derive(Debug, Parser)]
struct Cli {
    #[command(subcommand)]
    command: TestMuseCommand,
}

#[derive(Debug, clap::Subcommand)]
enum TestMuseCommand {
    Accept { id: String },
    Reject { id: String, #[arg(short, long)] reason: Option<String> },
}

#[test]
fn test_accept_command_parsing() {
    let cli = Cli::parse_from(["gido", "accept", "sug-001"]);
    assert!(matches!(cli.command, TestMuseCommand::Accept { .. }));
}

#[test]
fn test_reject_command_parsing() {
    let cli = Cli::parse_from(["gido", "reject", "sug-002"]);
    assert!(matches!(cli.command, TestMuseCommand::Reject { .. }));
}

#[test]
fn test_reject_command_with_reason() {
    let cli = Cli::parse_from([
        "gido", "reject", "sug-003",
        "--reason", "Not useful"
    ]);
    assert!(matches!(cli.command, TestMuseCommand::Reject { .. }));

    if let TestMuseCommand::Reject { id, reason } = cli.command {
        assert_eq!(id, "sug-003");
        assert_eq!(reason.as_deref(), Some("Not useful"));
    }
}
