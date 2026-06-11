use crate::lex::paths::artifact_path_matches_file;
use crate::lex::types::{LexContract, LexFinding, LexFindingKind, LexVerificationReport};
use std::collections::BTreeSet;
use std::path::Path;
use syn::{Item, Visibility};

pub fn verify_rust_contract_against_source(
    contract: &LexContract,
    path: &Path,
    source: &str,
) -> LexVerificationReport {
    let parsed = match syn::parse_file(source) {
        Ok(parsed) => parsed,
        Err(error) => {
            return LexVerificationReport {
                passed: false,
                summary: format!("failed to parse rust source: {}", error),
                findings: vec![LexFinding {
                    kind: LexFindingKind::ParseError,
                    message: format!("{}: {}", path.display(), error),
                }],
            };
        }
    };

    let actual_public_functions = parsed
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Fn(function) if matches!(function.vis, Visibility::Public(_)) => {
                Some(function.sig.ident.to_string())
            }
            _ => None,
        })
        .collect::<BTreeSet<_>>();

    let expected_public_functions = contract
        .artifacts
        .iter()
        .filter(|artifact| artifact_path_matches_file(&artifact.path, path))
        .flat_map(|artifact| artifact.kind.split(','))
        .filter_map(parse_public_function_requirement)
        .collect::<BTreeSet<_>>();

    let missing = expected_public_functions
        .difference(&actual_public_functions)
        .cloned()
        .collect::<Vec<_>>();
    let overshoot = actual_public_functions
        .difference(&expected_public_functions)
        .cloned()
        .collect::<Vec<_>>();

    let mut findings = Vec::new();

    findings.extend(missing.iter().map(|name| LexFinding {
        kind: LexFindingKind::MissingPublicFunction,
        message: format!(
            "missing required public function `{}` in {}",
            name,
            path.display()
        ),
    }));

    findings.extend(overshoot.iter().map(|name| LexFinding {
        kind: LexFindingKind::PublicOvershoot,
        message: format!(
            "unexpected public function `{}` in {}",
            name,
            path.display()
        ),
    }));

    let mut summary_parts = Vec::new();
    if !missing.is_empty() {
        summary_parts.push(format!("missing public functions: {}", missing.join(", ")));
    }
    if !overshoot.is_empty() {
        summary_parts.push(format!(
            "unexpected public functions: {}",
            overshoot.join(", ")
        ));
    }

    LexVerificationReport {
        passed: findings.is_empty(),
        summary: if summary_parts.is_empty() {
            format!("verified rust public functions for {}", path.display())
        } else {
            summary_parts.join("; ")
        },
        findings,
    }
}

fn parse_public_function_requirement(kind: &str) -> Option<String> {
    kind.strip_prefix("rust:public_fn=")
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToString::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lex::types::{LexArtifact, LexConstraints, LexMeta, LexWhitelist};

    #[test]
    fn unsafe_artifact_paths_do_not_contribute_expected_functions() {
        let outside = std::env::temp_dir().join("lex-outside.rs");
        let outside = outside.to_string_lossy().to_string();
        let contract = LexContract {
            meta: LexMeta {
                spec_id: "lex-path-test".to_string(),
                version: "1.0.0".to_string(),
            },
            artifacts: vec![LexArtifact {
                path: outside.clone(),
                kind: "rust:public_fn=must_not_match".to_string(),
            }],
            tests: Vec::new(),
            constraints: LexConstraints::default(),
            whitelist: LexWhitelist::default(),
            findings: Vec::new(),
            verification: LexVerificationReport::default(),
        };

        let report = verify_rust_contract_against_source(&contract, Path::new(&outside), "");

        assert!(report.passed, "{:?}", report.findings);
    }
}
