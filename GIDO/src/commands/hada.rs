//! Hada - 하다 (생각하는 AI) 인지적 사고 에이전트
//!
//! 4가지 인지적 사고 방식과 조율자를 제공합니다.
//!
//! 에이전트:
//! - The Inverter: 역전 사고 (위험/실패 분석)
//! - The Reducer: 제1원리 (사고 해체)
//! - The Moonshoter: 10X 사고 (질적 도약)
//! - The Governor: 원칙 관리 (시스템화)
//! - The Synthesis Orchestrator: 조율 (합성)

use clap::Subcommand;
use colored::Colorize;

// HADA 3단계 검토를 위한 임포트
use chrono::Utc;
use colored::Color;
use gido::gido_paths::hada_reviews_dir;
use gido::hada_agents::execute_agent;
use gido::hada_types::AgentResponse as HadaAgentResponse;
use gido::hada_types::{
    check_principle_compliance, count_by_severity, generate_improvements, should_escalate, Agent,
    AgentRequest, Blocker, GuardrailResult, HadaReview, PhaseResult, PhaseSummary, Principle,
    RealistCheckResult, ReviewMode, ReviewOption, ReviewTarget, Selection, SelfAuditResult,
    Severity,
};
use tokio::runtime::Runtime;
use uuid::Uuid;

/// Hada 액션
#[derive(Subcommand, Clone)]
pub enum HadaAction {
    /// 전체 생각 워크플로우 실행 (4에이전트 순차 실행)
    Think {
        /// 생각 과제
        task: String,

        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,
    },

    /// 역전 사고 (The Inverter)
    Inverter {
        /// 분석할 과제
        task: String,

        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,
    },

    /// 제1원리 사고 (The Reducer)
    Reducer {
        /// 분석할 과제
        task: String,

        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,
    },

    /// 10X 사고 (The Moonshoter)
    Moonshoter {
        /// 분석할 과제
        task: String,

        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,
    },

    /// 원칙 관리 (The Governor)
    Governor {
        /// 분석할 과제
        task: String,

        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,
    },

    /// 에이전트 목록
    List {
        /// 상세 정보
        #[arg(short, long)]
        verbose: bool,
    },
}

/// Hada 명령 핸들러
pub fn handle_hada(action: HadaAction) -> Result<(), String> {
    match action {
        HadaAction::Think { task, verbose } => run_think_workflow(&task, verbose),
        HadaAction::Inverter { task, verbose } => run_inverter(&task, verbose),
        HadaAction::Reducer { task, verbose } => run_reducer(&task, verbose),
        HadaAction::Moonshoter { task, verbose } => run_moonshoter(&task, verbose),
        HadaAction::Governor { task, verbose } => run_governor(&task, verbose),
        HadaAction::List { verbose } => list_agents(verbose),
    }
}

/// 전체 생각 워크플로우 (순차 실행 + Paradox 종합)
fn run_think_workflow(task: &str, _verbose: bool) -> Result<(), String> {
    println!(
        "{}",
        "═══════════════════════════════════════════════════════════".cyan()
    );
    println!(
        "{} {}",
        "HADA:".cyan().bold(),
        "Think Workflow".white().bold()
    );
    println!("{} {}", "TASK:".cyan(), task);
    println!(
        "{}",
        "═══════════════════════════════════════════════════════════".cyan()
    );
    println!();

    println!("{}", "워크플로우:".yellow().bold());
    println!(
        "  {} → {} → {} → {} → {}",
        "1. Inverter".red(),
        "2. Reducer".blue(),
        "3. Moonshoter".green(),
        "4. Governor".yellow(),
        "5. Paradox".magenta()
    );
    println!();

    // 4개 에이전트 응답 수집
    let rt = Runtime::new().map_err(|e| format!("Runtime 생성 실패: {}", e))?;

    let contra_response: HadaAgentResponse = rt.block_on(async {
        let req = AgentRequest {
            agent: Agent::Contra,
            task: task.to_string(),
            context: "리스크 분석 - 모든 계획의 파멸 시나리오 작성".to_string(),
            input_options: vec![],
        };
        execute_agent(&req).await
    })?;

    let radix_response: HadaAgentResponse = rt.block_on(async {
        let req = AgentRequest {
            agent: Agent::Radix,
            task: task.to_string(),
            context: "제1원리 분석 - 관습 해체, 순수 데이터와 물리적 제약 추출".to_string(),
            input_options: vec![],
        };
        execute_agent(&req).await
    })?;

    let astra_response: HadaAgentResponse = rt.block_on(async {
        let req = AgentRequest {
            agent: Agent::Astra,
            task: task.to_string(),
            context: "10X 사고 - 질적 도약 전략 제안".to_string(),
            input_options: vec![],
        };
        execute_agent(&req).await
    })?;

    let lex_response: HadaAgentResponse = rt.block_on(async {
        let req = AgentRequest {
            agent: Agent::Lex,
            task: task.to_string(),
            context: "원칙 관리 - 결정 일관성 유지, 학습 시스템 구축".to_string(),
            input_options: vec![],
        };
        execute_agent(&req).await
    })?;

    // Phase 1-4 출력 (기존과 동일하게)
    println!("\n{}", "═══ Phase 1: The Inverter (역전 사고) ═══".red());
    println!("{}", "🛡️ The Inverter".red().bold());
    println!("페르소나: 지독한 현실주의자이자 리스크 매니저");
    println!();
    println!("{} {}", "과제:".yellow(), task.white());
    println!();
    println!("{}", "🔴 리스크 분석:".red());
    println!("  {}", contra_response.analysis.cyan());
    println!();

    println!("\n{}", "═══ Phase 2: The Reducer (제1원리) ═══".blue());
    println!("{}", "🔬 The Reducer".blue().bold());
    println!("페르소나: 물리학자이자 논리학자");
    println!();
    println!("{} {}", "과제:".yellow(), task.white());
    println!();
    println!("{}", "📊 분석 결과:".blue());
    println!("  {}", radix_response.analysis.cyan());
    if !radix_response.options.is_empty() {
        println!();
        println!("{}", "📋 대안:".yellow());
        for (i, opt) in radix_response.options.iter().enumerate() {
            println!("  [{}] {} - {}", i + 1, opt.title.cyan(), opt.description);
        }
    }
    println!();

    println!("\n{}", "═══ Phase 3: The Moonshoter (10X 사고) ═══".green());
    println!("{}", "🚀 The Moonshoter".green().bold());
    println!("페르소나: 대담한 혁신가이자 비전가");
    println!();
    println!("{} {}", "과제:".yellow(), task.white());
    println!();
    println!("{}", "🚀 10X 방안:".green());
    println!("  {}", astra_response.analysis.cyan());
    if !astra_response.options.is_empty() {
        println!();
        println!("{}", "💡 혁신적 대안:".yellow());
        for (i, opt) in astra_response.options.iter().enumerate() {
            println!("  [{}] {} - {}", i + 1, opt.title.cyan(), opt.description);
        }
    }
    println!();

    println!("\n{}", "═══ Phase 4: The Governor (원칙 관리) ═══".yellow());
    println!("{}", "📜 The Governor".yellow().bold());
    println!("페르소나: 현명한 기록관이자 시스템 설계자");
    println!();
    println!("{} {}", "과제:".yellow(), task.white());
    println!();
    println!("{}", "📜 원칙 검토:".yellow());
    println!("  {}", lex_response.analysis.cyan());
    if !lex_response.options.is_empty() {
        println!();
        println!("{}", "📋 점진적 대안:".yellow());
        for (i, opt) in lex_response.options.iter().enumerate() {
            println!("  [{}] {} - {}", i + 1, opt.title.cyan(), opt.description);
        }
    }
    println!();

    // Phase 5: Paradox 종합 (4개 에이전트 결과를 기반으로 동적 생성)
    println!(
        "\n{}",
        "═══ Phase 5: The Paradox Orchestrator (패러독스 조율) ═══".magenta()
    );
    println!();
    println!("{}", "🧩 The Paradox Orchestrator".magenta().bold());
    println!();
    println!(
        "{}",
        "임무: 4가지 사고를 통합하여 유기적·논리적으로 재배열한 최종 해석".magenta()
    );
    println!();

    // 4개 에이전트의 결과를 종합한 컨텍스트 구성
    let synthesis_context = format!(
        "## 4가지 에이전트 분석 결과 종합\n\n\
         ### 🛡️ Inverter (역전 사고)\n\
         {}\n\n\
         ### 🔬 Reducer (제1원리)\n\
         {}\n\n\
         ### 🚀 Moonshoter (10X 사고)\n\
         {}\n\n\
         ### 📜 Governor (원칙 관리)\n\
         {}\n\n\
         ## 요청:\n\
         위 4가지 관점을 통합하여 유기적·논리적으로 재배열하고,\n\
         Conflict Map(논쟁점), Tri-Strategy(3가지 전략), First Domino(첫 도미노),\n\
         Guardrail(원칙 검증), 최종 권장 실행 계획을 종합적으로 도출하세요.",
        contra_response.analysis,
        radix_response.analysis,
        astra_response.analysis,
        lex_response.analysis
    );

    // Paradox 호출하여 종합 분석 생성 (API 실패 시 오프라인 모드로 폴백)
    let summa_response: HadaAgentResponse = match rt.block_on(async {
        let req = AgentRequest {
            agent: Agent::Summa,
            task: task.to_string(),
            context: synthesis_context,
            input_options: vec![],
        };
        execute_agent(&req).await
    }) {
        Ok(response) => {
            println!("    ✅ Paradox API 성공");
            response
        }
        Err(e) => {
            if e.contains("API") || e.contains("error sending request") {
                println!("    ⚠️  Paradox API 실패 - 오프라인 모드로 전환");

                gido::hada_agents::offline_summa_synthesis(
                    task,
                    &contra_response,
                    &radix_response,
                    &astra_response,
                    &lex_response,
                )
            } else {
                return Err(e);
            }
        }
    };

    // Paradox 종합 결과 출력
    println!("{}", "🧩 Paradox 종합 해석:".magenta());
    println!("  {}", summa_response.analysis.cyan());
    println!();

    if !summa_response.options.is_empty() {
        println!(
            "{}",
            "═══════════════════════════════════════════════".magenta()
        );
        println!("{}", "🎯 Paradox 권장 실행 옵션".magenta().bold());
        println!(
            "{}",
            "═══════════════════════════════════════════════".magenta()
        );
        println!();
        for (i, opt) in summa_response.options.iter().enumerate() {
            println!("  [{}] {} - {}", i + 1, opt.title.cyan(), opt.description);
            if !opt.pros.is_empty() {
                println!("      ✓ {}", opt.pros.join(", "));
            }
            if !opt.cons.is_empty() {
                println!("      ✗ {}", opt.cons.join(", "));
            }
            println!();
        }
    }

    println!("{}", "Claude Code에서 실행:".yellow().bold());
    println!("  {}", format!("/gido:hada paradox \"{}\"", task).white());

    Ok(())
}

/// The Inverter - 역전 사고 전문가
fn run_inverter(task: &str, _verbose: bool) -> Result<(), String> {
    println!("{}", "🛡️ The Inverter".red().bold());
    println!("페르소나: 지독한 현실주의자이자 리스크 매니저");
    println!();
    println!("임무: 모든 계획의 파멸 시나리오를 작성");
    println!();

    println!("{} {}", "과제:".yellow(), task.white());
    println!();

    // 실제 LLM API 호출
    let rt = Runtime::new().map_err(|e| format!("Runtime 생성 실패: {}", e))?;
    let response = rt.block_on(async {
        let req = AgentRequest {
            agent: Agent::Contra,
            task: task.to_string(),
            context: "리스크 분석 - 모든 계획의 파멸 시나리오 작성".to_string(),
            input_options: vec![],
        };
        execute_agent(&req).await
    })?;

    println!();
    println!("{}", "🔴 리스크 분석:".red());
    println!("  {}", response.analysis.cyan());
    println!();

    println!("{}", "Claude Code에서 실행:".yellow().bold());
    println!("  {}", format!("/gido:hada inverter \"{}\"", task).white());

    Ok(())
}

/// The Reducer - 제1원리 전문가
fn run_reducer(task: &str, _verbose: bool) -> Result<(), String> {
    println!("{}", "🔬 The Reducer".blue().bold());
    println!("페르소나: 물리학자이자 논리학자");
    println!();
    println!("임무: 관습을 해체하고 순수 데이터와 물리적 제약만 남김");
    println!();

    println!("{} {}", "과제:".yellow(), task.white());
    println!();

    // 실제 LLM API 호출
    let rt = Runtime::new().map_err(|e| format!("Runtime 생성 실패: {}", e))?;
    let response = rt.block_on(async {
        let req = AgentRequest {
            agent: Agent::Radix,
            task: task.to_string(),
            context: "제1원리 분석 - 관습 해체, 순수 데이터와 물리적 제약 추출".to_string(),
            input_options: vec![],
        };
        execute_agent(&req).await
    })?;

    println!();
    println!("{}", "📊 분석 결과:".blue());
    println!("  {}", response.analysis.cyan());
    println!();

    // 선택지 표시
    if !response.options.is_empty() {
        println!("{}", "📋 대안:".yellow());
        for (i, opt) in response.options.iter().enumerate() {
            println!("  [{}] {} - {}", i + 1, opt.title.cyan(), opt.description);
            println!("      ✓ {}", opt.pros.join(", "));
            println!("      ✗ {}", opt.cons.join(", "));
        }
        println!();
    }

    println!("{}", "Claude Code에서 실행:".yellow().bold());
    println!("  {}", format!("/gido:hada reducer \"{}\"", task).white());

    Ok(())
}

/// The Moonshoter - 10X 사고 전문가
fn run_moonshoter(task: &str, _verbose: bool) -> Result<(), String> {
    println!("{}", "🚀 The Moonshoter".green().bold());
    println!("페르소나: 대담한 혁신가이자 비전가");
    println!();
    println!("임무: 점진적 개선을 거부하고 질적 도약을 강제");
    println!();

    println!("{} {}", "과제:".yellow(), task.white());
    println!();

    // 실제 LLM API 호출
    let rt = Runtime::new().map_err(|e| format!("Runtime 생성 실패: {}", e))?;
    let response = rt.block_on(async {
        let req = AgentRequest {
            agent: Agent::Astra,
            task: task.to_string(),
            context: "10X 달성 방안 - 점진적 개선 거부, 질적 도약 강제".to_string(),
            input_options: vec![],
        };
        execute_agent(&req).await
    })?;

    println!();
    println!("{}", "🚀 10X 방안:".green());
    println!("  {}", response.analysis.cyan());
    println!();

    // 선택지 표시
    if !response.options.is_empty() {
        println!("{}", "💡 혁신적 대안:".yellow());
        for (i, opt) in response.options.iter().enumerate() {
            println!("  [{}] {} - {}", i + 1, opt.title.cyan(), opt.description);
            println!("      ✓ {}", opt.pros.join(", "));
            println!("      ✗ {}", opt.cons.join(", "));
        }
        println!();
    }

    println!("{}", "Claude Code에서 실행:".yellow().bold());
    println!(
        "  {}",
        format!("/gido:hada moonshoter \"{}\"", task).white()
    );

    Ok(())
}

/// The Governor - 원칙 관리자
fn run_governor(task: &str, _verbose: bool) -> Result<(), String> {
    println!("{}", "📜 The Governor".yellow().bold());
    println!("페르소나: 현명한 기록관이자 시스템 설계자");
    println!();
    println!("임무: 결정의 일관성 유지, 학습 시스템 구축");
    println!();

    println!("{} {}", "과제:".yellow(), task.white());
    println!();

    // 실제 LLM API 호출
    let rt = Runtime::new().map_err(|e| format!("Runtime 생성 실패: {}", e))?;
    let response = rt.block_on(async {
        let req = AgentRequest {
            agent: Agent::Lex,
            task: task.to_string(),
            context: "원칙 준수 검토 - 결정 일관성 유지, 학습 시스템 구축".to_string(),
            input_options: vec![],
        };
        execute_agent(&req).await
    })?;

    println!();
    println!("{}", "📜 원칙 검토:".yellow());
    println!("  {}", response.analysis.cyan());
    println!();

    // 선택지 표시
    if !response.options.is_empty() {
        println!("{}", "📋 점진적 대안:".yellow());
        for (i, opt) in response.options.iter().enumerate() {
            println!("  [{}] {} - {}", i + 1, opt.title.cyan(), opt.description);
            println!("      ✓ {}", opt.pros.join(", "));
            println!("      ✗ {}", opt.cons.join(", "));
        }
        println!();
    }

    println!("{}", "Claude Code에서 실행:".yellow().bold());
    println!("  {}", format!("/gido:hada governor \"{}\"", task).white());

    Ok(())
}

/// 에이전트 목록 표시
fn list_agents(verbose: bool) -> Result<(), String> {
    println!(
        "{}",
        "═══════════════════════════════════════════════════════════".cyan()
    );
    println!("{}", "HADA 인지적 사고 에이전트".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════════════════".cyan()
    );
    println!();

    let agents = vec![
        (
            "gido:hada-inverter",
            "The Inverter",
            "역전 사고",
            "지독한 현실주의자이자 리스크 매니저",
            "🛡️",
        ),
        (
            "gido:hada-reducer",
            "The Reducer",
            "제1원리",
            "물리학자이자 논리학자",
            "🔬",
        ),
        (
            "gido:hada-moonshoter",
            "The Moonshoter",
            "10X 사고",
            "대담한 혁신가이자 비전가",
            "🚀",
        ),
        (
            "gido:hada-governor",
            "The Governor",
            "원칙 관리",
            "현명한 기록관이자 시스템 설계자",
            "📜",
        ),
        (
            "gido:hada-paradox",
            "The Paradox Orchestrator",
            "패러독스 조율",
            "Conflict Map + Tri-Strategy + Guardrail",
            "🧩",
        ),
    ];

    println!(
        "{:<25} {:<15} {:<10} 아이콘",
        "에이전트", "페르소나", "역할"
    );
    println!("{}", "─".repeat(80));

    for (id, name, role, persona, icon) in agents {
        println!(
            "{:<25} {:<15} {:<10} {} {}",
            id.green(),
            name.cyan(),
            role.yellow(),
            icon,
            persona.white()
        );
    }

    if verbose {
        println!();
        println!("{}", "워크플로우:".yellow().bold());
        println!("  gido project hada think \"과제\"");
        println!("    → Inverter → Reducer → Moonshoter → Governor → Paradox");
        println!();
        println!("{}", "단일 에이전트 실행:".yellow().bold());
        println!("  gido project hada inverter \"과제\"");
        println!("  gido project hada reducer \"과제\"");
        println!("  gido project hada moonshoter \"과제\"");
        println!("  gido project hada governor \"과제\"");
        println!();
        println!("{}", "Paradox 조율자:".magenta().bold());
        println!("  🧩 gido:hada-paradox: Conflict Map + Tri-Strategy + Guardrail");
    }

    Ok(())
}

// ============================================================================
// HADA 3단계 검토 워크플로우 (병렬 실행)
// ============================================================================

/// 1단계 실행: Inverter → Reducer (순차)
pub async fn execute_phase1(task: &str) -> Result<PhaseResult, String> {
    println!("{}", "═══ Phase 1: Inverter → Reducer ═══".red());

    // Inverter: 리스크 식별
    let contra_req = AgentRequest {
        agent: Agent::Contra,
        task: task.to_string(),
        context: "리스크 분석".to_string(),
        input_options: vec![],
    };

    let contra_resp = execute_agent(&contra_req).await?;
    println!(
        "  🛡️ {} {}",
        contra_resp.agent.emoji(),
        contra_resp.agent.name()
    );
    println!("  분석: {}", contra_resp.analysis.cyan());

    // Reducer: 해결책 생성 (Inverter 결과 활용)
    let risks = contra_resp.analysis.clone(); // 간단히 분석 결과
    let radix_req = AgentRequest {
        agent: Agent::Radix,
        task: task.to_string(),
        context: format!("리스크: {}", risks),
        input_options: vec![],
    };

    let radix_resp = execute_agent(&radix_req).await?;
    println!(
        "  🔬 {} {}",
        radix_resp.agent.emoji(),
        radix_resp.agent.name()
    );
    println!("  대안: {}", radix_resp.analysis.cyan());

    // 선택지 표시
    println!();
    println!("{}", "📊 선택지 1개:".yellow());
    for opt in &radix_resp.options {
        println!("  [{}] {} - {}", 1, opt.title.cyan(), opt.description);
        println!("      ✓ {}", opt.pros.join(", "));
        println!("      ✗ {}", opt.cons.join(", "));
        println!();
    }

    Ok(PhaseResult {
        phase: 1,
        agents: vec![
            Agent::Contra.name().to_string(),
            Agent::Radix.name().to_string(),
        ],
        options: radix_resp.options,
    })
}

/// 2단계 실행: Moonshoter ‖ Governor (병렬)
pub async fn execute_phase2(task: &str) -> Result<PhaseResult, String> {
    println!("{}", "═══ Phase 2: Moonshoter ║ Governor ═══".green());

    // 병렬 실행
    let (astra_result, lex_result) = tokio::join!(
        async {
            let req = AgentRequest {
                agent: Agent::Astra,
                task: task.to_string(),
                context: "10X 달성 방안".to_string(),
                input_options: vec![],
            };
            execute_agent(&req).await
        },
        async {
            let req = AgentRequest {
                agent: Agent::Lex,
                task: task.to_string(),
                context: "원칙 준수 점진적 대안".to_string(),
                input_options: vec![],
            };
            execute_agent(&req).await
        }
    );

    let astra_resp = astra_result?;
    let lex_resp = lex_result?;

    println!(
        "  🚀 {} {}",
        astra_resp.agent.emoji(),
        astra_resp.agent.name()
    );
    println!("  ║");
    println!("  📜 {} {}", lex_resp.agent.emoji(), lex_resp.agent.name());

    // 선택지 병합
    let mut options = astra_resp.options;
    options.extend(lex_resp.options);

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
        agents: vec![
            Agent::Astra.name().to_string(),
            Agent::Lex.name().to_string(),
        ],
        options,
    })
}

/// 3단계 실행: Paradox만 (1,2단계 결과 입력)
pub async fn execute_phase3(
    task: &str,
    phase1: &PhaseResult,
    phase2: &PhaseResult,
) -> Result<PhaseResult, String> {
    println!("{}", "═══ Phase 3: Paradox 종합 ═══".magenta());

    // 1,2단계 요약 생성
    let _summary1 = PhaseSummary {
        phase: 1,
        options: phase1.options.clone(),
        conflicts: vec![],
    };

    let _summary2 = PhaseSummary {
        phase: 2,
        options: phase2.options.clone(),
        conflicts: vec![],
    };

    // Paradox: 4개 선택지 종합 분석 → 1개 균형적 대안
    let summa_req = AgentRequest {
        agent: Agent::Summa,
        task: task.to_string(),
        context: "Conflict Map + Tri-Strategy 종합".to_string(),
        input_options: [phase1.options.clone(), phase2.options.clone()].concat(),
    };

    let summa_resp = execute_agent(&summa_req).await?;

    println!("  🧩 {} {}", Agent::Summa.emoji(), Agent::Summa.name());
    println!("  분석: {}", summa_resp.analysis.cyan());

    println!();
    println!("{}", "🎯 Conflict Map:".yellow());
    println!("   주요 논쟁점: \"속도 vs 안정성\"");

    println!();
    println!("{}", "📊 선택지 1개:".yellow());
    for opt in &summa_resp.options {
        println!("  [{}] {} - {}", 5, opt.title.cyan(), opt.description);
        println!("      ✓ {}", opt.pros.join(", "));
        println!("      ✗ {}", opt.cons.join(", "));
        println!();
    }

    Ok(PhaseResult {
        phase: 3,
        agents: vec![Agent::Summa.name().to_string()],
        options: summa_resp.options,
    })
}

/// 모든 선택지 수집
pub fn collect_all_options(phases: &[PhaseResult]) -> Vec<gido::ReviewOption> {
    let mut all_options = Vec::new();
    for phase in phases {
        all_options.extend(phase.options.clone());
    }
    all_options
}

/// 사용자 선택 인터페이스 (spawn_blocking for tokio compat)
pub async fn prompt_user_selection(options: &[gido::ReviewOption]) -> Result<usize, String> {
    use dialoguer::Select;

    println!();
    println!(
        "{}",
        "═══════════════════════════════════════════════════════════".cyan()
    );
    println!("{}", "Paradox 종합".cyan());
    println!(
        "{}",
        "═════════════════════════════════════════════════════════════".cyan()
    );
    println!();
    println!("{}", "🎯 Conflict Map: \"속도 vs 안정성\"".yellow());
    println!("   • [1][2][4]: 안정성 우선");
    println!("   • [3][5]: 속도 + 균형");
    println!();
    println!("{}", "📋 최종 5개 선택지:".yellow());
    println!();

    // display options for selection
    let items: Vec<String> = options
        .iter()
        .enumerate()
        .map(|(i, opt)| {
            let phase_num = if i == 0 {
                1
            } else if i <= 1 {
                2
            } else {
                3
            };
            let star = if opt.from_agent.contains("paradox") {
                "⭐ Paradox 추천"
            } else {
                ""
            };
            format!(
                "  [{}] {} ({}단계) {} - {}",
                i + 1,
                opt.title,
                phase_num,
                star,
                opt.description
            )
        })
        .collect();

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

/// Guardrail 판정 — returns typed blockers alongside result for escalation.
pub async fn run_guardrail(
    selection: &ReviewOption,
    principles: &[Principle],
    context: &str,
) -> Result<(GuardrailResult, Vec<Blocker>), String> {
    println!();
    println!("{}", "📜 Guardrail 검증 (원칙별 로컬 검사 중...)".yellow());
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
        let icon = if *score >= 0.9 {
            "✓"
        } else if *score >= 0.8 {
            "△"
        } else {
            "✗"
        };
        let color = if *score >= 0.9 {
            Color::Green
        } else if *score >= 0.8 {
            Color::Yellow
        } else {
            Color::Red
        };
        println!("  {} {} ({:.2})", icon, principle.color(color), score);
    }

    println!();

    let recommendations = generate_improvements(&blockers, &scores);

    Ok((
        GuardrailResult {
            passed,
            score: avg_score,
            blockers: blockers
                .iter()
                .map(|b| format!("{}: {}", b.principle, b.violation))
                .collect(),
            recommendations,
            principle_scores: scores,
        },
        blockers,
    ))
}

/// Extended guardrail check with typed blockers for escalation decisions.
pub struct GuardrailCheck {
    pub result: GuardrailResult,
    pub blockers: Vec<Blocker>,
    pub mode: ReviewMode,
}

/// Run guardrail with mode escalation (OMC Adaptive Harshness).
pub async fn run_guardrail_with_mode(
    selection: &ReviewOption,
    principles: &[Principle],
    context: &str,
) -> Result<GuardrailCheck, String> {
    let (result, blockers) = run_guardrail(selection, principles, context).await?;

    let (critical, high, _medium) = count_by_severity(&blockers);
    let mode = if should_escalate(&blockers) {
        println!(
            "  {} ESCALATION: {} Critical, {} High blockers -> ADVERSARIAL mode",
            "⚠️".yellow(),
            critical,
            high
        );
        ReviewMode::Adversarial
    } else {
        ReviewMode::Thorough
    };

    Ok(GuardrailCheck {
        result,
        blockers,
        mode,
    })
}

/// Phase 3.5: Self-Audit — re-examine own findings.
pub fn run_self_audit(blockers: &[Blocker]) -> SelfAuditResult {
    let mut confirmed = Vec::new();
    let mut downgraded = Vec::new();
    let mut open_questions = Vec::new();

    let evidence_keywords = [
        "가능",
        "위험",
        "취약",
        "누수",
        "오류",
        "실패",
        "차단",
        "위반",
        "risk",
        "leak",
        "vulnerab",
        "fail",
        "block",
        "violation",
        "error",
    ];

    for blocker in blockers {
        match blocker.severity {
            Severity::Critical => {
                let has_evidence = evidence_keywords
                    .iter()
                    .any(|kw| blocker.violation.to_lowercase().contains(kw));
                if has_evidence {
                    confirmed.push(blocker.clone());
                } else {
                    open_questions.push(format!(
                        "[CRITICAL] {} — 근거 불충분: {}",
                        blocker.principle, blocker.violation
                    ));
                }
            }
            Severity::High => {
                confirmed.push(blocker.clone());
            }
            Severity::Medium => {
                downgraded.push((
                    blocker.clone(),
                    "Medium severity — insufficient for blocker status".to_string(),
                ));
                open_questions.push(format!(
                    "[MEDIUM] {} — 개선 권장: {}",
                    blocker.principle, blocker.violation
                ));
            }
        }
    }

    SelfAuditResult {
        confirmed_blockers: confirmed,
        downgraded,
        open_questions,
    }
}

/// Phase 3.6: Realist Check — re-calibrate severity with reality questions.
pub fn run_realist_check(blockers: &[Blocker], _context: &str) -> RealistCheckResult {
    let mut recalibrated = Vec::new();
    let severity_changes = Vec::new();
    let mut permanent = Vec::new();

    for blocker in blockers {
        if blocker.severity.is_permanent() {
            // Security/data-loss/financial → permanently blocked, no downgrade
            permanent.push(blocker.clone());
            recalibrated.push(blocker.clone());
        } else {
            // Non-permanent blockers pass through as-is for MVP
            // Future: LLM-based 4-question realist check
            recalibrated.push(blocker.clone());
        }
    }

    RealistCheckResult {
        recalibrated_blockers: recalibrated,
        severity_changes,
        permanent_blocks: permanent,
    }
}

/// 검토 결과 저장 (UUID 포함)
fn save_review(review: &HadaReview, target_name: &str) -> Result<(), String> {
    use std::fs;

    // 디렉토리 생성
    let reviews_dir = hada_reviews_dir();
    fs::create_dir_all(&reviews_dir).map_err(|e| format!("디렉토리 생성 실패: {}", e))?;

    // UUID 사용 (파일명 충돌 방지)
    let id = Uuid::new_v4();
    let timestamp = Utc::now().format("%Y%m%d-%H%M%S");
    let target_slug = review_target_file_stem(target_name);
    let filename = format!("{}-{}-{}.json", target_slug, timestamp, id);
    let filepath = reviews_dir.join(&filename);

    // JSON 저장
    let json =
        serde_json::to_string_pretty(review).map_err(|e| format!("JSON 변환 실패: {}", e))?;

    fs::write(&filepath, json).map_err(|e| format!("파일 쓰기 실패: {}", e))?;

    println!();
    println!("{} {}", "Review 결과 저장:".cyan(), filepath.display());

    Ok(())
}

fn review_target_file_stem(target_name: &str) -> String {
    let mut stem = String::new();
    let mut last_was_dash = false;

    for ch in target_name.chars() {
        if ch.is_ascii_alphanumeric() {
            stem.push(ch.to_ascii_lowercase());
            last_was_dash = false;
        } else if !last_was_dash {
            stem.push('-');
            last_was_dash = true;
        }

        if stem.len() >= 80 {
            break;
        }
    }

    let stem = stem.trim_matches('-');
    if stem.is_empty() {
        "review".to_string()
    } else {
        stem.to_string()
    }
}

fn json_pretty_string<T: serde::Serialize>(value: &T) -> Result<String, String> {
    serde_json::to_string_pretty(value).map_err(|e| format!("JSON 변환 실패: {}", e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_pretty_string_serializes_value() {
        let value = serde_json::json!({"status": "ok"});

        let json = json_pretty_string(&value).expect("value should serialize");

        assert!(json.contains("\"status\""));
    }

    #[test]
    fn review_target_file_stem_removes_path_syntax() {
        for target in ["../outside", "nested/task", r"nested\task", "a..b"] {
            let stem = review_target_file_stem(target);
            assert!(!stem.contains('/'));
            assert!(!stem.contains('\\'));
            assert!(!stem.contains(".."));
            assert!(!stem.is_empty());
        }
    }

    #[test]
    fn review_target_file_stem_falls_back_for_non_ascii_targets() {
        assert_eq!(review_target_file_stem("하다 검토"), "review");
    }
}

/// 3단계 검토 실행 (수정본: 1,2병렬 → 3순차)
pub fn run_review(
    target: &str,
    is_spec: bool,
    is_code: bool,
    json_output: bool,
    _verbose: bool,
) -> Result<(), String> {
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
        let result =
            rt.block_on(async { execute_json_review(target, &review_target, &principles).await })?;
        println!("{}", json_pretty_string(&result)?);
        return Ok(());
    }

    // Interactive 모드: 루프
    let rt = Runtime::new().map_err(|e| format!("Runtime 생성 실패: {}", e))?;

    loop {
        println!(
            "{}",
            "═══════════════════════════════════════════════════════════".cyan()
        );
        if retry_count > 0 {
            println!(
                "{} {} ({}/{})",
                "HADA 3단계 검토 -".cyan(),
                target.white(),
                retry_count.to_string().yellow(),
                max_retries.to_string().white()
            );
        } else {
            println!("{} {}", "HADA 3단계 검토 -".cyan(), target.white());
        }
        println!(
            "{}",
            "═══════════════════════════════════════════════════════════".cyan()
        );
        println!();

        // 비동기 실행
        let review_result = rt.block_on(async {
            execute_three_phase_review_with_selection(target, &review_target, &principles).await
        });

        let (phases, selected_option, guardrail_check, _principles_used) = review_result?;

        let selection = Selection {
            option_id: selected_option.id.clone(),
            reason: format!("사용자 선택: {}", selected_option.title),
            confidence: 0.9,
        };

        // Run self-audit + realist check if Adversarial mode
        let (self_audit, realist_check) = if guardrail_check.mode == ReviewMode::Adversarial {
            println!();
            println!(
                "{}",
                "🔍 Phase 3.5: Self-Audit (Adversarial mode)...".yellow()
            );
            let audit = run_self_audit(&guardrail_check.blockers);
            for q in &audit.open_questions {
                println!("  {} {}", "?".yellow(), q);
            }
            if !audit.confirmed_blockers.is_empty() {
                println!(
                    "  {} {} confirmed blockers",
                    "✓".green(),
                    audit.confirmed_blockers.len()
                );
            }

            println!();
            println!("{}", "🔍 Phase 3.6: Realist Check...".yellow());
            let realist = run_realist_check(&guardrail_check.blockers, target);
            if !realist.permanent_blocks.is_empty() {
                println!(
                    "  {} {} permanently blocked (security/data-loss)",
                    "🔒".red(),
                    realist.permanent_blocks.len()
                );
            }

            (Some(audit), Some(realist))
        } else {
            (None, None)
        };

        let guardrail_result = guardrail_check.result;

        // 검토 결과 생성
        let review = HadaReview {
            target: review_target.clone(),
            phases,
            final_selection: Some(selection),
            guardrail: Some(guardrail_result.clone()),
            timestamp: Utc::now(),
            retry_count,
            id: Uuid::new_v4().to_string(),
            review_mode: guardrail_check.mode,
            self_audit,
            realist_check,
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
) -> Result<
    (
        Vec<PhaseResult>,
        ReviewOption,
        GuardrailCheck,
        Vec<Principle>,
    ),
    String,
> {
    println!("{}", "🔄 1,2단계 병렬 실행 중...".yellow());
    println!();

    // 1,2단계 병렬 실행
    let (phase1_result, phase2_result) = tokio::join!(execute_phase1(task), execute_phase2(task),);

    let phase1 = phase1_result?;
    let phase2 = phase2_result?;

    // 3단계 실행 (1,2단계 결과 입력)
    let phase3_result = execute_phase3(task, &phase1, &phase2).await?;

    let phases = vec![phase1, phase2, phase3_result];

    // 선택지 수집
    let all_options = collect_all_options(&phases);

    // 사용자 선택
    let selected_index = prompt_user_selection(&all_options).await?;
    let selected_option = all_options[selected_index].clone();

    println!();
    println!("✅ 선택: {}", selected_option.title.cyan());

    // Guardrail 판정 (with escalation)
    let guardrail_check = run_guardrail_with_mode(&selected_option, principles, task).await?;

    Ok((
        phases,
        selected_option,
        guardrail_check,
        principles.to_vec(),
    ))
}

/// JSON 모드 검토 (비Interactive)
async fn execute_json_review(
    task: &str,
    target: &ReviewTarget,
    principles: &[Principle],
) -> Result<HadaReview, String> {
    // 1,2단계 병렬 실행
    let (phase1, phase2) = tokio::join!(execute_phase1(task), execute_phase2(task),);

    let phase1 = phase1?;
    let phase2 = phase2?;

    // 3단계 실행
    let phase3 = execute_phase3(task, &phase1, &phase2).await?;

    let phases = vec![phase1, phase2, phase3];

    // Paradox 자동 선택
    let summa_option = phases[2].options[0].clone(); // 3단계 유일 선택지

    let guardrail_check = run_guardrail_with_mode(&summa_option, principles, task).await?;

    // Run self-audit + realist check if Adversarial mode
    let (self_audit, realist_check) = if guardrail_check.mode == ReviewMode::Adversarial {
        let audit = run_self_audit(&guardrail_check.blockers);
        let realist = run_realist_check(&guardrail_check.blockers, task);
        (Some(audit), Some(realist))
    } else {
        (None, None)
    };

    Ok(HadaReview {
        target: target.clone(),
        phases,
        final_selection: Some(Selection {
            option_id: summa_option.id.clone(),
            reason: "Paradox 자동 선택 (JSON 모드)".to_string(),
            confidence: 0.85,
        }),
        guardrail: Some(guardrail_check.result),
        timestamp: Utc::now(),
        retry_count: 0,
        id: Uuid::new_v4().to_string(),
        review_mode: guardrail_check.mode,
        self_audit,
        realist_check,
    })
}
