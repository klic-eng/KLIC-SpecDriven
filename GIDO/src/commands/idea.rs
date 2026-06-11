//! Idea - 아이디어 모듈
//!
//! 창의적 기획 및 아이디어 발전을 지원합니다.
//! - brainstorm: 아이디어 탐색
//! - hada: 10개 도메인 창의적 연결
//! - tasks: 기획 → 태스크 자동 생성

use clap::Subcommand;
use colored::Colorize;
use std::fs;
use std::path::PathBuf;

use crate::commands::spec::helpers::safe_spec_dir_path;

/// Idea 액션
#[derive(Subcommand, Clone)]
pub enum IdeaAction {
    /// 아이디어 브레인스토밍
    Brainstorm {
        /// 주제/키워드
        topic: String,

        /// 출력 파일
        #[arg(short, long)]
        output: Option<String>,

        /// 아이디어 개수
        #[arg(short, long, default_value = "10")]
        count: u32,
    },
    /// 10개 도메인 창의적 연결 (hada)
    Hada {
        /// 문제/주제
        topic: String,

        /// 특정 도메인 필터
        #[arg(short, long)]
        domain: Option<String>,

        /// 상세 모드
        #[arg(short, long)]
        verbose: bool,
    },
    /// 기획 → 태스크 자동 생성
    Tasks {
        /// 스펙 이름
        spec: String,

        /// 출력 파일
        #[arg(short, long)]
        output: Option<String>,

        /// 우선순위 포함
        #[arg(long)]
        priority: bool,
    },
}

/// Hada 도메인 (10개 도메인)
const HADA_DOMAINS: &[(&str, &str, &str)] = &[
    ("🏛️", "건축", "공간 구조, 모듈화, 기초"),
    ("🎨", "예술", "표현, 미학, 감성 경험"),
    ("🔬", "과학", "실험, 검증, 재현성"),
    ("🌿", "자연", "생태계, 적응, 진화"),
    ("🎮", "게임", "규칙, 보상, 인터랙션"),
    ("🍳", "요리", "레시피, 재료 조합, 프로세스"),
    ("🎵", "음악", "리듬, 하모니, 패턴"),
    ("🏃", "스포츠", "전략, 팀워크, 훈련"),
    ("📚", "문학", "스토리텔링, 구조, 표현"),
    ("🧘", "철학", "본질, 원리, 가치"),
];

/// Idea 명령어 핸들러
pub fn handle_idea(action: IdeaAction) -> Result<(), String> {
    match action {
        IdeaAction::Brainstorm {
            topic,
            output,
            count,
        } => handle_brainstorm(&topic, output.as_deref(), count),
        IdeaAction::Hada {
            topic,
            domain,
            verbose,
        } => handle_hada(&topic, domain.as_deref(), verbose),
        IdeaAction::Tasks {
            spec,
            output,
            priority,
        } => handle_tasks(&spec, output.as_deref(), priority),
    }
}

fn handle_brainstorm(topic: &str, output: Option<&str>, count: u32) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       💡 브레인스토밍".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    println!("\n  {} 주제: {}", "🎯".cyan(), topic.bold());
    println!("  {} 목표 아이디어: {} 개", "🔢".cyan(), count);

    // 브레인스토밍 기법
    println!("\n  {}", "📋 브레인스토밍 기법".yellow());
    println!("  {}", "─".repeat(40));

    let techniques = [
        ("SCAMPER", "대체, 결합, 적용, 수정, 다른용도, 제거, 역전"),
        ("6모자", "사실, 감정, 비판, 긍정, 창의, 관리"),
        ("마인드맵", "중심 주제에서 가지치기"),
        ("역브레인스토밍", "문제를 악화시키는 방법 찾기"),
        ("무작위 연결", "랜덤 단어와 연결"),
    ];

    for (name, desc) in techniques {
        println!("    {} {}", name.cyan().bold(), desc.dimmed());
    }

    // 질문 프레임워크
    println!("\n  {}", "❓ 아이디어 발전 질문".yellow());
    println!("  {}", "─".repeat(40));
    println!("    • {}를 더 단순하게 만들 수 있나?", topic);
    println!("    • {}를 자동화할 수 있나?", topic);
    println!("    • {}를 다른 분야에 적용하면?", topic);
    println!("    • {}의 반대는 무엇인가?", topic);
    println!("    • 10배 더 크게/작게 하면?");

    if let Some(out) = output {
        println!("\n  {} 출력: {}", "📄".cyan(), out);
        println!("    결과가 {} 파일에 저장됩니다.", out);
    }

    // AI 지원 안내
    println!("\n  {}", "🤖 AI 지원 브레인스토밍".cyan());
    println!("  {}", "─".repeat(40));
    println!(
        "    Claude Code에서 /gido:idea brainstorm \"{}\" 실행",
        topic
    );
    println!("    → AI가 {} 개 아이디어 자동 생성", count);
    println!("    → SCAMPER, 마인드맵 등 다양한 기법 활용");

    Ok(())
}

fn handle_hada(topic: &str, domain_filter: Option<&str>, verbose: bool) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!(
        "{}",
        "       🎨 hada - 10개 도메인 창의적 연결".cyan().bold()
    );
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    println!("\n  {} 주제: {}", "🎯".cyan(), topic.bold());

    // 도메인 목록
    println!("\n  {}", "🌈 10개 도메인".yellow());
    println!("  {}", "─".repeat(40));

    for (icon, name, desc) in HADA_DOMAINS {
        if let Some(filter) = domain_filter {
            if !name.contains(filter) && !desc.contains(filter) {
                continue;
            }
        }

        println!("    {} {} - {}", icon, name.bold(), desc.dimmed());

        if verbose {
            // 각 도메인에서 영감을 얻는 질문
            let question = match *name {
                "건축" => format!("{}의 기초/구조는 무엇인가?", topic),
                "예술" => format!("{}를 어떻게 표현할 수 있나?", topic),
                "과학" => format!("{}를 어떻게 검증할 수 있나?", topic),
                "자연" => format!("자연에서 {}와 비슷한 것은?", topic),
                "게임" => format!("{}를 게임으로 만든다면?", topic),
                "요리" => format!("{}의 재료와 레시피는?", topic),
                "음악" => format!("{}의 리듬과 패턴은?", topic),
                "스포츠" => format!("{}의 전략과 훈련 방법은?", topic),
                "문학" => format!("{}의 스토리는 무엇인가?", topic),
                "철학" => format!("{}의 본질적 가치는?", topic),
                _ => format!("{}를 이 도메인에서 보면?", topic),
            };
            println!("      └ {}", question.italic());
        }
    }

    // hada 프로세스
    println!("\n  {}", "📋 hada 프로세스".yellow());
    println!("  {}", "─".repeat(40));
    println!("    1. 주제 정의: \"{}\"", topic);
    println!("    2. 10개 도메인 순회");
    println!("    3. 각 도메인에서 유사점/영감 찾기");
    println!("    4. 연결점 도출");
    println!("    5. 새로운 아이디어 생성");

    // 예시
    println!("\n  {}", "💡 연결 예시".yellow());
    println!("  {}", "─".repeat(40));
    println!("    주제: \"사용자 인증\"");
    println!("    🏛️ 건축: 출입문, 보안 게이트 → MFA");
    println!("    🎮 게임: 레벨/권한 시스템 → RBAC");
    println!("    🌿 자연: 면역 체계 → 행동 기반 인증");

    // AI 지원 안내
    println!("\n  {}", "🤖 AI 지원 hada".cyan());
    println!("  {}", "─".repeat(40));
    println!("    Claude Code에서 /gido:idea hada \"{}\" 실행", topic);
    println!("    → AI가 10개 도메인에서 창의적 연결 탐색");
    println!("    → 각 도메인별 구체적인 아이디어 생성");

    Ok(())
}

fn handle_tasks(spec: &str, output: Option<&str>, priority: bool) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       📝 태스크 자동 생성".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let spec_dir = idea_spec_dir_path(spec)?;
    if !spec_dir.exists() {
        return Err(format!("스펙이 존재하지 않습니다: {}", spec));
    }

    println!("\n  {} 스펙: {}", "📜".cyan(), spec.bold());

    // requirements.md 읽기
    let req_path = spec_dir.join("requirements.md");
    if !req_path.exists() {
        return Err("requirements.md 파일이 없습니다.".to_string());
    }

    let content = fs::read_to_string(&req_path).map_err(|e| format!("파일 읽기 실패: {}", e))?;

    // 요구사항 추출
    let requirements: Vec<&str> = content
        .lines()
        .filter(|line| line.starts_with("**REQ-") || line.starts_with("**NFR-"))
        .collect();

    println!("  {} 요구사항: {} 개", "📋".cyan(), requirements.len());

    // 태스크 생성 프리뷰
    println!("\n  {}", "📋 생성될 태스크 구조".yellow());
    println!("  {}", "─".repeat(40));

    for (i, req) in requirements.iter().enumerate().take(5) {
        let req_id = extract_req_id(req);
        let priority_str = if priority {
            let p = match i {
                0 => "[P0]",
                1..=2 => "[P1]",
                _ => "[P2]",
            };
            format!(" {}", p.red())
        } else {
            String::new()
        };

        println!("    □ {}{}", req_id, priority_str);
        println!(
            "      ├ 테스트 작성: {}_test",
            req_id.to_lowercase().replace("-", "_")
        );
        println!("      ├ 구현: {}", req_id);
        println!("      └ 리팩토링");
    }

    if requirements.len() > 5 {
        println!("    ... 외 {} 개", requirements.len() - 5);
    }

    // 출력 파일
    let default_output = format!(
        "{}/{{spec}}/tasks.md",
        crate::gido_paths::specs_dir().display()
    );
    let output_path = output.unwrap_or(&default_output);
    println!(
        "\n  {} 출력: {}",
        "📄".cyan(),
        output_path.replace("{spec}", spec)
    );

    // 태스크 템플릿
    println!("\n  {}", "📋 태스크 템플릿".yellow());
    println!("  {}", "─".repeat(40));
    println!("    ## Task: [REQ-ID]");
    println!("    - [ ] 테스트 작성 (RED)");
    println!("    - [ ] 구현 (GREEN)");
    println!("    - [ ] 리팩토링 (REFACTOR)");
    println!("    - [ ] 코드 리뷰");

    // AI 지원 안내
    println!("\n  {}", "🤖 AI 지원 태스크 생성".cyan());
    println!("  {}", "─".repeat(40));
    println!("    Claude Code에서 /gido:idea tasks {} 실행", spec);
    println!("    → AI가 요구사항 분석 후 태스크 자동 생성");
    println!("    → TDD 단계별 체크리스트 + 우선순위 설정");

    Ok(())
}

fn extract_req_id(line: &str) -> String {
    let start = line.find("**").unwrap_or(0) + 2;
    let end = line[start..]
        .find("**")
        .map(|i| start + i)
        .unwrap_or(line.len());
    line[start..end].to_string()
}

fn idea_spec_dir_path(spec: &str) -> Result<PathBuf, String> {
    safe_spec_dir_path(&crate::gido_paths::specs_dir(), spec)
        .map_err(|_| format!("유효하지 않은 스펙 이름입니다: {}", spec))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idea_spec_dir_path_rejects_traversal_names() {
        for spec_name in ["", "../outside", "spec/../../outside", "/tmp/outside"] {
            assert!(idea_spec_dir_path(spec_name).is_err());
        }
    }
}
