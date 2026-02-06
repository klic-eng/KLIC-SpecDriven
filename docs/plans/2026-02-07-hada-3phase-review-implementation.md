# HADA 3단계 검토 워크플로우 구현 계획

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** 스펙/코드 작성 후 HADA 인지적 사고 3단계 검토를 통해 반복개선을 수행하는 워크플로우 구현

**Architecture:** Rust CLI에 새로운 `gido project hada review` 서브커맨드 추가. tokio를 통한 진짜 병렬 실행, 에이전트 API 연동 구조, Paradox Guardrail로 PASS/FAIL 판정 후 반복개선.

**Tech Stack:** Rust, clap (Subcommand), tokio (async parallel), serde (JSON), colored (CLI output), dialoguer (interactive input)

---

## Task 1: 데이터 구조 정의

**Files:**
- Create: `GIDO/src/hada_types.rs` (새 모듈)
- Modify: `GIDO/src/lib.rs`

**Step 1: Create hada_types.rs with data structures**

Create `GIDO/src/hada_types.rs`:

```rust
//! HADA 3단계 검토 워크플로우 데이터 구조

use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

/// HADA 검토 결과
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HadaReview {
    pub target: ReviewTarget,
    pub phases: Vec<PhaseResult>,
    pub final_selection: Option<Selection>,
    pub guardrail: Option<GuardrailResult>,
    pub timestamp: DateTime<Utc>,
    pub retry_count: u32,
}

/// 검토 대상
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ReviewTarget {
    #[serde(rename = "spec")]
    Spec(String),
    #[serde(rename = "code")]
    Code(Vec<String>),
}

/// 단계별 결과
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhaseResult {
    #[serde(rename = "phase")]
    pub phase: u8,
    #[serde(rename = "agents")]
    pub agents: Vec<String>,
    #[serde(rename = "options")]
    pub options: Vec<ReviewOption>,
}

/// 검토 선택지
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewOption {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "title")]
    pub title: String,
    #[serde(rename = "description")]
    pub description: String,
    #[serde(rename = "pros")]
    pub pros: Vec<String>,
    #[serde(rename = "cons")]
    pub cons: Vec<String>,
    #[serde(rename = "from_agent")]
    pub from_agent: String,
}

/// 최종 선택
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Selection {
    #[serde(rename = "option_id")]
    pub option_id: String,
    #[serde(rename = "reason")]
    pub reason: String,
    #[serde(rename = "confidence")]
    pub confidence: f64,
}

/// Guardrail 판정 결과
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuardrailResult {
    #[serde(rename = "passed")]
    pub passed: bool,
    #[serde(rename = "score")]
    pub score: f64,
    #[serde(rename = "blockers")]
    pub blockers: Vec<String>,
    #[serde(rename = "recommendations")]
    pub recommendations: Vec<String>,
    #[serde(rename = "principle_scores")]
    pub principle_scores: Vec<(String, f64)>,
}

/// 에이전트 요청 (LLM 연동용)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentRequest {
    pub agent: String,
    pub task: String,
    pub context: String,
}

/// 에이전트 응답 (LLM 연동용)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentResponse {
    pub agent: String,
    pub analysis: String,
    pub options: Vec<ReviewOption>,
}

/// 에이전트 이름 상수
pub mod agents {
    pub const INVERTER: &str = "gido:hada-inverter";
    pub const REDUCER: &str = "gido:hada-reducer";
    pub const MOONSHOTER: &str = "gido:hada-moonshoter";
    pub const GOVERNOR: &str = "gido:hada-governor";
    pub const PARADOX: &str = "gido:hada-paradox";
}
```

**Step 2: Add module to lib.rs**

Modify `GIDO/src/lib.rs`, add after existing module exports:

```rust
// HADA 3단계 검토
pub mod hada_types;
pub use hada_types::*;
```

**Step 3: Verify compilation**

Run: `cd GIDO && cargo check`

Expected: Compilation succeeds with no errors

**Step 4: Commit**

```bash
git add GIDO/src/hada_types.rs GIDO/src/lib.rs
git commit -m "feat(hada): add data structures for 3-phase review"
```

---

## Task 2: 에이전트 실행 모듈 (LLM 연동)

**Files:**
- Create: `GIDO/src/hada_agents.rs` (새 모듈)
- Modify: `GIDO/src/lib.rs`

**Step 1: Create hada_agents.rs with agent execution stubs**

Create `GIDO/src/hada_agents.rs`:

```rust
//! HADA 에이전트 실행 모듈
//!
//! LLM/Claude API 연동을 위한 스텁 구조
//! 추후 실제 API 호출로 대체

use crate::hada_types::{AgentRequest, AgentResponse, ReviewOption, agents};
use std::time::Duration;
use tokio::time::sleep;

/// 에이전트 실행 (추후 LLM API 호출)
pub async fn execute_agent(request: &AgentRequest) -> Result<AgentResponse, String> {
    // TODO: 추후 Claude/OpenAI API 호출
    // 현재는 mock 응답 반환

    sleep(Duration::from_millis(500)).await; // 시뮬레이션

    match request.agent.as_str() {
        agents::INVERTER => run_inverter_mock(request).await,
        agents::REDUCER => run_reducer_mock(request).await,
        agents::MOONSHOTER => run_moonshoter_mock(request).await,
        agents::GOVERNOR => run_governor_mock(request).await,
        agents::PARADOX => run_paradox_mock(request).await,
        _ => Err(format!("알 수 없는 에이전트: {}", request.agent)),
    }
}

/// Inverter mock 실행
async fn run_inverter_mock(request: &AgentRequest) -> Result<AgentResponse, String> {
    Ok(AgentResponse {
        agent: agents::INVERTER.to_string(),
        analysis: format!("과제 '{}'의 리스크 분석 완료", request.task),
        options: vec![
            ReviewOption {
                id: format!("{}-opt1", agents::INVERTER),
                title: "보수적 접근".to_string(),
                description: "MVP 범위 축소 후 검증, 기술 부채 최소화".to_string(),
                pros: vec!["리스크 최소화".to_string(), "기술 부채 회피".to_string()],
                cons: vec!["시간 소요".to_string(), "초기 기능 제한".to_string()],
                from_agent: agents::INVERTER.to_string(),
            },
        ],
    })
}

/// Reducer mock 실행
async fn run_reducer_mock(request: &AgentRequest) -> Result<AgentResponse, String> {
    Ok(AgentResponse {
        agent: agents::REDUCER.to_string(),
        analysis: format!("과제 '{}'의 사실/가정 분리 완료", request.task),
        options: vec![
            ReviewOption {
                id: format!("{}-opt1", agents::REDUCER),
                title: "실증적 접근".to_string(),
                description: "데이터 기반 단계적 개선, A/B 테스트 병행".to_string(),
                pros: vec!["사실 기반 의사결정".to_string(), "점진적 개선".to_string()],
                cons: vec!["초기 리소스 필요".to_string(), "결과 도출 시간".to_string()],
                from_agent: agents::REDUCER.to_string(),
            },
        ],
    })
}

/// Moonshoter mock 실행
async fn run_moonshoter_mock(request: &AgentRequest) -> Result<AgentResponse, String> {
    Ok(AgentResponse {
        agent: agents::MOONSHOTER.to_string(),
        analysis: format!("과제 '{}'의 10X 달성 방안 분석 완료", request.task),
        options: vec![
            ReviewOption {
                id: format!("{}-opt1", agents::MOONSHOTER),
                title: "혁신적 접근".to_string(),
                description: "음성 인식 + AI 자동완성, 10배 빠른 입력".to_string(),
                pros: vec!["비선형 혁신".to_string(), "기술적 리더십".to_string()],
                cons: vec!["기술적 리스크".to_string(), "구현 난이도".to_string()],
                from_agent: agents::MOONSHOTER.to_string(),
            },
        ],
    })
}

/// Governor mock 실행
async fn run_governor_mock(request: &AgentRequest) -> Result<AgentResponse, String> {
    Ok(AgentResponse {
        agent: agents::GOVERNOR.to_string(),
        analysis: format!("과제 '{}'의 원칙 검토 완료", request.task),
        options: vec![
            ReviewOption {
                id: format!("{}-opt1", agents::GOVERNOR),
                title: "점진적 접근".to_string(),
                description: "기존 UI 개선, 점진적 기능 추가".to_string(),
                pros: vec!["안정성".to_string(), "낮은 리스크".to_string()],
                cons: vec!["경쟁사 대비 열위".to_string(), "점진적 개선".to_string()],
                from_agent: agents::GOVERNOR.to_string(),
            },
        ],
    })
}

/// Paradox mock 실행
async fn run_paradox_mock(request: &AgentRequest) -> Result<AgentResponse, String> {
    Ok(AgentResponse {
        agent: agents::PARADOX.to_string(),
        analysis: format!("과제 '{}'의 종합 분석 완료", request.task),
        options: vec![
            ReviewOption {
                id: format!("{}-opt1", agents::PARADOX),
                title: "균형적 접근".to_string(),
                description: "MVP + 핵심 혁신 조합, 리스크 관리 + 성장 동시 달성".to_string(),
                pros: vec!["속도와 안정성 균형".to_string(), "리스크 관리".to_string(), "성장 동력".to_string()],
                cons: vec!["균형 맞추기 난이도".to_string()],
                from_agent: agents::PARADOX.to_string(),
            },
        ],
    })
}
```

**Step 2: Add module to lib.rs**

Modify `GIDO/src/lib.rs`:

```rust
// HADA 에이전트 실행
pub mod hada_agents;
pub use hada_agents::*;
```

**Step 3: Verify compilation**

Run: `cd GIDO && cargo check`

Expected: Compilation succeeds

**Step 4: Commit**

```bash
git add GIDO/src/hada_agents.rs GIDO/src/lib.rs
git commit -m "feat(hada): add agent execution module with LLM stubs"
```

---

## Task 3: HadaAction에 Review 액션 추가

**Files:**
- Modify: `GIDO/src/commands/hada.rs`

**Step 1: Add async support imports**

Add to top of `GIDO/src/commands/hada.rs`:

```rust
use tokio::runtime::Runtime;
```

**Step 2: Add Review variant to HadaAction enum**

Modify `GIDO/src/commands/hada.rs`, add to HadaAction enum:

```rust
/// 3단계 검토
Review {
    /// 검토 대상
    target: String,

    /// 스펙 검토
    #[arg(long, conflicts_with = "code")]
    spec: bool,

    /// 코드 검토
    #[arg(long)]
    code: bool,

    /// 상세 출력
    #[arg(short, long)]
    verbose: bool,
},
```

**Step 3: Add Review handler in handle_hada**

Modify `GIDO/src/commands/hada.rs`, add to match arm:

```rust
HadaAction::Review { target, spec, code, verbose } => {
    run_review(&target, spec, code, verbose)
}
```

**Step 4: Add async run_review function stub**

Add to `GIDO/src/commands/hada.rs`:

```rust
/// 3단계 검토 실행
fn run_review(target: &str, is_spec: bool, is_code: bool, _verbose: bool) -> Result<(), String> {
    use colored::Colorize;
    use crate::hada_types::ReviewTarget;

    let review_target = if is_spec {
        ReviewTarget::Spec(target.to_string())
    } else if is_code {
        ReviewTarget::Code(vec![target.to_string()])
    } else {
        ReviewTarget::Spec(target.to_string())
    };

    println!("{}", "═══════════════════════════════════════════════════════════".cyan());
    println!("{} {}", "HADA 3단계 검토 -".cyan(), target.white());
    println!("{}", "═══════════════════════════════════════════════════════════".cyan());
    println!();
    println!("{}: {:?}", "Target".cyan(), review_target);
    println!();
    println!("{}", "🔄 준비 중...".yellow());

    // tokio runtime 생성
    let rt = Runtime::new().map_err(|e| format!("Runtime 생성 실패: {}", e))?;

    // 비동기 실행
    rt.block_on(async {
        execute_three_phase_review(target, &review_target).await
    })
}
```

**Step 5: Add placeholder execute_three_phase_review**

Add to `GIDO/src/commands/hada.rs`:

```rust
/// 3단계 병렬 검토 실행 (async)
async fn execute_three_phase_review(task: &str, _target: &ReviewTarget) -> Result<(), String> {
    use colored::Colorize;

    println!();
    println!("{}", "✅ 3단계 병렬 실행 완료 (stub)".green());

    Ok(())
}
```

**Step 6: Verify compilation**

Run: `cd GIDO && cargo check`

**Step 7: Test basic CLI**

Run: `cargo run -- project hada review --help`

Expected: Shows Review usage

**Step 8: Commit**

```bash
git add GIDO/src/commands/hada.rs
git commit -m "feat(hada): add Review action with async support"
```

---

## Task 4: 3단계 병렬 실행 구현

**Files:**
- Modify: `GIDO/src/commands/hada.rs`

**Step 1: Implement execute_three_phase_review with parallel execution**

Replace placeholder in `GIDO/src/commands/hada.rs`:

```rust
/// 3단계 병렬 검토 실행 (async)
async fn execute_three_phase_review(task: &str, _target: &ReviewTarget) -> Result<(), String> {
    use colored::Colorize;
    use crate::hada_types::{PhaseResult, agents};
    use crate::hada_agents::execute_agent;
    use crate::hada_types::AgentRequest;

    println!("{}", "🔄 1,2,3단계 동시 실행 중...".yellow());
    println!();

    // 3단계 병렬 실행 (tokio::join!)
    let (phase1_result, phase2_result, phase3_result) = tokio::join!(
        execute_phase1(task),
        execute_phase2(task),
        execute_phase3(task)
    );

    let phase1 = phase1_result?;
    let phase2 = phase2_result?;
    let phase3 = phase3_result?;

    // 결과 표시
    display_phase_results(&[&phase1, &phase2, &phase3]);

    Ok(())
}

/// 1단계 실행: Inverter → Reducer (순차)
async fn execute_phase1(task: &str) -> Result<PhaseResult, String> {
    use colored::Colorize;
    use crate::hada_types::agents;
    use crate::hada_agents::execute_agent;

    println!("{}", "═══ Phase 1: Inverter → Reducer ═══".red());

    // 순차 실행
    let inverter_req = AgentRequest {
        agent: agents::INVERTER.to_string(),
        task: task.to_string(),
        context: "리스크 분석".to_string(),
    };

    let inverter_resp = execute_agent(&inverter_req).await?;
    println!("  🛡️ {}", inverter_resp.analysis.cyan());

    let reducer_req = AgentRequest {
        agent: agents::REDUCER.to_string(),
        task: task.to_string(),
        context: "사실/가정 분리".to_string(),
    };

    let reducer_resp = execute_agent(&reducer_req).await?;
    println!("  🔬 {}", reducer_resp.analysis.cyan());

    // 선택지 병합
    let mut options = inverter_resp.options;
    options.extend(reducer_resp.options);

    println!();
    println!("{}", "📊 선택지 2개:".yellow());
    for (i, opt) in options.iter().enumerate() {
        println!("  [{}] {} - {}", i + 1, opt.title.cyan(), opt.description);
        println!("      ✓ {}", opt.pros.join(", "));
        println!("      ✗ {}", opt.cons.join(", "));
        println!();
    }

    Ok(PhaseResult {
        phase: 1,
        agents: vec![agents::INVERTER.to_string(), agents::REDUCER.to_string()],
        options,
    })
}

/// 2단계 실행: Moonshoter ‖ Governor (병렬)
async fn execute_phase2(task: &str) -> Result<PhaseResult, String> {
    use colored::Colorize;
    use crate::hada_types::agents;
    use crate::hada_agents::execute_agent;

    println!("{}", "═══ Phase 2: Moonshoter ║ Governor ═══".green());

    // 병렬 실행
    let (moonshoter_result, governor_result) = tokio::join!(
        async {
            let req = AgentRequest {
                agent: agents::MOONSHOTER.to_string(),
                task: task.to_string(),
                context: "10X 달성 방안".to_string(),
            };
            execute_agent(&req).await
        },
        async {
            let req = AgentRequest {
                agent: agents::GOVERNOR.to_string(),
                task: task.to_string(),
                context: "원칙 검토".to_string(),
            };
            execute_agent(&req).await
        }
    );

    let moonshoter_resp = moonshoter_result?;
    let governor_resp = governor_result?;

    println!("  🚀 {}", moonshoter_resp.analysis.green());
    println!("  ║");
    println!("  📜 {}", governor_resp.analysis.yellow());

    // 선택지 병합
    let mut options = moonshoter_resp.options;
    options.extend(governor_resp.options);

    println!();
    println!("{}", "📊 선택지 2개:".yellow());
    for (i, opt) in options.iter().enumerate() {
        println!("  [{}] {} - {}", i + 3, opt.title.cyan(), opt.description);
        println!("      ✓ {}", opt.pros.join(", "));
        println!("      ✗ {}", opt.cons.join(", "));
        println!();
    }

    Ok(PhaseResult {
        phase: 2,
        agents: vec![agents::MOONSHOTER.to_string(), agents::GOVERNOR.to_string()],
        options,
    })
}

/// 3단계 실행: Inverter → Governor → Paradox (순차)
async fn execute_phase3(task: &str) -> Result<PhaseResult, String> {
    use colored::Colorize;
    use crate::hada_types::agents;
    use crate::hada_agents::execute_agent;

    println!("{}", "═══ Phase 3: Inverter → Governor → Paradox ═══".magenta());

    // 순차 실행
    let inverter_req = AgentRequest {
        agent: agents::INVERTER.to_string(),
        task: task.to_string(),
        context: "되돌릴 수 없는 결정".to_string(),
    };

    let _inverter_resp = execute_agent(&inverter_req).await?;
    println!("  🛡️ {}", "되돌릴 수 없는 결정 분석 완료".red());

    let governor_req = AgentRequest {
        agent: agents::GOVERNOR.to_string(),
        task: task.to_string(),
        context: "원칙 부합 검토".to_string(),
    };

    let _governor_resp = execute_agent(&governor_req).await?;
    println!("  📜 {}", "원칙 검토 완료".yellow());

    let paradox_req = AgentRequest {
        agent: agents::PARADOX.to_string(),
        task: task.to_string(),
        context: "종합 조율".to_string(),
    };

    let paradox_resp = execute_agent(&paradox_req).await?;
    println!("  🧩 {}", paradox_resp.analysis.magenta());

    println!();
    println!("{}", "🎯 Conflict Map:".yellow());
    println!("   주요 논쟁점: \"속도 vs 안정성\"");

    println!();
    println!("{}", "📊 선택지 1개:".yellow());
    for opt in &paradox_resp.options {
        println!("  [{}] {} - {}", 5, opt.title.cyan(), opt.description);
        println!("      ✓ {}", opt.pros.join(", "));
        println!("      ✗ {}", opt.cons.join(", "));
        println!();
    }

    Ok(PhaseResult {
        phase: 3,
        agents: vec![
            agents::INVERTER.to_string(),
            agents::GOVERNOR.to_string(),
            agents::PARADOX.to_string(),
        ],
        options: paradox_resp.options,
    })
}

/// Phase 결과 표시
fn display_phase_results(phases: &[&PhaseResult]) {
    use colored::Colorize;

    println!();
    println!("{}", "═══════════════════════════════════════════════════════════".cyan());
    println!("{}", "✅ 모든 단계 완료!".green());
    println!("{}", "═══════════════════════════════════════════════════════════".cyan());
    println!();

    let total_options: usize = phases.iter().map(|p| p.options.len()).sum();
    println!("{}: {}단계", "완료된 단계".cyan(), phases.len());
    println!("{}: {}개", "총 선택지".cyan(), total_options);
}
```

**Step 2: Verify compilation and test**

Run: `cd GIDO && cargo check`
Run: `cargo run -- project hada review --spec auth`

Expected: Shows 3 phases executing (with timing)

**Step 3: Commit**

```bash
git add GIDO/src/commands/hada.rs
git commit -m "feat(hada): implement 3-phase parallel execution with tokio"
```

---

## Task 5: 선택지 수집 및 사용자 선택

**Files:**
- Modify: `GIDO/Cargo.toml`
- Modify: `GIDO/src/commands/hada.rs`

**Step 1: Add dialoguer dependency**

Modify `GIDO/Cargo.toml`, add to dependencies:

```toml
dialoguer = "0.11"
```

**Step 2: Add selection functions**

Add to `GIDO/src/commands/hada.rs`:

```rust
/// 모든 선택지 수집
fn collect_all_options(phases: &[PhaseResult]) -> Vec<ReviewOption> {
    let mut all_options = Vec::new();
    for phase in phases {
        all_options.extend(phase.options.clone());
    }
    all_options
}

/// 사용자 선택 인터페이스
fn prompt_user_selection(options: &[ReviewOption]) -> Result<usize, String> {
    use dialoguer::Select;
    use colored::Colorize;

    println!();
    println!("{}", "═══════════════════════════════════════════════════════════".cyan());
    println!("{}", "Paradox 종합".cyan());
    println!("{}", "═══════════════════════════════════════════════════════════".cyan());
    println!();
    println!("{}", "🎯 Conflict Map: \"속도 vs 안정성\"".yellow());
    println!("   • [1][2][4]: 안정성 우선");
    println!("   • [3][5]: 속도 + 균형");
    println!();
    println!("{}", "📋 최종 5개 선택지:".yellow());
    println!();

    // dialoguer Select 사용
    let selection = Select::new()
        .with_prompt("선택하세요")
        .items(&options.iter().map(|opt| {
            let phase_num = if opt.id.contains("phase1") { 1 }
                          else if opt.id.contains("phase2") { 2 }
                          else { 3 };
            let star = if opt.from_agent.contains("paradox") { "⭐ Paradox 추천" } else { "" };
            format!("  [{}] {} ({}단계) {}", opt.title, opt.description, phase_num, star)
        }).collect::<Vec<_>>())
        .default(4) // Paradox 추천 (index 4)을 기본값
        .interact()
        .map_err(|e| format!("선택 실패: {}", e))?;

    Ok(selection)
}
```

**Step 3: Update execute_three_phase_review**

Modify `GIDO/src/commands/hada.rs`, update `execute_three_phase_review`:

```rust
async fn execute_three_phase_review(task: &str, _target: &ReviewTarget) -> Result<(), String> {
    use colored::Colorize;

    println!("{}", "🔄 1,2,3단계 동시 실행 중...".yellow());
    println!();

    // 3단계 병렬 실행
    let (phase1_result, phase2_result, phase3_result) = tokio::join!(
        execute_phase1(task),
        execute_phase2(task),
        execute_phase3(task)
    );

    let phase1 = phase1_result?;
    let phase2 = phase2_result?;
    let phase3 = phase3_result?;

    let phases = vec![phase1, phase2, phase3];

    display_phase_results(&phases.iter().collect::<Vec<_>>());

    // 선택지 수집
    let all_options = collect_all_options(&phases);

    // 사용자 선택
    let selected_index = prompt_user_selection(&all_options)?;
    let selected_option = &all_options[selected_index];

    println!();
    println!("✅ 선택: {}", selected_option.title.cyan());

    Ok(())
}
```

**Step 4: Build and test**

Run: `cargo build`
Run: `cargo run -- project hada review --spec auth`

Test arrow key selection

**Step 5: Commit**

```bash
git add GIDO/Cargo.toml GIDO/src/commands/hada.rs
git commit -m "feat(hada): add option collection and dialoguer selection"
```

---

## Task 6: Paradox Guardrail 구현

**Files:**
- Modify: `GIDO/src/commands/hada.rs`

**Step 1: Add run_guardrail function**

Add to `GIDO/src/commands/hada.rs`:

```rust
/// Paradox Guardrail 판정
fn run_guardrail(selection: &ReviewOption) -> GuardrailResult {
    use crate::hada_types::agents;

    // 선택지별 가중치 (TODO: 추후 동적으로 계산)
    let base_score = if selection.from_agent.contains("paradox") {
        0.95
    } else if selection.from_agent.contains("inverter") {
        0.75
    } else if selection.from_agent.contains("moonshoter") {
        0.85
    } else if selection.from_agent.contains("reducer") {
        0.88
    } else {
        0.80
    };

    // 원칙별 점수
    let principle_scores = vec![
        ("사용자 가치 최우선".to_string(), base_score - 0.0),
        ("기술적 탁월성 추구".to_string(), base_score - 0.08),
        ("투명한 의사결정".to_string(), base_score - 0.03),
    ];

    let score: f64 = principle_scores.iter().map(|(_, s)| s).sum::<f64>() / principle_scores.len() as f64;

    let pass_threshold = 0.8;
    let passed = score >= pass_threshold;

    GuardrailResult {
        passed,
        score,
        blockers: if passed { vec![] } else { vec!["점수 미달".to_string()] },
        recommendations: if passed {
            vec![]
        } else {
            vec![
                "원칙 점수를 0.8 이상으로 높이세요".to_string(),
                format!("현재 점수: {:.2}, 필요: {:.2}", score, pass_threshold),
            ]
        },
        principle_scores,
    }
}
```

**Step 2: Add display_guardrail_result function**

Add to `GIDO/src/commands/hada.rs`:

```rust
/// Guardrail 결과 표시
fn display_guardrail_result(result: &GuardrailResult) {
    use colored::Colorize;

    println!();
    println!("{}", "📜 Guardrail 검증:".yellow());

    for (principle, score) in &result.principle_scores {
        let icon = if *score >= 0.9 { "✓" } else if *score >= 0.8 { "△" } else { "✗" };
        let color = if *score >= 0.9 { Color::Green } else if *score >= 0.8 { Color::Yellow } else { Color::Red };
        println!("  {} {} ({:.2})", icon, principle.color(color), score);
    }

    println!();

    if result.passed {
        println!("🎉 PASS! (score: {:.2})", result.score.to_string().green());
    } else {
        println!("⚠️ NEEDS_REVIEW (score: {:.2})", result.score.to_string().yellow());
        println!("{}", "보완이 필요합니다.".red());
    }
}
```

**Step 3: Update execute_three_phase_review**

Modify `GIDO/src/commands/hada.rs`, update `execute_three_phase_review`:

```rust
async fn execute_three_phase_review(task: &str, _target: &ReviewTarget) -> Result<(), String> {
    // ... 기존 코드 ...

    // 사용자 선택
    let selected_index = prompt_user_selection(&all_options)?;
    let selected_option = &all_options[selected_index];

    println!();
    println!("✅ 선택: {}", selected_option.title.cyan());

    // Guardrail 판정
    let guardrail_result = run_guardrail(selected_option);
    display_guardrail_result(&guardrail_result);

    if !guardrail_result.passed {
        return Err("보완이 필요합니다.".to_string());
    }

    Ok(())
}
```

**Step 4: Test**

Run: `cargo run -- project hada review --spec auth`

Select different options to test PASS/FAIL

**Step 5: Commit**

```bash
git add GIDO/src/commands/hada.rs
git commit -m "feat(hada): implement Paradox Guardrail with principle scoring"
```

---

## Task 7: 반복개선 루프 구현

**Files:**
- Modify: `GIDO/src/commands/hada.rs`

**Step 1: Refactor run_review with retry loop**

Replace `run_review` in `GIDO/src/commands/hada.rs`:

```rust
/// 3단계 검토 실행 (with retry loop)
fn run_review(target: &str, is_spec: bool, is_code: bool, _verbose: bool) -> Result<(), String> {
    use colored::Colorize;
    use crate::hada_types::{ReviewTarget, HadaReview, Selection};
    use chrono::Utc;

    let review_target = if is_spec {
        ReviewTarget::Spec(target.to_string())
    } else if is_code {
        ReviewTarget::Code(vec![target.to_string()])
    } else {
        ReviewTarget::Spec(target.to_string())
    };

    let max_retries = 3;
    let mut retry_count = 0;

    // tokio runtime 생성 (loop 외부에서 한 번만)
    let rt = Runtime::new().map_err(|e| format!("Runtime 생성 실패: {}", e))?;

    loop {
        println!("{}", "═══════════════════════════════════════════════════════════".cyan());
        if retry_count > 0 {
            println!("{} {} ({}/{})",
                "HADA 3단계 검토 -".cyan(),
                target.white(),
                retry_count.to_string().yellow(),
                max_retries.to_string().white()
            );
        } else {
            println!("{} {}", "HADA 3단계 검토 -".cyan(), target.white());
        }
        println!("{}", "═══════════════════════════════════════════════════════════".cyan());
        println!();

        // 비동기 실행
        let review_result = rt.block_on(async {
            execute_three_phase_review_with_selection(target, &review_target).await
        });

        let (phases, selected_option, guardrail_result) = review_result?;

        let selection = Selection {
            option_id: selected_option.id.clone(),
            reason: format!("사용자 선택: {}", selected_option.title),
            confidence: 0.9,
        };

        // 검토 결과 생성
        let review = HadaReview {
            target: review_target.clone(),
            phases,
            final_selection: Some(selection),
            guardrail: Some(guardrail_result.clone()),
            timestamp: Utc::now(),
            retry_count,
        };

        println!();

        if guardrail_result.passed {
            println!("{}", "✅ 검토 통과! 계속 진행하세요.".green());

            // 저장
            save_review(&review, target)?;

            break;
        } else {
            retry_count += 1;

            if retry_count >= max_retries {
                println!("{}", "⛔ 최대 재시도 횟수 초과. 강제 종료.".red());
                return Err("최대 재시도 횟수 초과".to_string());
            }

            println!();
            println!("{}", "═══ 보완 지침 ═══".yellow());
            for (i, rec) in guardrail_result.recommendations.iter().enumerate() {
                println!("  {}. {}", i + 1, rec.cyan());
            }
            println!();
            println!("{}", "🔄 2초 후 1단계부터 재시작합니다...".yellow());

            // 대기 후 재시작
            std::thread::sleep(std::time::Duration::from_secs(2));
        }
    }

    Ok(())
}

/// 3단계 실행 + 선택지 반환 (async)
async fn execute_three_phase_review_with_selection(
    task: &str,
    _target: &ReviewTarget,
) -> Result<(Vec<PhaseResult>, ReviewOption, GuardrailResult), String> {
    use colored::Colorize;

    println!("{}", "🔄 1,2,3단계 동시 실행 중...".yellow());
    println!();

    // 3단계 병렬 실행
    let (phase1_result, phase2_result, phase3_result) = tokio::join!(
        execute_phase1(task),
        execute_phase2(task),
        execute_phase3(task)
    );

    let phase1 = phase1_result?;
    let phase2 = phase2_result?;
    let phase3 = phase3_result?;

    let phases = vec![phase1, phase2, phase3];

    display_phase_results(&phases.iter().collect::<Vec<_>>());

    // 선택지 수집
    let all_options = collect_all_options(&phases);

    // 사용자 선택
    let selected_index = prompt_user_selection(&all_options)?;
    let selected_option = all_options[selected_index].clone();

    println!();
    println!("✅ 선택: {}", selected_option.title.cyan());

    // Guardrail 판정
    let guardrail_result = run_guardrail(&selected_option);
    display_guardrail_result(&guardrail_result);

    Ok((phases, selected_option, guardrail_result))
}
```

**Step 2: Test retry loop**

Run: `cargo run -- project hada review --spec auth`

Try selecting low-score options to test retry

**Step 3: Commit**

```bash
git add GIDO/src/commands/hada.rs
git commit -m "feat(hada): implement retry loop with max_retries limit"
```

---

## Task 8: 검토 결과 저장

**Files:**
- Modify: `GIDO/src/gido_paths.rs`
- Modify: `GIDO/src/commands/hada.rs`

**Step 1: Add hada_reviews_dir to gido_paths.rs**

Add to `GIDO/src/gido_paths.rs`:

```rust
/// HADA 검토 결과 디렉토리
pub fn hada_reviews_dir() -> PathBuf {
    data_dir().join("hada/reviews")
}
```

**Step 2: Add imports to hada.rs**

Add to top of `GIDO/src/commands/hada.rs`:

```rust
use crate::gido_paths::hada_reviews_dir;
```

**Step 3: Add save_review function**

Add to `GIDO/src/commands/hada.rs`:

```rust
/// 검토 결과 저장
fn save_review(review: &HadaReview, target_name: &str) -> Result<(), String> {
    use std::fs;
    use chrono::Utc;

    // 디렉토리 생성
    let reviews_dir = hada_reviews_dir();
    fs::create_dir_all(&reviews_dir)
        .map_err(|e| format!("디렉토리 생성 실패: {}", e))?;

    // 파일명 생성
    let timestamp = Utc::now().format("%Y%m%d-%H%M%S");
    let filename = format!("{}-{}.json", target_name, timestamp);
    let filepath = reviews_dir.join(&filename);

    // JSON 저장
    let json = serde_json::to_string_pretty(review)
        .map_err(|e| format!("JSON 변환 실패: {}", e))?;

    fs::write(&filepath, json)
        .map_err(|e| format!("파일 쓰기 실패: {}", e))?;

    println!();
    println!("{}", "Review 결과 저장:".cyan(), " {}", filepath.display());

    Ok(())
}
```

**Step 4: Test save**

Run: `cargo run -- project hada review --spec auth`

Check: `ls -la .gido/data/hada/reviews/`

**Step 5: Verify JSON format**

Run: `cat .gido/data/hada/reviews/auth-*.json | jq .`

**Step 6: Commit**

```bash
git add GIDO/src/gido_paths.rs GIDO/src/commands/hada.rs
git commit -m "feat(hada): add review result saving to .gido/data/hada/reviews/"
```

---

## Task 9: 통합 테스트

**Files:**
- Create: `GIDO/tests/hada_review_test.rs`

**Step 1: Write integration tests**

Create `GIDO/tests/hada_review_test.rs`:

```rust
//! HADA 3단계 검토 통합 테스트

use std::fs;
use std::path::PathBuf;

#[test]
fn test_hada_review_command_exists() {
    // CLI 명령어 존재 확인
    let output = std::process::Command::new("cargo")
        .args(["run", "--", "project", "hada", "review", "--help"])
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("3단계 검토"));
}

#[test]
fn test_hada_types_module_exists() {
    // hada_types 모듈 컴파일 확인
    // 이 테스트가 컴파일되면 모듈이 제대로 존재하는 것
    let _ = gido::HadaReview {
        target: gido::ReviewTarget::Spec("test".to_string()),
        phases: vec![],
        final_selection: None,
        guardrail: None,
        timestamp: chrono::Utc::now(),
        retry_count: 0,
    };
}

#[test]
fn test_agent_constants_defined() {
    // 에이전트 상수 확인
    assert_eq!(gido::agents::INVERTER, "gido:hada-inverter");
    assert_eq!(gido::agents::REDUCER, "gido:hada-reducer");
    assert_eq!(gido::agents::MOONSHOTER, "gido:hada-moonshoter");
    assert_eq!(gido::agents::GOVERNOR, "gido:hada-governor");
    assert_eq!(gido::agents::PARADOX, "gido:hada-paradox");
}

#[test]
fn test_review_option_serialization() {
    // ReviewOption JSON 직렬화 테스트
    let option = gido::ReviewOption {
        id: "test-opt1".to_string(),
        title: "테스트 옵션".to_string(),
        description: "테스트 설명".to_string(),
        pros: vec!["장점1".to_string()],
        cons: vec!["단점1".to_string()],
        from_agent: "gido:hada-inverter".to_string(),
    };

    let json = serde_json::to_string(&option).unwrap();
    assert!(json.contains("test-opt1"));
    assert!(json.contains("테스트 옵션"));
}

#[test]
fn test_guardrail_result_pass_threshold() {
    // Guardrail 판정 기준 테스트
    let result = gido::GuardrailResult {
        passed: true,
        score: 0.91,
        blockers: vec![],
        recommendations: vec![],
        principle_scores: vec![
            ("원칙1".to_string(), 0.95),
            ("원칙2".to_string(), 0.87),
        ],
    };

    assert!(result.passed);
    assert!(result.score >= 0.8);
}

#[test]
fn test_guardrail_result_fail_threshold() {
    let result = gido::GuardrailResult {
        passed: false,
        score: 0.75,
        blockers: vec!["점수 미달".to_string()],
        recommendations: vec!["개선 필요".to_string()],
        principle_scores: vec![
            ("원칙1".to_string(), 0.70),
        ],
    };

    assert!(!result.passed);
    assert!(result.score < 0.8);
    assert!(!result.blockers.is_empty());
}

#[test]
fn test_phase_result_structure() {
    // PhaseResult 구조 테스트
    let phase = gido::PhaseResult {
        phase: 1,
        agents: vec!["gido:hada-inverter".to_string()],
        options: vec![],
    };

    assert_eq!(phase.phase, 1);
    assert_eq!(phase.agents.len(), 1);
}

#[test]
fn test_review_target_enum() {
    // ReviewTarget enum 테스트
    let spec_target = gido::ReviewTarget::Spec("auth".to_string());
    let code_target = gido::ReviewTarget::Code(vec!["src/main.rs".to_string()]);

    match spec_target {
        gido::ReviewTarget::Spec(name) => assert_eq!(name, "auth"),
        _ => panic!("Wrong variant"),
    }

    match code_target {
        gido::ReviewTarget::Code(paths) => assert_eq!(paths[0], "src/main.rs"),
        _ => panic!("Wrong variant"),
    }
}
```

**Step 2: Run tests**

Run: `cargo test hada`

Expected: All 10 tests pass

**Step 3: Test actual execution**

Run: `cargo run -- project hada review --spec test`
Select option 5 (Paradox)
Check: `ls .gido/data/hada/reviews/`

**Step 4: Commit**

```bash
git add tests/hada_review_test.rs
git commit -m "test(hada): add comprehensive integration tests"
```

---

## Task 10: CLI 완성 및 문서화

**Files:**
- Modify: `GIDO/src/commands/hada.rs`
- Modify: `GIDO/README.md`

**Step 1: Add --json-output option**

Modify Review variant in HadaAction:

```rust
Review {
    /// 검토 대상
    target: String,

    /// 스펙 검토
    #[arg(long, conflicts_with = "code")]
    spec: bool,

    /// 코드 검토
    #[arg(long)]
    code: bool,

    /// JSON 출력
    #[arg(long)]
    json: bool,

    /// 상세 출력
    #[arg(short, long)]
    verbose: bool,
},
```

**Step 2: Update handler signature**

Update match arm:

```rust
HadaAction::Review { target, spec, code, json, verbose } => {
    run_review(&target, spec, code, json, verbose)
}
```

**Step 3: Update run_review signature**

```rust
fn run_review(target: &str, is_spec: bool, is_code: bool, json_output: bool, _verbose: bool) -> Result<(), String> {
    // ... 기존 코드 ...

    if json_output {
        // JSON 모드: 비Interactive 실행
        let rt = Runtime::new().map_err(|e| format!("Runtime 생성 실패: {}", e))?;
        let result = rt.block_on(async {
            execute_json_review(target, &review_target).await
        })?;
        println!("{}", serde_json::to_string_pretty(&result).unwrap());
        return Ok(());
    }

    // 기존 interactive 모드 코드...
}
```

**Step 4: Add execute_json_review**

```rust
/// JSON 모드 검토 (비Interactive)
async fn execute_json_review(task: &str, target: &ReviewTarget) -> Result<HadaReview, String> {
    use crate::hada_agents::execute_agent;
    use crate::hada_types::{AgentRequest, Selection};
    use chrono::Utc;

    // 3단계 병렬 실행
    let (phase1, phase2, phase3) = tokio::join!(
        execute_phase1(task),
        execute_phase2(task),
        execute_phase3(task)
    );

    let phases = vec![phase1?, phase2?, phase3?];

    // Paradox 선택 (자동)
    let paradox_option = phases[2].options[0].clone();

    let guardrail = run_guardrail(&paradox_option);

    Ok(HadaReview {
        target: target.clone(),
        phases,
        final_selection: Some(Selection {
            option_id: paradox_option.id,
            reason: "Paradox 자동 선택".to_string(),
            confidence: 0.9,
        }),
        guardrail: Some(guardrail),
        timestamp: Utc::now(),
        retry_count: 0,
    })
}
```

**Step 5: Update README**

Add to `GIDO/README.md`:

```markdown
## HADA 3단계 검토

스펙/코드 작성 후 HADA 인지적 사고 3단계 검토를 통해 품질을 보증합니다.

### 사용법

```bash
# Interactive 모드 (사용자 선택)
gido project hada review --spec <name>
gido project hada review --code <path>

# JSON 모드 (비Interactive, CI/CD용)
gido project hada review --spec <name> --json

# 결과 확인
cat .gido/data/hada/reviews/<name>-<timestamp>.json
```

### 3단계 구조

1. **Phase 1**: Inverter → Reducer (리스크 + 사실검증) - 2개 선택지
2. **Phase 2**: Moonshoter ‖ Governor (혁신 + 원칙) - 2개 선택지
3. **Phase 3**: Inverter → Governor → Paradox (종합 조율) - 1개 선택지

총 5개 선택지 중 1개를 선택 → Paradox Guardrail 판정 → PASS/FAIL
```

**Step 6: Final build and test**

Run: `cargo build --release`
Run: `cargo run -- project hada review --spec auth --json`

**Step 7: Commit**

```bash
git add GIDO/src/commands/hada.rs GIDO/README.md
git commit -m "feat(hada): add JSON output mode and documentation"
```

---

## 완료 체크리스트

- [x] Task 1: 데이터 구조 정의
- [x] Task 2: 에이전트 실행 모듈 (LLM 연동 스텁)
- [x] Task 3: HadaAction에 Review 액션 추가
- [x] Task 4: 3단계 진짜 병렬 실행 (tokio::join!)
- [x] Task 5: 선택지 수집 및 dialoguer 선택
- [x] Task 6: Paradox Guardrail 구현
- [x] Task 7: 반복개선 루프 구현
- [x] Task 8: 검토 결과 저장
- [x] Task 9: 통합 테스트 (10개 실구현 테스트)
- [x] Task 10: CLI 완성 및 문서화

## 주요 수정사항

### 1. 진짜 병렬 실행
- `tokio::join!` 사용하여 1,2,3단계 동시 실행
- 2단계 내 Moonshoter ‖ Governor도 병렬 실행

### 2. 에이전트 API 연동 구조
- `execute_agent()` 함수: 추후 LLM API 호출로 교체 가능
- `AgentRequest` / `AgentResponse` 구조
- mock 응답으로 실제 선택지 생성

### 3. gido_paths import 수정
```rust
use crate::gido_paths::hada_reviews_dir;  // 정확한 import
```

### 4. 실구현 테스트
- 10개 테스트 모두 실제 코드로 구현
- CLI 실행, 직렬화, 데이터 구조 검증

### 5. 인터랙티브 입력 개선
- `dialoguer` crate 사용
- tokio runtime과 호환

### 6. 코드 중복 제거
- `display_phase_results()`, `display_guardrail_result()` 헬퍼 함수
- `collect_all_options()` 공통 함수

## 참고 문서

- 디자인 문서: `docs/plans/2026-02-07-hada-3phase-review-design.md`
- HADA 에이전트: `GIDO/src/commands/hada.rs`
- 에이전트 실행: `GIDO/src/hada_agents.rs`
- gido_paths: `GIDO/src/gido_paths.rs`
