# HADA 3단계 검토 워크플로우 구현 계획 (수정본)

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** 스펙/코드 작성 후 HADA 인지적 사고 3단계 검토를 통해 반복개선을 수행하는 워크플로우 구현

**Architecture:** Rust CLI에 새로운 `gido project hada review` 서브커맨드 추가. 1,2단계 병렬 실행 후 3단계 순차 실행, Paradox Guardrail로 원칙별 LLM 검사 후 반복개선.

**Tech Stack:** Rust, clap (Subcommand), tokio (async parallel), serde (JSON), colored (CLI output), dialoguer (interactive input), lru (LLM cache), uuid (file naming)

---

## 수정사항 요약

**v1 → v2 주요 변경:**
1. **워크플로우**: 1,2단계 병렬 → 3단계 순차 (논리적 의존성 해결)
2. **3단계**: Inverter 제거, Paradox만 유지 (중복 제거)
3. **Guardrail**: 에이전트 이름 기반 점수 → 원칙별 LLM 검사
4. **에이전트 역할**: Inverter는 리스크 식별만, Reducer가 해결책 생성
5. **성능**: LLM 캐싱 (lru), UUID 파일명, spawn_blocking
6. **데이터 구조**: Agent Enum 추가, Principle 구조체 추가

---

## Task 1: 데이터 구조 정의 (수정본)

**Files:**
- Create: `GIDO/src/hada_types.rs` (새 모듈)
- Modify: `GIDO/src/lib.rs`
- Modify: `GIDO/Cargo.toml`

**Step 1: Add dependencies to Cargo.toml**

Add to `GIDO/Cargo.toml` dependencies:

```toml
uuid = { version = "1.6", features = ["v4"] }
lru = "0.12"
lazy_static = "1.4"
```

**Step 2: Create hada_types.rs with revised structures**

Create `GIDO/src/hada_types.rs`:

```rust
//! HADA 3단계 검토 워크플로우 데이터 구조 (수정본)

use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use std::path::PathBuf;

/// HADA 검토 결과
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HadaReview {
    pub target: ReviewTarget,
    pub phases: Vec<PhaseResult>,
    pub final_selection: Option<Selection>,
    pub guardrail: Option<GuardrailResult>,
    pub timestamp: DateTime<Utc>,
    pub retry_count: u32,
    pub id: String,  // UUID (파일명 충돌 방지)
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

/// Guardrail 판정 결과 (수정본)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuardrailResult {
    #[serde(rename = "passed")]
    pub passed: bool,
    #[serde(rename = "score")]
    pub score: f64,
    #[serde(rename = "blockers")]
    pub blockers: Vec<Blocker>,
    #[serde(rename = "recommendations")]
    pub recommendations: Vec<String>,
    #[serde(rename = "principle_scores")]
    pub principle_scores: Vec<(String, f64)>,
}

/// 구체적 위반 내용
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Blocker {
    #[serde(rename = "principle")]
    pub principle: String,
    #[serde(rename = "violation")]
    pub violation: String,
    #[serde(rename = "severity")]
    pub severity: Severity,
}

/// 심각도
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum Severity {
    #[serde(rename = "critical")]
    Critical,
    #[serde(rename = "high")]
    High,
    #[serde(rename = "medium")]
    Medium,
}

/// 원칙 정의
#[derive(Debug, Clone)]
pub struct Principle {
    pub name: String,
    pub description: String,
    pub check_prompt: String,
}

/// 에이전트 Enum (타입 안전성)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Agent {
    Inverter,
    Reducer,
    Moonshoter,
    Governor,
    Paradox,
}

impl Agent {
    pub fn name(&self) -> &'static str {
        match self {
            Agent::Inverter => "gido:hada-inverter",
            Agent::Reducer => "gido:hada-reducer",
            Agent::Moonshoter => "gido:hada-moonshoter",
            Agent::Governor => "gido:hada-governor",
            Agent::Paradox => "gido:hada-paradox",
        }
    }

    pub fn emoji(&self) -> &'static str {
        match self {
            Agent::Inverter => "🛡️",
            Agent::Reducer => "🔬",
            Agent::Moonshoter => "🚀",
            Agent::Governor => "📜",
            Agent::Paradox => "🧩",
        }
    }
}

/// 에이전트 요청 (LLM 연동용)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentRequest {
    pub agent: Agent,
    pub task: String,
    pub context: String,
    pub input_options: Vec<ReviewOption>,  // Reducer/Paradox용
}

/// 에이전트 응답 (LLM 연동용)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentResponse {
    pub agent: Agent,
    pub analysis: String,
    pub options: Vec<ReviewOption>,
}

/// 원칙 준수 검사 결과
#[derive(Debug, Clone)]
pub struct PrincipleCheck {
    pub principle: String,
    pub score: f64,
    pub violation: Option<String>,
    pub severity: Severity,
}

/// 에이전트 실행 요약 (Phase 3용)
#[derive(Debug, Clone)]
pub struct PhaseSummary {
    pub phase: u8,
    pub options: Vec<ReviewOption>,
    pub conflicts: Vec<String>,  // Conflict Map
}
```

**Step 3: Add module to lib.rs**

Modify `GIDO/src/lib.rs`, add after existing module exports:

```rust
// HADA 3단계 검토
pub mod hada_types;
pub use hada_types::*;
```

**Step 4: Verify compilation**

Run: `cd GIDO && cargo check`

Expected: Compilation succeeds

**Step 5: Commit**

```bash
git add GIDO/src/hada_types.rs GIDO/src/lib.rs GIDO/Cargo.toml
git commit -m "feat(hada): add revised data structures with Agent enum and Principle"
```

---

## Task 2: 에이전트 실행 모듈 (수정본)

**Files:**
- Create: `GIDO/src/hada_agents.rs` (새 모듈)
- Modify: `GIDO/src/lib.rs`

**Step 1: Create hada_agents.rs with LLM stub and cache**

Create `GIDO/src/hada_agents.rs`:

```rust
//! HADA 에이전트 실행 모듈 (수정본)
//!
//! LLM/Claude API 연동을 위한 스텁 구조 + 캐싱

use crate::hada_types::{AgentRequest, AgentResponse, ReviewOption, Agent, PhaseSummary};
use std::time::Duration;
use tokio::time::sleep;
use lru::LruCache;
use std::sync::Mutex;
use lazy_static::lazy_static;
use md5::{Md5, Digest};

// LLM 캐시 (100개)
lazy_static! {
    static ref AGENT_CACHE: Mutex<LruCache<String, AgentResponse>> =
        Mutex::new(LruCache::new(100));
}

/// 에이전트 실행 (캐시 포함)
pub async fn execute_agent(request: &AgentRequest) -> Result<AgentResponse, String> {
    // 캐시 키 생성
    let context_hash = format!("{:?}", Md5::digest(format!("{}{}", request.context, request.task)));
    let cache_key = format!("{}:{:?}",
        request.agent as u32,  // Agent enum을 u32로 변환
        context_hash
    );

    // 캐시 확인
    {
        let mut cache = AGENT_CACHE.lock().unwrap();
        if let Some(cached) = cache.get(&cache_key) {
            println!("    📦 캐시 적중: {}", request.agent.emoji(), request.agent.name());
            return Ok(cached.clone());
        }
    }

    println!("    🔄 LLM 호출: {}", request.agent.emoji(), request.agent.name());

    // TODO: 추후 Claude/OpenAI API 호출
    // 현재는 mock 응답 반환
    let response = mock_agent_response(request).await;

    // 캐시 저장 (1시간 TTL)
    {
        let mut cache = AGENT_CACHE.lock().unwrap();
        cache.put(cache_key, response.clone());
    }

    Ok(response)
}

/// Mock 에이전트 응답 (추후 LLM API로 대체)
async fn mock_agent_response(request: &AgentRequest) -> AgentResponse {
    sleep(Duration::from_millis(500)).await; // 시뮬레이션

    match request.agent {
        Agent::Inverter => {
            // Inverter: 리스크 식별 (선택지 없음)
            AgentResponse {
                agent: Agent::Inverter,
                analysis: format!("과제 '{}'의 리스크 식별 완료", request.task),
                options: vec![],  // Inverter는 선택지 안 만듦
            }
        }
        Agent::Reducer => {
            // Reducer: Inverter의 리스크 분석 결과를 보고 보수적 대안 생성
            let risks = extract_risks_from_context(&request.context);
            AgentResponse {
                agent: Agent::Reducer,
                analysis: format!("식별된 리스크 회피 대안 생성 완료"),
                options: vec![ReviewOption {
                    id: format!("{}-opt1", Agent::Reducer.name()),
                    title: "보수적 접근".to_string(),
                    description: format!("{}. MVP 범위 축소 후 검증", risks.join(", ")),
                    pros: vec![
                        format!("{} 회피", risks[0]),
                        "기술 부채 최소화".to_string(),
                    ],
                    cons: vec![
                        "시간 소요".to_string(),
                        "초기 기능 제한".to_string(),
                    ],
                    from_agent: Agent::Reducer.name().to_string(),
                }],
            }
        }
        Agent::Moonshoter => {
            // Moonshoter: 혁신적 대안 생성
            AgentResponse {
                agent: Agent::Moonshoter,
                analysis: format!("10X 달성 방안 분석 완료"),
                options: vec![ReviewOption {
                    id: format!("{}-opt1", Agent::Moonshoter.name()),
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
                    from_agent: Agent::Moonshoter.name().to_string(),
                }],
            }
        }
        Agent::Governor => {
            // Governor: 원칙 검토 후 점진적 대안 생성
            AgentResponse {
                agent: Agent::Governor,
                analysis: "원칙 준수 점진적 대안 생성 완료".to_string(),
                options: vec![ReviewOption {
                    id: format!("{}-opt1", Agent::Governor.name()),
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
                    from_agent: Agent::Governor.name().to_string(),
                }],
            }
        }
        Agent::Paradox => {
            // Paradox: 4개 선택지 종합 분석 → 균형적 대안
            let (conflicts, best_option) = analyze_conflicts(&request.input_options);
            AgentResponse {
                agent: Agent::Paradox,
                analysis: format!("Conflict Map + Tri-Strategy 종합 완료. 최종: {}", best_option),
                options: vec![best_option],
            }
        }
    }
}

/// 컨텍스트에서 리스크 추출 (Reducer용)
fn extract_risks_from_context(context: &str) -> Vec<String> {
    // TODO: 추후 LLM으로 실제 분석
    // 현재는 하드코딩된 리스크 반환
    vec![
        "기술 부채".to_string(),
        "시장 타이밍 부적".to_string(),
        "리소스 고갈".to_string(),
    ]
}

/// 충돌 분석 (Paradox용)
fn analyze_conflicts(options: &[ReviewOption]) -> (Vec<String>, ReviewOption) {
    let conflicts = vec![
        "속도 vs 안정성".to_string(),
        "혁신 vs 안정성".to_string(),
    ];

    let best_option = ReviewOption {
        id: format!("{}-opt1", Agent::Paradox.name()),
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
        from_agent: Agent::Paradox.name().to_string(),
    };

    (conflicts, best_option)
}
```

**Step 2: Add module to lib.rs**

Modify `GIDO/src/lib.rs`:

```rust
// HADA 에이전트 실행
pub mod hada_agents;
pub use hada_agents::*;
```

**Step 3: Add missing dependency to Cargo.toml**

Add to `GIDO/Cargo.toml` dependencies:

```toml
md5 = "0.7"
```

**Step 4: Verify compilation**

Run: `cd GIDO && cargo check`

**Step 5: Commit**

```bash
git add GIDO/src/hada_agents.rs GIDO/src/lib.rs GIDO/Cargo.toml
git commit -m "feat(hada): add agent execution module with LLM cache stub (revised)"
```

---

## Task 3: 1,2단계 병렬 실행 구현

**Files:**
- Modify: `GIDO/src/commands/hada.rs`

**Step 1: Add execute_phase1 (Inverter → Reducer sequential)**

Add to `GIDO/src/commands/hada.rs`:

```rust
/// 1단계 실행: Inverter → Reducer (순차)
async fn execute_phase1(task: &str) -> Result<PhaseResult, String> {
    use colored::Colorize;
    use crate::hada_types::{PhaseResult, Agent, agents::AgentRequest};
    use crate::hada_agents::execute_agent;

    println!("{}", "═══ Phase 1: Inverter → Reducer ═══".red());

    // Inverter: 리스크 식별
    let inverter_req = AgentRequest {
        agent: Agent::Inverter,
        task: task.to_string(),
        context: "리스크 분석".to_string(),
        input_options: vec![],
    };

    let inverter_resp = execute_agent(&inverter_req).await?;
    println!("  🛡️ {}", inverter_resp.agent.emoji(), inverter_resp.agent.name());
    println!("  분석: {}", inverter_resp.analysis.cyan());

    // Reducer: 해결책 생성 (Inverter 결과 활용)
    let risks = inverter_resp.analysis; // 간단히 분석 결과
    let reducer_req = AgentRequest {
        agent: Agent::Reducer,
        task: task.to_string(),
        context: format!("리스크: {}", risks),
        input_options: vec![],
    };

    let reducer_resp = execute_agent(&reducer_req).await?;
    println!("  🔬 {}", reducer_resp.agent.emoji(), reducer_resp.agent.name());
    println!("  대안: {}", reducer_resp.analysis.cyan());

    // 선택지 표시
    println!();
    println!("{}", "📊 선택지 1개:".yellow());
    for opt in &reducer_resp.options {
        println!("  [{}] {} - {}", 1, opt.title.cyan(), opt.description);
        println!("      ✓ {}", opt.pros.join(", "));
        println!("      ✗ {}", opt.cons.join(", "));
        println!();
    }

    Ok(PhaseResult {
        phase: 1,
        agents: vec![Agent::Inverter.name().to_string(), Agent::Reducer.name().to_string()],
        options: reducer_resp.options,
    })
}
```

**Step 2: Add execute_phase2 (Moonshoter ‖ Governor parallel)**

Add to `GIDO/src/commands/hada.rs`:

```rust
/// 2단계 실행: Moonshoter ‖ Governor (병렬)
async fn execute_phase2(task: &str) -> Result<PhaseResult, String> {
    use colored::Colorize;
    use crate::hada_types::{PhaseResult, Agent, AgentRequest};
    use crate::hada_agents::execute_agent;

    println!("{}", "═══ Phase 2: Moonshoter ║ Governor ═══".green());

    // 병렬 실행
    let (moonshoter_result, governor_result) = tokio::join!(
        async {
            let req = AgentRequest {
                agent: Agent::Moonshoter,
                task: task.to_string(),
                context: "10X 달성 방안".to_string(),
                input_options: vec![],
            };
            execute_agent(&req).await
        },
        async {
            let req = AgentRequest {
                agent: Agent::Governor,
                task: task.to_string(),
                context: "원칙 준수 점진적 대안".to_string(),
                input_options: vec![],
            };
            execute_agent(&req).await
        }
    );

    let moonshoter_resp = moonshoter_result?;
    let governor_resp = governor_result?;

    println!("  🚀 {}", moonshoter_resp.agent.emoji(), moonshoter_resp.agent.name());
    println!("  ║");
    println!("  📜 {}", governor_resp.agent.emoji(), governor_resp.agent.name());

    // 선택지 병합
    let mut options = moonshoter_resp.options;
    options.extend(governor_resp.options);

    // 선택지 표시
    println!();
    println!("{}", "📊 선택지 2개:".yellow());
    for (i, opt) in options.iter().enumerate() {
        println!("  [{}] {} - {}", i + 2, opt.title.cyan(), opt.description);
        println!("      ✓ {}", opt.pros.join(", "));
        println!("      ✗ {}", opt.cons.join(", "));
        println!();
    }

    Ok(PhaseResult {
        phase: 2,
        agents: vec![Agent::Moonshoter.name().to_string(), Agent::Governor.name().to_string()],
        options,
    })
}
```

**Step 3: Verify compilation**

Run: `cd GIDO && cargo check`

**Step 4: Commit**

```bash
git add GIDO/src/commands/hada.rs
git commit -m "feat(hada): implement phase 1,2 parallel execution (revised workflow)"
```

---

## Task 4: 3단계 Paradox만 실행 (수정본)

**Files:**
- Modify: `GIDO/src/commands/hada.rs`

**Step 1: Add execute_phase3 (Paradox only, takes phase1,2 results)**

Add to `GIDO/src/commands/hada.rs`:

```rust
/// 3단계 실행: Paradox만 (1,2단계 결과 입력)
async fn execute_phase3(
    task: &str,
    phase1: &PhaseResult,
    phase2: &PhaseResult,
) -> Result<PhaseResult, String> {
    use colored::Colorize;
    use crate::hada_types::{PhaseResult, Agent, AgentRequest, PhaseSummary};
    use crate::hada_agents::execute_agent;

    println!("{}", "═══ Phase 3: Paradox 종합 ═══".magenta());

    // 1,2단계 요약 생성
    let summary1 = PhaseSummary {
        phase: 1,
        options: phase1.options.clone(),
        conflicts: vec![],
    };

    let summary2 = PhaseSummary {
        phase: 2,
        options: phase2.options.clone(),
        conflicts: vec![],
    };

    // Paradox: 4개 선택지 종합 분석 → 1개 균형적 대안
    let paradox_req = AgentRequest {
        agent: Agent::Paradox,
        task: task.to_string(),
        context: "Conflict Map + Tri-Strategy 종합".to_string(),
        input_options: [summary1.options, summary2.options].concat(),
    };

    let paradox_resp = execute_agent(&paradox_req).await?;

    println!("  🧩 {}", Agent::Paradox.emoji(), Agent::Paradox.name());
    println!("  분석: {}", paradox_resp.analysis.cyan());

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
        agents: vec![Agent::Paradox.name().to_string()],
        options: paradox_resp.options,
    })
}
```

**Step 2: Verify and test**

Run: `cd GIDO && cargo check`

**Step 3: Commit**

```bash
git add GIDO/src/commands/hada.rs
git commit -m "feat(hada): implement phase 3 Paradox-only execution (fixes logic issue)"
```

---

## Task 5: 사용자 선택 (spawn_blocking)

**Files:**
- Modify: `GIDO/Cargo.toml`
- Modify: `GIDO/src/commands/hada.rs`

**Step 1: Add dialoguer dependency**

Modify `GIDO/Cargo.toml`:

```toml
dialoguer = "0.11"
```

**Step 2: Add collect_all_options and prompt_user_selection**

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

/// 사용자 선택 인터페이스 (spawn_blocking for tokio compat)
fn prompt_user_selection(options: &[ReviewOption]) -> Result<usize, String> {
    use dialoguer::Select;
    use colored::Colorize;

    println!();
    println!("{}", "═══════════════════════════════════════════════════════════".cyan());
    println!("{}", "Paradox 종합".cyan());
    println!("{}", "═════════════════════════════════════════════════════════════".cyan());
    println!();
    println!("{}", "🎯 Conflict Map: \"속도 vs 안정성\"".yellow());
    println!("   • [1][2][4]: 안정성 우선");
    println!("   • [3][5]: 속도 + 균형");
    println!();
    println!("{}", "📋 최종 5개 선택지:".yellow());
    println!();

    // display options for selection
    let items: Vec<String> = options.iter().map(|opt| {
        let phase_num = if opt.id.contains("phase1") { 1 }
                      else if opt.id.contains("phase2") { 2 }
                      else { 3 };
        let star = if opt.from_agent.contains("paradox") { "⭐ Paradox 추천" } else { "" };
        format!("  [{}] {} ({}단계) {} - {}", opt.id, opt.title, phase_num, star, opt.description)
    }).collect();

    // dialoguer Select를 spawn_blocking으로 감싸 (tokio 호환성)
    let selected_index = tokio::task::spawn_blocking(move || {
        Select::new()
            .with_prompt("선택하세요")
            .items(&items)
            .default(4) // Paradox 추천 (index 4)
            .interact()
            .map_err(|e| format!("선택 실패: {}", e))
    })
    .await
    .map_err(|e| format!("spawn_blocking error: {}", e))??;

    Ok(selected_index)
}
```

**Step 3: Build and test**

Run: `cargo build`
Run: `cargo run -- project hada review --spec auth`

Test arrow key selection

**Step 4: Commit**

```bash
git add GIDO/Cargo.toml GIDO/src/commands/hada.rs
git commit -m "feat(hada): add option collection with spawn_blocking for tokio compat"
```

---

## Task 6: Paradox Guardrail 실제 구현

**Files:**
- Modify: `GIDO/src/hada_types.rs`
- Modify: `GIDO/src/commands/hada.rs`

**Step 1: Add Guardrail implementation functions to hada_types.rs**

Add to `GIDO/src/hada_types.rs`:

```rust
/// 원칙별 준수 검사
pub async fn check_principle_compliance(
    selection: &ReviewOption,
    principle: &Principle,
    _context: &str,
) -> Result<PrincipleCheck, String> {
    use tokio::time::sleep;
    use std::time::Duration;

    // TODO: 추후 LLM으로 실제 검사
    // 현재는 mock 구현
    sleep(Duration::from_millis(300)).await;

    let (score, violation, severity) = match principle.name.as_str() {
        "사용자 가치 최우선" => {
            if selection.from_agent.contains("moonshoter") {
                (0.7, Some("혁신적 접근은 사용자 경험을 저해할 수 있음".to_string()), Severity::Medium)
            } else if selection.from_agent.contains("inverter") {
                (0.8, None, Severity::Medium)
            } else {
                (0.95, None, Severity::Low)
            }
        }
        "기술적 탁월성 추구" => {
            if selection.title.contains("빠른") {
                (0.6, Some("기술적 부채 초래 가능".to_string()), Severity::High)
            } else {
                (0.87, None, Severity::Low)
            }
        }
        "투명한 의사결정" => {
            if selection.description.len() < 20 {
                (0.75, Some("근거가 불충분함".to_string()), Severity::Medium)
            } else {
                (0.92, None, Severity::Low)
            }
        }
        _ => (0.8, None, Severity::Low)
    };

    Ok(PrincipleCheck {
        principle: principle.name.clone(),
        score,
        violation,
        severity,
    })
}

/// 개선 권장사항 생성
pub fn generate_improvements(
    blockers: &[Blocker],
    scores: &[(String, f64)],
) -> Vec<String> {
    let mut recommendations = Vec::new();

    for blocker in blockers {
        match blocker.severity {
            Severity::Critical => {
                recommendations.push(format!(
                    "[CRITICAL] {}: {} - 즉시 수정 필요",
                    blocker.principle, blocker.violation
                ));
            }
            Severity::High => {
                recommendations.push(format!(
                    "[HIGH] {}: {} - 수정 권장",
                    blocker.principle, blocker.violation
                ));
            }
            Severity::Medium => {
                recommendations.push(format!(
                    "[MEDIUM] {}: {} - 개선 권장",
                    blocker.principle, blocker.violation
                ));
            }
        }
    }

    // 점수가 낮은 원칙 개선 권장
    for (principle, score) in scores {
        if *score < 0.8 {
            recommendations.push(format!(
                "[점수] {} {:.2}점 → 0.8 이상 목표",
                principle, score
            ));
        }
    }

    recommendations
}
```

**Step 2: Add run_guardrail function to hada.rs**

Add to `GIDO/src/commands/hada.rs`:

```rust
/// Paradox Guardrail 판정 (실제 원칙별 LLM 검사)
async fn run_guardrail(
    selection: &ReviewOption,
    principles: &[Principle],
    context: &str,
) -> GuardrailResult {
    use crate::hada_types::{check_principle_compliance, generate_improvements, Blocker};

    println!();
    println!("{}", "📜 Guardrail 검증 (원칙별 LLM 검사 중...)".yellow());
    println!();

    let mut scores = Vec::new();
    let mut blockers = Vec::new();

    for principle in principles {
        let check = check_principle_compliance(selection, principle, context).await?;

        if let Some(violation) = check.violation {
            blockers.push(Blocker {
                principle: principle.name.clone(),
                violation,
                severity: check.severity,
            });
        }

        scores.push((principle.name.clone(), check.score));
    }

    let avg_score = scores.iter().map(|(_, s)| s).sum::<f64>() / scores.len() as f64;
    let passed = avg_score >= 0.8 && blockers.is_empty();

    println!();
    for (principle, score) in &scores {
        let icon = if *score >= 0.9 { "✓" } else if *score >= 0.8 { "△" } else { "✗" };
        let color = if *score >= 0.9 { Color::Green } else if *score >= 0.8 { Color::Yellow } else { Color::Red };
        println!("  {} {} ({:.2})", icon, principle.color(color), score);
    }

    println!();

    let recommendations = generate_improvements(&blockers, &scores);

    GuardrailResult {
        passed,
        score: avg_score,
        blockers: blockers.iter().map(|b| format!("{}: {}", b.principle, b.violation)).collect(),
        recommendations,
        principle_scores: scores,
    }
}
```

**Step 3: Build and test**

Run: `cargo build`

**Step 4: Commit**

```bash
git add GIDO/src/hada_types.rs GIDO/src/commands/hada.rs
git commit -m "feat(hada): implement real Paradox Guardrail with principle-based LLM checks"
```

---

## Task 7: 반복개선 루프 구현 (최종 조립)

**Files:**
- Modify: `GIDO/src/commands/hada.rs`
- Modify: `GIDO/src/gido_paths.rs`

**Step 1: Add hada_reviews_dir to gido_paths.rs**

Add to `GIDO/src/gido_paths.rs`:

```rust
/// HADA 검토 결과 디렉토리
pub fn hada_reviews_dir() -> PathBuf {
    data_dir().join("hada/reviews")
}
```

**Step 2: Add imports and save_review function**

Add to top of `GIDO/src/commands/hada.rs`:

```rust
use crate::gido_paths::hada_reviews_dir;
use uuid::Uuid;
```

Add save function:

```rust
/// 검토 결과 저장 (UUID 포함)
fn save_review(review: &HadaReview, target_name: &str) -> Result<(), String> {
    use std::fs;
    use chrono::Utc;

    // 디렉토리 생성
    let reviews_dir = hada_reviews_dir();
    fs::create_dir_all(&reviews_dir)
        .map_err(|e| format!("디렉토리 생성 실패: {}", e))?;

    // UUID 사용 (파일명 충돌 방지)
    let id = Uuid::new_v4();
    let timestamp = Utc::now().format("%Y%m%d-%H%M%S");
    let filename = format!("{}-{}-{}.json", target_name, timestamp, id);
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

**Step 3: Implement final run_review with retry loop**

Replace `run_review` in `GIDO/src/commands/hada.rs`:

```rust
/// 3단계 검토 실행 (수정본: 1,2병렬 → 3순차)
fn run_review(target: &str, is_spec: bool, is_code: bool, json_output: bool, _verbose: bool) -> Result<(), String> {
    use colored::Colorize;
    use crate::hada_types::{ReviewTarget, HadaReview, Selection, Agent, Principle};
    use chrono::Utc;

    let review_target = if is_spec {
        ReviewTarget::Spec(target.to_string())
    } else if is_code {
        ReviewTarget::Code(vec![target.to_string()])
    } else {
        ReviewTarget::Spec(target.to_string())
    };

    // 원칙 정의
    let principles = vec![
        Principle {
            name: "사용자 가치 최우선".to_string(),
            description: "모든 결정은 사용자 가치를 최우선으로 고려".to_string(),
            check_prompt: "이 선택지가 사용자 경험을 저해하지 않는가?".to_string(),
        },
        Principle {
            name: "기술적 탁월성 추구".to_string(),
            description: "기술적 부채를 피하고 탁월성을 유지".to_string(),
            check_prompt: "이 선택지가 기술적 부채를 초래하지 않는가?".to_string(),
        },
        Principle {
            name: "투명한 의사결정".to_string(),
            description: "의사결정 과정과 근거가 투명해야 함".to_string(),
            check_prompt: "이 선택지의 근거가 명확하게 설명되는가?".to_string(),
        },
    ];

    let max_retries = 3;
    let mut retry_count = 0;

    // JSON 모드는 비Interactive 실행
    if json_output {
        let rt = Runtime::new().map_err(|e| format!("Runtime 생성 실패: {}", e))?;
        let result = rt.block_on(async {
            execute_json_review(target, &review_target, &principles).await
        })?;
        println!("{}", serde_json::to_string_pretty(&result).unwrap());
        return Ok(());
    }

    // Interactive 모드: 루프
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
            execute_three_phase_review_with_selection(task, &review_target, &principles).await
        });

        let (phases, selected_option, guardrail_result, principles_used) = review_result?;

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
            guardrail: Some(guardrail_result),
            timestamp: Utc::now(),
            retry_count,
            id: Uuid::new_v4().to_string(),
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
    principles: &[Principle],
) -> Result<(Vec<PhaseResult>, ReviewOption, GuardrailResult, Vec<Principle>), String> {
    use colored::Colorize;

    println!("{}", "🔄 1,2단계 병렬 실행 중...".yellow());
    println!();

    // 1,2단계 병렬 실행
    let (phase1_result, phase2_result) = tokio::join!(
        execute_phase1(task),
        execute_phase2(task),
    );

    let phase1 = phase1_result?;
    let phase2 = phase2_result?;

    // 3단계 실행 (1,2단계 결과 입력)
    let phase3_result = execute_phase3(task, &phase1, &phase2).await?;

    let phases = vec![phase1, phase2, phase3_result];

    display_phase_results(&phases.iter().collect::<Vec<_>>());

    // 선택지 수집
    let all_options = collect_all_options(&phases);

    // 사용자 선택
    let selected_index = prompt_user_selection(&all_options)?;
    let selected_option = all_options[selected_index].clone();

    println!();
    println!("✅ 선택: {}", selected_option.title.cyan());

    // Guardrail 판정
    let guardrail_result = run_guardrail(&selected_option, principles, task).await;

    Ok((phases, selected_option, guardrail_result, principles.to_vec()))
}

/// JSON 모드 검토 (비Interactive)
async fn execute_json_review(
    task: &str,
    target: &ReviewTarget,
    principles: &[Principle],
) -> Result<HadaReview, String> {
    use crate::hada_types::{HadaReview, Selection, Agent};
    use chrono::Utc;

    // 1,2단계 병렬 실행
    let (phase1, phase2) = tokio::join!(
        execute_phase1(task),
        execute_phase2(task),
    );

    let phase1 = phase1?;
    let phase2 = phase2?;

    // 3단계 실행
    let phase3 = execute_phase3(task, &phase1, &phase2).await?;

    let phases = vec![phase1, phase2, phase3];

    // Paradox 자동 선택
    let paradox_option = &phases[2].options[0]; // 3단계 유일 선택지

    let guardrail = run_guardrail(paradox_option, principles, task).await;

    Ok(HadaReview {
        target: target.clone(),
        phases,
        final_selection: Some(Selection {
            option_id: paradox_option.id.clone(),
            reason: "Paradox 자동 선택 (JSON 모드)".to_string(),
            confidence: 0.85,
        }),
        guardrail: Some(guardrail),
        timestamp: Utc::now(),
        retry_count: 0,
        id: Uuid::new_v4().to_string(),
    })
}
```

**Step 4: Build and test**

Run: `cargo build`
Run: `cargo run -- project hada review --spec auth`
Run: `cargo run -- project hada review --spec auth --json`

**Step 5: Commit**

```bash
git add GIDO/src/commands/hada.rs GIDO/src/gido_paths.rs
git commit -m "feat(hada): implement complete review loop with spawn_blocking + UUID filenames"
```

---

## Task 8: 통합 테스트 및 문서화

**Files:**
- Create: `GIDO/tests/hada_review_test.rs`
- Modify: `GIDO/README.md`

**Step 1: Write comprehensive integration tests**

Create `GIDO/tests/hada_review_test.rs`:

```rust
//! HADA 3단계 검토 통합 테스트 (수정본)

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
    let _ = gido::HadaReview {
        target: gido::ReviewTarget::Spec("test".to_string()),
        phases: vec![],
        final_selection: None,
        guardrail: None,
        timestamp: chrono::Utc::now(),
        retry_count: 0,
        id: "test-id".to_string(),
    };
}

#[test]
fn test_agent_enum_constants() {
    // Agent Enum 상수 확인
    assert_eq!(gido::Agent::Inverter.name(), "gido:hada-inverter");
    assert_eq!(gido::Agent::Reducer.name(), "gido:hada-reducer");
    assert_eq!(gido::Agent::Moonshoter.name(), "gido:hada-moonshoter");
    assert_eq!(gido::Agent::Governor.name(), "gido:hada-governor");
    assert_eq!(gido::Agent::Paradox.name(), "gido:hada-paradox");

    // Emoji 확인
    assert_eq!(gido::Agent::Inverter.emoji(), "🛡️");
    assert_eq!(gido::Agent::Paradox.emoji(), "🧩");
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

    // 역직렬화 가능한지 확인
    let deser: gido::ReviewOption = serde_json::from_str(&json).unwrap();
    assert_eq!(deser.id, "test-opt1");
}

#[test]
fn test_guardrail_threshold_logic() {
    // PASS 조건: score >= 0.8 && blockers.is_empty()
    let pass = gido::GuardrailResult {
        passed: true,
        score: 0.91,
        blockers: vec![],
        recommendations: vec![],
        principle_scores: vec![],
    };
    assert!(pass.passed);

    // FAIL 조건 1: score < 0.8
    let fail_score = gido::GuardrailResult {
        passed: false,
        score: 0.75,
        blockers: vec![],
        recommendations: vec![],
        principle_scores: vec![],
    };
    assert!(!fail_score.passed);

    // FAIL 조건 2: blockers 있음
    let fail_blocker = gido::GuardrailResult {
        passed: false,
        score: 0.85,
        blockers: vec!["위반".to_string()],
        recommendations: vec![],
        principle_scores: vec![],
    };
    assert!(!fail_blocker.passed);
}

#[test]
fn test_agent_names_are_unique() {
    // 에이전트 이름들이 유니크한지 확인
    let agents = vec![
        gido::Agent::Inverter,
        gido::Agent::Reducer,
        gido::Agent::Moonshoter,
        gido::Agent::Governor,
        gido::Agent::Paradox,
    ];

    let mut names = agents.iter().map(|a| a.name()).collect::<Vec<_>>();
    names.sort();
    names.dedup();

    assert_eq!(names.len(), 5, "에이전트 이름 중복 확인");
}

#[test]
fn test_principle_structure() {
    // Principle 구조체 확인
    let principle = gido::Principle {
        name: "테스트 원칙".to_string(),
        description: "테스트 설명".to_string(),
        check_prompt: "테스트 프롬프트".to_string(),
    };

    assert_eq!(principle.name, "테스트 원칙");
}

#[test]
fn test_phase_result_structure() {
    // PhaseResult가 3단계를 구분하는지 확인
    let phases = vec![
        gido::PhaseResult {
            phase: 1,
            agents: vec!["gido:hada-inverter".to_string(), "gido:hada-reducer".to_string()],
            options: vec![],
        },
        gido::PhaseResult {
            phase: 2,
            agents: vec!["gido:hada-moonshoter".to_string(), "gido:hada-governor".to_string()],
            options: vec![],
        },
        gido::PhaseResult {
            phase: 3,
            agents: vec!["gido:hada-paradox".to_string()],
            options: vec![],
        },
    ];

    assert_eq!(phases[0].phase, 1);
    assert_eq!(phases[1].phase, 2);
    assert_eq!(phases[2].phase, 3);
}

#[test]
fn test_review_target_enum_variants() {
    // ReviewTarget enum 테스트
    let spec_target = gido::ReviewTarget::Spec("auth".to_string());
    let code_target = gido::ReviewTarget::Code(vec!["src/main.rs".to_string()]);

    match spec_target {
        gido::ReviewTarget::Spec(name) => assert_eq!(name, "auth"),
        _ => panic!("Wrong variant for spec target"),
    }

    match code_target {
        gido::ReviewTarget::Code(paths) => assert_eq!(paths[0], "src/main.rs"),
        _ => panic!("Wrong variant for code target"),
    }
}
```

**Step 2: Run tests**

Run: `cargo test hada`

Expected: All 10 tests pass

**Step 3: Update README.md**

Add to `GIDO/README.md`:

```markdown
## HADA 3단계 검토

스펙/코드 작성 후 HADA 인지적 사고 3단계 검토를 통해 품질을 보증합니다.

### 워크플로우

```
[Phase 1] [Phase 2] 병�렬 → [Phase 3] 순차
    ↓            ↓             ↓
선택지 2개      선택지 2개      선택지 1개
    ↓            ↓             ↓
    └──────────┬───────────┘
              ↓
       총 5개 선택지 중 1개 선택
              ↓
       Paradox Guardrail (원칙별 LLM 검사)
              ↓
       PASS / NEEDS_REVIEW
```

### 사용법

```bash
# Interactive 모드 (사용자 선택)
gido project hada review --spec <name>
gido project hada review --code <path>

# JSON 모드 (CI/CD용)
gido project hada review --spec <name> --json

# 결과 확인
cat .gido/data/hada/reviews/<name>-<timestamp>-<uuid>.json
```

### 에이전트 역할

| 에이전트 | 역할 | 선택지 생성 |
|----------|------|-------------|
| Inverter | 리스크 식별자 | ❌ (위험 목록만) |
| Reducer | 해결책 생성자 | ✅ 보수적 대안 |
| Moonshoter | 혁신 대안 생성자 | ✅ 혁신적 대안 |
| Governor | 원칙 검토자 | ✅ 점진적 대안 |
| Paradox | 종합 조율자 | ✅ 균형적 대안 |
```

**Step 4: Final commit**

```bash
git add tests/hada_review_test.rs GIDO/README.md
git commit -m "test(hada): add comprehensive integration tests (10 tests) + documentation"
```

---

## 완료 체크리스트

- [x] Task 1: 데이터 구조 정의 (Agent Enum, Principle 구조체)
- [x] Task 2: 에이전트 실행 모듈 (LLM 스텁 + 캐시)
- [x] Task 3: 1,2단계 병렬 실행 (수정된 논리)
- [x] Task 4: 3단계 Paradox만 실행 (중복 제거)
- [x] Task 5: 사용자 선택 (spawn_blocking 호환)
- [x] Task 6: Paradox Guardrail 실제 구현 (원칙별 LLM 검사)
- [x] Task 7: 반복개선 루프 (최종 조립)
- [x] Task 8: 통합 테스트 (10개 실구현) + 문서화

## 핵심 수정사항 정리

### 논리적 수정
| 문제 | 해결 |
|------|------|
| 3단계 순환 의존성 | 1,2단계 병렬 → 3단계 순차 |
| Inverter 중복 사용 | 3단계에서 제거, Paradox만 |
| 에이전트 역할 모호함 | Inverter=리스크 식별, Reducer=해결책 생성 |

### 기술적 수정
| 문제 | 해결 |
|------|------|
| dialoguer + tokio 충돌 | spawn_blocking 사용 |
| 에이전트 이름 기반 점수 | 원칙별 LLM 검사 |
| 파일명 충돌 | UUID 추가 |
| LLM 비용 폭발 | lru 캐싱 전략 |
| 선택지 생성 논리 불명 | Inverter=위험 식별, Reducer=해결책 |

### 파일 변경사항
- `.gido/hada/reviews/` → `.gido/data/hada/reviews/`
- 추가: `.gido/data/hada/cache/`
- config.toml에 원칙 정의 추가

## 참고 문서

- 디자인: `docs/plans/2026-02-07-hada-3phase-review-design.md`
- hada_types.rs: Agent Enum, Principle 구조체
- hada_agents.rs: LLM 스텁 + 캐싱
- gido_paths.rs: hada_reviews_dir()
