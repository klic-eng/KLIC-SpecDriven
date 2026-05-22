# Sponte Guard Metric + Quick Start + Fix/Debug Presets 구현 계획

> **For agentic workers:** REQUIRED: Use superpowers:subagent-driven-development (if subagents available) or superpowers:executing-plans to implement this plan. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** AutoResearch에서 영감받은 Guard Metric, Quick Start, Fix/Debug 프리셋 3가지를 Sponte에 추가

**Architecture:** metric_definition.toml에 optional `[[guards]]` 배열 추가 → orchestrator의 KEEP 판정 후 guard 체크 삽입 → 위반 시 DISCARD 강등. Quick Start는 run 서브커맨드에 인라인 플래그를 추가하여 setup 없이 바로 루프 진입. 프리셋은 presets.rs에 fix/debug 2개 추가.

**Tech Stack:** Rust, clap, serde, toml, dialoguer

**Spec:** `docs/superpowers/specs/2026-03-18-sponte-guard-quickstart-presets-design.md`

---

## File Map

| 파일 | 역할 | 변경 유형 |
|------|------|-----------|
| `GIDO/src/sponte/metric.rs` | 메트릭 설정 TOML 파싱 | Modify — `GuardDef` 구조체 추가 |
| `GIDO/src/sponte/veritas_code.rs` | 코드 트랙 판정 로직 | Modify — `check_guards()` 추가 |
| `GIDO/src/sponte/orchestrator.rs` | 실험 라운드 오케스트레이터 | Modify — guard 체크 삽입 |
| `GIDO/src/sponte/presets.rs` | 도메인 프리셋 | Modify — fix/debug 추가 + guard 필드 |
| `GIDO/src/sponte/scaffold.rs` | 디렉토리/파일 생성 | Modify — guard 템플릿 + quick scaffold |
| `GIDO/src/commands/sponte/mod.rs` | CLI 서브커맨드 정의 | Modify — Run에 인라인 플래그 추가 |
| `GIDO/src/commands/sponte/run.rs` | run 핸들러 | Modify — quick start 로직 |
| `GIDO/src/commands/sponte/setup.rs` | setup 인터뷰 | Modify — guard 질문 추가 |

---

## Task 1: Guard Metric — 데이터 구조

**Files:**
- Modify: `GIDO/src/sponte/metric.rs`
- Modify: `GIDO/src/sponte/presets.rs` (Preset 구조체에 guards 필드)
- Modify: `GIDO/src/sponte/scaffold.rs` (CodeTrackConfig에 guards 필드)

- [ ] **Step 1: metric.rs에 GuardDef 구조체 추가**

`MetricConfig`에 `guards` 필드를 `#[serde(default)]`로 추가. 기존 TOML 파싱 깨지지 않음.

```rust
// metric.rs 에 추가

#[derive(Debug, Deserialize, Clone)]
pub struct GuardDef {
    pub name: String,
    pub command: String,
    pub extract_pattern: String,
    pub minimum: Option<f64>,  // 이 값 미만이면 위반
    pub maximum: Option<f64>,  // 이 값 초과하면 위반
}

// MetricConfig에 필드 추가:
#[serde(default)]
pub guards: Vec<GuardDef>,
```

- [ ] **Step 2: scaffold.rs — CodeTrackConfig에 guards 필드 추가**

```rust
pub struct CodeTrackConfig {
    // ... 기존 필드
    pub guards: Vec<GuardDef>,  // 추가
}
```

`write_code_metric_definition()`에서 guards가 비어있지 않으면 `[[guards]]` 섹션 생성.

- [ ] **Step 3: presets.rs — Preset 구조체에 guards 필드 추가**

```rust
pub struct Preset {
    // ... 기존 필드
    pub guards: Vec<GuardDef>,  // 추가
}
```

기존 7개 프리셋의 guards를 `vec![]`로 초기화. build 프리셋에만 test guard 추가:
```rust
guards: vec![GuardDef {
    name: "test_pass".to_string(),
    command: "cargo test 2>&1 | tail -1".to_string(),
    extract_pattern: r"(\d+) passed".to_string(),
    minimum: Some(1.0),
    maximum: None,
}],
```

- [ ] **Step 4: cargo build 확인**

```bash
cd GIDO && cargo build 2>&1 | tail -5
```
Expected: 컴파일 성공 (경고 허용)

- [ ] **Step 5: 커밋**

```bash
git add GIDO/src/sponte/metric.rs GIDO/src/sponte/presets.rs GIDO/src/sponte/scaffold.rs
git commit -m "feat(sponte): add GuardDef data structure for guard metric"
```

---

## Task 2: Guard Metric — 판정 로직

**Files:**
- Modify: `GIDO/src/sponte/veritas_code.rs`
- Modify: `GIDO/src/sponte/orchestrator.rs`

- [ ] **Step 1: veritas_code.rs에 check_guards() 함수 추가**

guard 커맨드를 실행하고 추출한 값이 minimum/maximum 조건을 만족하는지 검사.

```rust
use super::metric::GuardDef;
use super::orchestrator::run_metric_command;

pub struct GuardResult {
    pub name: String,
    pub value: f64,
    pub passed: bool,
    pub reason: String,
}

pub fn check_guards(
    guards: &[GuardDef],
    working_dir: &Path,
    timeout_seconds: u64,
) -> Vec<GuardResult> {
    guards.iter().map(|guard| {
        let log = match run_metric_command(&guard.command, working_dir, timeout_seconds) {
            Ok(l) => l,
            Err(e) => return GuardResult {
                name: guard.name.clone(),
                value: 0.0,
                passed: false,
                reason: format!("guard 커맨드 실행 실패: {e}"),
            },
        };
        let value = match extract_metric(&log, &guard.extract_pattern) {
            Ok(v) => v,
            Err(e) => return GuardResult {
                name: guard.name.clone(),
                value: 0.0,
                passed: false,
                reason: format!("guard 메트릭 추출 실패: {e}"),
            },
        };
        let (passed, reason) = check_guard_threshold(guard, value);
        GuardResult { name: guard.name.clone(), value, passed, reason }
    }).collect()
}

fn check_guard_threshold(guard: &GuardDef, value: f64) -> (bool, String) {
    if let Some(min) = guard.minimum {
        if value < min {
            return (false, format!("guard '{}' 위반: {:.2} < {:.2} (minimum)", guard.name, value, min));
        }
    }
    if let Some(max) = guard.maximum {
        if value > max {
            return (false, format!("guard '{}' 위반: {:.2} > {:.2} (maximum)", guard.name, value, max));
        }
    }
    (true, "통과".to_string())
}
```

- [ ] **Step 2: orchestrator.rs — KEEP 판정 후 guard 체크 삽입**

`run_experiment_round()` 함수의 judge() 호출 직후, verdict가 KEEP일 때 guard 체크.

```rust
// 기존: let verdict = super::veritas::judge(...);
// 변경: guard 체크 추가

let mut verdict = super::veritas::judge(
    ctx.best_value, value, &ctx.metric_config.metric.direction, ctx.metric_config.metric.keep_threshold,
);

// Guard 체크 (KEEP일 때만, code 트랙에서만, guards가 있을 때만)
if verdict == Verdict::Keep && ctx.track == Track::Code && !ctx.metric_config.guards.is_empty() {
    let timeout = ctx.metric_config.timeout.as_ref().map(|t| t.experiment_seconds).unwrap_or(60);
    let guard_results = super::veritas_code::check_guards(
        &ctx.metric_config.guards, &project_root, timeout,
    );
    for gr in &guard_results {
        if !gr.passed {
            eprintln!("  {} {}", "⛨".red().bold(), gr.reason);
            verdict = Verdict::Discard;
            break;
        }
    }
}
```

- [ ] **Step 3: orchestrator.rs — DISCARD 시 git reset이 guard 위반에도 적용되도록 확인**

기존 로직이 `if verdict == Verdict::Discard { git_reset_hard_to(...) }` 이므로 guard 위반으로 DISCARD 강등된 경우에도 자동 적용됨. 변경 불필요 — 확인만.

- [ ] **Step 4: cargo build 확인**

```bash
cd GIDO && cargo build 2>&1 | tail -5
```

- [ ] **Step 5: 커밋**

```bash
git add GIDO/src/sponte/veritas_code.rs GIDO/src/sponte/orchestrator.rs
git commit -m "feat(sponte): guard metric check in orchestrator KEEP path"
```

---

## Task 3: Guard Metric — Setup 인터뷰

**Files:**
- Modify: `GIDO/src/commands/sponte/setup.rs`

- [ ] **Step 1: interview_code_track()에 guard 질문 추가**

커스텀 입력 플로우 끝(constraints 이후), scaffold 반환 전에 guard 인터뷰 추가.

```rust
// guard 인터뷰 (optional)
let mut guards = vec![];
let add_guard = Confirm::new()
    .with_prompt("보조 메트릭(guard)을 추가하시겠습니까? (최적화 중 퇴행 방지)")
    .default(false)
    .interact()
    .map_err(|e| format!("입력 오류: {e}"))?;

if add_guard {
    loop {
        let guard_name: String = Input::new()
            .with_prompt("Guard 이름")
            .interact_text()
            .map_err(|e| format!("입력 오류: {e}"))?;
        let guard_command: String = Input::new()
            .with_prompt("Guard 실행 커맨드")
            .interact_text()
            .map_err(|e| format!("입력 오류: {e}"))?;
        let guard_pattern: String = Input::new()
            .with_prompt("Guard 추출 패턴")
            .with_initial_text(r"(\d+\.?\d*)")
            .interact_text()
            .map_err(|e| format!("입력 오류: {e}"))?;

        let threshold_type = Select::new()
            .with_prompt("임계값 유형")
            .items(["minimum (미만이면 위반)", "maximum (초과하면 위반)"])
            .default(0)
            .interact()
            .map_err(|e| format!("입력 오류: {e}"))?;

        let threshold_value: f64 = Input::new()
            .with_prompt("임계값")
            .interact_text()
            .map_err(|e| format!("입력 오류: {e}"))?;

        let (minimum, maximum) = if threshold_type == 0 {
            (Some(threshold_value), None)
        } else {
            (None, Some(threshold_value))
        };

        guards.push(gido::sponte::metric::GuardDef {
            name: guard_name, command: guard_command,
            extract_pattern: guard_pattern, minimum, maximum,
        });

        let more = Confirm::new()
            .with_prompt("guard를 더 추가하시겠습니까?")
            .default(false)
            .interact()
            .map_err(|e| format!("입력 오류: {e}"))?;
        if !more { break; }
    }
}
```

프리셋 경로에서도 preset.guards를 CodeTrackConfig에 전달.

- [ ] **Step 2: cargo build 확인**

- [ ] **Step 3: 커밋**

```bash
git add GIDO/src/commands/sponte/setup.rs
git commit -m "feat(sponte): guard interview in setup wizard"
```

---

## Task 4: Fix/Debug 프리셋

**Files:**
- Modify: `GIDO/src/sponte/presets.rs`

- [ ] **Step 1: fix 프리셋 추가**

```rust
Preset {
    name: "fix",
    description: "빌드 에러 반복 수정 (에러 0 도달까지)",
    metric_command: "cargo build 2>&1 | grep -c '^error\\[' || echo 0",
    extract_pattern: r"(\d+)",
    direction: "lower_is_better",
    time_budget_seconds: 120,
    constraints: vec![
        "기존 테스트 삭제 금지".to_string(),
        "한 번에 하나의 에러만 수정".to_string(),
    ],
    suggested_targets: "src/**/*.rs",
    guards: vec![],
},
```

- [ ] **Step 2: debug 프리셋 추가**

```rust
Preset {
    name: "debug",
    description: "특정 테스트 통과까지 가설 기반 디버깅",
    metric_command: "cargo test <target> 2>&1 | grep -c 'test result: ok' || echo 0",
    extract_pattern: r"(\d+)",
    direction: "higher_is_better",
    time_budget_seconds: 120,
    constraints: vec![
        "관련 없는 코드 변경 금지".to_string(),
        "테스트 자체를 수정하지 않음".to_string(),
    ],
    suggested_targets: "src/**/*.rs",
    guards: vec![],
},
```

- [ ] **Step 3: cargo build 확인**

- [ ] **Step 4: 커밋**

```bash
git add GIDO/src/sponte/presets.rs
git commit -m "feat(sponte): add fix and debug presets"
```

---

## Task 5: Quick Start — CLI 플래그

**Files:**
- Modify: `GIDO/src/commands/sponte/mod.rs`

- [ ] **Step 1: Run variant에 인라인 플래그 추가**

```rust
Run {
    #[arg(long)]
    track: Track,
    #[arg(long)]
    rounds: Option<u32>,
    #[arg(long)]
    strategy: bool,
    /// Quick start: 목표 설명 (setup 없이 바로 실행)
    #[arg(long)]
    goal: Option<String>,
    /// Quick start: 메트릭 실행 커맨드
    #[arg(long)]
    command: Option<String>,
    /// Quick start: 메트릭 추출 패턴
    #[arg(long)]
    pattern: Option<String>,
    /// Quick start: 메트릭 방향 (higher_is_better / lower_is_better)
    #[arg(long, default_value = "higher_is_better")]
    direction: Option<String>,
    /// Quick start: 수정 대상 파일 (쉼표 구분)
    #[arg(long)]
    targets: Option<String>,
},
```

handle_sponte에서 새 필드를 run::handle_run에 전달하도록 수정.

- [ ] **Step 2: cargo build 확인**

- [ ] **Step 3: 커밋**

```bash
git add GIDO/src/commands/sponte/mod.rs
git commit -m "feat(sponte): add quick start CLI flags to run subcommand"
```

---

## Task 6: Quick Start — Run 핸들러

**Files:**
- Modify: `GIDO/src/commands/sponte/run.rs`
- Modify: `GIDO/src/sponte/scaffold.rs`

- [ ] **Step 1: scaffold.rs에 quick_scaffold() 함수 추가**

```rust
pub fn quick_scaffold(
    sponte_root: &Path,
    track: Track,
    goal: &str,
    command: &str,
    pattern: &str,
    direction: &str,
    targets: &[String],
) -> Result<(), String> {
    let config = TrackConfig::Code(CodeTrackConfig {
        target_files: targets.to_vec(),
        metric_command: command.to_string(),
        extract_pattern: pattern.to_string(),
        direction: direction.to_string(),
        keep_threshold: 0.0,
        experiment_seconds: 120,
        strategy_interval: 30,
        frozen_files: vec![],
        constraints: vec![],
        guards: vec![],
    });
    create_scaffold(sponte_root, config)
}
```

- [ ] **Step 2: run.rs에서 setup 미존재 시 quick scaffold 호출**

`handle_run()` 함수 인자 확장 + 시작 부분에 setup 존재 체크:

```rust
pub fn handle_run(
    track: Track,
    rounds: Option<u32>,
    strategy: bool,
    goal: Option<String>,
    command: Option<String>,
    pattern: Option<String>,
    direction: Option<String>,
    targets: Option<String>,
) -> Result<(), String> {
    let sponte_root = gido_paths::gido_dir().join("sponte");
    let metric_path = track.metric_definition_path(&sponte_root);

    // Quick start: setup 파일 없으면 인라인 인자로 생성
    if !metric_path.exists() {
        let cmd = command.ok_or(
            "setup이 필요합니다. `gido sponte setup --track code` 실행하거나 --command 플래그를 지정하세요"
        )?;
        let pat = pattern.unwrap_or_else(|| r"(\d+\.?\d*)".to_string());
        let dir = direction.unwrap_or_else(|| "higher_is_better".to_string());
        let tgt: Vec<String> = targets
            .map(|t| t.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect())
            .unwrap_or_else(|| vec!["src/".to_string()]);

        println!(
            "  {} Quick Start: setup 자동 생성",
            "⚡".yellow().bold()
        );
        gido::sponte::scaffold::quick_scaffold(
            &sponte_root, track,
            &goal.unwrap_or_default(), &cmd, &pat, &dir, &tgt,
        )?;
    }

    // 이후 기존 로직 동일...
```

- [ ] **Step 3: cargo build 확인**

- [ ] **Step 4: 커밋**

```bash
git add GIDO/src/commands/sponte/run.rs GIDO/src/commands/sponte/mod.rs GIDO/src/sponte/scaffold.rs
git commit -m "feat(sponte): quick start — auto-scaffold from inline flags"
```

---

## Task 7: 통합 빌드 + 테스트 검증

- [ ] **Step 1: 전체 빌드**

```bash
cd GIDO && cargo build 2>&1 | tail -10
```

- [ ] **Step 2: 전체 테스트**

```bash
cd GIDO && cargo test 2>&1 | tail -20
```

- [ ] **Step 3: clippy**

```bash
cd GIDO && cargo clippy -- -D warnings 2>&1 | tail -10
```

- [ ] **Step 4: 최종 커밋 (필요시)**

```bash
git add -A && git commit -m "fix(sponte): address build/clippy warnings"
```
