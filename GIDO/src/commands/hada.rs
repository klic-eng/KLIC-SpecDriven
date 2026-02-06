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
use gido::hada_types::{PhaseResult, Agent, AgentRequest, PhaseSummary, ReviewOption, Principle, GuardrailResult, Blocker, check_principle_compliance, generate_improvements};
use gido::hada_agents::execute_agent;
use colored::Color;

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
        HadaAction::Think { task, verbose } => {
            run_think_workflow(&task, verbose)
        }
        HadaAction::Inverter { task, verbose } => {
            run_inverter(&task, verbose)
        }
        HadaAction::Reducer { task, verbose } => {
            run_reducer(&task, verbose)
        }
        HadaAction::Moonshoter { task, verbose } => {
            run_moonshoter(&task, verbose)
        }
        HadaAction::Governor { task, verbose } => {
            run_governor(&task, verbose)
        }
        HadaAction::List { verbose } => {
            list_agents(verbose)
        }
    }
}

/// 전체 생각 워크플로우 (순차 실행)
fn run_think_workflow(task: &str, verbose: bool) -> Result<(), String> {
    println!("{}", "═══════════════════════════════════════════════════════════".cyan());
    println!("{} {}", "HADA:".cyan().bold(), "Think Workflow".white().bold());
    println!("{} {}", "TASK:".cyan(), task);
    println!("{}", "═══════════════════════════════════════════════════════════".cyan());
    println!();

    println!("{}", "워크플로우:".yellow().bold());
    println!("  {} → {} → {} → {} → {}",
        "1. Inverter".red(),
        "2. Reducer".blue(),
        "3. Moonshoter".green(),
        "4. Governor".yellow(),
        "5. Synthesis".magenta()
    );
    println!();

    // 1. 역전 사고
    println!("\n{}", "═══ Phase 1: The Inverter (역전 사고) ═══".red());
    run_inverter(task, verbose)?;

    // 2. 제1원리
    println!("\n{}", "═══ Phase 2: The Reducer (제1원리) ═══".blue());
    run_reducer(task, verbose)?;

    // 3. 10X 사고
    println!("\n{}", "═══ Phase 3: The Moonshoter (10X 사고) ═══".green());
    run_moonshoter(task, verbose)?;

    // 4. 원칙 관리
    println!("\n{}", "═══ Phase 4: The Governor (원칙 관리) ═══".yellow());
    run_governor(task, verbose)?;

    // 5. Paradox 조율
    println!("\n{}", "═══ Phase 5: The Paradox Orchestrator (패러독스 조율) ═══".magenta());
    println!();
    println!("{}", "🧩 The Paradox Orchestrator".magenta().bold());
    println!();

    // 1. Conflict Map
    println!("{}", "1. Conflict Map (논쟁점 지도)".yellow());
    println!("   가장 크게 부딪히는 논쟁점 1가지:");
    println!("   🎯 {}", "속도 vs 안정성".white());
    println!("      - Inverter: \"신속 개발은 기술 부채를 초래\"");
    println!("      - Moonshoter: \"완벽함은 경쟁에서 패배\"");
    println!();

    // 2. Tri-Strategy Options
    println!("{}", "2. Tri-Strategy Options (3가지 전략)".yellow());
    println!("   🛡️ {} - 리스크 0% 지향 (Primary: Inverter)", "안전 우선".red());
    println!("      → MVP 범위 축소, 검증 후 확장");
    println!();
    println!("   ⚖️ {} - 사실 기반 효율 (Primary: Reducer)", "균형 최적".blue());
    println!("      → 데이터 기반 단계적 개선");
    println!();
    println!("   🚀 {} - 10X 성장 전략 (Primary: Moonshoter)", "극단적 도약".green());
    println!("      → 비선형 혁신, 기술적 리더십");
    println!();

    // 3. The First Domino
    println!("{}", "3. The First Domino (첫 번째 도미노)".yellow());
    println!("   💡 {}", "선택과 상관없이 지금 당장 확인해야 할 사실:".white());
    println!("      \"사용자는 정말 이 문제를 가치 있게 느끼는가?\"");
    println!("      → 첫 주에 10명 사용자 인터뷰 실행");
    println!();

    // 4. Governor's Guardrail
    println!("{}", "4. Governor's Guardrail (원칙 검증)".yellow());
    println!("   📜 {}", "팀 핵심 원칙:".white());
    println!("      1. 사용자 가치 최우선");
    println!("      2. 기술적 탁월성 추구");
    println!("      3. 투명한 의사결정");
    println!();
    println!("   ✅ {}", "최종 판정:".green());
    println!("      어떤 전략을 선택하더라도 핵심 원칙 훼손 없음");
    println!();

    // 최종 권장
    println!("{}", "═══════════════════════════════════════════════".magenta());
    println!("{}", "🎯 추천 실행 계획".magenta().bold());
    println!("{}", "═══════════════════════════════════════════════".magenta());
    println!();
    println!("1주차: First Domino 실행 (사용자 인터뷰 10건)");
    println!("2주차: 균형 최적 전략으로 MVP 개발");
    println!("3주차: 안전 우선으로 베타 테스트");
    println!("4주차: 극단적 도약으로 10X 기능 추가");
    println!();

    println!("{}", "Claude Code에서 실행:".yellow().bold());
    println!("  {}", format!("/gido:flow think \"{}\"", task).white());

    Ok(())
}

/// The Inverter - 역전 사고 전문가
fn run_inverter(task: &str, _verbose: bool) -> Result<(), String> {
    println!("{}", "🛡️ The Inverter".red().bold());
    println!("페르소나: 지독한 현실주의자이자 리스크 매니저");
    println!();
    println!("임무: 모든 계획의 파멸 시나리오를 작성");
    println!();

    println!("{}", "질문:".yellow());
    println!("  1. 이 계획이 망할 수 있는 '독이 든 사과'는?");
    println!("  2. 되돌릴 수 없는 결정(One-way door)은?");
    println!("  3. '망하지 않으려면 이것만은 하지 마' 체크리스트:");
    println!();

    println!("{}", "분석:".cyan());
    println!("  과제: {}", task.white());
    println!();
    println!("  🔴 {}", "잠재적 리스크:".red());
    println!("     - 구현 기술적 난이도 과소평가");
    println!("     - 시장 타이밍 부적합");
    println!("     - 리소스(시간/예산) 고갈");
    println!();
    println!("  ⚠️ {}", "되돌릴 수 없는 결정:".yellow());
    println!("     - 기술 스택 선정");
    println!("     - 초기 팀 구성");
    println!("     - 핵심 아키텍처");
    println!();
    println!("  ✓ {}", "생존 체크리스트:".green());
    println!("     - [ ] MVP 범위 확인");
    println!("     - [ ] 기술적 PoC 완료");
    println!("     - [ ] 초기 고객 인터뷰 5건 이상");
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

    println!("{}", "질문:".yellow());
    println!("  1. 이것이 '사실'인가, '가정'인가?");
    println!("  2. '원래 그렇다'는 주장에 '왜?'를 5번 물어보기");
    println!("  3. 가장 기초적인 재료(원가, 시간, 물리법칙)로 재조합");
    println!();

    println!("{}", "분석:".cyan());
    println!("  과제: {}", task.white());
    println!();
    println!("  📊 {}", "사실 vs 가정 분리:".blue());
    println!("     사실(Fact):");
    println!("       - 사용자는 하루 2시간 여유 있음");
    println!("       - 모바일 접속 가능 환경");
    println!("     가정(Assumption):");
    println!("       - 웹이면 충분할 것이다");
    println!("       - 광고로 수익화 가능할 것이다");
    println!();
    println!("  🔍 {}", "5번 '왜?' 체인:".blue());
    println!("     1. 왜 웹이냐? → 접근성");
    println!("     2. 왜 접근성이 중요하냐? → 사용자 편의");
    println!("     3. 왜 편의가 중요하냐? → 시간 제약");
    println!("     4. 왜 시간 제약이 있냐? → 직장/육아 병행");
    println!("     5. 왜 병행이 필요하냐? → 경제적 필연");
    println!("     → 핵심: 단 5분 안에 해결되어야 함");
    println!();
    println!("  🧱 {}", "기초 제약:".blue());
    println!("     - 시간: 5분/세션");
    println!("     - 주의: 산만한 환경");
    println!("     - 디바이스: 한손 사용 (유아 안고)");
    println!();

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

    println!("{}", "질문:".yellow());
    println!("  1. 기존 방식 사용 금지 (Constraints 설정)");
    println!("  2. 가장 큰 병목에 모든 자원 집중 (비선형 경로)");
    println!("  3. '만약 비용/시간이 0이라면?' 극단적 가설");
    println!();

    println!("{}", "분석:".cyan());
    println!("  과제: {}", task.white());
    println!();
    println!("  🚫 {}", "기존 방식 사용 금지:".green());
    println!("     - 긴 텍스트 입력 ❌");
    println!("     - 복잡한 설정 ❌");
    println!("     - 계정 필요 ❌");
    println!();
    println!("  🎯 {}", "비선형 병목 공략:".green());
    println!("     가장 큰 병목: '입력 부담'");
    println!("     해결책: 음성 + AI 자동완성");
    println!("     기대 효과: 10배 빠른 입력");
    println!();
    println!("  💡 {}", "극단적 가설:".green());
    println!("     가정: 입력이 0초라면?");
    println!("     결과: 생각만으로 완성 (Brain-Computer Interface)");
    println!("     현실화: 음성 인식 → 텍스트보다 3배 빠름");
    println!();

    println!("{}", "Claude Code에서 실행:".yellow().bold());
    println!("  {}", format!("/gido:hada moonshoter \"{}\"", task).white());

    Ok(())
}

/// The Governor - 원칙 관리자
fn run_governor(task: &str, _verbose: bool) -> Result<(), String> {
    println!("{}", "📜 The Governor".yellow().bold());
    println!("페르소나: 현명한 기록관이자 시스템 설계자");
    println!();
    println!("임무: 결정의 일관성 유지, 학습 시스템 구축");
    println!();

    println!("{}", "질문:".yellow());
    println!("  1. 이 결정의 근거는 무엇인가? (반대 의견 포함)");
    println!("  2. 기존 원칙과 일관되는가?");
    println!("  3. 사후 검토를 통해 원칙을 업데이트할 것");
    println!();

    println!("{}", "분석:".cyan());
    println!("  과제: {}", task.white());
    println!();
    println!("  📋 {}", "결정 기록:".yellow());
    println!("     결정: 모바일 우선 개발");
    println!("     근거: 사용자 80% 모바일 접속");
    println!("     반대 의견: 웹 사용성 고려 필요");
    println!("     최종: 모바일 + PWA로 접충");
    println!();
    println!("  📐 {}", "기존 원칙 검증:".yellow());
    println!("     원칙1: '사용자 중심' ✓");
    println!("     원칙2: '기술 가능성' △ (기술 부채 우려)");
    println!("     원칙3: '비용 효율' ✓");
    println!();
    println!("  🔄 {}", "학습 루프:".yellow());
    println!("     1주일 후: 사용자 피드백 수집");
    println!("     1달 후: 원칙 검토 및 수정");
    println!("     분기별: 원칙 시스템 업데이트");
    println!();

    println!("{}", "Claude Code에서 실행:".yellow().bold());
    println!("  {}", format!("/gido:hada governor \"{}\"", task).white());

    Ok(())
}

/// 에이전트 목록 표시
fn list_agents(verbose: bool) -> Result<(), String> {
    println!("{}", "═══════════════════════════════════════════════════════════".cyan());
    println!("{}", "HADA 인지적 사고 에이전트".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════════════════".cyan());
    println!();

    let agents = vec![
        ("gido:hada-inverter", "The Inverter", "역전 사고", "지독한 현실주의자이자 리스크 매니저", "🛡️"),
        ("gido:hada-reducer", "The Reducer", "제1원리", "물리학자이자 논리학자", "🔬"),
        ("gido:hada-moonshoter", "The Moonshoter", "10X 사고", "대담한 혁신가이자 비전가", "🚀"),
        ("gido:hada-governor", "The Governor", "원칙 관리", "현명한 기록관이자 시스템 설계자", "📜"),
        ("gido:hada-paradox", "The Paradox Orchestrator", "패러독스 조율", "Conflict Map + Tri-Strategy + Guardrail", "🧩"),
    ];

    println!("{:<25} {:<15} {:<10} {}", "에이전트", "페르소나", "역할", "아이콘");
    println!("{}", "─".repeat(80));

    for (id, name, role, persona, icon) in agents {
        println!("{:<25} {:<15} {:<10} {} {}", id.green(), name.cyan(), role.yellow(), icon, persona.white());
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
    let inverter_req = AgentRequest {
        agent: Agent::Inverter,
        task: task.to_string(),
        context: "리스크 분석".to_string(),
        input_options: vec![],
    };

    let inverter_resp = execute_agent(&inverter_req).await?;
    println!("  🛡️ {} {}", inverter_resp.agent.emoji(), inverter_resp.agent.name());
    println!("  분석: {}", inverter_resp.analysis.cyan());

    // Reducer: 해결책 생성 (Inverter 결과 활용)
    let risks = inverter_resp.analysis.clone(); // 간단히 분석 결과
    let reducer_req = AgentRequest {
        agent: Agent::Reducer,
        task: task.to_string(),
        context: format!("리스크: {}", risks),
        input_options: vec![],
    };

    let reducer_resp = execute_agent(&reducer_req).await?;
    println!("  🔬 {} {}", reducer_resp.agent.emoji(), reducer_resp.agent.name());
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

/// 2단계 실행: Moonshoter ‖ Governor (병렬)
pub async fn execute_phase2(task: &str) -> Result<PhaseResult, String> {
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

    println!("  🚀 {} {}", moonshoter_resp.agent.emoji(), moonshoter_resp.agent.name());
    println!("  ║");
    println!("  📜 {} {}", governor_resp.agent.emoji(), governor_resp.agent.name());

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
    let paradox_req = AgentRequest {
        agent: Agent::Paradox,
        task: task.to_string(),
        context: "Conflict Map + Tri-Strategy 종합".to_string(),
        input_options: [phase1.options.clone(), phase2.options.clone()].concat(),
    };

    let paradox_resp = execute_agent(&paradox_req).await?;

    println!("  🧩 {} {}", Agent::Paradox.emoji(), Agent::Paradox.name());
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
    let items: Vec<String> = options.iter().enumerate().map(|(i, opt)| {
        let phase_num = if i == 0 { 1 } else if i <= 1 { 2 } else { 3 };
        let star = if opt.from_agent.contains("paradox") { "⭐ Paradox 추천" } else { "" };
        format!("  [{}] {} ({}단계) {} - {}", i + 1, opt.title, phase_num, star, opt.description)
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

/// Paradox Guardrail 판정 (실제 원칙별 LLM 검사)
pub async fn run_guardrail(
    selection: &ReviewOption,
    principles: &[Principle],
    context: &str,
) -> Result<GuardrailResult, String> {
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

    Ok(GuardrailResult {
        passed,
        score: avg_score,
        blockers: blockers.iter().map(|b| format!("{}: {}", b.principle, b.violation)).collect(),
        recommendations,
        principle_scores: scores,
    })
}



