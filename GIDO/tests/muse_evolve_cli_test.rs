//! CLI evolve command tests

use clap::Parser;

// Minimal CLI wrapper for testing
#[derive(Debug, Parser)]
struct Cli {
    #[command(subcommand)]
    command: TestMuseCommand,
}

#[derive(Debug, clap::Subcommand)]
enum TestMuseCommand {
    Evolve {
        #[arg(short, long)]
        domain: Option<String>,
    },
}

#[test]
fn test_evolve_command() {
    let cli = Cli::parse_from(["gido", "evolve"]);
    assert!(matches!(cli.command, TestMuseCommand::Evolve { .. }));
}

#[test]
fn test_evolve_domain_command() {
    let cli = Cli::parse_from(["gido", "evolve", "--domain", "testing"]);
    assert!(matches!(cli.command, TestMuseCommand::Evolve { .. }));

    if let TestMuseCommand::Evolve { domain } = cli.command {
        assert_eq!(domain.as_deref(), Some("testing"));
    }
}
