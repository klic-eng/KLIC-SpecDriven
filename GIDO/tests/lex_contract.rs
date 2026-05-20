use gido::gido_paths;
use gido::lex::contract::{parse_contract, serialize_contract};
use gido::lex::types::LexContract;
use tempfile::TempDir;

#[test]
fn test_parse_serialize_contract_and_contract_paths() {
    let temp_dir = TempDir::new().unwrap();
    std::fs::create_dir_all(temp_dir.path().join(".gido")).unwrap();

    let previous_gido_home = std::env::var_os("GIDO_HOME");
    std::env::set_var("GIDO_HOME", temp_dir.path());

    let input = r#"
[meta]
spec_id = "lex-enforcement"
version = "1.0.0"

[[artifacts]]
path = "GIDO/src/lex/mod.rs"
kind = "source"

[[tests]]
path = "GIDO/tests/lex_contract.rs"
kind = "integration"

[constraints]
forbidden_paths = ["/tmp"]

[whitelist]
extensions = ["rs", "toml"]
paths = ["GIDO/src", "GIDO/tests"]

[[findings]]
kind = "missing_artifact"
message = "contract missing required file"

[verification]
passed = true
summary = "initial verification"
"#;

    let contract = parse_contract(input).unwrap();
    assert_eq!(contract.meta.spec_id, "lex-enforcement");
    assert_eq!(contract.meta.version, "1.0.0");
    assert_eq!(contract.artifacts.len(), 1);
    assert_eq!(contract.artifacts[0].path, "GIDO/src/lex/mod.rs");
    assert_eq!(contract.tests.len(), 1);
    assert_eq!(contract.tests[0].kind, "integration");
    assert_eq!(contract.constraints.forbidden_paths, vec!["/tmp"]);
    assert_eq!(contract.whitelist.extensions, vec!["rs", "toml"]);
    assert_eq!(contract.findings.len(), 1);
    assert_eq!(contract.verification.summary, "initial verification");

    let serialized = serialize_contract(&contract).unwrap();
    let reparsed: LexContract = parse_contract(&serialized).unwrap();
    assert_eq!(reparsed.meta.spec_id, contract.meta.spec_id);
    assert_eq!(reparsed.artifacts[0].kind, contract.artifacts[0].kind);
    assert_eq!(reparsed.tests[0].path, contract.tests[0].path);
    assert_eq!(reparsed.findings[0].message, contract.findings[0].message);
    assert_eq!(reparsed.verification.passed, contract.verification.passed);

    assert_eq!(
        gido_paths::contracts_dir(),
        temp_dir.path().join(".gido/contracts")
    );
    assert_eq!(
        gido_paths::contract_file("lex-enforcement"),
        temp_dir.path().join(".gido/contracts/lex-enforcement.toml")
    );

    match previous_gido_home {
        Some(value) => std::env::set_var("GIDO_HOME", value),
        None => std::env::remove_var("GIDO_HOME"),
    }
}
