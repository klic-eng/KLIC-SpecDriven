//! Plan - 티어 기반 구현 계획 (MVP/Core/Product/RFP)
//!
//! 비개발자/초보 개발자를 위한 단계별 요구사항 도출 시스템

use clap::Subcommand;
use colored::Colorize;
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;

use crate::commands::spec::helpers::safe_spec_dir_path;

/// Plan 액션
#[derive(Subcommand, Clone)]
pub enum PlanAction {
    /// 새 기획 세션 시작
    Start {
        /// 프로젝트/기능 이름
        #[arg(short, long)]
        name: Option<String>,

        /// 출력 파일 (기본: .gido/specs/{name}/planning.md)
        #[arg(short, long)]
        output: Option<String>,

        /// 대화형 모드 비활성화
        #[arg(long)]
        non_interactive: bool,
    },
    /// 기존 기획 세션 이어하기
    Resume {
        /// 이어할 기획 이름
        name: String,
    },
    /// 기획 상태 확인
    Status {
        /// 기획 이름 (없으면 전체)
        name: Option<String>,
    },
    /// 기획 질문 목록 보기
    Questions,
}

/// 기획 질문 카테고리
const QUESTION_CATEGORIES: &[(&str, &[&str])] = &[
    (
        "🎯 비전 & 목표",
        &[
            "이 프로젝트/기능의 핵심 목표는 무엇인가요?",
            "성공을 어떻게 측정할 수 있나요?",
            "가장 중요한 사용자 가치는 무엇인가요?",
        ],
    ),
    (
        "👥 사용자",
        &[
            "주요 사용자는 누구인가요?",
            "사용자가 해결하고 싶은 문제는 무엇인가요?",
            "사용자의 기술 수준은 어느 정도인가요?",
        ],
    ),
    (
        "📝 기능 요구사항",
        &[
            "반드시 있어야 하는 핵심 기능은 무엇인가요?",
            "있으면 좋은 추가 기능은 무엇인가요?",
            "없어도 되는 기능은 무엇인가요?",
        ],
    ),
    (
        "🔄 워크플로우",
        &[
            "사용자의 주요 작업 흐름은 어떻게 되나요?",
            "어떤 단계에서 시작하고 어떤 단계에서 끝나나요?",
            "예외 상황은 어떻게 처리하나요?",
        ],
    ),
    (
        "💾 데이터",
        &[
            "어떤 데이터를 저장해야 하나요?",
            "데이터 간의 관계는 어떻게 되나요?",
            "민감한 데이터가 있나요?",
        ],
    ),
    (
        "🔗 통합",
        &[
            "외부 시스템과 연동이 필요한가요?",
            "기존 시스템과의 호환성이 필요한가요?",
            "API나 인터페이스 요구사항이 있나요?",
        ],
    ),
    (
        "⚡ 품질 속성",
        &[
            "성능 요구사항이 있나요? (응답 시간, 처리량 등)",
            "보안 요구사항이 있나요?",
            "확장성이나 유지보수성 요구사항이 있나요?",
        ],
    ),
];

/// Plan 명령어 핸들러
pub fn handle_plan(action: PlanAction) -> Result<(), String> {
    match action {
        PlanAction::Start {
            name,
            output,
            non_interactive,
        } => handle_start(name, output, non_interactive),
        PlanAction::Resume { name } => handle_resume(&name),
        PlanAction::Status { name } => handle_status(name.as_deref()),
        PlanAction::Questions => handle_questions(),
    }
}

fn handle_start(
    name: Option<String>,
    output: Option<String>,
    non_interactive: bool,
) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!(
        "{}",
        "       🎯 GIDO Plan - 티어 기반 구현 계획".cyan().bold()
    );
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    // 프로젝트 이름 결정
    let project_name = if let Some(n) = name {
        n
    } else if non_interactive {
        return Err("--non-interactive 모드에서는 --name이 필수입니다.".to_string());
    } else {
        print!("\n  {} 프로젝트/기능 이름: ", "📝".cyan());
        io::stdout().flush().map_err(|e| e.to_string())?;
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .map_err(|e| e.to_string())?;
        input.trim().to_string()
    };

    if project_name.is_empty() {
        return Err("프로젝트 이름이 필요합니다.".to_string());
    }

    let project_spec_dir = plan_spec_dir_path(&project_name)?;

    // 출력 경로 결정
    let output_path = output.map(PathBuf::from).unwrap_or(project_spec_dir);

    fs::create_dir_all(&output_path).map_err(|e| format!("디렉토리 생성 실패: {}", e))?;

    let planning_file = output_path.join("planning.md");

    println!("\n  {} 프로젝트: {}", "📁".cyan(), project_name);
    println!("  {} 출력 경로: {}", "📄".cyan(), planning_file.display());

    if non_interactive {
        // 비대화형: 템플릿만 생성
        let template = generate_template(&project_name);
        fs::write(&planning_file, template).map_err(|e| format!("파일 저장 실패: {}", e))?;

        println!("\n  {} 템플릿 생성 완료!", "✅".green());
        println!("  {} 파일을 편집하여 답변을 작성하세요.", "→".dimmed());
    } else {
        // 대화형: 질문에 답변 받기
        let answers = run_interactive_session(&project_name)?;
        let content = generate_planning_document(&project_name, &answers);
        fs::write(&planning_file, &content).map_err(|e| format!("파일 저장 실패: {}", e))?;

        println!("\n  {} 기획 문서 생성 완료!", "✅".green());
    }

    println!("\n  {} 다음 단계:", "📋".cyan());
    println!("    gido spec new {}      # 스펙 문서 생성", project_name);
    println!("    gido project status    # 프로젝트 상태 확인");

    println!("\n  {} AI 지원 기획:", "🤖".cyan());
    println!(
        "    Claude Code에서 /gido:project:plan {} 실행",
        project_name
    );
    println!("    → AI가 대화형으로 티어 기반 계획 수립 + 스펙 자동 생성");

    Ok(())
}

fn handle_resume(name: &str) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       🔄 기획 세션 이어하기".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let planning_file = plan_spec_dir_path(name)?.join("planning.md");

    if !planning_file.exists() {
        return Err(format!("기획 파일이 없습니다: {}", planning_file.display()));
    }

    let content =
        fs::read_to_string(&planning_file).map_err(|e| format!("파일 읽기 실패: {}", e))?;

    // 미답변 질문 찾기
    let unanswered: Vec<&str> = content
        .lines()
        .filter(|line| line.contains("[답변 필요]") || line.contains("TBD"))
        .collect();

    if unanswered.is_empty() {
        println!("\n  {} 모든 질문에 답변 완료!", "✅".green());
        println!("\n  {} 다음 단계:", "📋".cyan());
        println!("    gido spec new {}      # 스펙 문서 생성", name);
    } else {
        println!("\n  {} 미답변 질문: {} 개", "⚠".yellow(), unanswered.len());
        for (i, q) in unanswered.iter().enumerate() {
            println!("    {}. {}", i + 1, q.trim());
        }
        println!("\n  {} 파일을 편집하여 답변을 완성하세요:", "→".dimmed());
        println!("    {}", planning_file.display());
    }

    Ok(())
}

fn handle_status(name: Option<&str>) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       📊 기획 상태".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let specs_dir = crate::gido_paths::specs_dir();
    if !specs_dir.exists() {
        return Err(
            "스펙 디렉토리가 없습니다. 먼저 gido spec new <name>을 실행하세요.".to_string(),
        );
    }

    if let Some(n) = name {
        // 특정 기획 상태
        let planning_file = plan_spec_dir_path(n)?.join("planning.md");
        if !planning_file.exists() {
            return Err(format!("기획 파일이 없습니다: {}", n));
        }
        show_single_status(n, &planning_file)?;
    } else {
        // 전체 기획 목록
        let entries: Vec<_> = fs::read_dir(&specs_dir)
            .map_err(|e| e.to_string())?
            .filter_map(|e| e.ok())
            .filter(|e| e.path().is_dir())
            .filter(|e| e.path().join("planning.md").exists())
            .collect();

        if entries.is_empty() {
            println!("\n  {} 기획된 프로젝트가 없습니다.", "📭".dimmed());
            println!("  {} gido spec new <name>", "→".dimmed());
            return Ok(());
        }

        println!("\n  {:<20} {:>10} {:>10}", "프로젝트", "답변율", "상태");
        println!("  {}", "─".repeat(45));

        for entry in entries {
            let name = entry.file_name();
            let name_str = name.to_str().unwrap_or("unknown");
            let planning_file = entry.path().join("planning.md");

            if let Ok((answered, total)) = count_answers(&planning_file) {
                let pct = (answered * 100).checked_div(total).unwrap_or(0);
                let status = if pct == 100 {
                    "✅"
                } else if pct > 50 {
                    "🔄"
                } else {
                    "📝"
                };
                println!("  {:<20} {:>8}% {:>10}", name_str, pct, status);
            }
        }
    }

    Ok(())
}

fn handle_questions() -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       📋 기획 질문 목록".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let mut q_num = 1;
    for (category, questions) in QUESTION_CATEGORIES {
        println!("\n  {}", category.yellow());
        println!("  {}", "─".repeat(40));
        for question in *questions {
            println!("    {}. {}", q_num, question);
            q_num += 1;
        }
    }

    println!("\n  {} 총 {} 개 질문", "📊".cyan(), q_num - 1);
    println!("\n  {} 사용법:", "→".dimmed());
    println!("    /gido:project:plan <name>       # 대화형 기획 시작");

    Ok(())
}

fn plan_spec_dir_path(name: &str) -> Result<PathBuf, String> {
    safe_spec_dir_path(&crate::gido_paths::specs_dir(), name)
        .map_err(|_| format!("유효하지 않은 기획 이름입니다: {}", name))
}

// ============================================================================
// 헬퍼 함수
// ============================================================================

fn generate_template(name: &str) -> String {
    let mut content = format!(
        r#"---
name: {}
status: draft
created_at: {}
---

# {} 기획 문서

> 기획 질문에 답변하여 요구사항을 정의합니다.

"#,
        name,
        chrono_lite_now(),
        name
    );

    let mut q_num = 1;
    for (category, questions) in QUESTION_CATEGORIES {
        content.push_str(&format!("\n## {}\n\n", category));
        for question in *questions {
            content.push_str(&format!("### Q{}. {}\n\n[답변 필요]\n\n", q_num, question));
            q_num += 1;
        }
    }

    content.push_str(
        r#"
---

## 다음 단계

1. 위 질문들에 답변을 작성하세요.
2. `gido project status`로 진행 상황을 확인하세요.
3. 완료 후 `gido spec new <name>`으로 스펙 문서를 생성하세요.
"#,
    );

    content
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plan_spec_dir_path_rejects_traversal_names() {
        for spec_name in ["", "../outside", "spec/../../outside", "/tmp/outside"] {
            assert!(plan_spec_dir_path(spec_name).is_err());
        }
    }
}

fn run_interactive_session(_name: &str) -> Result<Vec<(String, String)>, String> {
    println!("\n  {} 기획 질문에 답변해주세요.", "📝".cyan());
    println!(
        "  {} Enter를 두 번 누르면 다음 질문으로 넘어갑니다.",
        "→".dimmed()
    );
    println!(
        "  {} 'skip'을 입력하면 나중에 답변할 수 있습니다.\n",
        "→".dimmed()
    );

    let mut answers = Vec::new();
    let mut q_num = 1;

    for (category, questions) in QUESTION_CATEGORIES {
        println!("\n  {}", category.yellow().bold());
        println!("  {}", "═".repeat(40));

        for question in *questions {
            println!("\n  {} Q{}. {}", "❓".cyan(), q_num, question);
            print!("  > ");
            io::stdout().flush().map_err(|e| e.to_string())?;

            let mut answer = String::new();
            let mut empty_count = 0;

            loop {
                let mut line = String::new();
                io::stdin()
                    .read_line(&mut line)
                    .map_err(|e| e.to_string())?;

                if line.trim().is_empty() {
                    empty_count += 1;
                    if empty_count >= 2 {
                        break;
                    }
                } else {
                    empty_count = 0;
                    answer.push_str(&line);
                }
            }

            let answer = answer.trim().to_string();
            if answer.to_lowercase() == "skip" || answer.is_empty() {
                answers.push((question.to_string(), "[답변 필요]".to_string()));
                println!("  {} 나중에 답변하기로 표시됨", "⏭".dimmed());
            } else {
                answers.push((question.to_string(), answer));
                println!("  {} 저장됨", "✓".green());
            }

            q_num += 1;
        }
    }

    Ok(answers)
}

fn generate_planning_document(name: &str, answers: &[(String, String)]) -> String {
    let mut content = format!(
        r#"---
name: {}
status: draft
created_at: {}
---

# {} 기획 문서

"#,
        name,
        chrono_lite_now(),
        name
    );

    let mut answer_idx = 0;
    let mut q_num = 1;

    for (category, questions) in QUESTION_CATEGORIES {
        content.push_str(&format!("\n## {}\n\n", category));
        for _ in *questions {
            if let Some((question, answer)) = answers.get(answer_idx) {
                content.push_str(&format!("### Q{}. {}\n\n{}\n\n", q_num, question, answer));
            }
            answer_idx += 1;
            q_num += 1;
        }
    }

    content
}

fn show_single_status(name: &str, path: &PathBuf) -> Result<(), String> {
    let (answered, total) = count_answers(path)?;
    let pct = (answered * 100).checked_div(total).unwrap_or(0);

    println!("\n  {} {}", "📁".cyan(), name.bold());
    println!("    답변: {}/{} ({}%)", answered, total, pct);

    let bar_len: usize = 30;
    let filled = pct * bar_len / 100;
    let empty = bar_len - filled;
    println!("    [{}{}]", "█".repeat(filled).green(), "░".repeat(empty));

    if pct == 100 {
        println!("\n  {} 기획 완료! 스펙 생성 가능", "✅".green());
        println!("    gido spec new {}", name);
    } else {
        println!("\n  {} 미완료 질문이 있습니다.", "⚠".yellow());
        println!("    gido project status");
    }

    Ok(())
}

fn count_answers(path: &PathBuf) -> Result<(usize, usize), String> {
    let content = fs::read_to_string(path).map_err(|e| format!("파일 읽기 실패: {}", e))?;

    let total = content.matches("### Q").count();
    let unanswered = content.matches("[답변 필요]").count() + content.matches("TBD").count();
    let answered = total.saturating_sub(unanswered);

    Ok((answered, total))
}

/// 간단한 현재 시간 문자열 (chrono 없이)
fn chrono_lite_now() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let secs = duration.as_secs();
    // 간단한 ISO 형식 근사값
    format!("{}", secs)
}
