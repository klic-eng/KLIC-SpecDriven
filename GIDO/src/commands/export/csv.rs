//! CSV 내보내기 모듈
//!
//! 요구사항을 CSV 형식으로 내보내기

use colored::Colorize;
use std::fs;

use super::helpers::{collect_spec_names, extract_requirements, find_specs_dir, truncate};

pub fn handle_csv(name: Option<&str>, output: Option<&str>, delimiter: &str) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       📊 CSV 내보내기".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let spec_dir = find_specs_dir();
    if !spec_dir.exists() {
        return Err(
            "스펙 디렉토리가 존재하지 않습니다. (.gido/specs 또는 .gido/specs)".to_string(),
        );
    }

    let specs = if let Some(n) = name {
        vec![n.to_string()]
    } else {
        collect_spec_names(&spec_dir)?
    };

    if specs.is_empty() {
        println!("\n  {} 내보낼 스펙이 없습니다.", "ℹ️".blue());
        return Ok(());
    }

    println!("\n  {} 스펙: {} 개", "📜".cyan(), specs.len());
    println!("  {} 구분자: '{}'", "📊".cyan(), delimiter);

    let mut all_reqs = Vec::new();
    for spec_name in &specs {
        let reqs = extract_requirements(&spec_dir, spec_name)?;
        all_reqs.extend(reqs);
    }

    let mut csv = String::new();
    csv.push_str(&format!(
        "ID{}Type{}Description{}Priority{}Spec\n",
        delimiter, delimiter, delimiter, delimiter
    ));

    for req in &all_reqs {
        let desc = req.description.replace(delimiter, " ").replace('\n', " ");
        csv.push_str(&format!(
            "{}{}{}{}{}{}{}{}{}",
            req.id,
            delimiter,
            req.req_type,
            delimiter,
            truncate(&desc, 100),
            delimiter,
            req.priority,
            delimiter,
            req.spec_name
        ));
        csv.push('\n');
    }

    if let Some(out_path) = output {
        fs::write(out_path, &csv).map_err(|e| format!("파일 쓰기 실패: {}", e))?;
        println!("  {} → {}", "✅".green(), out_path);
    } else {
        let default_path = format!("{}/requirements.csv", spec_dir.display());
        fs::write(&default_path, &csv).map_err(|e| format!("파일 쓰기 실패: {}", e))?;
        println!("  {} → {}", "✅".green(), default_path);
    }

    println!(
        "\n  {} 총 {} 개 요구사항 내보냄",
        "📊".cyan(),
        all_reqs.len()
    );

    Ok(())
}
