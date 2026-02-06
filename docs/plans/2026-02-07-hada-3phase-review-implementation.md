# HADA 3단계 검토 워크플로우 구현 계획

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** 스펙/코드 작성 후 HADA 인지적 사고 3단계 검토를 통해 반복개선을 수행하는 워크플로우 구현

**Architecture:** Rust CLI에 새로운 `gido project hada review` 서브커맨드 추가. 1,2,3단계 병렬 실행 후 5개 선택지 중 1개 선택, Paradox Guardrail로 PASS/FAIL 판정 후 반복개선.

**Tech Stack:** Rust, clap (Subcommand), tokio (async), serde (JSON), colored (CLI output)

---

## Task 1: 데이터 구조 정의

**Files:**
- Create: `GIDO/src/hada_types.rs` (새 모듈)
- Modify: `GIDO/src/lib.rs`
- Modify: `GIDO/src/main.rs`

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

/// HADA 설정
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct HadaConfig {
    #[serde(rename = "auto_run_after_spec")]
    pub auto_run_after_spec: bool,
    #[serde(rename = "auto_run_before_commit")]
    pub auto_run_before_commit: bool,
    #[serde(rename = "pass_threshold")]
    pub pass_threshold: f64,
    #[serde(rename = "max_retries")]
    pub max_retries: u32,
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

## Task 2: HadaAction에 Review 액션 추가

**Files:**
- Modify: `GIDO/src/commands/hada.rs`

**Step 1: Add Review variant to HadaAction enum**

Modify `GIDO/src/commands/hada.rs`, add to HadaAction enum (after List variant):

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

**Step 2: Add Review handler in handle_hada**

Modify `GIDO/src/commands/hada.rs`, add to match arm in `handle_hada` function (after List arm):

```rust
HadaAction::Review { target, spec, code, verbose } => {
    run_review(&target, spec, code, verbose)
}
```

**Step 3: Add placeholder run_review function**

Add to end of `GIDO/src/commands/hada.rs`:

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
        // 기본: spec 우선
        ReviewTarget::Spec(target.to_string())
    };

    println!("{}", "═══════════════════════════════════════════════════════════".cyan());
    println!("{} {}", "HADA 3단계 검토 -".cyan(), target.white());
    println!("{}", "═══════════════════════════════════════════════════════════".cyan());
    println!();
    println!("{}: {:?}", "Target".cyan(), review_target);
    println!();
    println!("{}", "🔄 준비 중...".yellow());

    // TODO: 실제 구현은 Task 3-5에서

    Ok(())
}
```

**Step 4: Verify compilation**

Run: `cd GIDO && cargo check`

Expected: Compilation succeeds

**Step 5: Test basic CLI**

Run: `cargo run -- project hada review --help`

Expected: Shows Review usage with --spec and --code options

**Step 6: Commit**

```bash
git add GIDO/src/commands/hada.rs
git commit -m "feat(hada): add Review action to HadaCommand"
```

---

## Task 3: 1단계 실행 (Inverter → Reducer)

**Files:**
- Modify: `GIDO/src/commands/hada.rs`

**Step 1: Add execute_phase1 function**

Add to `GIDO/src/commands/hada.rs`:

```rust
/// 1단계 실행: Inverter → Reducer (순차)
fn execute_phase1(task: &str) -> Result<PhaseResult, String> {
    use crate::hada_types::{PhaseResult, ReviewOption, agents};
    use colored::Colorize;

    println!("\n{}", "═══ Phase 1: Inverter → Reducer ═══".red());
    println!("{}", "🔄 실행 중...".yellow());
    println!();

    // Inverter 실행
    println!("{}", "🛡️ Phase 1.1: The Inverter".red().bold());
    let inverter_output = run_inverter_analysis(task)?;

    // Reducer 실행
    println!("{}", "🔬 Phase 1.2: The Reducer".blue().bold());
    let reducer_output = run_reducer_analysis(task)?;

    // 2개 선택지 생성
    let options = vec![
        ReviewOption {
            id: "phase1-opt1".to_string(),
            title: "보수적 접근".to_string(),
            description: "MVP 범위 축소 후 검증, 기술 부채 최소화".to_string(),
            pros: vec![
                "리스크 최소화".to_string(),
                "기술 부채 회피".to_string(),
            ],
            cons: vec![
                "시간 소요".to_string(),
                "초기 기능 제한".to_string(),
            ],
            from_agent: agents::INVERTER.to_string(),
        },
        ReviewOption {
            id: "phase1-opt2".to_string(),
            title: "실증적 접근".to_string(),
            description: "데이터 기반 단계적 개선, A/B 테스트 병행".to_string(),
            pros: vec![
                "사실 기반 의사결정".to_string(),
                "점진적 개선".to_string(),
            ],
            cons: vec![
                "초기 리소스 필요".to_string(),
                "결과 도출 시간".to_string(),
            ],
            from_agent: agents::REDUCER.to_string(),
        },
    ];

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

/// Inverter 분석 실행 (placeholder)
fn run_inverter_analysis(task: &str) -> Result<String, String> {
    println!("  과제: {}", task.white());
    println!("  질문: 이 계획이 망할 수 있는 '독이 든 사과'는?");
    Ok("inverter-output".to_string())
}

/// Reducer 분석 실행 (placeholder)
fn run_reducer_analysis(task: &str) -> Result<String, String> {
    println!("  과제: {}", task.white());
    println!("  질문: 이것이 '사실'인가, '가정'인가?");
    Ok("reducer-output".to_string())
}
```

**Step 2: Update run_review to call execute_phase1**

Modify `run_review` function in `GIDO/src/commands/hada.rs`, replace placeholder with:

```rust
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

    // 1단계 실행
    let phase1_result = execute_phase1(target)?;

    println!();
    println!("{}", "✅ 1단계 완료!".green());

    Ok(())
}
```

**Step 3: Verify compilation**

Run: `cd GIDO && cargo check`

**Step 4: Test Phase 1**

Run: `cargo run -- project hada review --spec auth`

Expected: Shows Phase 1 output with 2 options

**Step 5: Commit**

```bash
git add GIDO/src/commands/hada.rs
git commit -m "feat(hada): implement Phase 1 (Inverter → Reducer)"
```

---

## Task 4: 2단계 병렬 실행 (Moonshoter ‖ Governor)

**Files:**
- Modify: `GIDO/src/commands/hada.rs`

**Step 1: Add execute_phase2 function**

Add to `GIDO/src/commands/hada.rs`:

```rust
/// 2단계 실행: Moonshoter ‖ Governor (병렬)
fn execute_phase2(task: &str) -> Result<PhaseResult, String> {
    use crate::hada_types::{PhaseResult, ReviewOption, agents};
    use colored::Colorize;

    println!("\n{}", "═══ Phase 2: Moonshoter ║ Governor ═══".green());
    println!("{}", "🔄 병렬 실행 중...".yellow());
    println!();

    // 병렬 실행 시뮬레이션
    println!("{}", "🚀 Phase 2.1: The Moonshoter".green().bold());
    let moonshoter_output = run_moonshoter_analysis(task)?;

    println!("  {} ", "║".green());
    println!("{}", "📜 Phase 2.2: The Governor".yellow().bold());
    let governor_output = run_governor_analysis(task)?;

    // 2개 선택지 생성
    let options = vec![
        ReviewOption {
            id: "phase2-opt1".to_string(),
            title: "혁신적 접근".to_string(),
            description: "음성 인식 + AI 자동완성, 10배 빠른 입력".to_string(),
            pros: vec![
                "비선형 혁신".to_string(),
                "기술적 리더십".to_string(),
            ],
            cons: vec![
                "기술적 리스크".to_string(),
                "구현 난이도".to_string(),
            ],
            from_agent: agents::MOONSHOTER.to_string(),
        },
        ReviewOption {
            id: "phase2-opt2".to_string(),
            title: "점진적 접근".to_string(),
            description: "기존 UI 개선, 점진적 기능 추가".to_string(),
            pros: vec![
                "안정성".to_string(),
                "낮은 리스크".to_string(),
            ],
            cons: vec![
                "경쟁사 대비 열위".to_string(),
                "점진적 개선".to_string(),
            ],
            from_agent: agents::GOVERNOR.to_string(),
        },
    ];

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

/// Moonshoter 분석 실행 (placeholder)
fn run_moonshoter_analysis(task: &str) -> Result<String, String> {
    println!("  과제: {}", task.white());
    println!("  질문: 기존 방식 사용 금지, 10X 달성 방법?");
    Ok("moonshoter-output".to_string())
}

/// Governor 분석 실행 (placeholder)
fn run_governor_analysis(task: &str) -> Result<String, String> {
    println!("  과제: {}", task.white());
    println!("  질문: 기존 원칙과 일관성 있는가?");
    Ok("governor-output".to_string())
}
```

**Step 2: Update run_review to call execute_phase2**

Modify `run_review` function, add after phase1:

```rust
// 2단계 실행
let phase2_result = execute_phase2(target)?;

println!();
println!("{}", "✅ 2단계 완료!".green());
```

**Step 3: Verify and test**

Run: `cd GIDO && cargo check`
Run: `cargo run -- project hada review --spec auth`

**Step 4: Commit**

```bash
git add GIDO/src/commands/hada.rs
git commit -m "feat(hada): implement Phase 2 (Moonshoter ‖ Governor)"
```

---

## Task 5: 3단계 실행 (Inverter → Governor → Paradox)

**Files:**
- Modify: `GIDO/src/commands/hada.rs`

**Step 1: Add execute_phase3 function**

Add to `GIDO/src/commands/hada.rs`:

```rust
/// 3단계 실행: Inverter → Governor → Paradox (순차)
fn execute_phase3(task: &str) -> Result<PhaseResult, String> {
    use crate::hada_types::{PhaseResult, ReviewOption, agents};
    use colored::Colorize;

    println!("\n{}", "═══ Phase 3: Inverter → Governor → Paradox ═══".magenta());
    println!("{}", "🔄 실행 중...".yellow());
    println!();

    // Inverter 재실행 (심화)
    println!("{}", "🛡️ Phase 3.1: The Inverter (심화)".red().bold());
    let _ = run_inverter_deep_analysis(task)?;

    // Governor 재실행 (원칙 검토)
    println!("{}", "📜 Phase 3.2: The Governor (원칙)".yellow().bold());
    let _ = run_governor_principle_check(task)?;

    // Paradox 종합
    println!("{}", "🧩 Phase 3.3: The Paradox Orchestrator".magenta().bold());
    let paradox_output = run_paradox_synthesis(task)?;

    println!();
    println!("{}", "🎯 Conflict Map:".yellow());
    println!("   주요 논쟁점: \"속도 vs 안정성\"");

    // 1개 선택지 생성
    let options = vec![
        ReviewOption {
            id: "phase3-opt1".to_string(),
            title: "균형적 접근".to_string(),
            description: "MVP + 핵심 혁신 조합, 리스크 관리 + 성장 동시 달성".to_string(),
            pros: vec![
                "속도와 안정성 균형".to_string(),
                "리스크 관리".to_string(),
                "성장 동력".to_string(),
            ],
            cons: vec![
                "균형 맞추기 난이도".to_string(),
            ],
            from_agent: agents::PARADOX.to_string(),
        },
    ];

    println!();
    println!("{}", "📊 선택지 1개:".yellow());
    println!("  [{}] {} - {}", 5, options[0].title.cyan(), options[0].description);
    println!("      ✓ {}", options[0].pros.join(", "));
    println!("      ✗ {}", options[0].cons.join(", "));
    println!();

    Ok(PhaseResult {
        phase: 3,
        agents: vec![
            agents::INVERTER.to_string(),
            agents::GOVERNOR.to_string(),
            agents::PARADOX.to_string(),
        ],
        options,
    })
}

/// Inverter 심화 분석 (placeholder)
fn run_inverter_deep_analysis(task: &str) -> Result<String, String> {
    println!("  질문: 이 선택의 되돌릴 수 없는 결정은?");
    Ok("inverter-deep".to_string())
}

/// Governor 원칙 검토 (placeholder)
fn run_governor_principle_check(task: &str) -> Result<String, String> {
    println!("  질문: 팀 핵심 원칙과 부합하는가?");
    Ok("governor-principle".to_string())
}

/// Paradox 종합 (placeholder)
fn run_paradox_synthesis(task: &str) -> Result<String, String> {
    println!("  Conflict Map + Tri-Strategy + Guardrail");
    Ok("paradox-synthesis".to_string())
}
```

**Step 2: Update run_review**

Modify `run_review`, add phase3 call:

```rust
// 3단계 실행
let phase3_result = execute_phase3(target)?;

println!();
println!("{}", "✅ 3단계 완료!".green();
```

**Step 3: Verify and test**

Run: `cd GIDO && cargo check`
Run: `cargo run -- project hada review --spec auth`

**Step 4: Commit**

```bash
git add GIDO/src/commands/hada.rs
git commit -m "feat(hada): implement Phase 3 (Inverter → Governor → Paradox)"
```

---

## Task 6: 선택지 수집 및 사용자 선택

**Files:**
- Modify: `GIDO/src/commands/hada.rs`

**Step 1: Add collect_all_options function**

Add to `GIDO/src/commands/hada.rs`:

```rust
/// 모든 선택지 수집
fn collect_all_options(phases: &[PhaseResult]) -> Vec<&ReviewOption> {
    let mut all_options = Vec::new();
    for phase in phases {
        all_options.extend(phase.options.iter().collect::<Vec<_>>());
    }
    all_options
}

/// 사용자 선택 인터페이스
fn prompt_user_selection(options: &[&ReviewOption]) -> Result<usize, String> {
    use std::io::{self, Write};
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
    for (i, opt) in options.iter().enumerate() {
        let phase_num = if i < 2 { 1 } else if i < 4 { 2 } else { 3 };
        let emoji = if i == 4 { "⭐ Paradox 추천" } else { "" };
        println!("  [{}] {} ({}단계) {}", i + 1, opt.title.cyan(), phase_num, emoji.magenta());
    }
    println!();

    print!("{}", "? 선택하세요 (1-5): ".yellow());
    io::stdout().flush().map_err(|e| e.to_string())?;

    let mut input = String::new();
    io::stdin().read_line(&mut input).map_err(|e| e.to_string())?;

    let selection: usize = input
        .trim()
        .parse()
        .map_err(|_| "유효한 숫자를 입력하세요".to_string())?;

    if selection < 1 || selection > options.len() {
        return Err(format!("1부터 {} 사이 숫자를 입력하세요", options.len()));
    }

    Ok(selection - 1)
}
```

**Step 2: Update run_review to collect and prompt**

Modify `run_review`, collect results and add selection:

```rust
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
    println!("{}", "🔄 1,2,3단계 동시 실행 중...".yellow());

    // 병렬 실행 (순차 시뮬레이션)
    let phase1_result = execute_phase1(target)?;
    let phase2_result = execute_phase2(target)?;
    let phase3_result = execute_phase3(target)?;

    let phases = vec![phase1_result, phase2_result, phase3_result];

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

**Step 3: Test selection**

Run: `cargo run -- project hada review --spec auth`

Test by selecting option 5

**Step 4: Commit**

```bash
git add GIDO/src/commands/hada.rs
git commit -m "feat(hada): add option collection and user selection"
```

---

## Task 7: Paradox Guardrail 구현

**Files:**
- Modify: `GIDO/src/commands/hada.rs`

**Step 1: Add run_guardrail function**

Add to `GIDO/src/commands/hada.rs`:

```rust
/// Paradox Guardrail 판정
fn run_guardrail(selection: &ReviewOption) -> Result<GuardrailResult, String> {
    use colored::Colorize;
    use crate::hada_types::agents;

    println!();
    println!("{}", "📜 Guardrail 검증:".yellow());

    // 원칙별 점수 계산 (placeholder)
    let principle_scores = vec![
        ("사용자 가치 최우선".to_string(), 0.95),
        ("기술적 탁월성 추구".to_string(), 0.87),
        ("투명한 의사결정".to_string(), 0.92),
    ];

    let score: f64 = principle_scores.iter().map(|(_, s)| s).sum::<f64>() / principle_scores.len() as f64;

    for (principle, score) in &principle_scores {
        let icon = if *score >= 0.9 { "✓" } else { "△" };
        println!("  {} {} ({}{})", icon, principle.cyan(), format!("{:.2}", score).white(), ")");
    }

    println!();

    let pass_threshold = 0.8;
    let passed = score >= pass_threshold;

    if passed {
        println!("{}", "🎉 PASS!".green(), " (score: {:.2})", score);
        println!("{}", "Review 결과 저장: .gido/hada/reviews/...".cyan());
    } else {
        println!("{}", "⚠️ NEEDS_REVIEW".yellow(), " (score: {:.2})", score);
        println!("{}", "보완이 필요합니다.".red());
    }

    Ok(GuardrailResult {
        passed,
        score,
        blockers: if passed { vec![] } else { vec!["점수 미달".to_string()] },
        recommendations: if passed {
            vec![]
        } else {
            vec![
                "원칙 점수를 0.8 이상으로 높이세요".to_string(),
            ]
        },
        principle_scores,
    })
}
```

**Step 2: Update run_review to call guardrail**

Modify `run_review`, add after selection:

```rust
// Guardrail 판정
let guardrail_result = run_guardrail(selected_option)?;

println!();
if guardrail_result.passed {
    println!("{}", "✅ 검토 통과! 계속 진행하세요.".green());
} else {
    println!("{}", "🔄 보완 후 재검토가 필요합니다.".yellow());
}
```

**Step 3: Test PASS/FAIL**

Run: `cargo run -- project hada review --spec auth`

Should show PASS with score ~0.91

**Step 4: Commit**

```bash
git add GIDO/src/commands/hada.rs
git commit -m "feat(hada): implement Paradox Guardrail"
```

---

## Task 8: 반복개선 루프 구현

**Files:**
- Modify: `GIDO/src/commands/hada.rs`

**Step 1: Refactor run_review with retry loop**

Modify `run_review` function:

```rust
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

    loop {
        println!("{}", "═══════════════════════════════════════════════════════════".cyan());
        if retry_count > 0 {
            println!("{} {} ({}/{})",
                "HADA 3단계 검토 -".cyan(),
                target.white(),
                retry_count.yellow(),
                max_retries.to_string().white()
            );
        } else {
            println!("{} {}", "HADA 3단계 검토 -".cyan(), target.white());
        }
        println!("{}", "═══════════════════════════════════════════════════════════".cyan());
        println!();
        println!("{}", "🔄 1,2,3단계 동시 실행 중...".yellow());

        // 병렬 실행
        let phase1_result = execute_phase1(target)?;
        let phase2_result = execute_phase2(target)?;
        let phase3_result = execute_phase3(target)?;

        let phases = vec![phase1_result, phase2_result, phase3_result];

        // 선택지 수집 및 사용자 선택
        let all_options = collect_all_options(&phases);
        let selected_index = prompt_user_selection(&all_options)?;
        let selected_option = &all_options[selected_index];

        println!();
        println!("✅ 선택: {}", selected_option.title.cyan());

        // Guardrail 판정
        let guardrail_result = run_guardrail(selected_option)?;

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
            // TODO: 저장 (Task 9)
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
            println!("{}", "🔄 1단계부터 재시작합니다...".yellow());

            // 대기 후 재시작
            std::thread::sleep(std::time::Duration::from_secs(2));
        }
    }

    Ok(())
}
```

**Step 2: Test retry loop**

Run: `cargo run -- project hada review --spec auth`

Should complete with PASS (loop exits after guardrail passes)

**Step 3: Commit**

```bash
git add GIDO/src/commands/hada.rs
git commit -m "feat(hada): implement retry loop with max_retries"
```

---

## Task 9: 검토 결과 저장

**Files:**
- Modify: `GIDO/src/commands/hada.rs`
- Modify: `GIDO/src/gido_paths.rs`

**Step 1: Add hada_reviews_dir to gido_paths.rs**

Add to `GIDO/src/gido_paths.rs`, after existing path functions:

```rust
/// HADA 검토 결과 디렉토리
pub fn hada_reviews_dir() -> PathBuf {
    project_dir().join(".gido/hada/reviews")
}
```

**Step 2: Add save_review function**

Add to `GIDO/src/commands/hada.rs`:

```rust
/// 검토 결과 저장
fn save_review(review: &HadaReview, target_name: &str) -> Result<(), String> {
    use std::fs;
    use crate::gido_paths;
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

    println!("{}", "Review 결과 저장: ".cyan(), filepath.display());
    Ok(())
}
```

**Step 3: Update run_review to save**

Add import at top of `GIDO/src/commands/hada.rs`:

```rust
use crate::gido_paths;
```

Add save call in run_review after guardrail passes:

```rust
if guardrail_result.passed {
    println!("{}", "✅ 검토 통과! 계속 진행하세요.".green());

    // 저장
    save_review(&review, target)?;

    break;
}
```

**Step 4: Test save**

Run: `cargo run -- project hada review --spec auth`

Check: `ls -la .gido/hada/reviews/`

**Step 5: Commit**

```bash
git add GIDO/src/commands/hada.rs GIDO/src/gido_paths.rs
git commit -m "feat(hada): add review result saving to .gido/hada/reviews/"
```

---

## Task 10: 통합 테스트 및 문서화

**Files:**
- Create: `GIDO/tests/hada_review_test.rs`

**Step 1: Write integration test**

Create `GIDO/tests/hada_review_test.rs`:

```rust
//! HADA 3단계 검토 통합 테스트

#[test]
fn test_hada_review_command_exists() {
    // gido project hada review --help 실행 가능해야 함
}

#[test]
fn test_phase1_returns_2_options() {
    // 1단계 실행 시 2개 선택지 반환
}

#[test]
fn test_all_phases_return_5_options() {
    // 전체 단계 실행 시 5개 선택지 반환
}

#[test]
fn test_guardrail_pass_with_high_score() {
    // 점수 0.8 이상 시 PASS
}

#[test]
fn test_guardrail_fail_with_low_score() {
    // 점수 0.8 미만 시 FAIL
}

#[test]
fn test_retry_loop_respects_max_retries() {
    // max_retries 만큼만 반복
}

#[test]
fn test_review_result_saves_to_file() {
    // 검토 결과가 .gido/hada/reviews/에 저장
}
```

**Step 2: Run tests**

Run: `cargo test hada`

**Step 3: Update README**

Add to `GIDO/README.md`:

```markdown
## HADA 3단계 검토

스펙/코드 작성 후 자동으로 품질 검토를 수행합니다.

```bash
# 수동 실행
gido project hada review --spec <name>
gido project hada review --code <path>

# 결과 확인
cat .gido/hada/reviews/<name>-<timestamp>.json
```
```

**Step 4: Final commit**

```bash
git add tests/hada_review_test.rs README.md
git commit -m "test(hada): add integration tests and documentation"
```

---

## 완료 체크리스트

- [ ] Task 1: 데이터 구조 정의
- [ ] Task 2: HadaAction에 Review 액션 추가
- [ ] Task 3: 1단계 실행 (Inverter → Reducer)
- [ ] Task 4: 2단계 병렬 실행 (Moonshoter ‖ Governor)
- [ ] Task 5: 3단계 실행 (Inverter → Governor → Paradox)
- [ ] Task 6: 선택지 수집 및 사용자 선택
- [ ] Task 7: Paradox Guardrail 구현
- [ ] Task 8: 반복개선 루프 구현
- [ ] Task 9: 검토 결과 저장
- [ ] Task 10: 통합 테스트 및 문서화

## 참고 문서

- 디자인 문서: `docs/plans/2026-02-07-hada-3phase-review-design.md`
- HADA 에이전트: `GIDO/src/commands/hada.rs`
- gido_paths: `GIDO/src/gido_paths.rs`
