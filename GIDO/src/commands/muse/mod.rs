//! MUSE Command Handler
//!
//! MUSE system CLI command handling

mod feedback;
mod search;
mod status;
mod suggest;

/// MUSE commands
#[derive(Debug, clap::Subcommand)]
pub enum MuseCommand {
    /// Generate suggestions from patterns
    Suggest {
        /// Enable self-correction validation (GIDO rules-based)
        #[arg(long)]
        self_correct: bool,
    },

    /// List pending suggestions
    Suggestions,

    /// Accept suggestion
    Accept {
        /// Suggestion ID
        id: String,
    },

    /// Reject suggestion
    Reject {
        /// Suggestion ID
        id: String,
        /// Rejection reason (optional)
        #[arg(short, long)]
        reason: Option<String>,
    },

    /// Generate evolution proposals
    Evolve {
        /// Filter by specific domain (optional)
        #[arg(short, long)]
        domain: Option<String>,
    },

    /// Check MUSE status
    Status,

    /// Show MUSE statistics
    Stats,

    /// Keyword search (BM25)
    Search {
        /// Search query
        query: String,
    },

    /// Semantic search (Vector)
    Vsearch {
        /// Search query
        query: String,
    },

    /// Hybrid search (Re-ranking)
    Query {
        /// Search query
        query: String,
    },

    /// Run context collection
    Collect {
        /// Specific layer only (optional)
        #[arg(short, long)]
        layer: Option<String>,

        /// Run in parallel
        #[arg(short, long)]
        parallel: bool,

        /// Clear existing context before collecting
        #[arg(short, long)]
        reset: bool,
    },

    /// Analyze observation data (pattern extraction)
    Analyze {
        /// Minimum confidence (0.0-1.0)
        #[arg(short, long, default_value = "0.5")]
        confidence: f64,

        /// Jaccard threshold
        #[arg(long, default_value = "0.3")]
        jaccard: f64,

        /// Minimum support
        #[arg(long, default_value = "2")]
        support: usize,

        /// JSON output
        #[arg(short, long)]
        json: bool,
    },
}

impl MuseCommand {
    /// Execute command
    pub async fn run(self) -> Result<(), String> {
        match &self {
            MuseCommand::Suggest { self_correct } => {
                suggest::run_suggest(*self_correct).await
            }

            MuseCommand::Suggestions => suggest::run_suggestions().await,

            MuseCommand::Accept { id } => feedback::accept_suggestion(id, None).await,

            MuseCommand::Reject { id, reason } => {
                feedback::reject_suggestion(id, reason.clone()).await
            }

            MuseCommand::Evolve { domain } => status::evolve(domain.clone()).await,

            MuseCommand::Status => status::show_status().await,

            MuseCommand::Stats => status::show_stats().await,

            MuseCommand::Search { query } => search::run_search(query).await,

            MuseCommand::Vsearch { query } => search::run_vsearch(query).await,

            MuseCommand::Query { query } => search::run_query(query).await,

            MuseCommand::Collect {
                layer,
                parallel,
                reset,
            } => suggest::run_collect(layer.clone(), *parallel, *reset).await,

            MuseCommand::Analyze {
                confidence,
                jaccard,
                support,
                json,
            } => suggest::run_analyze(*confidence, *jaccard, *support, *json).await,
        }
    }
}
