//! Workflow - 워크플로우 관리 모듈
//!
//! 세션 관리 + 병렬 에이전트 오케스트레이션을 통합합니다.
//! - 세션 관리: start, plan, status, phase
//! - 워크플로우: feature, bugfix, refactor, security, custom
//! - 정보: list, agents

use clap::Subcommand;
use colored::Colorize;

/// Workflow 액션
#[derive(Subcommand, Clone)]
pub enum WorkflowAction {
    // ==================== 세션 관리 ====================
    /// 워크플로우 세션 시작
    Start,

    /// 구현 계획 수립
    Plan {
        /// 스펙 이름
        spec: String,
    },

    /// 계획 실행 (현재는 feature workflow로 위임)
    Execute {
        /// 스펙 이름
        spec: String,
    },

    /// 진행 상태 확인
    Status {
        /// 상세 정보 표시
        #[arg(short, long)]
        detail: bool,
    },

    /// 특정 단계 실행
    Phase {
        /// 단계 번호 (1-9)
        number: u32,

        /// 관련 스펙 이름
        #[arg(short, long)]
        spec: Option<String>,

        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,
    },

    // ==================== 병렬 에이전트 워크플로우 ====================
    /// 기능 구현 워크플로우
    Feature {
        /// 작업 설명
        task: String,

        /// 관련 스펙 이름
        #[arg(short, long)]
        spec: Option<String>,

        /// 순차 실행 모드 (병렬 비활성화)
        #[arg(long)]
        sequential: bool,

        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,
    },

    /// 버그 수정 워크플로우
    Bugfix {
        /// 버그 설명
        task: String,

        /// 관련 스펙 이름
        #[arg(short, long)]
        spec: Option<String>,

        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,
    },

    /// 리팩토링 워크플로우
    Refactor {
        /// 리팩토링 설명
        task: String,

        /// 대상 경로
        #[arg(short, long)]
        path: Option<String>,

        /// 순차 실행 모드
        #[arg(long)]
        sequential: bool,

        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,
    },

    /// 보안 검토 워크플로우
    Security {
        /// 검토 대상 설명
        task: String,

        /// 대상 경로
        #[arg(short, long)]
        path: Option<String>,

        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,
    },

    /// 커스텀 워크플로우
    Custom {
        /// 작업 설명
        task: String,

        /// 에이전트 목록 (쉼표 구분)
        #[arg(short, long)]
        agents: String,

        /// 순차 실행 모드
        #[arg(long)]
        sequential: bool,

        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,
    },

    /// 워크플로우 목록 및 정보
    List {
        /// 상세 정보 표시
        #[arg(short, long)]
        verbose: bool,
    },

    /// 에이전트 목록
    Agents {
        /// JSON 형식 출력
        #[arg(long)]
        json: bool,
    },
}

/// 워크플로우 정의
#[derive(Debug, Clone)]
struct Workflow {
    name: String,
    description: String,
    agents: Vec<AgentStep>,
}

/// 에이전트 단계 (순차 또는 병렬)
#[derive(Debug, Clone)]
enum AgentStep {
    Sequential(String),
    Parallel(Vec<String>),
}

/// 에이전트 정보
#[derive(Debug, Clone)]
struct Agent {
    name: String,
    description: String,
    tools: Vec<String>,
}

/// Workflow 명령 핸들러
pub fn handle_workflow(action: WorkflowAction) -> Result<(), String> {
    match action {
        // 세션 관리
        WorkflowAction::Start => super::start::handle_start(),
        WorkflowAction::Plan { spec } => {
            // Skill tip for interactive planning
            eprintln!(
                "\n{}",
                "TIP: For interactive planning, use Skill instead:".yellow()
            );
            eprintln!("     {}\n", "/gido:project:plan".cyan());

            super::plan::handle_plan(super::plan::PlanAction::Start {
                name: Some(spec),
                output: None,
                non_interactive: false,
            })
        }
        WorkflowAction::Execute { spec } => {
            // Skill tip for guided implementation
            eprintln!(
                "\n{}",
                "TIP: For guided implementation, use Skill instead:".yellow()
            );
            eprintln!("     {}\n", "/gido:project:implement".cyan());

            // Execute는 feature workflow로 직접 실행 (flow 모듈 제거)
            run_feature_workflow(&format!("implement {}", spec), Some(&spec), false, false)
                .map_err(|e| e.to_string())
        }
        WorkflowAction::Status { detail } => {
            super::progress::handle_progress(super::progress::ProgressAction::Show { detail })
        }
        WorkflowAction::Phase {
            number,
            spec,
            verbose,
        } => super::phase::handle_phase(super::phase::PhaseAction::Run {
            number,
            spec,
            verbose,
        }),

        // 병렬 에이전트 워크플로우 (flow.rs에서 통합)
        WorkflowAction::Feature {
            task,
            spec,
            sequential,
            verbose,
        } => run_feature_workflow(&task, spec.as_deref(), sequential, verbose)
            .map_err(|e| e.to_string()),
        WorkflowAction::Bugfix {
            task,
            spec,
            verbose,
        } => run_bugfix_workflow(&task, spec.as_deref(), verbose).map_err(|e| e.to_string()),
        WorkflowAction::Refactor {
            task,
            path,
            sequential,
            verbose,
        } => run_refactor_workflow(&task, path.as_deref(), sequential, verbose)
            .map_err(|e| e.to_string()),
        WorkflowAction::Security {
            task,
            path,
            verbose,
        } => run_security_workflow(&task, path.as_deref(), verbose).map_err(|e| e.to_string()),
        WorkflowAction::Custom {
            task,
            agents,
            sequential,
            verbose,
        } => run_custom_workflow(&task, &agents, sequential, verbose).map_err(|e| e.to_string()),
        WorkflowAction::List { verbose } => list_workflows(verbose).map_err(|e| e.to_string()),
        WorkflowAction::Agents { json } => list_agents(json).map_err(|e| e.to_string()),
    }
}

/// Feature 워크플로우 실행
fn run_feature_workflow(
    task: &str,
    spec: Option<&str>,
    sequential: bool,
    verbose: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    println!(
        "{}",
        "═══════════════════════════════════════════════════════════".cyan()
    );
    println!("{} {}", "WORKFLOW:".cyan().bold(), "feature".green().bold());
    println!("{} {}", "TASK:".cyan(), task);
    if let Some(s) = spec {
        println!("{} {}", "SPEC:".cyan(), s);
    }
    println!(
        "{}",
        "═════════════════════════════════════════════════════════════".cyan()
    );
    println!();

    let mode = if sequential { "순차" } else { "병렬" };
    println!("{} {} 모드로 실행합니다.", "INFO:".blue(), mode);
    println!();

    // 워크플로우 단계 표시
    println!("{}", "워크플로우:".yellow().bold());
    if sequential {
        println!(
            "  {} → {} → {} → {}",
            "gido:spec-planner".cyan(),
            "gido:spec-tdd".cyan(),
            "gido:spec-security".cyan(),
            "gido:spec-code".cyan()
        );
    } else {
        println!(
            "  {} → [{} ║ {}] → {}",
            "gido:spec-planner".cyan(),
            "gido:spec-tdd".green(),
            "gido:spec-security".green(),
            "gido:spec-code".cyan()
        );
        println!("             {} 병렬 실행", "↑".green());
    }
    println!();

    // Claude Code 안내
    println!("{}", "Claude Code에서 실행:".yellow().bold());
    println!("  {}", format!("/gido:flow feature \"{}\"", task).white());
    println!();

    // 에이전트 안내
    if verbose {
        println!("{}", "에이전트 설명:".yellow().bold());
        println!(
            "  {} - 티어 기반 구현 계획 수립",
            "gido:spec-planner".cyan()
        );
        println!("  {} - RED-GREEN-REFACTOR TDD 구현", "gido:spec-tdd".cyan());
        println!("  {} - OWASP + KLAW 보안 검토", "gido:spec-security".cyan());
        println!("  {} - 스펙 준수 및 품질 검사", "gido:spec-code".cyan());
    }

    Ok(())
}

/// Bugfix 워크플로우 실행
fn run_bugfix_workflow(
    task: &str,
    spec: Option<&str>,
    verbose: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    println!(
        "{}",
        "═══════════════════════════════════════════════════════════".cyan()
    );
    println!("{} {}", "WORKFLOW:".cyan().bold(), "bugfix".yellow().bold());
    println!("{} {}", "TASK:".cyan(), task);
    if let Some(s) = spec {
        println!("{} {}", "SPEC:".cyan(), s);
    }
    println!(
        "{}",
        "═════════════════════════════════════════════════════════════".cyan()
    );
    println!();

    println!("{}", "워크플로우:".yellow().bold());
    println!(
        "  {} → {} → {}",
        "gido:spec-debug".cyan(),
        "gido:spec-tdd".cyan(),
        "gido:spec-code".cyan()
    );
    println!();

    println!("{}", "Claude Code에서 실행:".yellow().bold());
    println!("  {}", format!("/gido:flow bugfix \"{}\"", task).white());
    println!();

    if verbose {
        println!("{}", "에이전트 설명:".yellow().bold());
        println!(
            "  {} - 체계적 버그 분석 및 근본 원인 탐색",
            "gido:spec-debug".cyan()
        );
        println!("  {} - 테스트 추가 및 버그 수정", "gido:spec-tdd".cyan());
        println!("  {} - 수정 코드 리뷰", "gido:spec-code".cyan());
    }

    Ok(())
}

/// Refactor 워크플로우 실행
fn run_refactor_workflow(
    task: &str,
    path: Option<&str>,
    sequential: bool,
    _verbose: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    println!(
        "{}",
        "═══════════════════════════════════════════════════════════".cyan()
    );
    println!(
        "{} {}",
        "WORKFLOW:".cyan().bold(),
        "refactor".magenta().bold()
    );
    println!("{} {}", "TASK:".cyan(), task);
    if let Some(p) = path {
        println!("{} {}", "PATH:".cyan(), p);
    }
    println!(
        "{}",
        "═══════════════════════════════════════════════════════════".cyan()
    );
    println!();

    let mode = if sequential { "순차" } else { "병렬" };
    println!("{} {} 모드로 실행합니다.", "INFO:".blue(), mode);
    println!();

    println!("{}", "워크플로우:".yellow().bold());
    if sequential {
        println!(
            "  {} → {} → {} → {}",
            "gido:spec-planner".cyan(),
            "gido:spec-tdd".cyan(),
            "gido:spec-code".cyan(),
            "verify".cyan()
        );
    } else {
        println!(
            "  {} → [{} ║ {}] → {}",
            "gido:spec-planner".cyan(),
            "gido:spec-tdd".green(),
            "gido:spec-code".green(),
            "verify".cyan()
        );
    }
    println!();

    println!("{}", "Claude Code에서 실행:".yellow().bold());
    println!("  {}", format!("/gido:flow refactor \"{}\"", task).white());

    Ok(())
}

/// Security 워크플로우 실행
fn run_security_workflow(
    task: &str,
    path: Option<&str>,
    _verbose: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    println!(
        "{}",
        "═══════════════════════════════════════════════════════════".cyan()
    );
    println!("{} {}", "WORKFLOW:".cyan().bold(), "security".red().bold());
    println!("{} {}", "TASK:".cyan(), task);
    if let Some(p) = path {
        println!("{} {}", "PATH:".cyan(), p);
    }
    println!(
        "{}",
        "═══════════════════════════════════════════════════════════".cyan()
    );
    println!();

    println!("{}", "워크플로우:".yellow().bold());
    println!(
        "  {} → {} → {}",
        "gido:spec-security".red(),
        "gido:spec-code".cyan(),
        "verify".cyan()
    );
    println!();

    println!("{}", "검사 항목:".yellow().bold());
    println!("  • OWASP Top 10 취약점");
    println!("  • 시크릿 하드코딩");
    println!("  • 입력 검증");
    println!("  • 한국 AI 기본법(KLAW) 준수");
    println!();

    println!("{}", "Claude Code에서 실행:".yellow().bold());
    println!("  {}", format!("/gido:flow security \"{}\"", task).white());

    Ok(())
}

/// Custom 워크플로우 실행
fn run_custom_workflow(
    task: &str,
    agents: &str,
    sequential: bool,
    _verbose: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let agent_list: Vec<&str> = agents.split(',').map(|s| s.trim()).collect();

    println!(
        "{}",
        "═══════════════════════════════════════════════════════════".cyan()
    );
    println!("{} {}", "WORKFLOW:".cyan().bold(), "custom".white().bold());
    println!("{} {}", "TASK:".cyan(), task);
    println!("{} {}", "AGENTS:".cyan(), agents);
    println!(
        "{}",
        "═══════════════════════════════════════════════════════════".cyan()
    );
    println!();

    let mode = if sequential {
        "순차"
    } else {
        "병렬 가능"
    };
    println!("{} {} 모드", "MODE:".blue(), mode);
    println!();

    println!("{}", "워크플로우:".yellow().bold());
    print!("  ");
    for (i, agent) in agent_list.iter().enumerate() {
        if i > 0 {
            print!(" → ");
        }
        print!("{}", agent.cyan());
    }
    println!();
    println!();

    println!("{}", "Claude Code에서 실행:".yellow().bold());
    println!(
        "  {}",
        format!("/gido:flow custom \"{}\" --agents \"{}\"", task, agents).white()
    );

    Ok(())
}

/// 워크플로우 목록 표시
fn list_workflows(verbose: bool) -> Result<(), Box<dyn std::error::Error>> {
    println!(
        "{}",
        "═══════════════════════════════════════════════════════════".cyan()
    );
    println!("{}", "GIDO Workflow".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════════════════".cyan()
    );
    println!();

    let workflows = vec![
        (
            "feature",
            "기능 구현",
            "gido:spec-planner → [gido:spec-tdd ║ gido:spec-security] → gido:spec-code",
        ),
        (
            "bugfix",
            "버그 수정",
            "gido:spec-debug → gido:spec-tdd → gido:spec-code",
        ),
        (
            "refactor",
            "리팩토링",
            "gido:spec-planner → [gido:spec-tdd ║ gido:spec-code] → verify",
        ),
        (
            "security",
            "보안 검토",
            "gido:spec-security → gido:spec-code → verify",
        ),
        ("custom", "사용자 정의", "--agents로 지정"),
    ];

    println!("{:<12} {:<15} 에이전트 체인", "워크플로우", "설명");
    println!("{}", "─".repeat(60));

    for (name, desc, chain) in workflows {
        println!("{:<12} {:<15} {}", name.green(), desc, chain.cyan());
    }

    if verbose {
        println!();
        println!("{}", "사용법:".yellow().bold());
        println!("  gido project workflow feature \"작업 설명\"");
        println!("  gido project workflow bugfix \"버그 설명\"");
        println!("  gido project workflow refactor \"리팩토링 설명\"");
        println!("  gido project workflow security \"검토 대상\"");
        println!("  gido project workflow custom \"작업\" --agents \"agent1,agent2\"");
    }

    Ok(())
}

/// 에이전트 목록 표시
fn list_agents(json: bool) -> Result<(), Box<dyn std::error::Error>> {
    // 기존 에이전트 (스펙 작성용)
    let spec_agents = vec![
        Agent {
            name: "gido:spec-planner".to_string(),
            description: "티어 기반 구현 계획 수립".to_string(),
            tools: ["Read", "Glob", "Grep"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
        },
        Agent {
            name: "gido:spec-tdd".to_string(),
            description: "RED-GREEN-REFACTOR TDD 구현".to_string(),
            tools: ["Read", "Write", "Edit", "Bash", "Glob", "Grep"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
        },
        Agent {
            name: "gido:spec-security".to_string(),
            description: "OWASP Top 10 및 KLAW 준수 검사".to_string(),
            tools: ["Read", "Grep", "Glob", "Bash"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
        },
        Agent {
            name: "gido:spec-code".to_string(),
            description: "스펙 준수 및 품질 검사".to_string(),
            tools: ["Read", "Grep", "Glob"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
        },
        Agent {
            name: "gido:spec-debug".to_string(),
            description: "체계적 버그 분석 및 근본 원인 탐색".to_string(),
            tools: ["Read", "Grep", "Glob", "Bash"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
        },
        Agent {
            name: "gido:spec-writer".to_string(),
            description: "EARS + RFC 2119 스펙 작성".to_string(),
            tools: ["Read", "Write", "Edit", "Glob", "Grep"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
        },
        Agent {
            name: "gido:spec-orchestrator".to_string(),
            description: "병렬/순차 에이전트 워크플로우 조율".to_string(),
            tools: ["Read", "Glob", "Grep", "Task"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
        },
    ];

    // 새 에이전트 (프로젝트 운영용)
    let project_agents = vec![
        Agent {
            name: "gido:project-technical".to_string(),
            description: "SRE Logic - 가용성 및 원인 규명 (증상→재현→기대→시도→긴급도)".to_string(),
            tools: ["Read", "Grep", "Glob", "Bash"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
        },
        Agent {
            name: "gido:project-rebuild".to_string(),
            description: "Legacy Expert - 부채 정산 및 전환 (현행→이유→유지→제거→데이터→호환)"
                .to_string(),
            tools: ["Read", "Write", "Edit", "Grep", "Bash"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
        },
        Agent {
            name: "gido:project-ideation".to_string(),
            description: "Creative Consultant - 확장 및 발산 (목표→제약→방향→영감→평가기준)"
                .to_string(),
            tools: ["Read", "Grep", "Glob", "Task"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
        },
        Agent {
            name: "gido:project-planning-pm".to_string(),
            description: "Senior PM - 비즈니스 가치 및 설계 ([Gate 1-4] 목적→목표→조사→전략)"
                .to_string(),
            tools: ["Read", "Glob", "Grep"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
        },
        Agent {
            name: "gido:project-implementation".to_string(),
            description: "Full-Stack Dev - 구현 및 검증 (기능→시나리오→UI/UX→연동→검증)"
                .to_string(),
            tools: ["Read", "Write", "Edit", "Bash", "Glob", "Grep"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
        },
    ];

    if json {
        // JSON 출력
        println!("[");
        let all_agents: Vec<&Agent> = spec_agents.iter().chain(project_agents.iter()).collect();
        for (i, agent) in all_agents.iter().enumerate() {
            let comma = if i < all_agents.len() - 1 { "," } else { "" };
            println!("  {{");
            println!("    \"name\": \"{}\",", agent.name);
            println!("    \"description\": \"{}\",", agent.description);
            println!("    \"tools\": {:?}", agent.tools);
            println!("  }}{}", comma);
        }
        println!("]");
    } else {
        println!(
            "{}",
            "═══════════════════════════════════════════════════════════".cyan()
        );
        println!("{}", "GIDO Workflow 에이전트".cyan().bold());
        println!(
            "{}",
            "═══════════════════════════════════════════════════════════".cyan()
        );
        println!();

        println!("{}", "📝 스펙 작성용 (Spec Agents)".yellow());
        println!("{:<20} {:<50} 도구", "에이전트", "설명");
        println!("{}", "─".repeat(80));
        for agent in &spec_agents {
            println!(
                "{:<20} {:<50} {}",
                agent.name.green(),
                agent.description,
                agent.tools.join(", ").cyan()
            );
        }

        println!();
        println!("{}", "🚀 프로젝트 운영용 (Project Agents)".yellow());
        println!("{:<20} {:<50} 도구", "에이전트", "설명");
        println!("{}", "─".repeat(80));
        for agent in &project_agents {
            println!(
                "{:<20} {:<50} {}",
                agent.name.green(),
                agent.description,
                agent.tools.join(", ").cyan()
            );
        }
        println!();

        println!("{}", "프로젝트 운영 워크플로우:".yellow().bold());
        println!(
            "  {}",
            "technical: 증상 → 재현 → 기대 → 시도 → 긴급도".cyan()
        );
        println!(
            "  {}",
            "rebuild: 현행 → 이유 → 유지 → 제거 → 데이터 → 호환".cyan()
        );
        println!(
            "  {}",
            "ideation: 목표 → 제약 → 방향 → 영감 → 평가기준".cyan()
        );
        println!("  {}", "planning-pm: Gate1 → Gate2 → Gate3 → Gate4".cyan());
        println!(
            "  {}",
            "implementation: 기능 → 시나리오 → UI/UX → 연동 → 검증".cyan()
        );
    }

    Ok(())
}
