# Sponte Policy Track Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add a dedicated `policy` track to Sponte so GIDO can run measured experiments on constitution and prompt-policy text with the existing hypothesis → patch → evaluate → verdict loop.

**Architecture:** Extend the existing `Track` / scaffold / setup / run pipeline with a third track that stores its state exactly like `spec` and `code`, but only targets allowlisted policy files. Reuse the current Sponte orchestration loop and add a policy-specific scaffold, prompt constraints, and regression metric definition instead of building a new subsystem.

**Tech Stack:** Rust, clap, serde, toml, existing Sponte orchestration modules, cargo test

---

## File Structure

### Files to modify
- `GIDO/src/sponte/track.rs` — add `Track::Policy` and make per-track path helpers support the new track
- `GIDO/src/sponte/scaffold.rs` — add `PolicyTrackConfig`, `TrackConfig::Policy`, and policy-specific scaffold writers for `goal.md` and `metric.toml`
- `GIDO/src/commands/sponte/setup.rs` — extend interactive setup to support `policy` track and collect allowlisted targets / bootstrap metric commands
- `GIDO/src/commands/sponte/run.rs` — ensure the normal run path and quick-start/scaffold assumptions do not break when `track == policy`
- `GIDO/src/sponte/dispatch.rs` — add policy-specific ratio/corpus prompt constraints so the loop proposes and applies minimal textual policy patches only
- `GIDO/src/cli.rs` — update help text/examples so `gido sponte setup/run --track policy` is discoverable
- `GIDO/src/sponte/mod.rs` — export any new policy-specific modules if introduced

### Files likely to inspect while implementing
- `GIDO/src/commands/sponte/strategy.rs` — ensure strategy path reports the new track cleanly
- `GIDO/src/sponte/metric.rs` — reuse current metric config loading for policy regression scoring
- `GIDO/src/muse/context/collectors.rs` — confirm constitution and rules are already available as context inputs
- `GIDO/src/main.rs` — confirm CLI tests should target the binary instead of non-exported internal modules

### Files to create
- `GIDO/tests/sponte_policy_track_setup.rs` — integration tests for policy setup/scaffold output
- `GIDO/tests/sponte_policy_track_run.rs` — integration tests for policy track path handling and prompt constraints

---

### Task 1: Add the policy track enum and path support

**Files:**
- Modify: `GIDO/src/sponte/track.rs:5-69`
- Test: `GIDO/tests/sponte_policy_track_run.rs`

- [ ] **Step 1: Write the failing test**

```rust
use gido::sponte::Track;
use std::path::Path;

#[test]
fn policy_track_uses_policy_directory_prefix() {
    let root = Path::new("/tmp/sponte-root");
    let path = Track::Policy.base_dir(root, "ruleset");
    assert_eq!(path, root.join("policy-ruleset"));
    assert_eq!(Track::Policy.as_str(), "policy");
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test --test sponte_policy_track_run policy_track_uses_policy_directory_prefix -- --nocapture`
Expected: FAIL with a compile error because `Track::Policy` does not exist yet.

- [ ] **Step 3: Write minimal implementation**

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum, Serialize, Deserialize)]
pub enum Track {
    Spec,
    Code,
    Policy,
}

impl Track {
    pub fn as_str(&self) -> &'static str {
        match self {
            Track::Spec => "spec",
            Track::Code => "code",
            Track::Policy => "policy",
        }
    }
}
```

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test --test sponte_policy_track_run policy_track_uses_policy_directory_prefix -- --nocapture`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add GIDO/src/sponte/track.rs GIDO/tests/sponte_policy_track_run.rs
git commit -m "feat: add sponte policy track enum"
```

### Task 2: Add policy scaffold configuration

**Files:**
- Modify: `GIDO/src/sponte/scaffold.rs:1-259`
- Test: `GIDO/tests/sponte_policy_track_setup.rs`

- [ ] **Step 1: Write the failing test**

```rust
use gido::sponte::metric::GuardDef;
use gido::sponte::scaffold::{create_scaffold, PolicyTrackConfig, TrackConfig};
use tempfile::tempdir;

#[test]
fn create_scaffold_writes_policy_goal_and_metric_files() {
    let temp = tempdir().unwrap();

    let config = TrackConfig::Policy(PolicyTrackConfig {
        target_files: vec![
            ".gido/config/constitution.toml".to_string(),
            "GIDO/marketplace/plugins/gido/skills/init/SKILL.md".to_string(),
        ],
        metric_command: "cargo test --test sponte_policy_track_run".to_string(),
        extract_pattern: "(\\d+\\.?\\d*)".to_string(),
        direction: "higher_is_better".to_string(),
        keep_threshold: 0.0,
        strategy_interval: 10,
        frozen_files: vec![".gido/sponte/".to_string()],
        constraints: vec!["minimal diff only".to_string()],
        guards: Vec::<GuardDef>::new(),
    });

    create_scaffold(temp.path(), "ruleset", config).unwrap();

    let base = temp.path().join("policy-ruleset");
    let goal = std::fs::read_to_string(base.join("goal.md")).unwrap();
    let metric = std::fs::read_to_string(base.join("metric.toml")).unwrap();

    assert!(goal.contains("## 도메인\npolicy"));
    assert!(goal.contains("constitution.toml"));
    assert!(goal.contains("minimal diff only"));
    assert!(metric.contains("name = \"policy_quality\""));
    assert!(metric.contains("metric = \"cargo test --test sponte_policy_track_run\""));
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test --test sponte_policy_track_setup create_scaffold_writes_policy_goal_and_metric_files -- --nocapture`
Expected: FAIL with missing `PolicyTrackConfig` / `TrackConfig::Policy` definitions.

- [ ] **Step 3: Write minimal implementation**

```rust
pub struct PolicyTrackConfig {
    pub target_files: Vec<String>,
    pub metric_command: String,
    pub extract_pattern: String,
    pub direction: String,
    pub keep_threshold: f64,
    pub strategy_interval: u32,
    pub frozen_files: Vec<String>,
    pub constraints: Vec<String>,
    pub guards: Vec<GuardDef>,
}

pub enum TrackConfig {
    Code(CodeTrackConfig),
    Spec(SpecTrackConfig),
    Policy(PolicyTrackConfig),
}
```

```rust
fn write_policy_metric_definition(base: &Path, config: &PolicyTrackConfig) -> Result<(), String> {
    let content = format!(
        r#"[metric]
name = "policy_quality"
direction = "{direction}"
extract_pattern = "{pattern}"
keep_threshold = {threshold}

[commands]
metric = "{command}"
"#,
        direction = config.direction,
        pattern = config.extract_pattern,
        threshold = config.keep_threshold,
        command = config.metric_command,
    );
    fs::write(base.join("metric.toml"), content)
        .map_err(|e| format!("metric.toml 쓰기 실패: {e}"))
}
```

```rust
fn write_policy_program_md(base: &Path, config: &PolicyTrackConfig) -> Result<(), String> {
    let targets = config
        .target_files
        .iter()
        .map(|f| format!("- {f}"))
        .collect::<Vec<_>>()
        .join("\n");
    let frozen = config
        .frozen_files
        .iter()
        .map(|f| format!("- {f}"))
        .collect::<Vec<_>>()
        .join("\n");
    let constraints = config.constraints.join("\n");

    let content = format!(
        r#"# 연구 디렉티브

## 도메인
policy

## 목표
정책 텍스트 품질 점수를 최적화한다. (방향: {direction})

## 수정 가능한 파일
{targets}

## 수정 불가 파일
- .gido/sponte/eval/ (전체)
- .gido/sponte/meta.toml (불변)
{frozen}

## 전략 사이클 간격
실험 {interval}회마다 전략 사이클 실행

## 제약 조건
{constraints}

## 단순성 원칙
동일한 개선이라면 더 작은 정책 패치를 선택한다.

## NEVER STOP
루프가 시작되면 사용자가 수동 중단할 때까지 절대 멈추지 않는다.
"#,
        direction = config.direction,
        targets = targets,
        frozen = frozen,
        interval = config.strategy_interval,
        constraints = constraints,
    );
    fs::write(base.join("goal.md"), content)
        .map_err(|e| format!("goal.md 쓰기 실패: {e}"))
}
```

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test --test sponte_policy_track_setup create_scaffold_writes_policy_goal_and_metric_files -- --nocapture`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add GIDO/src/sponte/scaffold.rs GIDO/tests/sponte_policy_track_setup.rs
git commit -m "feat: add sponte policy scaffold"
```

### Task 3: Extend setup command for interactive policy configuration

**Files:**
- Modify: `GIDO/src/commands/sponte/setup.rs:1-220`
- Modify: `GIDO/src/commands/sponte/run.rs:23-170`
- Test: `GIDO/tests/sponte_policy_track_setup.rs`

- [ ] **Step 1: Write the failing test**

```rust
use gido::sponte::metric::MetricConfig;
use gido::sponte::scaffold::{create_scaffold, PolicyTrackConfig, TrackConfig};
use tempfile::tempdir;

#[test]
fn policy_track_bootstrap_metric_is_loadable_by_run_flow() {
    let temp = tempdir().unwrap();

    let config = TrackConfig::Policy(PolicyTrackConfig {
        target_files: vec![".gido/config/constitution.toml".to_string()],
        metric_command: "cargo test --test sponte_policy_track_run".to_string(),
        extract_pattern: "(\\d+\\.?\\d*)".to_string(),
        direction: "higher_is_better".to_string(),
        keep_threshold: 0.0,
        strategy_interval: 10,
        frozen_files: vec![],
        constraints: vec!["minimal diff only".to_string()],
        guards: vec![],
    });

    create_scaffold(temp.path(), "ruleset", config).unwrap();

    let metric_path = temp.path().join("policy-ruleset").join("metric.toml");
    let loaded = MetricConfig::load(&metric_path).unwrap();
    assert_eq!(loaded.metric.name, "policy_quality");
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test --test sponte_policy_track_setup policy_track_bootstrap_metric_is_loadable_by_run_flow -- --nocapture`
Expected: FAIL until setup/scaffold produce a policy metric file compatible with the normal run flow.

- [ ] **Step 3: Write minimal implementation**

```rust
use gido::sponte::scaffold::{self, CodeTrackConfig, PolicyTrackConfig, SpecTrackConfig, TrackConfig};
```

```rust
let config = match track {
    Track::Code => interview_code_track()?,
    Track::Spec => interview_spec_track()?,
    Track::Policy => interview_policy_track()?,
};
```

```rust
fn interview_policy_track() -> Result<TrackConfig, String> {
    println!("\n{}", "정책 트랙 설정".yellow().bold());

    let target_files: String = Input::new()
        .with_prompt("수정 대상 정책 파일 경로 (쉼표 구분)")
        .with_initial_text(".gido/config/constitution.toml,GIDO/marketplace/plugins/gido/skills/init/SKILL.md")
        .interact_text()
        .map_err(|e| format!("입력 오류: {e}"))?;

    let metric_command: String = Input::new()
        .with_prompt("정책 부트스트랩 평가 커맨드")
        .with_initial_text("cargo test --test sponte_policy_track_run")
        .interact_text()
        .map_err(|e| format!("입력 오류: {e}"))?;

    let extract_pattern: String = Input::new()
        .with_prompt("정책 점수 추출 정규식")
        .with_initial_text(r"(\d+\.?\d*)")
        .interact_text()
        .map_err(|e| format!("입력 오류: {e}"))?;

    let frozen_input: String = Input::new()
        .with_prompt("수정 불가 파일/디렉토리 (쉼표 구분, 없으면 빈 칸)")
        .default(String::new())
        .interact_text()
        .map_err(|e| format!("입력 오류: {e}"))?;

    let constraints_input: String = Input::new()
        .with_prompt("정책 제약 조건 (쉼표 구분, 없으면 빈 칸)")
        .with_initial_text("minimal diff only,one logical patch per round")
        .interact_text()
        .map_err(|e| format!("입력 오류: {e}"))?;

    let guards = interview_guards()?;

    Ok(TrackConfig::Policy(PolicyTrackConfig {
        target_files: parse_csv(&target_files),
        metric_command,
        extract_pattern,
        direction: "higher_is_better".to_string(),
        keep_threshold: 0.0,
        strategy_interval: 10,
        frozen_files: parse_csv(&frozen_input),
        constraints: parse_csv(&constraints_input),
        guards,
    }))
}
```

```rust
if !metric_path.exists() {
    if track == Track::Policy {
        return Err(
            "policy 트랙은 setup 이후 실행해야 합니다. `gido sponte setup --track policy --project <name>`를 먼저 실행하세요"
                .to_string(),
        );
    }

    let cmd = quick.command.ok_or(
        "setup이 필요합니다. `gido sponte setup --track code --project <name>`를 실행하거나 --command 플래그를 지정하세요",
    )?;
    // 기존 code/spec quick scaffold 흐름 유지
}
```

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test --test sponte_policy_track_setup policy_track_bootstrap_metric_is_loadable_by_run_flow -- --nocapture`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add GIDO/src/commands/sponte/setup.rs GIDO/src/commands/sponte/run.rs GIDO/tests/sponte_policy_track_setup.rs
git commit -m "feat: add sponte policy setup flow"
```

### Task 4: Add policy-specific prompt constraints to dispatch

**Files:**
- Modify: `GIDO/src/sponte/dispatch.rs:1-220`
- Test: `GIDO/tests/sponte_policy_track_run.rs`

- [ ] **Step 1: Write the failing test**

```rust
use gido::sponte::dispatch::build_corpus_prompt;

#[test]
fn policy_corpus_prompt_forbids_broad_rewrites() {
    let prompt = build_corpus_prompt(
        "- What: tighten one constitution rule wording",
        "## 도메인\npolicy",
        "policy",
    );

    assert!(prompt.contains("정책 파일만 수정"));
    assert!(prompt.contains("전면 재작성 금지"));
    assert!(prompt.contains("한 번에 하나의 정책 패치만"));
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test --test sponte_policy_track_run policy_corpus_prompt_forbids_broad_rewrites -- --nocapture`
Expected: FAIL because the current prompt only has generic code/spec constraints.

- [ ] **Step 3: Write minimal implementation**

```rust
pub fn build_corpus_prompt(hypothesis: &str, program_md: &str, track: &str) -> String {
    let commit_prefix = if track == "spec" {
        "sponte[spec]"
    } else if track == "policy" {
        "sponte[policy]"
    } else {
        "sponte"
    };

    let policy_rules = if track == "policy" {
        "\n- 정책 파일만 수정\n- 전면 재작성 금지\n- 한 번에 하나의 정책 패치만\n- wording tightening 또는 규칙 1개 수정 같은 최소 diff만 허용\n"
    } else {
        ""
    };

    format!(
        r#"# Sponte Corpus — 가설 구현

당신은 sponte:corpus 에이전트입니다. 아래 가설을 코드/스펙으로 구현합니다.

## 규칙 (CRITICAL — 반드시 준수)
- goal.md의 수정 가능한 파일만 수정
- 수정 불가 파일은 절대 건드리지 않음
- 한 번에 하나의 변경만
- 단순성 우선 — 동일 개선이면 더 단순한 구현
{policy_rules}- 완료 후 반드시: git add -A && git commit -m "{commit_prefix}: {{가설 설명}}"

## goal.md
{program_md}

## 구현할 가설
{hypothesis}
"#,
    )
}
```

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test --test sponte_policy_track_run policy_corpus_prompt_forbids_broad_rewrites -- --nocapture`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add GIDO/src/sponte/dispatch.rs GIDO/tests/sponte_policy_track_run.rs
git commit -m "feat: constrain sponte policy prompts"
```

### Task 5: Expose policy track in CLI help and command examples

**Files:**
- Modify: `GIDO/src/cli.rs:357-369`
- Test: `GIDO/tests/sponte_policy_track_run.rs`

- [ ] **Step 1: Write the failing test**

```rust
use assert_cmd::Command;

#[test]
fn sponte_help_mentions_policy_track_examples() {
    Command::cargo_bin("gido")
        .unwrap()
        .args(["sponte", "--help"])
        .assert()
        .success()
        .stdout(predicates::str::contains("gido sponte setup --track policy"))
        .stdout(predicates::str::contains("gido sponte run --track policy"));
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test --test sponte_policy_track_run sponte_help_mentions_policy_track_examples -- --nocapture`
Expected: FAIL because the current help only mentions `code` and `spec`.

- [ ] **Step 3: Write minimal implementation**

```rust
/// 자율 실험 루프 엔진 (spec/code/policy 3트랙)
#[command(long_about = r#"Sponte: 자율 실험 루프 엔진

Karpathy autoresearch + AgentIR 추론 기반 자율 개선 루프.
spec 트랙 (요구사항 품질 최적화), code 트랙 (코드 메트릭 최적화), policy 트랙 (정책 텍스트 최적화)을 지원한다.

사용법:
  gido sponte setup --track code    # 코드 트랙 셋업
  gido sponte setup --track spec    # 스펙 트랙 셋업
  gido sponte setup --track policy  # 정책 트랙 셋업
  gido sponte run --track code      # 실험 사이클 시작
  gido sponte run --track policy    # 정책 실험 사이클 시작"#)]
```

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test --test sponte_policy_track_run sponte_help_mentions_policy_track_examples -- --nocapture`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add GIDO/src/cli.rs GIDO/tests/sponte_policy_track_run.rs
git commit -m "docs: expose sponte policy track in cli help"
```

### Task 6: Verify end-to-end build and targeted tests

**Files:**
- Modify: none expected
- Test: `GIDO/tests/sponte_policy_track_setup.rs`
- Test: `GIDO/tests/sponte_policy_track_run.rs`

- [ ] **Step 1: Run targeted policy track tests**

```bash
cargo test --test sponte_policy_track_setup -- --nocapture
cargo test --test sponte_policy_track_run -- --nocapture
```

- [ ] **Step 2: Run Sponte-related regression checks**

```bash
cargo test sponte -- --nocapture
cargo test --test sponte_policy_track_setup -- --nocapture
cargo test --test sponte_policy_track_run -- --nocapture
```

Expected: PASS with the new policy track included in existing Sponte flows.

- [ ] **Step 3: Run format and lint checks**

```bash
cargo fmt --check
cargo clippy -- -D warnings
```

Expected: PASS with no new warnings.

- [ ] **Step 4: Run a manual scaffold smoke check**

```bash
cargo run -- sponte setup --track policy --project smoke-test
```

Expected: interactive prompts for policy target files, regression command, and policy constraints; generated directory under `.gido/sponte/policy-smoke-test/`.

- [ ] **Step 5: Commit final verification state**

```bash
git add GIDO/src/sponte/track.rs GIDO/src/sponte/scaffold.rs GIDO/src/commands/sponte/setup.rs GIDO/src/sponte/dispatch.rs GIDO/src/cli.rs GIDO/tests/sponte_policy_track_setup.rs GIDO/tests/sponte_policy_track_run.rs
git commit -m "feat: add initial sponte policy track"
```

## Metric staging note

This plan intentionally splits policy metrics into two stages:

1. **Bootstrap infrastructure metric**
   - proves the new `policy` track scaffolds, loads, and runs through the existing Sponte loop
   - acceptable initial command example: targeted cargo test for policy-track plumbing

2. **Real policy behavior metric**
   - added after the track exists
   - measures evidence discipline, unsupported-claim rate, over-edit behavior, and process-skill correctness on a fixed regression set

The first implementation slice only promises stage 1. Stage 2 is the next logical expansion once the track is operational.

## Self-Review

### Spec coverage
- New dedicated `policy` track: covered by Tasks 1-3
- Reuse existing Sponte storage/lifecycle: covered by Tasks 1-4
- Policy-specific prompt constraints: covered by Task 4
- Discoverability and CLI entry points: covered by Task 5
- Small first slice with regression verification: covered by Task 6

### Placeholder scan
- No `TODO`, `TBD`, or deferred implementation markers remain.
- All code-changing steps include concrete code.
- All test steps include exact commands and expected outcomes.

### Type consistency
- The plan consistently uses `Track::Policy`, `PolicyTrackConfig`, and `TrackConfig::Policy`.
- The plan consistently uses `target_files` for policy targets and `higher_is_better` as the initial direction.
