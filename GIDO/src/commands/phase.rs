//! Phase - 9단계 개발 파이프라인
//!
//! 체계적인 개발 프로세스를 9단계로 나눠 실행합니다.
//! 1. Schema/Terminology - 용어 및 데이터 구조 정의
//! 2. Coding Convention - 코딩 규칙 설정
//! 3. Mockup Development - 목업 개발
//! 4. API Design/Implementation - API 설계 및 구현
//! 5. Design System - 디자인 시스템 구축
//! 6. UI Integration - UI 통합
//! 7. SEO/Security - SEO 및 보안
//! 8. Review - 코드 리뷰
//! 9. Deployment - 배포

use clap::Subcommand;
use colored::Colorize;

/// Phase 액션
#[derive(Subcommand, Clone)]
pub enum PhaseAction {
    /// 전체 현황
    Status,
    /// 특정 단계 실행
    Run {
        /// 단계 번호 (1-9)
        number: u32,

        /// 스펙 이름
        #[arg(short, long)]
        spec: Option<String>,

        /// 상세 모드
        #[arg(short, long)]
        verbose: bool,
    },
    /// 단계 가이드
    Guide {
        /// 단계 번호 (1-9)
        number: u32,
    },
    /// 체크리스트 생성
    Checklist {
        /// 스펙 이름
        spec: String,

        /// 출력 파일
        #[arg(short, long)]
        output: Option<String>,
    },
}

/// 파이프라인 단계 정의
struct PipelinePhase {
    number: u32,
    name: &'static str,
    korean: &'static str,
    description: &'static str,
    deliverables: &'static [&'static str],
    tools: &'static [&'static str],
}

const PHASES: &[PipelinePhase] = &[
    PipelinePhase {
        number: 1,
        name: "Schema/Terminology",
        korean: "스키마/용어 정의",
        description: "프로젝트 전반의 용어, 데이터 구조, 타입 정의",
        deliverables: &["용어 사전", "데이터 스키마", "타입 정의 파일"],
        tools: &["TypeScript types", "JSON Schema", "Prisma Schema"],
    },
    PipelinePhase {
        number: 2,
        name: "Coding Convention",
        korean: "코딩 규칙",
        description: "코드 스타일, 네이밍, 디렉토리 구조 표준화",
        deliverables: &["ESLint/Prettier 설정", "editorconfig", "CONTRIBUTING.md"],
        tools: &["ESLint", "Prettier", "EditorConfig"],
    },
    PipelinePhase {
        number: 3,
        name: "Mockup Development",
        korean: "목업 개발",
        description: "UI/UX 프로토타입 및 와이어프레임 작성",
        deliverables: &["와이어프레임", "UI 프로토타입", "사용자 플로우"],
        tools: &["Figma", "Storybook", "Excalidraw"],
    },
    PipelinePhase {
        number: 4,
        name: "API Design/Implementation",
        korean: "API 설계 및 구현",
        description: "REST/GraphQL API 설계 및 구현",
        deliverables: &["OpenAPI 스펙", "GraphQL Schema", "API 엔드포인트"],
        tools: &["OpenAPI", "tRPC", "Postman"],
    },
    PipelinePhase {
        number: 5,
        name: "Design System",
        korean: "디자인 시스템",
        description: "재사용 가능한 UI 컴포넌트 라이브러리 구축",
        deliverables: &["컴포넌트 라이브러리", "스타일 가이드", "디자인 토큰"],
        tools: &["Storybook", "Tailwind", "shadcn/ui"],
    },
    PipelinePhase {
        number: 6,
        name: "UI Integration",
        korean: "UI 통합",
        description: "디자인 시스템과 API를 연결한 UI 구현",
        deliverables: &["페이지 컴포넌트", "상태 관리", "라우팅"],
        tools: &["React", "Next.js", "Tanstack Query"],
    },
    PipelinePhase {
        number: 7,
        name: "SEO/Security",
        korean: "SEO 및 보안",
        description: "검색 최적화, 접근성, 보안 강화",
        deliverables: &["메타 태그", "sitemap.xml", "보안 헤더"],
        tools: &["next-seo", "Lighthouse", "OWASP ZAP"],
    },
    PipelinePhase {
        number: 8,
        name: "Review",
        korean: "코드 리뷰",
        description: "코드 품질 검증, 테스트 커버리지 확인",
        deliverables: &["리뷰 완료", "테스트 통과", "문서 업데이트"],
        tools: &["GitHub PR", "CodeRabbit", "SonarQube"],
    },
    PipelinePhase {
        number: 9,
        name: "Deployment",
        korean: "배포",
        description: "프로덕션 배포 및 모니터링 설정",
        deliverables: &["배포 완료", "모니터링 설정", "롤백 계획"],
        tools: &["Vercel", "Docker", "GitHub Actions"],
    },
];

/// Phase 명령어 핸들러
pub fn handle_phase(action: PhaseAction) -> Result<(), String> {
    match action {
        PhaseAction::Status => handle_status(),
        PhaseAction::Run { number, spec, verbose } => handle_run(number, spec.as_deref(), verbose),
        PhaseAction::Guide { number } => handle_guide(number),
        PhaseAction::Checklist { spec, output } => handle_checklist(&spec, output.as_deref()),
    }
}

fn handle_status() -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       📊 9단계 파이프라인 현황".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    println!("\n  {}", "📋 단계 목록".yellow());
    println!("  {}", "─".repeat(50));
    println!("  {:>2} │ {:<25} │ {:<15}", "##", "Phase", "상태");
    println!("  {}", "─".repeat(50));

    for phase in PHASES {
        // 실제 프로젝트에서는 상태를 파일에서 읽어옴
        let status = "⬜ 대기";

        println!("  {:>2} │ {:<25} │ {:<15}",
            phase.number,
            phase.name,
            status
        );
    }

    println!("  {}", "─".repeat(50));

    // 파이프라인 다이어그램
    println!("\n  {}", "🔄 파이프라인 흐름".yellow());
    println!("  {}", "─".repeat(50));
    println!("    ┌───────┐   ┌───────┐   ┌───────┐");
    println!("    │   1   │ → │   2   │ → │   3   │");
    println!("    │Schema │   │ Conv  │   │Mockup │");
    println!("    └───────┘   └───────┘   └───────┘");
    println!("                                ↓");
    println!("    ┌───────┐   ┌───────┐   ┌───────┐");
    println!("    │   6   │ ← │   5   │ ← │   4   │");
    println!("    │  UI   │   │Design │   │  API  │");
    println!("    └───────┘   └───────┘   └───────┘");
    println!("        ↓");
    println!("    ┌───────┐   ┌───────┐   ┌───────┐");
    println!("    │   7   │ → │   8   │ → │   9   │");
    println!("    │SEO/Sec│   │Review │   │Deploy │");
    println!("    └───────┘   └───────┘   └───────┘");

    // 다음 단계 권장
    println!("\n  {}", "💡 다음 단계".yellow());
    println!("  {}", "─".repeat(50));
    println!("    gido phase run 1 --spec <name>    # Phase 1 시작");
    println!("    gido phase guide 1                 # Phase 1 가이드");

    // AI 지원 안내
    println!("\n  {}", "🤖 AI 지원 파이프라인".cyan());
    println!("  {}", "─".repeat(50));
    println!("    Claude Code에서 /gido:phase run 1 실행");
    println!("    → AI가 9단계 파이프라인 각 단계 자동 진행");
    println!("    → Schema → Convention → Mockup → ... → Deploy");

    Ok(())
}

fn handle_run(number: u32, spec: Option<&str>, verbose: bool) -> Result<(), String> {
    if number < 1 || number > 9 {
        return Err("단계 번호는 1-9 사이여야 합니다.".to_string());
    }

    let phase = &PHASES[(number - 1) as usize];

    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", format!("       Phase {} - {}", phase.number, phase.name).cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    println!("\n  {} {}", "📌".cyan(), phase.korean.bold());
    println!("  {}", phase.description.dimmed());

    if let Some(s) = spec {
        println!("\n  {} 스펙: {}", "📜".cyan(), s.bold());
    }

    // 산출물
    println!("\n  {}", "📦 산출물".yellow());
    println!("  {}", "─".repeat(40));
    for item in phase.deliverables {
        println!("    □ {}", item);
    }

    // 도구
    println!("\n  {}", "🛠️ 추천 도구".yellow());
    println!("  {}", "─".repeat(40));
    for tool in phase.tools {
        println!("    • {}", tool);
    }

    if verbose {
        // 상세 가이드
        println!("\n  {}", "📋 상세 가이드".yellow());
        println!("  {}", "─".repeat(40));

        match number {
            1 => {
                println!("    1. 도메인 용어 정의");
                println!("       - 비즈니스 용어와 기술 용어 매핑");
                println!("       - 용어 사전 작성 (.gido/terminology.md)");
                println!("    2. 데이터 스키마 설계");
                println!("       - ERD 작성");
                println!("       - TypeScript 타입 정의");
                println!("    3. API 스키마 정의");
                println!("       - 요청/응답 타입");
            }
            2 => {
                println!("    1. 린터/포매터 설정");
                println!("       - ESLint, Prettier, Biome 중 선택");
                println!("    2. 네이밍 컨벤션");
                println!("       - 파일: kebab-case");
                println!("       - 변수: camelCase");
                println!("       - 타입: PascalCase");
                println!("    3. 디렉토리 구조 표준화");
            }
            3 => {
                println!("    1. 와이어프레임 작성");
                println!("       - 주요 화면 스케치");
                println!("    2. 사용자 플로우 정의");
                println!("       - 주요 시나리오별 플로우");
                println!("    3. 프로토타입 작성");
                println!("       - 인터랙티브 목업");
            }
            4 => {
                println!("    1. API 엔드포인트 정의");
                println!("       - RESTful 또는 GraphQL");
                println!("    2. 요청/응답 스키마");
                println!("       - OpenAPI 또는 tRPC");
                println!("    3. API 구현");
                println!("       - TDD 방식 (테스트 먼저)");
            }
            5 => {
                println!("    1. 디자인 토큰 정의");
                println!("       - 색상, 타이포그래피, 간격");
                println!("    2. 기본 컴포넌트 구현");
                println!("       - Button, Input, Card 등");
                println!("    3. Storybook 구성");
            }
            6 => {
                println!("    1. 페이지 컴포넌트 구현");
                println!("       - 라우팅 설정");
                println!("    2. 상태 관리 연결");
                println!("       - API 데이터 연동");
                println!("    3. 폼/인터랙션 구현");
            }
            7 => {
                println!("    1. SEO 최적화");
                println!("       - 메타 태그, OG 태그");
                println!("       - sitemap, robots.txt");
                println!("    2. 접근성 (a11y)");
                println!("       - ARIA 속성");
                println!("       - 키보드 네비게이션");
                println!("    3. 보안 강화");
                println!("       - CSP, CORS 설정");
                println!("       - XSS/CSRF 방어");
            }
            8 => {
                println!("    1. 코드 리뷰");
                println!("       - PR 검토");
                println!("       - 정적 분석");
                println!("    2. 테스트 확인");
                println!("       - 커버리지 80% 이상");
                println!("       - E2E 테스트 통과");
                println!("    3. 문서 업데이트");
                println!("       - README 갱신");
            }
            9 => {
                println!("    1. 빌드 및 테스트");
                println!("       - CI 파이프라인 통과");
                println!("    2. 스테이징 배포");
                println!("       - QA 검증");
                println!("    3. 프로덕션 배포");
                println!("       - 모니터링 설정");
                println!("       - 롤백 계획 확보");
            }
            _ => {}
        }
    }

    // 다음 단계
    println!("\n  {}", "💡 다음 단계".yellow());
    println!("  {}", "─".repeat(40));
    if number < 9 {
        println!("    gido phase run {} --spec <name>    # Phase {} 진행",
            number + 1, number + 1);
    } else {
        println!("    🎉 파이프라인 완료!");
        println!("    gido phase status    # 전체 현황 확인");
    }

    // AI 지원 안내
    println!("\n  {}", "🤖 AI 지원 Phase".cyan());
    println!("  {}", "─".repeat(40));
    println!("    Claude Code에서 /gido:phase run {} 실행", number);
    println!("    → AI가 Phase {} ({}) 산출물 자동 생성", number, phase.korean);
    println!("    → 도구 실행 + 코드 생성 + 검증");

    Ok(())
}

fn handle_guide(number: u32) -> Result<(), String> {
    if number < 1 || number > 9 {
        return Err("단계 번호는 1-9 사이여야 합니다.".to_string());
    }

    // verbose 모드로 run 호출
    handle_run(number, None, true)
}

fn handle_checklist(spec: &str, output: Option<&str>) -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       📝 파이프라인 체크리스트 생성".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    println!("\n  {} 스펙: {}", "📜".cyan(), spec.bold());

    let default_output = format!("{}/{{spec}}/pipeline-checklist.md", crate::gido_paths::specs_dir().display());
    let output_path = output.unwrap_or(&default_output);
    let resolved_path = output_path.replace("{spec}", spec);
    println!("  {} 출력: {}", "📄".cyan(), resolved_path);

    // 체크리스트 프리뷰
    println!("\n  {}", "📋 체크리스트 프리뷰".yellow());
    println!("  {}", "─".repeat(40));

    println!("    # {} 파이프라인 체크리스트", spec);
    println!();

    for phase in PHASES {
        println!("    ## Phase {}: {}", phase.number, phase.name);
        for item in phase.deliverables {
            println!("    - [ ] {}", item);
        }
        println!();
    }

    println!("  {}", "─".repeat(40));
    println!("\n  {} 체크리스트가 생성됩니다.", "✅".green());

    // AI 지원 안내
    println!("\n  {}", "🤖 AI 지원 체크리스트".cyan());
    println!("  {}", "─".repeat(40));
    println!("    Claude Code에서 /gido:phase checklist {} 실행", spec);
    println!("    → AI가 스펙 분석 후 맞춤형 체크리스트 생성");
    println!("    → 9단계 전체 진행 상황 추적");

    Ok(())
}
