//! chobo guide - PDCA 워크플로우 가이드

use colored::Colorize;

/// PDCA 워크플로우 가이드
pub fn handle_guide() -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════════════════".cyan());
    println!("{}", "       📚 Chobo PDCA 워크플로우 가이드".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════════════════".cyan());

    println!(r#"
  {} Chobo는 비개발자를 위한 간소화 PDCA 방법론입니다.

  ┌─────────────────────────────────────────────────────────────┐
  │                      PDCA 워크플로우                          │
  ├─────────────────────────────────────────────────────────────┤
  │                                                             │
  │   ① Plan        ② Design       ③ Tasks        ④ Check     │
  │   ┌─────────┐   ┌─────────┐   ┌─────────┐   ┌─────────┐   │
  │   │require- │ → │ design  │ → │ tasks   │ → │accept-  │   │
  │   │ments.md │   │   .md   │   │   .md   │   │ance.md  │   │
  │   └─────────┘   └─────────┘   └─────────┘   └─────────┘   │
  │                                                   │         │
  │                                                   ▼         │
  │                                            ⑤ Report         │
  │                                            ┌─────────┐     │
  │                                            │ report  │     │
  │                                            │   .md   │     │
  │                                            └─────────┘     │
  │                                                   │         │
  │                                     ┌─────────────┴──────┐ │
  │                                     ▼                    ▼ │
  │                               {} archive        {} convert │
  │                                (보관)             (승격)   │
  │                                                             │
  └─────────────────────────────────────────────────────────────┘
"#, "ℹ".blue(), "gido chobo".cyan(), "gido chobo".cyan());

    println!("  {} 각 단계 설명:", "📋".cyan().bold());
    println!(r#"
  ┌────────────┬────────────────────────────────────────────────┐
  │ {} Plan     │ 프로젝트 목표, 요구사항, 성공 기준 정의          │
  │            │ 파일: requirements.md                           │
  ├────────────┼────────────────────────────────────────────────┤
  │ {} Design  │ 화면 구성, 데이터 구조, 기술 스택 설계           │
  │            │ 파일: design.md                                 │
  ├────────────┼────────────────────────────────────────────────┤
  │ {} Tasks   │ 구현할 작업 목록, 마일스톤, 의존성 정의          │
  │            │ 파일: tasks.md                                  │
  ├────────────┼────────────────────────────────────────────────┤
  │ {} Check   │ 인수 조건, 테스트 시나리오, 검증 결과 기록        │
  │            │ 파일: acceptance.md                             │
  ├────────────┼────────────────────────────────────────────────┤
  │ {} Report  │ 완료 보고, 성과, 배운 점, 향후 계획 정리          │
  │            │ 파일: report.md                                 │
  └────────────┴────────────────────────────────────────────────┘
"#, "①".cyan(), "②".cyan(), "③".cyan(), "④".cyan(), "⑤".cyan());

    println!("  {} 명령어 요약:", "⌨".cyan().bold());
    println!(r#"
  {} gido chobo new <name>       새 프로젝트 시작
  {} gido chobo list             프로젝트 목록
  {} gido chobo status <name>    상태 확인
  {} gido chobo next <name>      다음 단계 안내 ⭐
  {} gido chobo validate <name>  스펙 검증
  {} gido chobo export <name>    내보내기 (HTML/JSON/MD)
  {} gido chobo archive <name>   완료 후 보관
  {} gido chobo convert <name>   정식 스펙으로 승격
"#,
        "→".green(), "→".green(), "→".green(), "→".green(),
        "→".green(), "→".green(), "→".green(), "→".green()
    );

    println!("  {} 단계 완료 방법:", "💡".yellow().bold());
    println!(r#"
    각 파일의 frontmatter에서:
    {}  →  {}

    완료 후 {} 로 다음 단계 확인
"#, "status: draft".dimmed(), "status: done".green(), "gido chobo next <name>".cyan());

    Ok(())
}
