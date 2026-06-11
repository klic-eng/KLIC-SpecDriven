//! AI 위험평가 보고서 생성

use chrono::Local;
use colored::Colorize;
use dialoguer::{theme::ColorfulTheme, Input, MultiSelect, Select};
use std::fs;
use std::path::{Path, PathBuf};

use super::types::{RiskItem, RiskLevel, RiskReport, HIGH_IMPACT_DOMAINS};

/// handle_report: 위험평가 보고서 생성
pub fn handle_report(name: Option<String>, output: Option<String>) -> Result<(), String> {
    use std::io::IsTerminal;

    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!(
        "{}",
        "    AI 위험평가 보고서 생성 (KLAW 2026)".cyan().bold()
    );
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    // 비대화형 터미널 체크
    if !std::io::stdin().is_terminal() {
        return Err("대화형 터미널에서 실행해주세요.".to_string());
    }

    // 1. 시스템 정보 수집
    println!("\n{}", "📋 Step 1: 시스템 식별 정보".yellow().bold());

    let system_name: String = if let Some(n) = name {
        println!("  시스템명: {}", n.cyan());
        n
    } else {
        Input::with_theme(&ColorfulTheme::default())
            .with_prompt("  시스템/프로젝트 이름")
            .interact_text()
            .map_err(|e| e.to_string())?
    };

    let system_description: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("  시스템 설명 (한 줄)")
        .interact_text()
        .map_err(|e| e.to_string())?;

    // 주요 기능 입력 (최대 5개)
    println!(
        "\n  {} (빈 줄 입력 시 종료, 최대 5개)",
        "주요 기능 입력:".cyan()
    );
    let mut main_functions = Vec::new();
    for i in 1..=5 {
        let func: String = Input::with_theme(&ColorfulTheme::default())
            .with_prompt(format!("    기능 {}", i))
            .allow_empty(true)
            .interact_text()
            .map_err(|e| e.to_string())?;
        if func.is_empty() {
            break;
        }
        main_functions.push(func);
    }

    // 2. 고영향 AI 판단
    println!("\n{}", "📋 Step 2: 고영향 AI 판단".yellow().bold());

    let domain_names: Vec<&str> = HIGH_IMPACT_DOMAINS
        .iter()
        .map(|(_, desc)| *desc)
        .chain(std::iter::once("해당 없음 (일반 AI)"))
        .collect();

    let domain_idx = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("  적용 영역 선택")
        .items(&domain_names)
        .default(domain_names.len() - 1)
        .interact()
        .map_err(|e| e.to_string())?;

    let is_high_impact = domain_idx < HIGH_IMPACT_DOMAINS.len();
    let high_impact_domain = if is_high_impact {
        Some(HIGH_IMPACT_DOMAINS[domain_idx].0.to_string())
    } else {
        None
    };

    let high_impact_reason: String = if is_high_impact {
        Input::with_theme(&ColorfulTheme::default())
            .with_prompt("  고영향 AI 판단 근거")
            .with_initial_text("인간의 경제적 기회와 생계에 직결되는 영역")
            .interact_text()
            .map_err(|e| e.to_string())?
    } else {
        "해당 없음".to_string()
    };

    // 3. 위험 요소 평가
    println!("\n{}", "📋 Step 3: 위험 요소 평가".yellow().bold());

    let risk_categories = vec![
        "편향성/차별 위험",
        "개인정보 침해 위험",
        "투명성/설명가능성 부족",
        "보안 취약점",
        "오용/악용 가능성",
        "정확성/신뢰성 문제",
    ];

    let selected_risks = MultiSelect::with_theme(&ColorfulTheme::default())
        .with_prompt("  해당되는 위험 요소 선택 (Space로 선택)")
        .items(&risk_categories)
        .interact()
        .map_err(|e| e.to_string())?;

    let risk_levels = vec![
        "심각 (Critical)",
        "높음 (High)",
        "중간 (Medium)",
        "낮음 (Low)",
    ];
    let mut risks = Vec::new();

    for idx in selected_risks {
        println!("\n  [{}] 상세 평가:", risk_categories[idx].cyan());

        let level_idx = Select::with_theme(&ColorfulTheme::default())
            .with_prompt("    위험 수준")
            .items(&risk_levels)
            .default(2)
            .interact()
            .map_err(|e| e.to_string())?;

        let level = match level_idx {
            0 => RiskLevel::Critical,
            1 => RiskLevel::High,
            2 => RiskLevel::Medium,
            _ => RiskLevel::Low,
        };

        let description: String = Input::with_theme(&ColorfulTheme::default())
            .with_prompt("    위험 설명")
            .interact_text()
            .map_err(|e| e.to_string())?;

        let mitigation: String = Input::with_theme(&ColorfulTheme::default())
            .with_prompt("    완화 조치")
            .interact_text()
            .map_err(|e| e.to_string())?;

        risks.push(RiskItem {
            category: risk_categories[idx].to_string(),
            description,
            level,
            likelihood: "중간".to_string(),
            impact: level.as_str().to_string(),
            mitigation,
        });
    }

    // 4. 데이터 처리 정보
    println!("\n{}", "📋 Step 4: 데이터 처리 정보".yellow().bold());

    let data_type_options = vec![
        "개인식별정보 (이름, 연락처)",
        "민감정보 (건강, 금융)",
        "행동데이터 (로그, 클릭)",
        "생체정보 (얼굴, 음성)",
        "위치정보",
        "공개 데이터만",
    ];

    let selected_data = MultiSelect::with_theme(&ColorfulTheme::default())
        .with_prompt("  처리하는 데이터 유형")
        .items(&data_type_options)
        .interact()
        .map_err(|e| e.to_string())?;

    let data_types: Vec<String> = selected_data
        .iter()
        .map(|&i| data_type_options[i].to_string())
        .collect();

    let data_retention: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("  데이터 보관 기간")
        .with_initial_text("서비스 이용 기간 + 1년")
        .interact_text()
        .map_err(|e| e.to_string())?;

    // 5. 평가자 정보
    println!("\n{}", "📋 Step 5: 평가자 정보".yellow().bold());

    let assessor: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("  평가자 (이름/부서)")
        .interact_text()
        .map_err(|e| e.to_string())?;

    // 보고서 생성
    let report = RiskReport {
        system_name: system_name.clone(),
        system_description,
        main_functions,
        is_high_impact,
        high_impact_domain,
        high_impact_reason,
        risks,
        data_types,
        data_sources: vec!["사용자 입력".to_string()],
        data_retention,
        mitigations: vec![],
        assessor,
        assessment_date: Local::now().format("%Y-%m-%d").to_string(),
        version: "1.0".to_string(),
    };

    // 출력 디렉토리 결정 (compliance-reports/{시스템명}/)
    let output_dir = if let Some(out) = output {
        PathBuf::from(out)
    } else {
        PathBuf::from("compliance-reports").join(safe_report_dir_name(&system_name))
    };

    // 디렉토리 생성
    fs::create_dir_all(&output_dir).map_err(|e| format!("디렉토리 생성 실패: {}", e))?;

    // Markdown 보고서 생성
    let md_path = output_dir.join("compliance-report.md");
    let md_content = generate_markdown_report(&report);
    fs::write(&md_path, md_content).map_err(|e| format!("MD 파일 쓰기 실패: {}", e))?;

    // TOML 보고서 생성
    let toml_path = output_dir.join("compliance-report.toml");
    let toml_content = generate_toml_report(&report);
    fs::write(&toml_path, toml_content).map_err(|e| format!("TOML 파일 쓰기 실패: {}", e))?;

    // HTML 보고서 생성 (PDF 변환용)
    let html_path = output_dir.join("compliance-report.html");
    let html_content = generate_html_report(&report);
    fs::write(&html_path, &html_content).map_err(|e| format!("HTML 파일 쓰기 실패: {}", e))?;

    // PDF 생성 시도
    let pdf_path = output_dir.join("compliance-report.pdf");
    let pdf_result = generate_pdf(&html_path, &pdf_path);

    // 완료 메시지
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".green()
    );
    println!("{}", "    ✅ 위험평가 보고서 생성 완료".green().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".green()
    );
    println!("\n  생성된 파일:");
    println!("    {} {}", "📄".cyan(), md_path.display());
    println!("    {} {}", "📊".cyan(), toml_path.display());
    println!("    {} {}", "🌐".cyan(), html_path.display());

    match pdf_result {
        Ok(_) => {
            println!(
                "    {} {} {}",
                "📑".cyan(),
                pdf_path.display(),
                "(PDF)".green()
            );
        }
        Err(e) => {
            println!("\n  {} PDF 생성 실패: {}", "⚠".yellow(), e);
            println!("    PDF 수동 생성 방법:");
            println!("      • 브라우저에서 HTML 열기 → 인쇄 → PDF로 저장");
            println!(
                "      • 또는: {} {}",
                "wkhtmltopdf".cyan(),
                html_path.display()
            );
        }
    }

    if report.is_high_impact {
        println!("\n  {} 고영향 AI로 분류되었습니다.", "⚠".yellow());
        println!("    - AI 기본법에 따른 추가 의무사항을 확인하세요");
        println!("    - 정기적인 위험평가 업데이트가 필요합니다");
    }

    Ok(())
}

fn safe_report_dir_name(system_name: &str) -> String {
    let mut name = String::new();
    let mut last_was_dash = false;

    for ch in system_name.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' {
            name.push(ch.to_ascii_lowercase());
            last_was_dash = false;
        } else if !ch.is_ascii() && !ch.is_control() {
            name.push(ch);
            last_was_dash = false;
        } else if !last_was_dash {
            name.push('-');
            last_was_dash = true;
        }

        if name.len() >= 96 {
            break;
        }
    }

    let name = name.trim_matches('-');
    if name.is_empty() {
        "system".to_string()
    } else {
        name.to_string()
    }
}

/// Markdown 보고서 생성
fn generate_markdown_report(report: &RiskReport) -> String {
    let mut md = String::new();

    // 헤더
    md.push_str(&format!("# {} 위험평가 보고서\n\n", report.system_name));
    md.push_str(&format!("> **평가일**: {}  \n", report.assessment_date));
    md.push_str(&format!("> **평가자**: {}  \n", report.assessor));
    md.push_str(&format!("> **버전**: {}  \n", report.version));
    md.push_str("> **상태**: Draft  \n\n");

    // 1. 대상 시스템 식별
    md.push_str("## 1. 대상 시스템 식별\n\n");
    md.push_str(&format!("**시스템명**: {}\n\n", report.system_name));
    md.push_str(&format!("**설명**: {}\n\n", report.system_description));
    md.push_str("**주요 기능**:\n");
    for func in &report.main_functions {
        md.push_str(&format!("- {}\n", func));
    }
    md.push('\n');

    // 2. 고영향 AI 판단
    md.push_str("## 2. 고영향 AI 판단 (K-LAW_001)\n\n");
    md.push_str(&format!(
        "**해당 여부**: {}\n\n",
        if report.is_high_impact {
            "✅ YES"
        } else {
            "❌ NO"
        }
    ));

    if let Some(ref domain) = report.high_impact_domain {
        md.push_str(&format!("**적용 영역**: {}\n\n", domain));
    }
    md.push_str(&format!("**판단 근거**: {}\n\n", report.high_impact_reason));

    if report.is_high_impact {
        md.push_str("**법적 근거**: AI 기본법 2026 고영향 AI 10대 영역\n\n");
    }

    // 3. 세부 위험 평가
    md.push_str("## 3. 세부 위험 평가 (Risk Matrix)\n\n");
    md.push_str("| 위험 요소 | 위험 수준 | 설명 | 완화 조치 |\n");
    md.push_str("|-----------|----------|------|----------|\n");

    for risk in &report.risks {
        md.push_str(&format!(
            "| {} | {} {} | {} | {} |\n",
            risk.category,
            risk.level.emoji(),
            risk.level.as_str(),
            risk.description,
            risk.mitigation
        ));
    }
    md.push('\n');

    // 4. 데이터 처리 정보
    md.push_str("## 4. 데이터 처리 정보\n\n");
    md.push_str("**처리 데이터 유형**:\n");
    for dtype in &report.data_types {
        md.push_str(&format!("- {}\n", dtype));
    }
    md.push_str(&format!("\n**보관 기간**: {}\n\n", report.data_retention));

    // 5. 필수 조치사항
    md.push_str("## 5. 필수 조치사항\n\n");
    if report.is_high_impact {
        md.push_str("### 고영향 AI 의무사항 (AI 기본법 2026)\n\n");
        md.push_str("- [ ] 위험관리체계 수립 및 문서화\n");
        md.push_str("- [ ] 편향성 테스트 및 공정성 검증\n");
        md.push_str("- [ ] 설명가능성 확보 (결정 근거 제시)\n");
        md.push_str("- [ ] 인간 감독 체계 구축\n");
        md.push_str("- [ ] 이용자 고지 및 동의 절차\n");
        md.push_str("- [ ] 정기 모니터링 및 감사 계획\n");
        md.push_str("- [ ] 이의제기 처리 절차 마련\n\n");
    } else {
        md.push_str("- [ ] 개인정보 처리 방침 준수\n");
        md.push_str("- [ ] AI 생성 콘텐츠 표시\n");
        md.push_str("- [ ] 정기 점검 계획 수립\n\n");
    }

    // 6. 서명
    md.push_str("## 6. 승인\n\n");
    md.push_str("| 구분 | 이름 | 서명 | 날짜 |\n");
    md.push_str("|------|------|------|------|\n");
    md.push_str(&format!(
        "| 작성자 | {} | | {} |\n",
        report.assessor, report.assessment_date
    ));
    md.push_str("| 검토자 | | | |\n");
    md.push_str("| 승인자 | | | |\n\n");

    // 푸터
    md.push_str("---\n");
    md.push_str("*이 보고서는 GIDO CLI `gido compliance report` 명령으로 생성되었습니다.*\n");

    md
}

/// TOML 보고서 생성
fn generate_toml_report(report: &RiskReport) -> String {
    let mut toml = String::new();

    toml.push_str("# AI 위험평가 보고서 (구조화 데이터)\n");
    toml.push_str("# Generated by: gido compliance report\n\n");

    // 메타데이터
    toml.push_str("[meta]\n");
    toml.push_str(&format!("version = \"{}\"\n", report.version));
    toml.push_str(&format!(
        "assessment_date = \"{}\"\n",
        report.assessment_date
    ));
    toml.push_str(&format!("assessor = \"{}\"\n", report.assessor));
    toml.push_str("status = \"draft\"\n\n");

    // 시스템 정보
    toml.push_str("[system]\n");
    toml.push_str(&format!("name = \"{}\"\n", report.system_name));
    toml.push_str(&format!(
        "description = \"{}\"\n",
        report.system_description
    ));
    toml.push_str(&format!("functions = {:?}\n\n", report.main_functions));

    // 고영향 AI 판단
    toml.push_str("[high_impact]\n");
    toml.push_str(&format!("is_high_impact = {}\n", report.is_high_impact));
    if let Some(ref domain) = report.high_impact_domain {
        toml.push_str(&format!("domain = \"{}\"\n", domain));
    }
    toml.push_str(&format!("reason = \"{}\"\n\n", report.high_impact_reason));

    // 위험 요소
    for (i, risk) in report.risks.iter().enumerate() {
        toml.push_str("[[risks]]\n");
        toml.push_str(&format!("id = \"RISK_{:03}\"\n", i + 1));
        toml.push_str(&format!("category = \"{}\"\n", risk.category));
        toml.push_str(&format!("description = \"{}\"\n", risk.description));
        toml.push_str(&format!("level = \"{}\"\n", risk.level.as_str()));
        toml.push_str(&format!("mitigation = \"{}\"\n\n", risk.mitigation));
    }

    // 데이터 처리
    toml.push_str("[data]\n");
    toml.push_str(&format!("types = {:?}\n", report.data_types));
    toml.push_str(&format!("retention = \"{}\"\n\n", report.data_retention));

    toml
}

/// HTML 보고서 생성 (PDF 변환용)
fn generate_html_report(report: &RiskReport) -> String {
    let mut html = String::new();

    // HTML 헤더 (한글 지원, 인쇄 최적화 스타일)
    html.push_str(r#"<!DOCTYPE html>
<html lang="ko">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>AI 위험평가 보고서</title>
    <style>
        @page { size: A4; margin: 20mm; }
        body {
            font-family: 'Malgun Gothic', '맑은 고딕', 'Apple SD Gothic Neo', sans-serif;
            line-height: 1.6; color: #333; max-width: 210mm; margin: 0 auto; padding: 20px;
        }
        h1 { color: #1a365d; border-bottom: 3px solid #2b6cb0; padding-bottom: 10px; font-size: 24px; }
        h2 { color: #2c5282; border-left: 4px solid #4299e1; padding-left: 10px; margin-top: 30px; font-size: 18px; }
        .meta-box { background: #f7fafc; border: 1px solid #e2e8f0; border-radius: 8px; padding: 15px; margin: 20px 0; }
        .meta-box p { margin: 5px 0; }
        .meta-label { font-weight: bold; color: #4a5568; }
        table { width: 100%; border-collapse: collapse; margin: 15px 0; font-size: 14px; }
        th, td { border: 1px solid #cbd5e0; padding: 10px; text-align: left; }
        th { background: #edf2f7; font-weight: bold; }
        .risk-critical { background: #fed7d7; color: #c53030; }
        .risk-high { background: #feebc8; color: #c05621; }
        .risk-medium { background: #fefcbf; color: #975a16; }
        .risk-low { background: #c6f6d5; color: #276749; }
        .badge { display: inline-block; padding: 2px 8px; border-radius: 4px; font-size: 12px; font-weight: bold; }
        .high-impact-yes { background: #c53030; color: white; padding: 5px 15px; border-radius: 4px; }
        .high-impact-no { background: #38a169; color: white; padding: 5px 15px; border-radius: 4px; }
        ul { margin: 10px 0; padding-left: 25px; }
        li { margin: 5px 0; }
        .checklist { list-style: none; padding-left: 5px; }
        .checklist li::before { content: "☐ "; }
        .footer { margin-top: 40px; padding-top: 20px; border-top: 1px solid #e2e8f0; font-size: 12px; color: #718096; text-align: center; }
        .signature-table td { height: 50px; vertical-align: middle; }
        @media print { body { padding: 0; } h1, h2 { page-break-after: avoid; } table { page-break-inside: avoid; } }
    </style>
</head>
<body>
"#);

    // 제목
    html.push_str(&format!(
        "<h1>📋 {} 위험평가 보고서</h1>\n",
        report.system_name
    ));

    // 메타 정보
    html.push_str(r#"<div class="meta-box">"#);
    html.push_str(&format!(
        r#"<p><span class="meta-label">평가일:</span> {}</p>"#,
        report.assessment_date
    ));
    html.push_str(&format!(
        r#"<p><span class="meta-label">평가자:</span> {}</p>"#,
        report.assessor
    ));
    html.push_str(&format!(
        r#"<p><span class="meta-label">버전:</span> {}</p>"#,
        report.version
    ));
    html.push_str(r#"<p><span class="meta-label">상태:</span> <span class="badge" style="background:#ecc94b;color:#744210;">Draft</span></p>"#);
    html.push_str("</div>\n");

    // 1. 대상 시스템 식별
    html.push_str("<h2>1. 대상 시스템 식별</h2>\n");
    html.push_str(&format!(
        "<p><strong>시스템명:</strong> {}</p>\n",
        report.system_name
    ));
    html.push_str(&format!(
        "<p><strong>설명:</strong> {}</p>\n",
        report.system_description
    ));
    html.push_str("<p><strong>주요 기능:</strong></p>\n<ul>\n");
    for func in &report.main_functions {
        html.push_str(&format!("<li>{}</li>\n", func));
    }
    html.push_str("</ul>\n");

    // 2. 고영향 AI 판단
    html.push_str("<h2>2. 고영향 AI 판단 (K-LAW_001)</h2>\n");
    if report.is_high_impact {
        html.push_str(r#"<p><strong>해당 여부:</strong> <span class="high-impact-yes">✅ YES - 고영향 AI</span></p>"#);
    } else {
        html.push_str(r#"<p><strong>해당 여부:</strong> <span class="high-impact-no">❌ NO - 일반 AI</span></p>"#);
    }
    html.push('\n');

    if let Some(ref domain) = report.high_impact_domain {
        let domain_desc = HIGH_IMPACT_DOMAINS
            .iter()
            .find(|(d, _)| *d == domain)
            .map(|(_, desc)| *desc)
            .unwrap_or(domain);
        html.push_str(&format!(
            "<p><strong>적용 영역:</strong> {}</p>\n",
            domain_desc
        ));
    }
    html.push_str(&format!(
        "<p><strong>판단 근거:</strong> {}</p>\n",
        report.high_impact_reason
    ));

    if report.is_high_impact {
        html.push_str("<p><strong>법적 근거:</strong> AI 기본법 2026 고영향 AI 10대 영역</p>\n");
    }

    // 3. 세부 위험 평가
    html.push_str("<h2>3. 세부 위험 평가 (Risk Matrix)</h2>\n");
    html.push_str("<table>\n<thead>\n<tr><th>위험 요소</th><th>위험 수준</th><th>설명</th><th>완화 조치</th></tr>\n</thead>\n<tbody>\n");

    for risk in &report.risks {
        let (class, emoji) = match risk.level {
            RiskLevel::Critical => ("risk-critical", "🔴"),
            RiskLevel::High => ("risk-high", "🟠"),
            RiskLevel::Medium => ("risk-medium", "🟡"),
            RiskLevel::Low => ("risk-low", "🟢"),
        };
        html.push_str(&format!(
            r#"<tr><td>{}</td><td class="{}">{} {}</td><td>{}</td><td>{}</td></tr>"#,
            risk.category,
            class,
            emoji,
            risk.level.as_str(),
            risk.description,
            risk.mitigation
        ));
        html.push('\n');
    }
    html.push_str("</tbody>\n</table>\n");

    // 4. 데이터 처리 정보
    html.push_str("<h2>4. 데이터 처리 정보</h2>\n");
    html.push_str("<p><strong>처리 데이터 유형:</strong></p>\n<ul>\n");
    for dtype in &report.data_types {
        html.push_str(&format!("<li>{}</li>\n", dtype));
    }
    html.push_str("</ul>\n");
    html.push_str(&format!(
        "<p><strong>보관 기간:</strong> {}</p>\n",
        report.data_retention
    ));

    // 5. 필수 조치사항
    html.push_str("<h2>5. 필수 조치사항</h2>\n");
    if report.is_high_impact {
        html.push_str("<h3>고영향 AI 의무사항 (AI 기본법 2026)</h3>\n");
        html.push_str(r#"<ul class="checklist">"#);
        html.push_str("<li>위험관리체계 수립 및 문서화</li>\n");
        html.push_str("<li>편향성 테스트 및 공정성 검증</li>\n");
        html.push_str("<li>설명가능성 확보 (결정 근거 제시)</li>\n");
        html.push_str("<li>인간 감독 체계 구축</li>\n");
        html.push_str("<li>이용자 고지 및 동의 절차</li>\n");
        html.push_str("<li>정기 모니터링 및 감사 계획</li>\n");
        html.push_str("<li>이의제기 처리 절차 마련</li>\n");
        html.push_str("</ul>\n");
    } else {
        html.push_str(r#"<ul class="checklist">"#);
        html.push_str("<li>개인정보 처리 방침 준수</li>\n");
        html.push_str("<li>AI 생성 콘텐츠 표시</li>\n");
        html.push_str("<li>정기 점검 계획 수립</li>\n");
        html.push_str("</ul>\n");
    }

    // 6. 서명
    html.push_str("<h2>6. 승인</h2>\n");
    html.push_str(r#"<table class="signature-table">"#);
    html.push_str(
        "<thead><tr><th>구분</th><th>이름</th><th>서명</th><th>날짜</th></tr></thead>\n<tbody>\n",
    );
    html.push_str(&format!(
        "<tr><td>작성자</td><td>{}</td><td></td><td>{}</td></tr>\n",
        report.assessor, report.assessment_date
    ));
    html.push_str("<tr><td>검토자</td><td></td><td></td><td></td></tr>\n");
    html.push_str("<tr><td>승인자</td><td></td><td></td><td></td></tr>\n");
    html.push_str("</tbody></table>\n");

    // 푸터
    html.push_str(r#"<div class="footer">"#);
    html.push_str("<p>이 보고서는 GIDO CLI <code>gido compliance report</code> 명령으로 생성되었습니다.</p>\n");
    html.push_str(&format!(
        "<p>한국 AI 기본법 2026 준수 | 생성일: {}</p>",
        report.assessment_date
    ));
    html.push_str("</div>\n");

    html.push_str("</body>\n</html>\n");

    html
}

/// PDF 생성 (외부 도구 활용)
fn generate_pdf(html_path: &Path, pdf_path: &Path) -> Result<(), String> {
    use std::process::Command;

    let html_str = html_path.to_string_lossy().to_string();
    let pdf_str = pdf_path.to_string_lossy().to_string();

    // 1. wkhtmltopdf 시도
    let wkhtmltopdf = Command::new("wkhtmltopdf")
        .args(["--enable-local-file-access", "--encoding", "utf-8"])
        .arg(&html_str)
        .arg(&pdf_str)
        .output();

    if let Ok(output) = wkhtmltopdf {
        if output.status.success() {
            return Ok(());
        }
    }

    // 2. weasyprint 시도
    let weasyprint = Command::new("weasyprint")
        .arg(&html_str)
        .arg(&pdf_str)
        .output();

    if let Ok(output) = weasyprint {
        if output.status.success() {
            return Ok(());
        }
    }

    // 3. Chrome/Chromium headless 시도
    let chrome_commands = ["google-chrome", "chromium", "chromium-browser", "chrome"];
    let html_abs = html_path.canonicalize().unwrap_or(html_path.to_path_buf());
    let file_url = format!("file://{}", html_abs.display());
    let print_arg = format!("--print-to-pdf={}", pdf_str);

    for chrome in chrome_commands {
        let chrome_result = Command::new(chrome)
            .args(["--headless", "--disable-gpu", "--no-sandbox"])
            .arg(&print_arg)
            .arg(&file_url)
            .output();

        if let Ok(output) = chrome_result {
            if output.status.success() {
                return Ok(());
            }
        }
    }

    // 4. Edge (Windows)
    #[cfg(target_os = "windows")]
    {
        let file_url_win = format!("file:///{}", html_abs.display());
        let edge = Command::new("msedge")
            .args(["--headless", "--disable-gpu"])
            .arg(&print_arg)
            .arg(&file_url_win)
            .output();

        if let Ok(output) = edge {
            if output.status.success() {
                return Ok(());
            }
        }
    }

    Err("PDF 변환 도구를 찾을 수 없습니다.".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_report_dir_name_removes_path_syntax() {
        for name in ["../outside", "nested/system", r"nested\system", "a..b"] {
            let dir = safe_report_dir_name(name);
            assert!(!dir.contains('/'));
            assert!(!dir.contains('\\'));
            assert!(!dir.contains(".."));
            assert!(!dir.is_empty());
        }
    }

    #[test]
    fn safe_report_dir_name_preserves_korean_text() {
        assert_eq!(safe_report_dir_name("위험 평가 시스템"), "위험-평가-시스템");
    }
}
