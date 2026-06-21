// src/commands/mapping.rs
use clap::Subcommand;
use colored::Colorize;
use gido::mapping::{
    normalize_mapping_file_path, resolve_mapping_file_path, FunctionScanner, MappingEntry,
    MappingFile, MappingManager,
};
use serde::Serialize;
use std::path::{Path, PathBuf};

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
    let project_root =
        std::env::current_dir().map_err(|e| format!("현재 디렉토리 가져오기 실패: {}", e))?;

    match action {
        MappingAction::Add {
            spec_id,
            file,
            rules,
        } => add_mapping(&project_root, &spec_id, &file, rules),
        MappingAction::Remove { spec_id, file } => remove_mapping(&project_root, &spec_id, &file),
        MappingAction::Sync => sync_mappings(&project_root),
        MappingAction::Scan { directory } => scan_mappings(&project_root, directory),
        MappingAction::Show { spec_id } => show_mapping(&project_root, &spec_id),
        MappingAction::List => list_mappings(&project_root),
        MappingAction::Init { from_gap } => init_mappings(&project_root, from_gap),
        MappingAction::Quality { spec_id, json } => quality_analysis(&project_root, spec_id, json),
    }
}

#[derive(Serialize)]
struct MappingQueryResult<'a> {
    query: &'a str,
    matches: Vec<MappingQueryMatch<'a>>,
}

#[derive(Serialize)]
struct MappingQueryMatch<'a> {
    spec_id: &'a str,
    files: &'a [String],
    functions: &'a [String],
    tests: &'a [String],
    quality_rules: &'a [String],
}

pub fn handle_mapping_query(
    spec: Option<String>,
    code: Option<String>,
    requirement: Option<String>,
    format: &str,
    output: Option<String>,
) -> std::result::Result<(), String> {
    let manager = MappingManager::new();
    let mapping_file = manager.load()?;

    let query = if let Some(spec) = spec {
        ("spec", spec)
    } else if let Some(code) = code {
        ("code", code)
    } else if let Some(requirement) = requirement {
        ("requirement", requirement)
    } else {
        ("all", String::new())
    };

    let matches = query_mapping(&mapping_file, query.0, &query.1);
    let rendered = if format == "json" {
        serde_json::to_string_pretty(&MappingQueryResult {
            query: if query.1.is_empty() {
                query.0
            } else {
                &query.1
            },
            matches,
        })
        .map_err(|err| format!("serialize mapping query: {err}"))?
    } else {
        render_mapping_query(query.0, &query.1, &matches)
    };

    if let Some(output) = output {
        std::fs::write(&output, rendered).map_err(|err| format!("write mapping output: {err}"))?;
    } else {
        println!("{rendered}");
    }

    Ok(())
}

fn query_mapping<'a>(
    mapping_file: &'a MappingFile,
    query_kind: &str,
    query: &str,
) -> Vec<MappingQueryMatch<'a>> {
    mapping_file
        .mappings
        .iter()
        .filter(|(spec_id, entry)| match query_kind {
            "spec" | "requirement" => spec_id.as_str() == query,
            "code" => {
                entry.files.iter().any(|file| file == query)
                    || entry.functions.iter().any(|function| function == query)
                    || entry.tests.iter().any(|test| test == query)
            }
            _ => true,
        })
        .map(|(spec_id, entry)| MappingQueryMatch {
            spec_id,
            files: &entry.files,
            functions: &entry.functions,
            tests: &entry.tests,
            quality_rules: &entry.quality_rules,
        })
        .collect()
}

fn render_mapping_query(
    query_kind: &str,
    query: &str,
    matches: &[MappingQueryMatch<'_>],
) -> String {
    let title = if query.is_empty() {
        "스펙-코드 매핑".to_string()
    } else {
        format!("스펙-코드 매핑: {query}")
    };
    let mut out = String::new();
    out.push_str(&title);
    out.push('\n');

    if matches.is_empty() {
        out.push_str(match query_kind {
            "code" => "해당 코드 파일/함수/테스트에 대한 매핑을 찾을 수 없습니다\n",
            "requirement" => "해당 요구사항에 대한 매핑을 찾을 수 없습니다\n",
            "spec" => "해당 스펙에 대한 매핑을 찾을 수 없습니다\n",
            _ => "매핑을 찾을 수 없습니다\n",
        });
        return out;
    }

    for matched in matches {
        out.push_str(&format!("\n{}\n", matched.spec_id));
        out.push_str(&format!("  파일: {}\n", matched.files.len()));
        for file in matched.files {
            out.push_str(&format!("    - {file}\n"));
        }
        out.push_str(&format!("  함수: {}\n", matched.functions.len()));
        for function in matched.functions {
            out.push_str(&format!("    - {function}\n"));
        }
        out.push_str(&format!("  테스트: {}\n", matched.tests.len()));
        for test in matched.tests {
            out.push_str(&format!("    - {test}\n"));
        }
        out.push_str(&format!("  품질 규칙: {}\n", matched.quality_rules.len()));
    }

    out
}

fn add_mapping(
    project_root: &Path,
    spec_id: &str,
    file: &str,
    rules: Option<Vec<String>>,
) -> std::result::Result<(), String> {
    let manager = MappingManager::new();
    let mut mapping_file = manager.load()?;
    let file = normalize_mapping_file_path(file)?;

    // Scan functions from file
    let file_path = resolve_mapping_file_path(project_root, &file)?;
    let scanner = FunctionScanner::new();
    let functions = if file_path.exists() {
        scanner.scan_file(&file_path).unwrap_or_default()
    } else {
        vec![]
    };

    let entry = mapping_file
        .mappings
        .entry(spec_id.to_string())
        .or_insert_with(|| MappingEntry {
            files: vec![],
            functions: vec![],
            tests: vec![],
            quality_rules: vec![],
        });

    if !entry.files.contains(&file) {
        entry.files.push(file.clone());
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

fn remove_mapping(
    _project_root: &Path,
    spec_id: &str,
    file: &str,
) -> std::result::Result<(), String> {
    let manager = MappingManager::new();
    let mut mapping_file = manager.load()?;
    let file = normalize_mapping_file_path(file)?;

    if let Some(entry) = mapping_file.mappings.get_mut(spec_id) {
        entry.files.retain(|f| f != &file);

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

fn sync_mappings(project_root: &Path) -> std::result::Result<(), String> {
    let manager = MappingManager::new();
    let mapping_file = manager.load()?;

    let mut missing_files: Vec<(String, String)> = Vec::new();

    for (spec_id, entry) in &mapping_file.mappings {
        for file in &entry.files {
            let Ok(file_path) = resolve_mapping_file_path(project_root, file) else {
                missing_files.push((spec_id.clone(), format!("{} (invalid path)", file)));
                continue;
            };
            if !file_path.exists() {
                missing_files.push((spec_id.clone(), file.clone()));
            }
        }
    }

    if missing_files.is_empty() {
        println!("{}", "✓ 모든 매핑된 파일이 존재합니다".green().bold());
    } else {
        println!("{}", "⚠ 누락된 파일:".yellow().bold());
        for (spec_id, file) in missing_files {
            println!("  {} -> {}", spec_id.cyan(), file.red());
        }
    }

    Ok(())
}

fn scan_mappings(
    project_root: &Path,
    directory: Option<PathBuf>,
) -> std::result::Result<(), String> {
    let scan_dir = directory.unwrap_or_else(|| project_root.to_path_buf());

    let scanner = FunctionScanner::new();
    let results = scanner.scan_directory(&scan_dir)?;

    println!("{}", "📊 함수 스캔 결과".cyan().bold());
    println!();

    for (file, functions) in results {
        println!(
            "  {} ({})",
            file.as_str().yellow(),
            format!("{}개 함수", functions.len()).as_str().green()
        );
        for func in functions.iter().take(5) {
            println!("    • {}", func);
        }
        if functions.len() > 5 {
            println!("    ... {}개 더", functions.len() - 5);
        }
        println!();
    }

    Ok(())
}

fn show_mapping(_project_root: &Path, spec_id: &str) -> std::result::Result<(), String> {
    let manager = MappingManager::new();
    let mapping_file = manager.load()?;

    if let Some(entry) = mapping_file.mappings.get(spec_id) {
        println!("{}", format!("{} 매핑", spec_id).cyan().bold());
        println!();
        println!("  파일: {}", format!("{}", entry.files.len()).yellow());
        for file in &entry.files {
            println!("    • {}", file);
        }

        if !entry.functions.is_empty() {
            println!();
            println!("  함수: {}", format!("{}", entry.functions.len()).yellow());
            for func in &entry.functions {
                println!("    • {}", func);
            }
        }

        if !entry.tests.is_empty() {
            println!();
            println!("  테스트: {}", format!("{}", entry.tests.len()).yellow());
            for test in &entry.tests {
                println!("    • {}", test);
            }
        }

        if !entry.quality_rules.is_empty() {
            println!();
            println!(
                "  품질 규칙: {}",
                format!("{}", entry.quality_rules.len()).yellow()
            );
            for rule in &entry.quality_rules {
                println!("    • {}", rule);
            }
        }
    } else {
        println!(
            "{}",
            format!("⚠ {}에 대한 매핑을 찾을 수 없습니다", spec_id).yellow()
        );
    }

    Ok(())
}

fn list_mappings(_project_root: &Path) -> std::result::Result<(), String> {
    let manager = MappingManager::new();
    let mapping_file = manager.load()?;

    if mapping_file.mappings.is_empty() {
        println!("{}", "매핑을 찾을 수 없습니다".yellow());
        println!(
            "첫 번째 매핑을 생성하려면 {} 사용",
            "gido mapping add".cyan()
        );
        return Ok(());
    }

    println!("{}", "📋 스펙-코드 매핑".cyan().bold());
    println!();

    for (spec_id, entry) in mapping_file.mappings.iter() {
        println!("  {}", spec_id.as_str().cyan().bold());
        println!("    파일: {}", entry.files.len());
        println!("    함수: {}", entry.functions.len());
        println!("    규칙: {}", entry.quality_rules.len());
        println!();
    }

    Ok(())
}

fn init_mappings(_project_root: &Path, from_gap: bool) -> std::result::Result<(), String> {
    if from_gap {
        return Err(
            "--from-gap not yet implemented (requires gap analysis integration)".to_string(),
        );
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
    println!(
        "  Location: {}",
        format!(
            "{}/requirements.toml",
            crate::gido_paths::mappings_dir().display()
        )
        .yellow()
    );

    Ok(())
}

/// Mapping-quality integration analysis
fn quality_analysis(
    project_root: &Path,
    spec_id: Option<String>,
    json: bool,
) -> std::result::Result<(), String> {
    use gido::code_quality::MappingQualityIntegrator;

    let integrator = MappingQualityIntegrator::new(project_root);

    if let Some(spec) = spec_id {
        // Analyze single spec
        if let Some(summary) = integrator.get_spec_quality(&spec)? {
            if json {
                let output = serde_json::to_string_pretty(&summary)
                    .map_err(|e| format!("JSON 직렬화 실패: {}", e))?;
                println!("{}", output);
            } else {
                print_spec_quality_summary(&summary);
            }
        } else {
            println!(
                "{}",
                format!("⚠ 스펙에 대한 매핑을 찾을 수 없습니다: {}", spec).yellow()
            );
        }
    } else {
        // Generate full report
        let report = integrator.generate_report()?;

        if json {
            let output = serde_json::to_string_pretty(&report)
                .map_err(|e| format!("JSON 직렬화 실패: {}", e))?;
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
    println!("  매핑-품질 보고서");
    println!("{}", "═".repeat(60));
    println!("\n프로젝트: {}", report.project_path);
    println!("\n통계:");
    println!("  전체 스펙:       {}", report.total_specs);
    println!("  전체 파일:       {}", report.total_files);
    println!(
        "  매핑된 파일:      {}",
        report.mapped_files.to_string().green()
    );
    println!(
        "  매핑되지 않은 파일:  {}",
        report.unmapped_files.to_string().yellow()
    );
    println!(
        "  전체 품질:       {:.2} ({})",
        report.overall_quality_score, report.overall_grade
    );

    if !report.spec_summaries.is_empty() {
        println!("\n{}", "─".repeat(60));
        println!("  스펙 품질 요약");
        println!("{}", "─".repeat(60));

        for spec in &report.spec_summaries {
            println!("\n  Spec: {}", spec.spec_id.cyan());
            println!(
                "    Files:     {} / {} ({:.0}%)",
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
                    println!(
                        "      {} {} ({:.2}, {} violations)",
                        status, file.path, file.quality_score, file.violation_count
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
            println!(
                "  ⚠ {} ({:.2}, {} violations)",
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
    println!(
        "\nFiles: {} / {} ({:.0}%)",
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
            println!(
                "  {} {} ({:.2}, {} violations)",
                status, file.path, file.quality_score, file.violation_count
            );
        }
    }

    println!("\n{}\n", "═".repeat(50));
}
