//! JSON 내보내기 모듈
//!
//! 스펙을 JSON 형식으로 내보내기

use colored::Colorize;
use std::fs;
use std::path::Path;

use super::helpers::{
    collect_spec_names, escape_json, export_spec_dir_path, extract_requirements, find_specs_dir,
};

pub fn handle_json(name: Option<&str>, output: Option<&str>, pretty: bool) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       📊 JSON 내보내기".cyan().bold());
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

    let mut all_data = Vec::new();

    for spec_name in &specs {
        let data = generate_json_data(&spec_dir, spec_name)?;
        all_data.push(data);
    }

    let json = if specs.len() == 1 {
        if pretty {
            format_json_pretty(&all_data[0])
        } else {
            format_json(&all_data[0])
        }
    } else {
        let combined = format!("{{\"specs\": [{}]}}", all_data.join(", "));
        if pretty {
            combined
                .replace("{", "{\n  ")
                .replace("}", "\n}")
                .replace(",", ",\n  ")
        } else {
            combined
        }
    };

    if let Some(out_path) = output {
        fs::write(out_path, &json).map_err(|e| format!("파일 쓰기 실패: {}", e))?;
        println!("  {} → {}", "✅".green(), out_path);
    } else {
        println!("\n{}", json);
    }

    Ok(())
}

/// JSON 데이터 생성
fn generate_json_data(spec_dir: &Path, name: &str) -> Result<String, String> {
    let spec_path = export_spec_dir_path(spec_dir, name)?;
    let reqs = extract_requirements(spec_dir, name)?;
    let has_design = spec_path.join("design.md").exists();
    let has_tasks = spec_path.join("tasks.md").exists();

    let reqs_json: Vec<String> = reqs
        .iter()
        .map(|r| {
            format!(
                "{{\"id\":\"{}\",\"type\":\"{}\",\"description\":\"{}\",\"priority\":\"{}\"}}",
                r.id,
                r.req_type,
                escape_json(&r.description),
                r.priority
            )
        })
        .collect();

    Ok(format!(
        "{{\"name\":\"{}\",\"hasDesign\":{},\"hasTasks\":{},\"requirements\":[{}]}}",
        name,
        has_design,
        has_tasks,
        reqs_json.join(",")
    ))
}

fn format_json_pretty(json: &str) -> String {
    json.replace("{", "{\n  ")
        .replace("}", "\n}")
        .replace(",", ",\n  ")
        .replace("[", "[\n    ")
        .replace("]", "\n  ]")
}

fn format_json(json: &str) -> String {
    json.to_string()
}
