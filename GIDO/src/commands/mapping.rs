// src/commands/mapping.rs
use gido::mapping::{MappingManager, MappingFile, MappingEntry, FunctionScanner};
use clap::Subcommand;
use colored::Colorize;
use std::path::PathBuf;

#[derive(Subcommand, Clone)]
pub enum MappingAction {
    /// Add spec-to-code mapping
    Add {
        /// Spec ID (e.g., G-SFR-AUTH-001)
        spec_id: String,
        /// File path
        file: String,
        /// Optional quality rules
        #[arg(long)]
        rules: Option<Vec<String>>,
    },
    /// Remove mapping
    Remove {
        /// Spec ID
        spec_id: String,
        /// File path to remove
        file: String,
    },
    /// Synchronize mappings (verify files exist)
    Sync,
    /// Auto-scan directory for functions
    Scan {
        /// Directory to scan (default: current)
        directory: Option<PathBuf>,
    },
    /// Show mappings for a spec
    Show {
        /// Spec ID
        spec_id: String,
    },
    /// List all mappings
    List,
    /// Initialize mappings from gap analysis
    Init {
        #[arg(long)]
        from_gap: bool,
    },
    /// Analyze mapping-quality integration
    Quality {
        /// Spec ID to analyze (optional - shows all if not provided)
        spec_id: Option<String>,
        /// JSON output
        #[arg(long)]
        json: bool,
    },
}

pub fn handle_mapping(action: MappingAction) -> std::result::Result<(), String> {
    let project_root = std::env::current_dir()
        .map_err(|e| format!("Failed to get current directory: {}", e))?;

    match action {
        MappingAction::Add { spec_id, file, rules } => {
            add_mapping(&project_root, &spec_id, &file, rules)
        }
        MappingAction::Remove { spec_id, file } => {
            remove_mapping(&project_root, &spec_id, &file)
        }
        MappingAction::Sync => {
            sync_mappings(&project_root)
        }
        MappingAction::Scan { directory } => {
            scan_mappings(&project_root, directory)
        }
        MappingAction::Show { spec_id } => {
            show_mapping(&project_root, &spec_id)
        }
        MappingAction::List => {
            list_mappings(&project_root)
        }
        MappingAction::Init { from_gap } => {
            init_mappings(&project_root, from_gap)
        }
        MappingAction::Quality { spec_id, json } => {
            quality_analysis(&project_root, spec_id, json)
        }
    }
}

fn add_mapping(
    project_root: &PathBuf,
    spec_id: &str,
    file: &str,
    rules: Option<Vec<String>>,
) -> std::result::Result<(), String> {
    let manager = MappingManager::new();
    let mut mapping_file = manager.load()?;

    // Scan functions from file
    let file_path = project_root.join(file);
    let scanner = FunctionScanner::new();
    let functions = if file_path.exists() {
        scanner.scan_file(&file_path).unwrap_or_default()
    } else {
        vec![]
    };

    let entry = mapping_file.mappings.entry(spec_id.to_string())
        .or_insert_with(|| MappingEntry {
            files: vec![],
            functions: vec![],
            tests: vec![],
            quality_rules: vec![],
        });

    if !entry.files.contains(&file.to_string()) {
        entry.files.push(file.to_string());
    }

    for func in functions {
        if !entry.functions.contains(&func) {
            entry.functions.push(func);
        }
    }

    if let Some(rules) = rules {
        for rule in rules {
            if !entry.quality_rules.contains(&rule) {
                entry.quality_rules.push(rule);
            }
        }
    }

    manager.save(&mapping_file)?;

    println!("{}", "✓ Added mapping".green().bold());
    println!("  Spec: {}", spec_id.cyan());
    println!("  File: {}", file.yellow());

    Ok(())
}

fn remove_mapping(_project_root: &PathBuf, spec_id: &str, file: &str) -> std::result::Result<(), String> {
    let manager = MappingManager::new();
    let mut mapping_file = manager.load()?;

    if let Some(entry) = mapping_file.mappings.get_mut(spec_id) {
        entry.files.retain(|f| f != file);

        if entry.files.is_empty() {
            mapping_file.mappings.remove(spec_id);
        }

        manager.save(&mapping_file)?;
        println!("{}", "✓ Removed mapping".green().bold());
    } else {
        println!("{}", "⚠ Mapping not found".yellow());
    }

    Ok(())
}

fn sync_mappings(project_root: &PathBuf) -> std::result::Result<(), String> {
    let manager = MappingManager::new();
    let mapping_file = manager.load()?;

    let mut missing_files: Vec<(String, String)> = Vec::new();

    for (spec_id, entry) in &mapping_file.mappings {
        for file in &entry.files {
            let file_path = project_root.join(file);
            if !file_path.exists() {
                missing_files.push((spec_id.clone(), file.clone()));
            }
        }
    }

    if missing_files.is_empty() {
        println!("{}", "✓ All mapped files exist".green().bold());
    } else {
        println!("{}", "⚠ Missing files:".yellow().bold());
        for (spec_id, file) in missing_files {
            println!("  {} -> {}", spec_id.cyan(), file.red());
        }
    }

    Ok(())
}

fn scan_mappings(project_root: &PathBuf, directory: Option<PathBuf>) -> std::result::Result<(), String> {
    let scan_dir = directory.unwrap_or_else(|| project_root.clone());

    let scanner = FunctionScanner::new();
    let results = scanner.scan_directory(&scan_dir)?;

    println!("{}", "📊 Function Scan Results".cyan().bold());
    println!();

    for (file, functions) in results {
        println!("  {} ({})", file.as_str().yellow(), format!("{} functions", functions.len()).as_str().green());
        for func in functions.iter().take(5) {
            println!("    • {}", func);
        }
        if functions.len() > 5 {
            println!("    ... {} more", functions.len() - 5);
        }
        println!();
    }

    Ok(())
}

fn show_mapping(_project_root: &PathBuf, spec_id: &str) -> std::result::Result<(), String> {
    let manager = MappingManager::new();
    let mapping_file = manager.load()?;

    if let Some(entry) = mapping_file.mappings.get(spec_id) {
        println!("{}", format!("Mapping for {}", spec_id).cyan().bold());
        println!();
        println!("  Files: {}", format!("{}", entry.files.len()).yellow());
        for file in &entry.files {
            println!("    • {}", file);
        }

        if !entry.functions.is_empty() {
            println!();
            println!("  Functions: {}", format!("{}", entry.functions.len()).yellow());
            for func in &entry.functions {
                println!("    • {}", func);
            }
        }

        if !entry.tests.is_empty() {
            println!();
            println!("  Tests: {}", format!("{}", entry.tests.len()).yellow());
            for test in &entry.tests {
                println!("    • {}", test);
            }
        }

        if !entry.quality_rules.is_empty() {
            println!();
            println!("  Quality Rules: {}", format!("{}", entry.quality_rules.len()).yellow());
            for rule in &entry.quality_rules {
                println!("    • {}", rule);
            }
        }
    } else {
        println!("{}", format!("⚠ No mapping found for {}", spec_id).yellow());
    }

    Ok(())
}

fn list_mappings(_project_root: &PathBuf) -> std::result::Result<(), String> {
    let manager = MappingManager::new();
    let mapping_file = manager.load()?;

    if mapping_file.mappings.is_empty() {
        println!("{}", "No mappings found".yellow());
        println!("Use {} to create your first mapping", "gido mapping add".cyan());
        return Ok(());
    }

    println!("{}", "📋 Spec-to-Code Mappings".cyan().bold());
    println!();

    for (spec_id, entry) in mapping_file.mappings.iter() {
        println!("  {}", spec_id.as_str().cyan().bold());
        println!("    Files: {}", entry.files.len());
        println!("    Functions: {}", entry.functions.len());
        println!("    Rules: {}", entry.quality_rules.len());
        println!();
    }

    Ok(())
}

fn init_mappings(_project_root: &PathBuf, from_gap: bool) -> std::result::Result<(), String> {
    if from_gap {
        return Err("--from-gap not yet implemented (requires gap analysis integration)".to_string());
    }

    let manager = MappingManager::new();

    if manager.exists() {
        println!("{}", "⚠ Mapping file already exists".yellow());
        println!("Use {} to add mappings", "gido mapping add".cyan());
        return Ok(());
    }

    let mapping_file = MappingFile {
        mappings: Default::default(),
    };

    manager.save(&mapping_file)?;

    println!("{}", "✓ Initialized mapping file".green().bold());
    println!("  Location: {}", format!("{}/requirements.toml", crate::gido_paths::mappings_dir().display()).yellow());

    Ok(())
}

/// Mapping-quality integration analysis
fn quality_analysis(project_root: &PathBuf, spec_id: Option<String>, json: bool) -> std::result::Result<(), String> {
    use gido::code_quality::MappingQualityIntegrator;

    let integrator = MappingQualityIntegrator::new(project_root);

    if let Some(spec) = spec_id {
        // Analyze single spec
        if let Some(summary) = integrator.get_spec_quality(&spec)? {
            if json {
                let output = serde_json::to_string_pretty(&summary)
                    .map_err(|e| format!("Failed to serialize JSON: {}", e))?;
                println!("{}", output);
            } else {
                print_spec_quality_summary(&summary);
            }
        } else {
            println!("{}", format!("⚠ No mapping found for spec: {}", spec).yellow());
        }
    } else {
        // Generate full report
        let report = integrator.generate_report()?;

        if json {
            let output = serde_json::to_string_pretty(&report)
                .map_err(|e| format!("Failed to serialize JSON: {}", e))?;
            println!("{}", output);
        } else {
            print_mapping_quality_report(&report);
        }
    }

    Ok(())
}

/// Print mapping-quality report in table format
fn print_mapping_quality_report(report: &gido::code_quality::MappingQualityReport) {
    println!("\n{}", "═".repeat(60));
    println!("  Mapping-Quality Report");
    println!("{}", "═".repeat(60));
    println!("\nProject: {}", report.project_path);
    println!("\nStatistics:");
    println!("  Total Specs:      {}", report.total_specs);
    println!("  Total Files:      {}", report.total_files);
    println!("  Mapped Files:     {}", report.mapped_files.to_string().green());
    println!("  Unmapped Files:   {}", report.unmapped_files.to_string().yellow());
    println!("  Overall Quality:  {:.2} ({})", report.overall_quality_score, report.overall_grade);

    if !report.spec_summaries.is_empty() {
        println!("\n{}", "─".repeat(60));
        println!("  Spec Quality Summaries");
        println!("{}", "─".repeat(60));

        for spec in &report.spec_summaries {
            println!("\n  Spec: {}", spec.spec_id.cyan());
            println!("    Files:     {} / {} ({:.0}%)",
                spec.mapped_files,
                spec.total_files,
                spec.coverage * 100.0
            );
            println!("    Quality:   {:.2} ({})", spec.quality_score, spec.grade);
            println!("    Violations: {}", spec.total_violations);

            if !spec.file_summaries.is_empty() {
                println!("    Files:");
                for file in &spec.file_summaries {
                    let status = if file.violation_count == 0 {
                        "✓".green().to_string()
                    } else if file.critical_count > 0 {
                        "✗".red().to_string()
                    } else {
                        "⚠".yellow().to_string()
                    };
                    println!("      {} {} ({:.2}, {} violations)",
                        status,
                        file.path,
                        file.quality_score,
                        file.violation_count
                    );
                }
            }
        }
    }

    if !report.unmapped_with_issues.is_empty() {
        println!("\n{}", "─".repeat(60));
        println!("  Unmapped Files with Violations");
        println!("{}", "─".repeat(60));

        for unmapped in &report.unmapped_with_issues {
            println!("  ⚠ {} ({:.2}, {} violations)",
                unmapped.path.yellow(),
                unmapped.quality_score,
                unmapped.violation_count
            );
        }
    }

    println!("\n{}\n", "═".repeat(60));
}

/// Print spec quality summary
fn print_spec_quality_summary(summary: &gido::code_quality::SpecQualitySummary) {
    println!("\n{}", "═".repeat(50));
    println!("  Spec: {}", summary.spec_id.cyan());
    println!("{}", "═".repeat(50));
    println!("\nFiles: {} / {} ({:.0}%)",
        summary.mapped_files,
        summary.total_files,
        summary.coverage * 100.0
    );
    println!("Quality: {:.2} ({})", summary.quality_score, summary.grade);
    println!("Violations: {}", summary.total_violations);

    if !summary.file_summaries.is_empty() {
        println!("\nMapped Files:");
        for file in &summary.file_summaries {
            let status = if file.violation_count == 0 {
                "✓".green().to_string()
            } else if file.critical_count > 0 {
                "✗".red().to_string()
            } else {
                "⚠".yellow().to_string()
            };
            println!("  {} {} ({:.2}, {} violations)",
                status,
                file.path,
                file.quality_score,
                file.violation_count
            );
        }
    }

    println!("\n{}\n", "═".repeat(50));
}
