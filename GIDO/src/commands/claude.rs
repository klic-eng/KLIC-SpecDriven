//! Claude 스킬 명령어
//!
//! Claude Code와 통합되는 CLI 명령어

use gido::muse::claude::MuseSkill;
use anyhow::Result;
use clap::Subcommand;

/// Claude 스킬 명령어
#[derive(Subcommand)]
pub enum ClaudeCommand {
    /// Execute MUSE skill command
    Muse {
        /// Command to execute (patterns, instincts, memory, search, evolve)
        command: String,
        /// Command arguments
        #[arg(trailing_var_arg = true)]
        args: Vec<String>,
    },
    /// Inject context for current session
    InjectContext {
        /// Current query for relevance filtering
        #[arg(short, long)]
        query: Option<String>,
    },
}

impl ClaudeCommand {
    pub fn execute(self) -> Result<()> {
        match self {
            ClaudeCommand::Muse { command, args } => {
                execute_muse_command(&command, &args)
            }
            ClaudeCommand::InjectContext { query } => {
                inject_context(query.as_deref())
            }
        }
    }
}

fn execute_muse_command(command: &str, args: &[String]) -> Result<()> {
    use crate::gido_paths;

    let base_path = gido_paths::muse_dir();
    let skill = MuseSkill::new(base_path)?;

    let output = skill.execute(command, args)?;

    println!("{}", output);

    Ok(())
}

fn inject_context(query: Option<&str>) -> Result<()> {
    use crate::gido_paths;

    let base_path = gido_paths::muse_dir();
    let skill = MuseSkill::new(base_path)?;

    let output = skill.inject_context(query);

    println!("{}", output);

    Ok(())
}
