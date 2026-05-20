use assert_cmd::cargo::cargo_bin_cmd;
use gido::lex::adapters::spec::build_contract_from_requirements_md;
use gido::lex::contract::parse_contract;
use predicates::prelude::*;
use std::fs;
use tempfile::tempdir;

#[test]
fn spec_adapter_builds_contract_from_frontmatter_and_requirement_ids() {
    let requirements_md = r#"---
spec_id: "lex-spec"
version: "1.2.3"
tier: "core"
---

## Context
### Related Files
- GIDO/src/lex/mod.rs

## Security
### G-SER

🟢 **[G-SFR-AUTH-001]** [MVP]
WHEN 사용자가 로그인하면,
시스템은 MUST 토큰을 발급한다

GIVEN 사용자가 유효한 자격증명을 제출하면
THEN 시스템은 토큰을 발급한다

🔵 **[G-SER-AUTH-002]** [Core]
WHEN 토큰이 만료되면,
시스템은 MUST 재인증을 요구한다

GIVEN 토큰이 만료되면
THEN 시스템은 재인증을 요구한다
"#;

    let contract = build_contract_from_requirements_md("fallback-spec", requirements_md)
        .expect("contract should build");

    assert_eq!(contract.meta.spec_id, "lex-spec");
    assert_eq!(contract.meta.version, "1.2.3");
    assert_eq!(
        contract
            .artifacts
            .iter()
            .map(|artifact| artifact.path.as_str())
            .collect::<Vec<_>>(),
        vec!["GIDO/src/lex/mod.rs", "GIDO/src/lex/mod.rs"]
    );
    assert_eq!(
        contract.artifacts.iter().map(|artifact| artifact.kind.as_str()).collect::<Vec<_>>(),
        vec![
            "requirement:requirement_id=G-SFR-AUTH-001:tier=core:max_tier=core:requirement_tier=mvp",
            "requirement:requirement_id=G-SER-AUTH-002:tier=core:max_tier=core:requirement_tier=core"
        ]
    );
    assert_eq!(
        contract
            .tests
            .iter()
            .map(|test| test.path.as_str())
            .collect::<Vec<_>>(),
        vec!["GIDO/src/lex/mod.rs", "GIDO/src/lex/mod.rs"]
    );
    assert_eq!(
        contract
            .tests
            .iter()
            .map(|test| test.kind.as_str())
            .collect::<Vec<_>>(),
        vec![
            "trace:requirement_id=G-SFR-AUTH-001:tier=core:max_tier=core:requirement_tier=mvp",
            "trace:requirement_id=G-SER-AUTH-002:tier=core:max_tier=core:requirement_tier=core"
        ]
    );
    assert_eq!(
        contract.verification.summary,
        "generated from requirements.md; tier=core; max_tier=core"
    );
}

#[test]
fn spec_adapter_infers_max_tier_when_frontmatter_tier_is_absent() {
    let requirements_md = r#"---
spec_id: "lex-spec"
version: "1.2.3"
---

## Context
### Related Files
- GIDO/src/lex/mod.rs

## Security
### G-SER

🟢 **[G-SFR-AUTH-001]** [MVP]
WHEN 사용자가 로그인하면,
시스템은 MUST 토큰을 발급한다

GIVEN 사용자가 유효한 자격증명을 제출하면
THEN 시스템은 토큰을 발급한다

🟡 **[G-SER-AUTH-002]** [Product]
WHEN 관리자가 정책을 변경하면,
시스템은 MUST 감사 기록을 남긴다

GIVEN 정책이 변경되면
THEN 시스템은 감사 기록을 남긴다
"#;

    let contract = build_contract_from_requirements_md("fallback-spec", requirements_md)
        .expect("contract should build");

    assert_eq!(contract.meta.spec_id, "lex-spec");
    assert_eq!(
        contract.artifacts[0].kind,
        "requirement:requirement_id=G-SFR-AUTH-001:tier=product:max_tier=product:requirement_tier=mvp"
    );
    assert_eq!(
        contract.tests[0].kind,
        "trace:requirement_id=G-SFR-AUTH-001:tier=product:max_tier=product:requirement_tier=mvp"
    );
    assert_eq!(
        contract.verification.summary,
        "generated from requirements.md; tier=product; max_tier=product"
    );
}

#[test]
fn spec_adapter_ignores_stray_tier_words_outside_requirement_markers() {
    let requirements_md = r#"---
spec_id: "lex-spec"
version: "1.2.3"
---

## Context
This paragraph mentions core platform ideas and product direction.

## Security
### G-SER

### Notes
The product roadmap references core concepts, but this is not a requirement marker.

**[G-SFR-AUTH-001]**
Core capabilities are discussed here, but not as a tier marker.
WHEN 사용자가 로그인하면,
시스템은 MUST 토큰을 발급한다

GIVEN 사용자가 유효한 자격증명을 제출하면
THEN 시스템은 토큰을 발급한다
"#;

    let contract = build_contract_from_requirements_md("fallback-spec", requirements_md)
        .expect("contract should build");

    assert_eq!(
        contract.artifacts[0].kind,
        "requirement:requirement_id=G-SFR-AUTH-001:tier=mvp:max_tier=mvp:requirement_tier=mvp"
    );
    assert_eq!(
        contract.verification.summary,
        "generated from requirements.md; tier=mvp; max_tier=mvp"
    );
}

#[test]
fn spec_adapter_ignores_adjacent_line_stray_tier_words() {
    let requirements_md = r#"---
spec_id: "lex-spec"
version: "1.2.3"
---

## Context
### Related Files
- GIDO/src/lex/mod.rs

## Security
### G-SER

**[G-SFR-AUTH-001]**
Product rollout note only, not a requirement marker.
WHEN 사용자가 로그인하면,
시스템은 MUST 토큰을 발급한다

GIVEN 사용자가 유효한 자격증명을 제출하면
THEN 시스템은 토큰을 발급한다
"#;

    let contract = build_contract_from_requirements_md("fallback-spec", requirements_md)
        .expect("contract should build");

    assert_eq!(
        contract.artifacts[0].kind,
        "requirement:requirement_id=G-SFR-AUTH-001:tier=mvp:max_tier=mvp:requirement_tier=mvp"
    );
}

#[test]
fn spec_adapter_preserves_per_requirement_tiers_for_mixed_tier_specs() {
    let requirements_md = r#"---
spec_id: "lex-spec"
version: "1.2.3"
tier: "core"
---

## Context
### Related Files
- GIDO/src/lex/mod.rs

## Security
### G-SER

🟢 **[G-SFR-AUTH-001]** [MVP]
WHEN 사용자가 로그인하면,
시스템은 MUST 토큰을 발급한다

GIVEN 사용자가 유효한 자격증명을 제출하면
THEN 시스템은 토큰을 발급한다

🟡 **[G-SER-AUTH-002]** [Product]
WHEN 관리자가 정책을 변경하면,
시스템은 MUST 감사 기록을 남긴다

GIVEN 정책이 변경되면
THEN 시스템은 감사 기록을 남긴다
"#;

    let contract = build_contract_from_requirements_md("fallback-spec", requirements_md)
        .expect("contract should build");

    assert_eq!(
        contract.artifacts.iter().map(|artifact| artifact.kind.as_str()).collect::<Vec<_>>(),
        vec![
            "requirement:requirement_id=G-SFR-AUTH-001:tier=core:max_tier=product:requirement_tier=mvp",
            "requirement:requirement_id=G-SER-AUTH-002:tier=core:max_tier=product:requirement_tier=product"
        ]
    );
    assert_eq!(
        contract.tests.iter().map(|test| test.kind.as_str()).collect::<Vec<_>>(),
        vec![
            "trace:requirement_id=G-SFR-AUTH-001:tier=core:max_tier=product:requirement_tier=mvp",
            "trace:requirement_id=G-SER-AUTH-002:tier=core:max_tier=product:requirement_tier=product"
        ]
    );
}

#[test]
fn spec_adapter_summary_does_not_overclaim_static_proof() {
    let requirements_md = r#"---
spec_id: "lex-spec"
version: "1.2.3"
tier: "core"
---

## Context
### Related Files
- GIDO/src/lex/mod.rs

## Security
### G-SER

🟢 **[G-SFR-AUTH-001]** [MVP]
WHEN 사용자가 로그인하면,
시스템은 MUST 토큰을 발급한다

GIVEN 사용자가 유효한 자격증명을 제출하면
THEN 시스템은 토큰을 발급한다
"#;

    let contract = build_contract_from_requirements_md("fallback-spec", requirements_md)
        .expect("contract should build");

    assert!(!contract.verification.summary.contains("tests first proven"));
    assert!(!contract
        .verification
        .summary
        .contains("logical correctness proven"));
    assert!(!contract
        .verification
        .summary
        .contains("private overshoot proven"));
}

#[test]
fn validate_command_writes_contract_for_valid_spec() {
    let dir = tempdir().unwrap();
    let spec_dir = dir.path().join(".gido/specs/lex-spec");
    fs::create_dir_all(&spec_dir).unwrap();
    fs::write(
        spec_dir.join("requirements.md"),
        r#"---
spec_id: "lex-spec"
version: "2.0.0"
tier: "core"
---

## Context
### Related Files
- GIDO/src/lex/mod.rs

## Security
### G-SER

🟢 **[G-SFR-AUTH-001]** [MVP]
WHEN 사용자가 로그인하면,
THE SYSTEM MUST issue a token
GIVEN valid credentials
THEN the system issues a token
"#,
    )
    .unwrap();

    let mut cmd = cargo_bin_cmd!("gido");
    cmd.current_dir(dir.path())
        .env("GIDO_HOME", dir.path())
        .arg("spec")
        .arg("validate")
        .arg("lex-spec");
    cmd.assert().success();

    let contract_path = dir.path().join(".gido/contracts/lex-spec.toml");
    assert!(contract_path.exists());
    let contract = parse_contract(&fs::read_to_string(contract_path).unwrap()).unwrap();
    assert_eq!(contract.meta.spec_id, "lex-spec");
    assert_eq!(contract.meta.version, "2.0.0");
    assert_eq!(contract.artifacts.len(), 1);
    assert_eq!(contract.artifacts[0].path, "GIDO/src/lex/mod.rs");
    assert_eq!(
        contract.artifacts[0].kind,
        "requirement:requirement_id=G-SFR-AUTH-001:tier=core:max_tier=mvp:requirement_tier=mvp"
    );
    assert_eq!(
        contract.tests[0].kind,
        "trace:requirement_id=G-SFR-AUTH-001:tier=core:max_tier=mvp:requirement_tier=mvp"
    );
    assert_eq!(
        contract.verification.summary,
        "generated from requirements.md; tier=core; max_tier=mvp"
    );
}

#[test]
fn lex_check_command_uses_spec_generated_contract_targets() {
    let dir = tempdir().unwrap();
    let spec_dir = dir.path().join(".gido/specs/lex-spec");
    let source_dir = dir.path().join("GIDO/src/lex");
    fs::create_dir_all(&spec_dir).unwrap();
    fs::create_dir_all(&source_dir).unwrap();
    fs::write(
        spec_dir.join("requirements.md"),
        r#"---
spec_id: "lex-spec"
version: "2.0.0"
tier: "core"
---

## Context
### Related Files
- GIDO/src/lex/mod.rs

## Security
### G-SER

🟢 **[G-SFR-AUTH-001]** [MVP]
WHEN 사용자가 로그인하면,
THE SYSTEM MUST issue a token
GIVEN valid credentials
THEN the system issues a token
"#,
    )
    .unwrap();
    fs::write(source_dir.join("mod.rs"), "pub fn login() {}\n").unwrap();

    let mut validate = cargo_bin_cmd!("gido");
    validate
        .current_dir(dir.path())
        .env("GIDO_HOME", dir.path())
        .arg("spec")
        .arg("validate")
        .arg("lex-spec");
    validate.assert().success();

    let mut check = cargo_bin_cmd!("gido");
    check
        .current_dir(dir.path())
        .env("GIDO_HOME", dir.path())
        .arg("lex")
        .arg("check")
        .arg("lex-spec");
    check
        .assert()
        .failure()
        .stderr(predicate::str::contains("lex check failed"))
        .stderr(predicate::str::contains("GIDO/src/lex/mod.rs"))
        .stderr(predicate::str::contains(
            "unexpected public functions: login",
        ));
}

#[test]
fn validate_command_fails_when_selected_spec_has_no_requirements_md() {
    let dir = tempdir().unwrap();
    fs::create_dir_all(dir.path().join(".gido/specs/missing-reqs")).unwrap();

    let mut cmd = cargo_bin_cmd!("gido");
    cmd.current_dir(dir.path())
        .env("GIDO_HOME", dir.path())
        .arg("spec")
        .arg("validate")
        .arg("missing-reqs");
    cmd.assert().failure().stderr(
        predicate::str::contains("스펙 검증 실패")
            .or(predicate::str::contains("requirements.md 없음")),
    );
}

#[test]
fn validate_command_rolls_back_written_contracts_when_later_write_fails() {
    let dir = tempdir().unwrap();

    let first_spec_dir = dir.path().join(".gido/specs/a-first");
    fs::create_dir_all(&first_spec_dir).unwrap();
    fs::write(
        first_spec_dir.join("requirements.md"),
        r#"---
spec_id: "a-first"
version: "1.0.0"
tier: "mvp"
---

## Context
### Related Files
- GIDO/src/lex/mod.rs

## Security
### G-SER

🟢 **[G-SFR-AUTH-001]** [MVP]
WHEN 사용자가 로그인하면,
THE SYSTEM MUST issue a token
GIVEN valid credentials
THEN the system issues a token
"#,
    )
    .unwrap();

    let second_spec_dir = dir.path().join(".gido/specs/b-second");
    fs::create_dir_all(&second_spec_dir).unwrap();
    fs::write(
        second_spec_dir.join("requirements.md"),
        r#"---
spec_id: "b-second"
version: "1.0.0"
tier: "mvp"
---

## Context
### Related Files
- GIDO/src/lex/mod.rs

## Security
### G-SER

🟢 **[G-SFR-AUTH-002]** [MVP]
WHEN 사용자가 로그인하면,
THE SYSTEM MUST issue a token
GIVEN valid credentials
THEN the system issues a token
"#,
    )
    .unwrap();

    let mut cmd = cargo_bin_cmd!("gido");
    cmd.current_dir(dir.path())
        .env("GIDO_HOME", dir.path())
        .env("GIDO_LEX_WRITE_FAIL", "1")
        .arg("spec")
        .arg("validate");
    cmd.assert().failure().stderr(predicate::str::contains(
        "injected lex contract write failure",
    ));

    assert!(!dir.path().join(".gido/contracts/a-first.toml").exists());
    assert!(!dir.path().join(".gido/contracts/b-second.toml").exists());
}

#[test]
fn validate_command_fails_when_contract_write_fails() {
    let dir = tempdir().unwrap();
    let spec_dir = dir.path().join(".gido/specs/lex-spec");
    fs::create_dir_all(&spec_dir).unwrap();
    fs::write(
        spec_dir.join("requirements.md"),
        r#"---
spec_id: "lex-spec"
version: "1.0.0"
tier: "mvp"
---

## Context
### Related Files
- GIDO/src/lex/mod.rs

## Security
### G-SER

🟢 **[G-SFR-AUTH-001]** [MVP]
WHEN 사용자가 로그인하면,
THE SYSTEM MUST issue a token
GIVEN valid credentials
THEN the system issues a token
"#,
    )
    .unwrap();

    let mut cmd = cargo_bin_cmd!("gido");
    cmd.current_dir(dir.path())
        .env("GIDO_HOME", dir.path())
        .env("GIDO_LEX_WRITE_FAIL", "1")
        .arg("spec")
        .arg("validate")
        .arg("lex-spec");
    cmd.assert().failure().stderr(predicate::str::contains(
        "injected lex contract write failure",
    ));
}
