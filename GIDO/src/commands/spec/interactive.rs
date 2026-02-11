//! 인터랙티브 스펙 생성 (단계별 질문 답변)

use colored::Colorize;
use dialoguer::{Input, Select, theme::ColorfulTheme};
use chrono::Local;
use std::fs;

use super::templates::{
    generate_steering_md_custom,
    generate_requirements_md_interactive,
    generate_design_md_interactive,
    generate_tasks_md_interactive,
    generate_acceptance_md_interactive,
};

/// Steering 데이터 구조체
#[derive(Debug, Clone)]
pub struct SteeringData {
    pub product_users: String,
    pub product_goal: String,
    pub tech_architecture: String,
    pub tech_stack: String,
    pub team_structure: String,
    pub development_process: String,
}

/// Requirements 데이터 구조체
#[derive(Debug, Clone)]
pub struct RequirementsData {
    pub purpose: String,
    pub scope: String,
    pub requirements: Vec<RequirementEntry>,
}

/// Design 데이터 구조체
#[derive(Debug, Clone)]
pub struct DesignData {
    pub architecture: String,
    pub components: String,
    pub data_models: String,
    pub api_style: String,
    pub database: String,
}

/// Tasks 데이터 구조체
#[derive(Debug, Clone)]
pub struct TasksData {
    pub tasks: Vec<String>,
}

/// Acceptance 데이터 구조체
#[derive(Debug, Clone)]
pub struct AcceptanceData {
    pub criteria: Vec<String>,
}

/// 인터랙티브 모드로 스펙 생성
pub fn handle_interactive_new(name: &str, auto_classify: bool, scan_path: &str) -> Result<(), String> {
    let date = Local::now().format("%Y-%m-%d").to_string();

    // 스펙 디렉토리 생성
    let base_dir = crate::gido_paths::specs_dir();
    let spec_dir = base_dir.join(name);

    if spec_dir.exists() {
        return Err(format!("스펙이 이미 존재합니다: {}", name));
    }

    fs::create_dir_all(&spec_dir)
        .map_err(|e| format!("디렉토리 생성 실패: {}", e))?;

    // 프로젝트 분석 (선택 사항)
    let (task_size, pdca_level) = if auto_classify {
        println!("\n  {} 프로젝트 분석 중...", "🔍".cyan());
        let result = super::scan::scan_project_for_classification(scan_path);
        println!("    완료: {} 파일, {} 라인",
            result.file_count.to_string().green(),
            result.total_lines.to_string().green()
        );
        println!("    작업 크기: {}", result.task_size.name().cyan());
        println!("    PDCA 레벨: {}", result.pdca_level.name().cyan());
        (Some(result.task_size), Some(result.pdca_level))
    } else {
        (None, None)
    };

    // 1단계: Steering
    let steering_data = prompt_steering(name)?;

    // 2단계: Requirements
    let steering_summary = format!(
        "Product: {} / {}\nTech: {}\nStructure: {} / {}",
        steering_data.product_users,
        steering_data.product_goal,
        steering_data.tech_stack,
        steering_data.team_structure,
        steering_data.development_process
    );
    let requirements_data = prompt_requirements(name, &steering_summary)?;

    // 3단계: Design
    let requirements_summary = format!(
        "목적: {}\n범위: {}\n요구사항: {} 개",
        requirements_data.purpose,
        requirements_data.scope,
        requirements_data.requirements.len()
    );
    let design_data = prompt_design(name, &requirements_summary)?;

    // 4단계: Tasks
    let design_summary = format!(
        "아키텍처: {}\n컴포넌트: {}\nAPI: {}\nDB: {}",
        design_data.architecture,
        design_data.components,
        design_data.api_style,
        design_data.database
    );
    let tasks_data = prompt_tasks(name, &design_summary)?;

    // 5단계: Acceptance
    let tasks_summary = format!("총 태스크: {} 개", tasks_data.tasks.len());
    let acceptance_data = prompt_acceptance(name, &tasks_summary)?;

    // 파일 생성
    println!("\n{}", "═══════════════════════════════════════════════".green());
    println!("{}", "    📝 파일 생성 중...".green().bold());
    println!("{}", "═══════════════════════════════════════════════".green());

    // steering.md
    let steering_content = generate_steering_md_custom(
        name,
        &date,
        &steering_data.product_users,
        &steering_data.product_goal,
        &steering_data.tech_architecture,
        &steering_data.tech_stack,
        &steering_data.team_structure,
        &steering_data.development_process,
    );
    fs::write(spec_dir.join("steering.md"), steering_content)
        .map_err(|e| format!("steering.md 쓰기 실패: {}", e))?;
    println!("    ✅ steering.md");

    // requirements.md
    let requirements_content = generate_requirements_md_interactive(
        name,
        &date,
        &requirements_data.purpose,
        &requirements_data.scope,
        &requirements_data.requirements,
        task_size.as_ref(),
        pdca_level.as_ref(),
    );
    fs::write(spec_dir.join("requirements.md"), requirements_content)
        .map_err(|e| format!("requirements.md 쓰기 실패: {}", e))?;
    println!("    ✅ requirements.md");

    // design.md
    let design_content = generate_design_md_interactive(
        name,
        &date,
        &design_data.architecture,
        &design_data.components,
        &design_data.data_models,
        &design_data.api_style,
        &design_data.database,
    );
    fs::write(spec_dir.join("design.md"), design_content)
        .map_err(|e| format!("design.md 쓰기 실패: {}", e))?;
    println!("    ✅ design.md");

    // tasks.md
    let tasks_content = generate_tasks_md_interactive(
        name,
        &date,
        &tasks_data.tasks.join("\n"),
    );
    fs::write(spec_dir.join("tasks.md"), tasks_content)
        .map_err(|e| format!("tasks.md 쓰기 실패: {}", e))?;
    println!("    ✅ tasks.md");

    // acceptance.md
    let acceptance_content = generate_acceptance_md_interactive(
        name,
        &date,
        &acceptance_data.criteria.join("\n\n"),
    );
    fs::write(spec_dir.join("acceptance.md"), acceptance_content)
        .map_err(|e| format!("acceptance.md 쓰기 실패: {}", e))?;
    println!("    ✅ acceptance.md");

    // constitution.md (자동 생성)
    let constitution_content = super::templates::generate_constitution_md(name, &date);
    fs::write(spec_dir.join("constitution.md"), constitution_content)
        .map_err(|e| format!("constitution.md 쓰기 실패: {}", e))?;
    println!("    ✅ constitution.md");

    // metadata.json (자동 생성)
    let metadata_content = super::templates::generate_metadata_json(name, &date, "", task_size.as_ref(), pdca_level.as_ref());
    fs::write(spec_dir.join("metadata.json"), metadata_content)
        .map_err(|e| format!("metadata.json 쓰기 실패: {}", e))?;
    println!("    ✅ metadata.json");

    // 완료 메시지
    println!("\n{}", "═══════════════════════════════════════════════".green());
    println!("{}", "    ✅ 인터랙티브 스펙 생성 완료!".green().bold());
    println!("{}", "═══════════════════════════════════════════════".green());

    println!("\n  {}", "생성된 문서:".cyan());
    println!("     1. 🧭 steering.md      - 3축 방향 정의");
    println!("     2. 📄 requirements.md  - EARS 요구사항");
    println!("     3. 📐 design.md        - 기술 설계");
    println!("     4. ✅ tasks.md         - 구현 태스크");
    println!("     5. 🧪 acceptance.md    - 인수 조건");
    println!("     +   📜 constitution.md - 헌법 준수");
    println!("     +   📋 metadata.json    - 메타데이터");

    println!("\n  {}", "다음 단계:".yellow());
    println!("     1. {} - 스펙 검증", "gido spec validate".cyan());
    println!("     2. {} - 구현 계획", "gido plan".cyan());
    println!("     3. {} - TDD 구현", "gido amen".cyan());

    Ok(())
}

/// 1단계: Steering (제품/기술/구조 3축 방향)
pub fn prompt_steering(_name: &str) -> Result<SteeringData, String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       🧭 1단계: 방향 설정 (Steering)".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    println!("\n  Steering은 제품(Product), 기술(Tech), 구조(Structure) 3축의 방향을 정의합니다.");

    // Product 방향
    println!("\n  {}", "🎯 Product 방향".cyan().bold());
    println!("     대상 사용자와 제품 목적을 정의합니다.");
    let product_direction: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("  대상 사용자")
        .with_initial_text("일반 사용자")
        .interact_text()
        .map_err(|e| e.to_string())?;

    let product_goal: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("  제품 목적")
        .interact_text()
        .map_err(|e| e.to_string())?;

    // Tech 방향
    println!("\n  {}", "🔧 Tech 방향".cyan().bold());
    println!("     기술 스택과와 아키텍처 원칙을 정의합니다.");

    let tech_options = vec![
        "Monolith (단일 서버)",
        "Microservices (마이크로서비스)",
        "Serverless (서버리스)",
        "Hybrid (혼합형)",
    ];

    let tech_architecture = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("  아키텍처 스타일")
        .items(&tech_options)
        .default(0)
        .interact()
        .map_err(|e| e.to_string())?;

    let tech_stack: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("  주요 기술 스택 (예: React, Node.js, Rust)")
        .interact_text()
        .map_err(|e| e.to_string())?;

    // Structure 방향
    println!("\n  {}", "🏗️  Structure 방향".cyan().bold());
    println!("     팀 구조와 개발 프로세스를 정의합니다.");

    let team_size_options = vec![
        "1인 (Solo)",
        "2-3인 (Small Team)",
        "4-6인 (Medium Team)",
        "7인+ (Large Team)",
    ];

    let team_structure = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("  팀 규모")
        .items(&team_size_options)
        .default(0)
        .interact()
        .map_err(|e| e.to_string())?;

    let development_process = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("  개발 방법론 (예: TDD, Agile, Waterfall)")
        .with_initial_text("Agile + TDD")
        .interact_text()
        .map_err(|e| e.to_string())?;

    // 요약 표시
    let steering_summary = format!(
        "Product: {} ({})\nTech: {} ({})\nStructure: {} ({})",
        product_direction, product_goal,
        tech_architecture, tech_stack,
        team_structure, development_process
    );

    println!("\n  {}", "📋 Steering 요약".green());
    println!("     {}", steering_summary.dimmed());

    Ok(SteeringData {
        product_users: product_direction,
        product_goal,
        tech_architecture: tech_architecture.to_string(),
        tech_stack,
        team_structure: team_structure.to_string(),
        development_process,
    })
}

/// 2단계: Requirements (EARS + RFC 2119 요구사항)
pub fn prompt_requirements(name: &str, steering_info: &str) -> Result<RequirementsData, String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       📄 2단계: 요구사항 정의 (Requirements)".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    println!("\n  {}", "Steering 기반 방향:".dimmed());
    println!("     {}", steering_info);

    println!("\n  {}", "📋 EARS + RFC 2119 형식 안내".cyan());
    println!("     WHEN <조건/이벤트>");
    println!("     THE SYSTEM SHALL <행동> (MUST/SHOULD/MAY)");
    println!();

    // 기본 정보
    let purpose: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("  스펙 목적 (한 줄)")
        .interact_text()
        .map_err(|e| e.to_string())?;

    let scope: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("  범위 (포함/제외 사항)")
        .interact_text()
        .map_err(|e| e.to_string())?;

    // 요구사항 입력 루프
    let mut requirements = Vec::new();
    let mut idx = 1;
    let prefix = name.to_uppercase().chars().take(4).collect::<String>();

    println!("\n  {}", "✅ MVP 요구사항 입력".cyan());
    println!("     (빈 제목 입력 시 종료, 최소 3개 권장)");
    println!();

    loop {
        let req_id = format!("{}-{:03}", prefix, idx);

        // 제목 입력
        let title: String = Input::with_theme(&ColorfulTheme::default())
            .with_prompt(format!("  {} 제목", req_id.cyan()))
            .allow_empty(true)
            .interact_text()
            .map_err(|e| e.to_string())?;

        if title.trim().is_empty() {
            if requirements.len() < 3 {
                println!("  ⚠️  최소 3개의 요구사항이 권장됩니다.");
                continue;
            }
            break;
        }

        // 우선순위 선택
        let priority_options = vec![
            "✅ MVP (핵심 기능, 반드시 구현)",
            "🔵 Core (주요 기능, 첫 릴리스)",
            "🟡 Product (개선 기능)",
            "🔴 RFP (제안용)",
        ];

        let priority_idx = Select::with_theme(&ColorfulTheme::default())
            .with_prompt(format!("  {} 우선순위", req_id.cyan()))
            .items(&priority_options)
            .default(0)
            .interact()
            .map_err(|e| e.to_string())?;

        let (tier, priority_keyword) = match priority_idx {
            0 => ("MVP", "MUST"),
            1 => ("Core", "SHOULD"),
            2 => ("Product", "MAY"),
            3 => ("RFP", "MAY"),
            _ => ("MVP", "MUST"),
        };

        // 카테고리 선택
        let category_options = vec![
            "G-SFR (기능 요구사항)",
            "G-DAR (데이터 요구사항)",
            "G-SER (보안)",
            "G-PER (성능)",
            "G-STR (표준)",
        ];

        let category_idx = Select::with_theme(&ColorfulTheme::default())
            .with_prompt(format!("  {} 카테고리", req_id.cyan()))
            .items(&category_options)
            .default(0)
            .interact()
            .map_err(|e| e.to_string())?;

        let category_str = category_options[category_idx];
        let category = category_str.split('(').next().unwrap_or("G-SFR").trim().to_string();

        // WHEN 조건
        println!("\n     {}", "EARS 형식: WHEN <조건> THE SYSTEM SHALL <행동>".dimmed());
        let when_clause: String = Input::with_theme(&ColorfulTheme::default())
            .with_prompt("  WHEN (조건/이벤트)")
            .interact_text()
            .map_err(|e| e.to_string())?;

        // THE 행동
        let action_clause: String = Input::with_theme(&ColorfulTheme::default())
            .with_prompt("  THE SYSTEM SHALL (행동)")
            .interact_text()
            .map_err(|e| e.to_string())?;

        // 요구사항 생성
        let _requirement_text = format!(
            "### [{}-{}] {} {}\nWHEN {}\nTHE SYSTEM SHALL {} ({})",
            prefix, idx, tier, title,
            when_clause, action_clause, priority_keyword
        );

        requirements.push(RequirementEntry {
            id: req_id,
            tier: tier.to_string(),
            category: category.split('(').next().unwrap_or("G-SFR").trim().to_string(),
            title: title.clone(),
            when: when_clause,
            action: action_clause,
            priority: priority_keyword.to_string(),
        });

        idx += 1;
        println!();
    }

    let requirements_summary = format!(
        "목적: {}\n범위: {}\n요구사항: {} 개",
        purpose, scope, requirements.len()
    );

    println!("\n  {}", "📋 Requirements 요약".green());
    println!("     {}", requirements_summary.dimmed());

    Ok(RequirementsData {
        purpose,
        scope,
        requirements,
    })
}

/// 3단계: Design (기술 설계)
pub fn prompt_design(_name: &str, requirements_summary: &str) -> Result<DesignData, String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       📐 3단계: 기술 설계 (Design)".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    println!("\n  {}", "Requirements 기반 설계:".dimmed());
    println!("     {}", requirements_summary);

    println!("\n  {}", "🏗️  아키텍처 설계".cyan());

    // 아키텍처 패턴
    let arch_options = vec![
        "Layered (계층형)",
        "Hexagonal (육각형)",
        "Event-Driven (이벤트 기반)",
        "CQRS (CQRS)",
    ];

    let architecture = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("  아키텍처 패턴")
        .items(&arch_options)
        .default(0)
        .interact()
        .map_err(|e| e.to_string())?;

    // 주요 컴포넌트
    println!("\n  {}", "📦 주요 컴포넌트".cyan());
    let components: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("  주요 컴포넌트 (쉼표 구분)")
        .with_initial_text("UI, API, Database")
        .interact_text()
        .map_err(|e| e.to_string())?;

    // 데이터 모델
    println!("\n  {}", "🗄️  데이터 모델".cyan());
    let data_models: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("  주요 데이터 모델 (쉼표 구분)")
        .with_initial_text("User, Session, Config")
        .interact_text()
        .map_err(|e| e.to_string())?;

    // API 설계
    println!("\n  {}", "🔌 API 설계".cyan());
    let api_style = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("  API 스타일")
        .items(&["REST", "GraphQL", "gRPC", "WebSocket"])
        .default(0)
        .interact()
        .map_err(|e| e.to_string())?;

    // 데이터베이스
    println!("\n  {}", "🗄️  데이터베이스".cyan());
    let database = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("  데이터베이스")
        .items(&["PostgreSQL", "MySQL", "MongoDB", "SQLite", "Redis Cache"])
        .default(0)
        .interact()
        .map_err(|e| e.to_string())?;

    let design_summary = format!(
        "아키텍처: {}\n컴포넌트: {}\n데이터: {}\nAPI: {}\nDB: {}",
        architecture, components, data_models, api_style, database
    );

    println!("\n  {}", "📋 Design 요약".green());
    println!("     {}", design_summary.dimmed());

    Ok(DesignData {
        architecture: architecture.to_string(),
        components,
        data_models,
        api_style: api_style.to_string(),
        database: database.to_string(),
    })
}

/// 4단계: Tasks (구현 태스크)
pub fn prompt_tasks(_name: &str, design_summary: &str) -> Result<TasksData, String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       ✅ 4단계: 구현 태스크 (Tasks)".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    println!("\n  {}", "Design 기반 태스크:".dimmed());
    println!("     {}", design_summary);

    println!("\n  {}", "📋 TDD 태스크 작성".cyan());
    println!("     (빈 입력 시 종료, 최소 3개 권장)");
    println!();

    let mut tasks = Vec::new();
    let mut idx = 1;

    loop {
        let task_id = format!("TASK-{:03}", idx);

        // 태스크 제목
        let title: String = Input::with_theme(&ColorfulTheme::default())
            .with_prompt(format!("  {} 제목", task_id.cyan()))
            .allow_empty(true)
            .interact_text()
            .map_err(|e| e.to_string())?;

        if title.trim().is_empty() {
            if tasks.len() < 3 {
                println!("  ⚠️  최소 3개의 태스크가 권장됩니다.");
                continue;
            }
            break;
        }

        // 태스크 유형
        let type_options = vec![
            "Spike (탐색/기술 검증)",
            "Spec (스펙 작성)",
            "Impl (구현)",
            "Test (테스트)",
            "Refactor (리팩토링)",
        ];

        let task_type = Select::with_theme(&ColorfulTheme::default())
            .with_prompt(format!("  {} 타입", task_id.cyan()))
            .items(&type_options)
            .default(2) // Default to Impl
            .interact()
            .map_err(|e| e.to_string())?;

        // 담당자/예상 시간
        let assignee: String = Input::with_theme(&ColorfulTheme::default())
            .with_prompt("  담당자 (팀/개인)")
            .with_initial_text("TBD")
            .interact_text()
            .map_err(|e| e.to_string())?;

        let estimate: String = Input::with_theme(&ColorfulTheme::default())
            .with_prompt("  예상 소요시간")
            .with_initial_text("TBD")
            .interact_text()
            .map_err(|e| e.to_string())?;

        tasks.push(format!(
            "- [ ] {}: {} ({}) - {} | {}",
            task_id, title, task_type, assignee, estimate
        ));

        idx += 1;
    }

    let tasks_summary = format!(
        "총 태스크: {} 개\n{}",
        tasks.len(),
        tasks.join("\n")
    );

    println!("\n  {}", "📋 Tasks 요약".green());
    println!("     {}", tasks_summary.dimmed());

    Ok(TasksData { tasks })
}

/// 5단계: Acceptance (인수 조건)
pub fn prompt_acceptance(_name: &str, tasks_summary: &str) -> Result<AcceptanceData, String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       🧪 5단계: 인수 조건 (Acceptance)".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    println!("\n  {}", "Tasks 기반 인수 조건:".dimmed());
    println!("     {}", tasks_summary);

    println!("\n  {}", "🧪 인수 조건 작성".cyan());
    println!("     각 태스크별 완료 조건을 정의합니다.");
    println!();

    // Given-When-Then 형식
    println!("\n  {}", "Gherkin 형식 안내".dimmed());
    println!("     GIVEN <사전 조건>");
    println!("     WHEN <동작/이벤트>");
    println!("     THEN <예상 결과>");
    println!();

    let mut acceptance_criteria = Vec::new();
    let mut idx = 1;

    loop {
        let crit_id = format!("AC-{:03}", idx);

        // 시나리오 제목
        let scenario: String = Input::with_theme(&ColorfulTheme::default())
            .with_prompt(format!("  {} 시나리오 제목", crit_id.cyan()))
            .allow_empty(true)
            .interact_text()
            .map_err(|e| e.to_string())?;

        if scenario.trim().is_empty() {
            if acceptance_criteria.is_empty() {
                println!("  ⚠️  최소 1개의 인수 조건이 필요합니다.");
                continue;
            }
            break;
        }

        // GIVEN
        let given: String = Input::with_theme(&ColorfulTheme::default())
            .with_prompt("  GIVEN (사전 조건)")
            .interact_text()
            .map_err(|e| e.to_string())?;

        // WHEN
        let when: String = Input::with_theme(&ColorfulTheme::default())
            .with_prompt("  WHEN (동작)")
            .interact_text()
            .map_err(|e| e.to_string())?;

        // THEN
        let then: String = Input::with_theme(&ColorfulTheme::default())
            .with_prompt("  THEN (예상 결과)")
            .interact_text()
            .map_err(|e| e.to_string())?;

        acceptance_criteria.push(format!(
            "### {}\n**Given** {}\n**When** {}\n**Then** {}",
            scenario, given, when, then
        ));

        idx += 1;
    }

    let acceptance_summary = format!(
        "인수 조건: {} 개\n{}",
        acceptance_criteria.len(),
        acceptance_criteria.join("\n\n")
    );

    println!("\n  {}", "📋 Acceptance 요약".green());
    println!("     {}", acceptance_summary.dimmed());

    Ok(AcceptanceData {
        criteria: acceptance_criteria,
    })
}

/// 요구사항 항목 (내부 구조체)
#[derive(Debug, Clone)]
pub struct RequirementEntry {
    pub id: String,
    pub tier: String,
    pub category: String,
    pub title: String,
    pub when: String,
    pub action: String,
    pub priority: String,
}

impl RequirementEntry {
    /// EARS 형식의 전체 텍스트 생성
    pub fn full_text(&self) -> String {
        let icon = match self.tier.as_str() {
            "MVP" => "✅",
            "Core" => "🔵",
            "Product" => "🟡",
            "RFP" => "🔴",
            _ => "📋",
        };

        format!(
            "{} **[{}-{}]** {}\n\nWHEN {}\nTHE SYSTEM SHALL {} ({})",
            icon, self.id, self.tier, self.title, self.when, self.action, self.priority
        )
    }
}
