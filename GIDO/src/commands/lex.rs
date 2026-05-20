use clap::Subcommand;

#[derive(Subcommand)]
pub enum LexAction {
    Check {
        spec: Option<String>,

        #[arg(long)]
        staged: bool,
    },
}

pub fn handle_lex(action: LexAction) -> Result<(), String> {
    match action {
        LexAction::Check { spec, staged } => {
            gido::lex::gate::run_lex_check(spec.as_deref(), staged)
        }
    }
}
