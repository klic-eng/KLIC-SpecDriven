//! 한국 AI 기본법 준수 검사 명령어
//!
//! 2026-01-22 시행 한국 AI 기본법 준수 여부를 검사합니다.

use clap::Subcommand;
use colored::Colorize;
use std::io::{self, Write};

use crate::compliance::{
    pii_filter, deepfake, beginner,
    pii_filter::check_pii,
    deepfake::{assess_deepfake_risk, DeepfakeContentType, SubjectType},
    beginner::{quick_beginner_check, BeginnerQuestions, office_worker_checklist, creator_checklist},
};

#[derive(Subcommand, Clone)]
pub enum ComplianceAction {
    /// 전체 준법성 검사
    Check {
        /// 검사할 파일 경로
        #[arg(default_value = "-")]
        file: String,
    },
    /// 개인정보(PII) 포함 여부 검사
    Pii {
        /// 검사할 파일 경로
        #[arg(default_value = "-")]
        file: String,
    },
    /// 딥페이크 위험도 평가
    Deepfake,
    /// 초보자용 대화형 안전 체크 (5가지 질문)
    Beginner,
    /// 직장인 체크리스트 출력
    Office,
    /// 크리에이터 체크리스트 출력
    Creator,
}

pub fn handle_compliance(action: ComplianceAction) -> Result<(), String> {
    match action {
        ComplianceAction::Check { file } => handle_check(&file),
        ComplianceAction::Pii { file } => handle_pii_check(&file),
        ComplianceAction::Deepfake => handle_deepfake_check(),
        ComplianceAction::Beginner => handle_beginner_check(),
        ComplianceAction::Office => handle_office_checklist(),
        ComplianceAction::Creator => handle_creator_checklist(),
    }
}

fn read_input(file: &str) -> Result<String, String> {
    if file == "-" {
        println!("{}", "검사할 텍스트를 입력하세요 (Ctrl+D로 종료):".cyan());
        let mut content = String::new();
        io::stdin().read_line(&mut content)
            .map_err(|e| format!("입력 읽기 실패: {}", e))?;
        Ok(content)
    } else {
        std::fs::read_to_string(file)
            .map_err(|e| format!("파일 읽기 실패: {}", e))
    }
}

fn handle_check(file: &str) -> Result<(), String> {
    let content = read_input(file)?;

    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       AI 기본법 준수 검사 결과".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    // PII 검사
    let pii_result = check_pii(&content);
    println!("\n{}", "[ 개인정보(PII) 검사 ]".yellow().bold());
    if pii_result.has_pii {
        println!("  {} 개인정보가 감지되었습니다!", "".red());
        for item in &pii_result.detected_items {
            println!("    - {}: {}",
                item.pii_type.beginner_explanation(),
                item.masked_preview);
        }
    } else {
        println!("  {} 개인정보가 감지되지 않았습니다.", "".green());
    }

    // 최종 결과
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    if pii_result.has_pii {
        println!("{}", " 주의: AI에 입력하기 전에 개인정보를 제거하세요!".red().bold());
    } else {
        println!("{}", " 안전: AI에 입력해도 됩니다.".green().bold());
    }
    println!("{}", "═══════════════════════════════════════════════".cyan());

    Ok(())
}

fn handle_pii_check(file: &str) -> Result<(), String> {
    let content = read_input(file)?;
    let result = check_pii(&content);

    pii_filter::print_pii_check_result(&result);
    Ok(())
}

fn handle_deepfake_check() -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       딥페이크 위험도 평가".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    // 대화형 질문
    println!("\n다음 질문에 답해주세요 (y/n):\n");

    let is_other_person = ask_yes_no("다른 사람의 얼굴/목소리를 사용하나요?")?;
    let has_consent = if is_other_person {
        ask_yes_no("그 사람의 동의를 받았나요?")?
    } else {
        true
    };
    let will_disclose = ask_yes_no("AI로 만들었다고 표시할 건가요?")?;

    // 간편 체크
    let (is_safe, message) = deepfake::beginner_deepfake_check(
        is_other_person,
        has_consent,
        will_disclose,
    );

    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "결과:".bold());
    if is_safe {
        println!("  {} {}", "".green(), message.green());
    } else {
        println!("  {} {}", "".red(), message.red());
    }
    println!("{}", "═══════════════════════════════════════════════".cyan());

    Ok(())
}

fn handle_beginner_check() -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       초보자용 AI 사용 안전 체크".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    println!("\n다음 질문에 답해주세요 (y/n):\n");

    let questions = BeginnerQuestions {
        has_personal_info: ask_yes_no("1. 주민번호, 계좌번호, 비밀번호가 포함되어 있나요?")?,
        uses_others_face_voice: ask_yes_no("2. 다른 사람의 얼굴/목소리를 사용하나요?")?,
        has_consent: ask_yes_no("3. (2번이 예라면) 그 사람의 동의를 받았나요?")?,
        will_disclose: ask_yes_no("4. AI로 만들었다고 표시할 건가요?")?,
        is_for_work: ask_yes_no("5. 회사 업무용인가요?")?,
    };

    let result = quick_beginner_check(&questions);
    beginner::print_beginner_result(&result);

    Ok(())
}

fn handle_office_checklist() -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       직장인 AI 사용 체크리스트".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    for (i, (question, hint)) in office_worker_checklist().iter().enumerate() {
        println!("\n  {} {}", format!("{}.", i + 1).yellow(), question);
        println!("     {} {}", "".cyan(), hint);
    }

    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", " 모든 항목을 확인한 후 AI를 사용하세요!".green());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    Ok(())
}

fn handle_creator_checklist() -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       크리에이터 AI 사용 체크리스트".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    for (i, (question, hint)) in creator_checklist().iter().enumerate() {
        println!("\n  {} {}", format!("{}.", i + 1).yellow(), question);
        println!("     {} {}", "".cyan(), hint);
    }

    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", " 모든 항목을 확인한 후 콘텐츠를 공개하세요!".green());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    Ok(())
}

fn ask_yes_no(question: &str) -> Result<bool, String> {
    print!("  {} (y/n): ", question);
    io::stdout().flush().map_err(|e| e.to_string())?;

    let mut input = String::new();
    io::stdin().read_line(&mut input)
        .map_err(|e| format!("입력 읽기 실패: {}", e))?;

    let answer = input.trim().to_lowercase();
    Ok(answer == "y" || answer == "yes" || answer == "예" || answer == "네")
}
