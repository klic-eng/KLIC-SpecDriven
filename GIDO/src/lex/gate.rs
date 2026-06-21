use crate::gido_paths;
use crate::lex::artifacts::verify_rust_contract_against_source;
use crate::lex::contract::parse_contract;
use crate::lex::paths::{artifact_path_matches_file, safe_artifact_file_path};
use crate::lex::report::format_report;
use crate::lex::types::{
    LexArtifact, LexContract, LexFinding, LexFindingKind, LexVerificationReport,
};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub fn run_lex_check(spec: Option<&str>, staged: bool) -> Result<(), String> {
    let contracts = load_contracts(spec)?;
    let staged_paths = if staged {
        let paths = staged_file_paths()?;
        if paths.is_empty() {
            print_lex_check_summary(0, &[]);
            return Ok(());
        }
        Some(paths)
    } else {
        None
    };
    let mut checked = 0usize;
    let mut failures = Vec::new();

    for (contract_path, contract) in contracts {
        if staged_paths.is_none() {
            for (target, error) in contract_target_errors(&contract) {
                checked += 1;
                failures.push(LexCheckFailure {
                    contract_path: contract_path.clone(),
                    target,
                    report: LexVerificationReport {
                        passed: false,
                        summary: error.clone(),
                        findings: vec![LexFinding {
                            kind: LexFindingKind::ConstraintViolation,
                            message: error,
                        }],
                    },
                });
            }
        }

        for target in contract_target_files(&contract) {
            if let Some(paths) = &staged_paths {
                if !paths.contains(&target) {
                    continue;
                }
            }
            checked += 1;

            let report = match load_target_source(&target, staged) {
                Ok(source) => verify_contract_against_file(&contract, &target, &source),
                Err(error) => LexVerificationReport {
                    passed: false,
                    summary: error.clone(),
                    findings: vec![LexFinding {
                        kind: LexFindingKind::ParseError,
                        message: error,
                    }],
                },
            };

            if !report.passed {
                failures.push(LexCheckFailure {
                    contract_path: contract_path.clone(),
                    target,
                    report,
                });
            }
        }
    }

    print_lex_check_summary(checked, &failures);

    if failures.is_empty() {
        Ok(())
    } else {
        let summaries = failures
            .iter()
            .map(|failure| failure.report.summary.to_string())
            .collect::<Vec<_>>()
            .join(" | ");
        Err(format!(
            "lex check failed: {} file(s) failed verification: {}",
            failures.len(),
            summaries
        ))
    }
}

fn staged_file_paths() -> Result<HashSet<PathBuf>, String> {
    let repo_root = repo_root();
    let output = Command::new("git")
        .args(["diff", "--cached", "--name-only", "-z"])
        .current_dir(&repo_root)
        .output()
        .map_err(|error| format!("failed to inspect staged files: {}", error))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(format!(
            "failed to inspect staged files: {}",
            if stderr.is_empty() {
                "git diff failed"
            } else {
                &stderr
            }
        ));
    }

    output
        .stdout
        .split(|byte| *byte == 0)
        .filter(|path| !path.is_empty())
        .map(|path| {
            String::from_utf8(path.to_vec())
                .map(|relative| repo_root.join(relative))
                .map_err(|error| format!("staged path is not valid utf-8: {}", error))
        })
        .collect()
}

pub fn classify_parse_failure(contract: &LexContract, path: &Path) -> &'static str {
    if contract
        .artifacts
        .iter()
        .any(|artifact| is_contract_target_file(artifact, path))
    {
        "block"
    } else {
        "warn"
    }
}

pub fn verify_contract_against_file(
    contract: &LexContract,
    path: &Path,
    source: &str,
) -> LexVerificationReport {
    if path.extension().and_then(|ext| ext.to_str()) == Some("rs") {
        let report = verify_rust_contract_against_source(contract, path, source);
        return soften_static_claims(report, path);
    }

    LexVerificationReport {
        passed: true,
        summary: format!("no verifier for {}", path.display()),
        findings: Vec::new(),
    }
}

fn load_contracts(spec: Option<&str>) -> Result<Vec<(PathBuf, LexContract)>, String> {
    match spec {
        Some(spec_id) => {
            let path = gido_paths::contract_file(spec_id);
            Ok(vec![(path.clone(), load_contract(&path)?)])
        }
        None => {
            let contracts_dir = gido_paths::contracts_dir();
            if !contracts_dir.exists() {
                return Ok(Vec::new());
            }

            let mut contract_paths = fs::read_dir(&contracts_dir)
                .map_err(|error| {
                    format!(
                        "failed to read contracts directory {}: {}",
                        contracts_dir.display(),
                        error
                    )
                })?
                .filter_map(|entry| entry.ok().map(|entry| entry.path()))
                .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("toml"))
                .collect::<Vec<_>>();
            contract_paths.sort();

            contract_paths
                .into_iter()
                .map(|path| load_contract(&path).map(|contract| (path, contract)))
                .collect()
        }
    }
}

fn load_contract(path: &Path) -> Result<LexContract, String> {
    let source = fs::read_to_string(path)
        .map_err(|error| format!("failed to read contract {}: {}", path.display(), error))?;
    parse_contract(&source)
        .map_err(|error| format!("failed to parse contract {}: {}", path.display(), error))
}

fn contract_target_files(contract: &LexContract) -> Vec<PathBuf> {
    let repo_root = repo_root();
    let mut targets = Vec::new();

    for artifact in &contract.artifacts {
        let Ok(Some(relative_path)) = safe_artifact_file_path(&artifact.path) else {
            continue;
        };

        let path = repo_root.join(relative_path);
        if target_is_inside_repo(&repo_root, &path) && !targets.contains(&path) {
            targets.push(path);
        }
    }

    targets
}

fn contract_target_errors(contract: &LexContract) -> Vec<(PathBuf, String)> {
    let repo_root = repo_root();
    let mut errors = Vec::new();

    for artifact in &contract.artifacts {
        match safe_artifact_file_path(&artifact.path) {
            Ok(Some(relative_path)) => {
                let path = repo_root.join(&relative_path);
                if !target_is_inside_repo(&repo_root, &path) {
                    errors.push((
                        path,
                        format!(
                            "unsafe lex artifact path `{}`: target resolves outside repo root",
                            artifact.path
                        ),
                    ));
                }
            }
            Ok(None) => {}
            Err(error) => errors.push((PathBuf::from(&artifact.path), error)),
        }
    }

    errors
}

fn target_is_inside_repo(repo_root: &Path, target: &Path) -> bool {
    if !target.exists() {
        return true;
    }

    let Ok(canonical_repo_root) = repo_root.canonicalize() else {
        return false;
    };
    let Ok(canonical_target) = target.canonicalize() else {
        return false;
    };

    canonical_target.starts_with(canonical_repo_root)
}

fn load_target_source(path: &Path, staged: bool) -> Result<String, String> {
    if staged {
        if let Some(source) = read_staged_file(path)? {
            return Ok(source);
        }
    }

    if !is_real_file(path) {
        return Err(format!("target is not a real file: {}", path.display()));
    }

    fs::read_to_string(path)
        .map_err(|error| format!("failed to read {}: {}", path.display(), error))
}

fn read_staged_file(path: &Path) -> Result<Option<String>, String> {
    let repo_root = repo_root();
    let relative_path = path.strip_prefix(&repo_root).map_err(|_| {
        format!(
            "{} is outside repo root {}",
            path.display(),
            repo_root.display()
        )
    })?;
    let git_path = relative_path.to_string_lossy().replace('\\', "/");

    let status = Command::new("git")
        .args(["diff", "--cached", "--name-only", "--", &git_path])
        .current_dir(&repo_root)
        .output()
        .map_err(|error| format!("failed to inspect staged file {}: {}", git_path, error))?;

    if !status.status.success() {
        let stderr = String::from_utf8_lossy(&status.stderr).trim().to_string();
        return Err(format!(
            "failed to inspect staged file {}: {}",
            git_path,
            if stderr.is_empty() {
                "git diff failed"
            } else {
                &stderr
            }
        ));
    }

    if String::from_utf8_lossy(&status.stdout).trim().is_empty() {
        return Ok(None);
    }

    let show_output = Command::new("git")
        .arg("show")
        .arg(format!(":{}", git_path))
        .current_dir(&repo_root)
        .output()
        .map_err(|error| format!("failed to read staged file {}: {}", git_path, error))?;

    if !show_output.status.success() {
        let stderr = String::from_utf8_lossy(&show_output.stderr)
            .trim()
            .to_string();
        return Err(format!(
            "failed to read staged file {}: {}",
            git_path,
            if stderr.is_empty() {
                "git show failed"
            } else {
                &stderr
            }
        ));
    }

    String::from_utf8(show_output.stdout)
        .map(Some)
        .map_err(|error| format!("staged file {} is not valid utf-8: {}", git_path, error))
}

fn repo_root() -> PathBuf {
    gido_paths::gido_dir()
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."))
}

fn is_real_file(path: &Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| metadata.file_type().is_file())
        .unwrap_or(false)
}

fn print_lex_check_summary(checked: usize, failures: &[LexCheckFailure]) {
    if failures.is_empty() {
        println!("lex check passed: checked {} file(s)", checked);
        return;
    }

    eprintln!(
        "lex check failed: {} of {} checked file(s) failed",
        failures.len(),
        checked
    );

    for failure in failures {
        eprintln!(
            "contract {} -> {}",
            failure.contract_path.display(),
            failure.target.display()
        );
        eprintln!("{}", format_report(&failure.report));
    }
}

fn soften_static_claims(report: LexVerificationReport, path: &Path) -> LexVerificationReport {
    if report.passed
        && report.summary == format!("verified rust public functions for {}", path.display())
    {
        return LexVerificationReport {
            summary: format!(
                "checked rust public function surface for {}",
                path.display()
            ),
            ..report
        };
    }

    report
}

fn is_contract_target_file(artifact: &LexArtifact, path: &Path) -> bool {
    artifact_path_matches_file(&artifact.path, path)
}

struct LexCheckFailure {
    contract_path: PathBuf,
    target: PathBuf,
    report: LexVerificationReport,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lex::types::{LexConstraints, LexMeta, LexWhitelist};

    fn contract_with_artifacts(paths: &[&str]) -> LexContract {
        LexContract {
            meta: LexMeta {
                spec_id: "lex-path-test".to_string(),
                version: "1.0.0".to_string(),
            },
            artifacts: paths
                .iter()
                .map(|path| LexArtifact {
                    path: (*path).to_string(),
                    kind: "rust:public_fn=expected".to_string(),
                })
                .collect(),
            tests: Vec::new(),
            constraints: LexConstraints::default(),
            whitelist: LexWhitelist::default(),
            findings: Vec::new(),
            verification: LexVerificationReport::default(),
        }
    }

    #[test]
    fn contract_target_files_rejects_parent_artifact_paths() {
        let contract = contract_with_artifacts(&["../outside.rs"]);

        let targets = contract_target_files(&contract);

        assert!(targets.is_empty());
    }

    #[test]
    fn contract_target_errors_report_parent_artifact_paths() {
        let contract = contract_with_artifacts(&["../outside.rs"]);

        let errors = contract_target_errors(&contract);

        assert_eq!(errors.len(), 1);
        assert!(errors[0].1.contains("unsafe lex artifact path"));
    }

    #[test]
    fn classify_parse_failure_ignores_absolute_artifact_paths() {
        let outside = std::env::temp_dir().join("lex-outside.rs");
        let outside = outside.to_string_lossy().to_string();
        let contract = contract_with_artifacts(&[&outside]);

        assert_eq!(
            classify_parse_failure(&contract, Path::new(&outside)),
            "warn"
        );
    }

    #[cfg(unix)]
    #[test]
    fn load_target_source_rejects_symlinked_file() {
        let dir = tempfile::TempDir::new().unwrap();
        let outside = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(outside.path(), "pub fn outside() {}\n").unwrap();
        let link = dir.path().join("linked.rs");
        std::os::unix::fs::symlink(outside.path(), &link).unwrap();

        assert!(load_target_source(&link, false).is_err());
    }
}
