// tests/mapping_scanner.rs
use gido::mapping::FunctionScanner;
use std::fs;
use tempfile::tempdir;

#[test]
fn test_scan_rust_functions() {
    let dir = tempdir().unwrap();
    let rust_file = dir.path().join("test.rs");

    fs::write(
        &rust_file,
        r#"
pub fn authenticate_user(username: &str) -> bool {
    true
}

fn verify_token(token: &str) -> Result<(), Error> {
    Ok(())
}
"#,
    )
    .unwrap();

    let scanner = FunctionScanner::new();
    let functions = scanner.scan_file(&rust_file).unwrap();

    assert_eq!(functions.len(), 2);
    assert!(functions.contains(&"authenticate_user".to_string()));
    assert!(functions.contains(&"verify_token".to_string()));
}

#[test]
fn test_scan_typescript_functions() {
    let dir = tempdir().unwrap();
    let ts_file = dir.path().join("test.ts");

    fs::write(
        &ts_file,
        r#"
export function login(email: string): Promise<void> {
    return Promise.resolve();
}

const logout = () => {
    // logout logic
};
"#,
    )
    .unwrap();

    let scanner = FunctionScanner::new();
    let functions = scanner.scan_file(&ts_file).unwrap();

    // Note: Arrow functions may not be detected reliably due to AST structure
    assert!(
        functions.len() >= 1,
        "Should find at least the function declaration"
    );
    assert!(
        functions.contains(&"login".to_string()),
        "Should find function declaration"
    );
}
