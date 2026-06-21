//! MUSE Command Handler
//!
//! MUSE system CLI command handling

pub mod domain;
pub mod errordb;
mod feedback;
pub mod migrate;
pub mod promote;
mod search;
mod status;
mod suggest;

/// MUSE commands
#[derive(Debug, clap::Subcommand)]
pub enum MuseCommand {
    /// List MUSE memory files
    List {
        /// Show file contents preview
        #[arg(long)]
        content: bool,

        /// Output format: text or json
        #[arg(long, default_value = "text")]
        format: String,

        /// Filter by type/name fragment
        #[arg(long = "type")]
        kind: Option<String>,
    },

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
    Status {
        /// Filter by memory domain
        #[arg(long)]
        memory_domain: Option<String>,
    },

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

    /// Error Knowledge Base commands
    #[command(subcommand)]
    ErrorDb(ErrorDbCommand),

    /// Memory domain management
    #[command(subcommand)]
    Domain(DomainCommand),

    /// Promote a skill to plugin path
    Promote {
        /// Format: domain:skill-name
        spec: String,
    },

    /// Demote a skill from plugin path
    Demote {
        /// Format: domain:skill-name
        spec: String,
    },

    /// Migrate from flat to domain structure
    Migrate,

    /// Migrate from JSONL to memvid-backed storage
    MigrateMemvid {
        /// Rollback to JSONL (restore .bak files)
        #[arg(long)]
        rollback: bool,

        /// Also migrate Sponte mem.md for given track
        #[arg(long)]
        sponte_track: Option<String>,
    },
}

/// Domain management commands
#[derive(Debug, Clone, clap::Subcommand)]
pub enum DomainCommand {
    /// List all memory domains
    List,
    /// Create a new memory domain
    Create {
        /// Domain name
        name: String,
        /// Domain description
        #[arg(long, default_value = "")]
        description: String,
        /// Minimum pattern occurrences for promotion
        #[arg(long, default_value_t = 100)]
        min_occurrences: usize,
        /// Minimum confidence threshold (0.0-1.0)
        #[arg(long, default_value_t = 0.85)]
        min_confidence: f64,
    },
    /// Show domain status
    Status {
        /// Domain name
        name: String,
    },
}

/// Error KB commands
#[derive(Debug, clap::Subcommand)]
pub enum ErrorDbCommand {
    /// Track an error (called by hooks)
    Track {
        /// Tool that generated the error (Bash, Edit, etc.)
        #[arg(long)]
        tool: String,

        /// Error type (compile, test, lint, etc.) or "auto" for auto-detect
        #[arg(long, default_value = "auto")]
        r#type: Option<String>,

        /// Error message
        #[arg(long)]
        message: String,

        /// File path where error occurred
        #[arg(long)]
        file: Option<String>,

        /// Additional context (JSON or tags)
        #[arg(long)]
        context: Option<String>,
    },

    /// Suggest solutions (stdout for hooks)
    Suggest {
        /// Query string to search
        #[arg(long)]
        query: Option<String>,

        /// File path to look up recent errors
        #[arg(long)]
        file: Option<String>,

        /// Maximum number of suggestions
        #[arg(long, default_value = "3")]
        limit: usize,
    },

    /// Record error resolution
    Resolve {
        /// Error ID to resolve
        id: String,

        /// Resolution description
        #[arg(long)]
        resolution: String,
    },

    /// Analyze error patterns and generate solutions
    Analyze {
        /// Run in auto mode (minimal output)
        #[arg(long)]
        auto: bool,
    },

    /// Show error statistics
    Stats,

    /// Search error knowledge base
    Search {
        /// Search query
        query: String,
    },
}

impl MuseCommand {
    /// Execute command
    pub async fn run(self) -> Result<(), String> {
        match &self {
            MuseCommand::List {
                content,
                format,
                kind,
            } => run_list(*content, format, kind.as_deref()),

            MuseCommand::Suggest { self_correct } => suggest::run_suggest(*self_correct).await,

            MuseCommand::Suggestions => suggest::run_suggestions().await,

            MuseCommand::Accept { id } => feedback::accept_suggestion(id, None).await,

            MuseCommand::Reject { id, reason } => {
                feedback::reject_suggestion(id, reason.clone()).await
            }

            MuseCommand::Evolve { domain } => status::evolve(domain.clone()).await,

            MuseCommand::Status { memory_domain } => {
                status::show_status(memory_domain.clone()).await
            }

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

            MuseCommand::ErrorDb(cmd) => cmd.run().await,

            MuseCommand::Domain(cmd) => domain::handle_domain(cmd.clone()).await,

            MuseCommand::Promote { spec } => promote::handle_promote(spec).await,

            MuseCommand::Demote { spec } => promote::handle_demote(spec).await,

            MuseCommand::Migrate => migrate::handle_migrate().await,

            MuseCommand::MigrateMemvid {
                rollback,
                sponte_track,
            } => migrate::handle_memvid_migrate(*rollback, sponte_track.as_deref()).await,
        }
    }
}

fn run_list(show_content: bool, format: &str, kind: Option<&str>) -> Result<(), String> {
    let muse_dir = gido::gido_paths::muse_dir();
    if !muse_dir.exists() {
        println!("MUSE directory not found: {}", muse_dir.display());
        return Ok(());
    }

    let mut entries = Vec::new();
    collect_muse_files(&muse_dir, &muse_dir, kind, &mut entries)?;
    entries.sort_by_key(|entry| entry.path.clone());

    if format == "json" {
        let json = serde_json::to_string_pretty(&entries)
            .map_err(|err| format!("serialize muse list: {err}"))?;
        println!("{json}");
        return Ok(());
    }

    println!("MUSE files: {}", muse_dir.display());
    if entries.is_empty() {
        println!("  No files found");
        return Ok(());
    }

    for entry in entries {
        println!("  {} ({} bytes)", entry.path, entry.size);
        if show_content {
            if let Some(preview) = entry.preview {
                println!("    {}", preview.replace('\n', "\n    "));
            }
        }
    }

    Ok(())
}

#[derive(serde::Serialize)]
struct MuseListEntry {
    path: String,
    size: u64,
    preview: Option<String>,
}

fn collect_muse_files(
    root: &std::path::Path,
    dir: &std::path::Path,
    kind: Option<&str>,
    entries: &mut Vec<MuseListEntry>,
) -> Result<(), String> {
    for entry in std::fs::read_dir(dir).map_err(|err| format!("read muse dir: {err}"))? {
        let entry = entry.map_err(|err| format!("read muse entry: {err}"))?;
        let path = entry.path();
        let file_type = entry
            .file_type()
            .map_err(|err| format!("read muse file type: {err}"))?;

        if file_type.is_dir() {
            collect_muse_files(root, &path, kind, entries)?;
            continue;
        }
        if !file_type.is_file() {
            continue;
        }

        let relative = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        if let Some(kind) = kind {
            if !relative.contains(kind) {
                continue;
            }
        }

        let metadata = entry
            .metadata()
            .map_err(|err| format!("read muse metadata: {err}"))?;
        let preview = std::fs::read_to_string(&path)
            .ok()
            .map(|text| text.lines().take(5).collect::<Vec<_>>().join("\n"));

        entries.push(MuseListEntry {
            path: relative,
            size: metadata.len(),
            preview,
        });
    }

    Ok(())
}

impl ErrorDbCommand {
    /// Execute ErrorDb command
    pub async fn run(&self) -> Result<(), String> {
        match self {
            ErrorDbCommand::Track {
                tool,
                r#type,
                message,
                file,
                context,
            } => {
                errordb::run_track(
                    tool.clone(),
                    r#type.clone(),
                    message.clone(),
                    file.clone(),
                    context.clone(),
                )
                .await
            }
            ErrorDbCommand::Suggest { query, file, limit } => {
                errordb::run_suggest(query.clone(), file.clone(), *limit).await
            }
            ErrorDbCommand::Resolve { id, resolution } => {
                errordb::run_resolve(id.clone(), resolution.clone()).await
            }
            ErrorDbCommand::Analyze { auto } => errordb::run_analyze(*auto).await,
            ErrorDbCommand::Stats => errordb::run_stats().await,
            ErrorDbCommand::Search { query } => errordb::run_search(query.clone()).await,
        }
    }
}
