use std::fs;
use std::path::Path;

use super::metric::GuardDef;
use super::research::{parse_research_config, ResearchConfig};
use super::Track;

fn toml_string(value: &str) -> String {
    toml::Value::String(value.to_string()).to_string()
}

pub struct CodeTrackConfig {
    pub target_files: Vec<String>,
    pub metric_command: String,
    pub extract_pattern: String,
    pub direction: String,
    pub keep_threshold: f64,
    pub experiment_seconds: u64,
    pub strategy_interval: u32,
    pub frozen_files: Vec<String>,
    pub constraints: Vec<String>,
    pub guards: Vec<GuardDef>,
}

pub struct SpecTrackConfig {
    pub target_specs: Vec<String>,
    pub weights_trust_plus: f64,
    pub weights_ears: f64,
    pub weights_completeness: f64,
    pub weights_constitution: f64,
    pub keep_threshold: f64,
    pub strategy_interval: u32,
    pub frozen_areas: Vec<String>,
    pub constraints: Vec<String>,
}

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

pub fn create_scaffold(
    sponte_root: &Path,
    project: &str,
    config: TrackConfig,
) -> Result<(), String> {
    let track = match &config {
        TrackConfig::Code(_) => Track::Code,
        TrackConfig::Spec(_) => Track::Spec,
        TrackConfig::Policy(_) => Track::Policy,
    };
    let base = track.base_dir(sponte_root, project);

    // Create directories
    let dirs = [
        base.join("eval"),
        base.join("output"),
        base.join("backups"),
    ];
    for dir in &dirs {
        fs::create_dir_all(dir).map_err(|e| format!("디렉토리 생성 실패: {e}"))?;
    }

    // Write track-specific files
    match &config {
        TrackConfig::Code(c) => {
            write_code_metric_definition(&base, c)?;
            write_code_program_md(&base, c)?;
        }
        TrackConfig::Spec(s) => {
            write_spec_metric_definition(&base, s)?;
            write_spec_program_md(&base, s)?;
        }
        TrackConfig::Policy(p) => {
            write_policy_metric_definition(&base, p)?;
            write_policy_program_md(&base, p)?;
        }
    }

    // Write common files
    write_initial_mem_md(&base)?;
    write_initial_session_md(&base)?;
    write_meta_eval_toml(&base)?;

    Ok(())
}

fn write_code_metric_definition(base: &Path, config: &CodeTrackConfig) -> Result<(), String> {
    let mut content = format!(r#"[metric]
name = "{name}"
direction = "{direction}"
extract_pattern = "{pattern}"
keep_threshold = {threshold}
crash_pattern = "^error\\\\[|FATAL|panic|CRASHED"

[commands]
metric = "{command}"

[timeout]
experiment_seconds = {timeout}
"#,
        name = config.metric_command.split_whitespace().next().unwrap_or("metric"),
        direction = config.direction,
        pattern = config.extract_pattern,
        threshold = config.keep_threshold,
        command = config.metric_command,
        timeout = config.experiment_seconds,
    );

    // Default clippy guard for code track
    let has_clippy_guard = config.guards.iter().any(|g| g.name == "clippy_warnings");
    if !has_clippy_guard {
        content.push_str(
            r#"
[[guards]]
name = "clippy_warnings"
command = "cargo clippy -- -W clippy::all 2>&1 | grep -c 'warning\\['"
extract_pattern = "(\\d+)"
maximum = 5
"#,
        );
    }

    for guard in &config.guards {
        content.push_str(&format!(
            r#"
[[guards]]
name = "{name}"
command = "{command}"
extract_pattern = "{pattern}"
{threshold}
"#,
            name = guard.name,
            command = guard.command,
            pattern = guard.extract_pattern,
            threshold = match (guard.minimum, guard.maximum) {
                (Some(min), _) => format!("minimum = {min}"),
                (_, Some(max)) => format!("maximum = {max}"),
                _ => String::new(),
            },
        ));
    }

    fs::write(base.join("metric.toml"), content)
        .map_err(|e| format!("metric.toml 쓰기 실패: {e}"))
}

fn write_spec_metric_definition(base: &Path, config: &SpecTrackConfig) -> Result<(), String> {
    let content = format!(r#"[metric]
name = "spec_quality"
direction = "higher_is_better"
keep_threshold = {threshold}

[weights]
trust_plus = {tp}
ears_compliance = {ears}
completeness = {comp}
constitution = {const_}

[commands]
trust_plus = "gido spec validate --trust10 --json"
ears = "gido spec validate --ears --json"
gap = "gido analyze gap --json"
constitution = "gido check compliance --json"
"#,
        threshold = config.keep_threshold,
        tp = config.weights_trust_plus,
        ears = config.weights_ears,
        comp = config.weights_completeness,
        const_ = config.weights_constitution,
    );
    fs::write(base.join("metric.toml"), content)
        .map_err(|e| format!("metric.toml 쓰기 실패: {e}"))
}

fn write_policy_metric_definition(base: &Path, config: &PolicyTrackConfig) -> Result<(), String> {
    let mut content = format!(r#"[metric]
name = "policy_quality"
direction = {direction}
extract_pattern = {pattern}
keep_threshold = {threshold}

[commands]
metric = {command}
"#,
        direction = toml_string(&config.direction),
        pattern = toml_string(&config.extract_pattern),
        threshold = config.keep_threshold,
        command = toml_string(&config.metric_command),
    );

    for guard in &config.guards {
        content.push_str(&format!(
            r#"
[[guards]]
name = {name}
command = {command}
extract_pattern = {pattern}
{threshold}
"#,
            name = toml_string(&guard.name),
            command = toml_string(&guard.command),
            pattern = toml_string(&guard.extract_pattern),
            threshold = match (guard.minimum, guard.maximum) {
                (Some(min), _) => format!("minimum = {min}"),
                (_, Some(max)) => format!("maximum = {max}"),
                _ => String::new(),
            },
        ));
    }

    fs::write(base.join("metric.toml"), content)
        .map_err(|e| format!("metric.toml 쓰기 실패: {e}"))
}

fn write_code_program_md(base: &Path, config: &CodeTrackConfig) -> Result<(), String> {
    let targets = config.target_files.iter()
        .map(|f| format!("- {f}"))
        .collect::<Vec<_>>()
        .join("\n");
    let frozen = config.frozen_files.iter()
        .map(|f| format!("- {f}"))
        .collect::<Vec<_>>()
        .join("\n");
    let constraints = config.constraints.join("\n");

    let content = format!(r#"# 연구 디렉티브

## 도메인
code

## 목표
메트릭을 최적화한다. (방향: {direction})

## 수정 가능한 파일
{targets}

## 수정 불가 파일
- .gido/sponte/eval/ (전체)
- .gido/sponte/meta.toml (불변)
{frozen}

## 시간 예산
실험 1회당 최대 {timeout}초

## 전략 사이클 간격
실험 {interval}회마다 전략 사이클 실행

## 제약 조건
{constraints}

## 단순성 원칙
동일한 개선이라면 더 단순한 구현을 선택한다.

## NEVER STOP
루프가 시작되면 사용자가 수동 중단할 때까지 절대 멈추지 않는다.
"#,
        direction = config.direction,
        timeout = config.experiment_seconds,
        interval = config.strategy_interval,
    );
    fs::write(base.join("goal.md"), content)
        .map_err(|e| format!("goal.md 쓰기 실패: {e}"))
}

fn write_spec_program_md(base: &Path, config: &SpecTrackConfig) -> Result<(), String> {
    let targets = config.target_specs.iter()
        .map(|f| format!("- {f}"))
        .collect::<Vec<_>>()
        .join("\n");
    let frozen = config.frozen_areas.iter()
        .map(|f| format!("- {f}"))
        .collect::<Vec<_>>()
        .join("\n");
    let constraints = config.constraints.join("\n");

    let content = format!(r#"# 연구 디렉티브

## 도메인
spec

## 목표
스펙 품질 점수를 최적화한다. (방향: higher_is_better)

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
동일한 개선이라면 더 단순한 표현을 선택한다.

## NEVER STOP
루프가 시작되면 사용자가 수동 중단할 때까지 절대 멈추지 않는다.
"#,
        interval = config.strategy_interval,
    );
    fs::write(base.join("goal.md"), content)
        .map_err(|e| format!("goal.md 쓰기 실패: {e}"))
}

fn write_policy_program_md(base: &Path, config: &PolicyTrackConfig) -> Result<(), String> {
    let targets = config.target_files.iter()
        .map(|f| format!("- {f}"))
        .collect::<Vec<_>>()
        .join("\n");
    let frozen = config.frozen_files.iter()
        .map(|f| format!("- {f}"))
        .collect::<Vec<_>>()
        .join("\n");
    let constraints = config.constraints.join("\n");

    let content = format!(r#"# 연구 디렉티브

## 도메인
policy

## 목표
정책 품질 점수를 최적화한다. (방향: {direction})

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
동일한 개선이라면 더 단순한 정책 변경을 선택한다.

## NEVER STOP
루프가 시작되면 사용자가 수동 중단할 때까지 절대 멈추지 않는다.
"#,
        direction = config.direction,
        interval = config.strategy_interval,
    );
    fs::write(base.join("goal.md"), content)
        .map_err(|e| format!("goal.md 쓰기 실패: {e}"))
}

fn write_initial_mem_md(base: &Path) -> Result<(), String> {
    let content = r#"# Sponte Memory

## Confirmed Facts

## Active Hypotheses

## Rejected Hypotheses

## Bad Patterns (반복 방지)

## Useful Patterns (재활용)

## Open Questions
"#;
    fs::write(base.join("memory.md"), content)
        .map_err(|e| format!("memory.md 쓰기 실패: {e}"))
}

fn write_initial_session_md(base: &Path) -> Result<(), String> {
    let now = chrono::Local::now().to_rfc3339();
    let content = format!(r#"# Sponte Session

## 시작: {now}

## 전략 사이클 상태
- 현재 전략 라운드: 0
- 최고 점수: -
- 현재 전략: 초기

## 실험 기록

## 다음 시도 후보
"#);
    fs::write(base.join("session.md"), content)
        .map_err(|e| format!("session.md 쓰기 실패: {e}"))
}

/// Quick scaffold: setup 없이 인라인 인자로 최소 scaffold 생성.
pub fn quick_scaffold(
    sponte_root: &Path,
    project: &str,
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
    create_scaffold(sponte_root, project, config)
}

fn write_meta_eval_toml(base: &Path) -> Result<(), String> {
    let content = r#"# Meta evaluation config (Level 0: 절대 불변)
# 전략 사이클 outer score 산출 설정

[outer_score]
final_score_weight = 0.45
convergence_speed_weight = 0.25
improvement_per_experiment_weight = 0.15
stability_weight = 0.15
"#;
    fs::write(base.join("meta.toml"), content)
        .map_err(|e| format!("meta.toml 쓰기 실패: {e}"))
}

/// Read research config from goal.md, falling back to defaults.
pub fn load_research_config(goal_path: &Path) -> ResearchConfig {
    let content = match std::fs::read_to_string(goal_path) {
        Ok(c) => c,
        Err(_) => return ResearchConfig::default(),
    };
    parse_research_config(&content)
}
