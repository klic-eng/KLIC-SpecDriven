use gido::lex::constraints::maybe_has_forbidden_import;
use gido::lex::contract::parse_contract;
use gido::lex::gate::{classify_parse_failure, verify_contract_against_file};
use gido::lex::report::format_report;
use gido::lex::types::{
    LexArtifact, LexConstraints, LexContract, LexFinding, LexFindingKind, LexMeta,
    LexVerificationReport, LexWhitelist,
};
use std::fs;
use std::path::{Path, PathBuf};

fn fixture_path(relative: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("lex")
        .join(relative)
}

#[test]
fn gate_reports_missing_public_function_and_public_overshoot() {
    let contract_source =
        fs::read_to_string(fixture_path("rust_auth_contract.lex.toml")).expect("contract fixture");
    let source = fs::read_to_string(fixture_path("rust_auth.rs")).expect("source fixture");
    let contract = parse_contract(&contract_source).expect("contract parses");
    let target_path = fixture_path("rust_auth.rs");

    let report = verify_contract_against_file(&contract, &target_path, &source);

    assert!(!report.passed);
    assert!(report.summary.contains("missing public functions: logout"));
    assert!(report
        .summary
        .contains("unexpected public functions: health_check"));
    assert_eq!(report.findings.len(), 2);
    assert!(report.findings.iter().any(|finding| {
        finding.kind == LexFindingKind::MissingPublicFunction && finding.message.contains("logout")
    }));
    assert!(report.findings.iter().any(|finding| {
        finding.kind == LexFindingKind::PublicOvershoot && finding.message.contains("health_check")
    }));
}

#[test]
fn parse_failure_is_blocking_for_contract_target_files() {
    let contract_source =
        fs::read_to_string(fixture_path("rust_auth_contract.lex.toml")).expect("contract fixture");
    let contract = parse_contract(&contract_source).expect("contract parses");

    assert_eq!(
        classify_parse_failure(&contract, &fixture_path("rust_auth.rs")),
        "block"
    );
    assert_eq!(
        classify_parse_failure(&contract, Path::new("tests/fixtures/lex/not_listed.rs")),
        "warn"
    );
}

#[test]
fn format_report_labels_findings_by_kind() {
    let report = LexVerificationReport {
        passed: false,
        summary: "verification failed".to_string(),
        findings: vec![
            LexFinding {
                kind: LexFindingKind::MissingPublicFunction,
                message: "missing logout".to_string(),
            },
            LexFinding {
                kind: LexFindingKind::PublicOvershoot,
                message: "unexpected health_check".to_string(),
            },
            LexFinding {
                kind: LexFindingKind::ParseError,
                message: "parse failure".to_string(),
            },
        ],
    };

    let formatted = format_report(&report);

    assert!(formatted.contains("summary: verification failed"));
    assert!(formatted.contains("[missing_public_function] missing logout"));
    assert!(formatted.contains("[public_overshoot] unexpected health_check"));
    assert!(formatted.contains("[parse_error] parse failure"));
}

#[test]
fn tdd_first_is_not_claimed_as_proven_by_static_report() {
    let contract = LexContract {
        meta: LexMeta {
            spec_id: "lex-spec".to_string(),
            version: "1.0.0".to_string(),
        },
        artifacts: vec![LexArtifact {
            path: "src/lib.rs".to_string(),
            kind: "rust:public_fn=login".to_string(),
        }],
        tests: Vec::new(),
        constraints: LexConstraints::default(),
        whitelist: LexWhitelist::default(),
        findings: Vec::new(),
        verification: LexVerificationReport::default(),
    };
    let source = "pub fn login() {}";
    let path = Path::new("src/lib.rs");

    let report = verify_contract_against_file(&contract, path, source);
    let formatted = format_report(&report);

    assert!(report.passed);
    assert!(!formatted.contains("tests first proven"));
    assert!(!formatted.contains("logical correctness proven"));
    assert!(!formatted.contains("private overshoot proven"));
    assert!(!formatted.contains("verified rust public functions"));
    assert!(formatted.contains("checked rust public function surface"));
}

#[test]
fn heuristic_import_detector_matches_basic_rust_and_python_patterns() {
    let rust_source = r#"
use std::process::Command;
use crate::safe::Thing;
"#;
    let python_source = r#"
import subprocess
from subprocess import Popen
from app import service
"#;

    assert!(maybe_has_forbidden_import(
        rust_source,
        "std::process::Command"
    ));
    assert!(maybe_has_forbidden_import(python_source, "subprocess"));
    assert!(!maybe_has_forbidden_import(
        rust_source,
        "tokio::process::Command"
    ));
    assert!(!maybe_has_forbidden_import(python_source, "asyncio"));
}

#[test]
fn pre_commit_hook_runs_lex_after_sync_block() {
    let hook_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("repo root")
        .join(".gido/hooks/git/pre-commit.sh");
    let hook = fs::read_to_string(hook_path).expect("pre-commit hook source");

    let sync_add = hook
        .find("git add skills/")
        .expect("skills sync add command");
    let lex_check = hook
        .find("gido lex check --staged || exit 1")
        .expect("staged lex check");

    assert!(
        lex_check > sync_add,
        "lex check should run after the skills sync block"
    );
    assert!(hook.contains("# 3. Lex check (final staged state)"));
}

#[test]
fn pre_commit_installer_still_targets_repo_hook_source() {
    let init_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/commands/init.rs");
    let init_source = fs::read_to_string(init_path).expect("init command source");

    assert!(init_source.contains("target_dir.join(\".gido\").join(\"hooks\").join(\"git\")"));
    assert!(!init_source.contains("marketplace/plugins/gido/.claude-plugin/hooks/git"));
    assert!(!init_source.contains("marketplace/plugins/gido/hooks/git"));
}
