//! chobo export - chobo 스펙 내보내기

use colored::Colorize;
use std::fs;
use std::path::{Path, PathBuf};

use super::chobo_base_dir;

/// chobo 스펙 내보내기
pub fn handle_export(name: &str, format: &str, output: Option<&str>) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", format!("       📤 {} 내보내기", name).cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let spec_dir = chobo_base_dir().join(name);

    if !spec_dir.exists() {
        return Err(format!("프로젝트를 찾을 수 없습니다: {}", name));
    }

    let output_path = output
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(format!("{}-export.{}", name, format)));

    match format {
        "html" => export_html(&spec_dir, name, &output_path)?,
        "json" => export_json(&spec_dir, name, &output_path)?,
        "md" => export_markdown(&spec_dir, name, &output_path)?,
        _ => {
            return Err(format!(
                "지원하지 않는 형식: {} (html, json, md 지원)",
                format
            ))
        }
    }

    println!(
        "\n  {} 내보내기 완료: {}",
        "✅".green(),
        output_path.display()
    );

    Ok(())
}

fn export_html(spec_dir: &Path, name: &str, output: &Path) -> Result<(), String> {
    let mut html = format!(
        r#"<!DOCTYPE html>
<html lang="ko">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>{} - Chobo 스펙</title>
    <style>
        body {{ font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif; max-width: 900px; margin: 0 auto; padding: 2rem; }}
        h1 {{ color: #2563eb; border-bottom: 2px solid #2563eb; padding-bottom: 0.5rem; }}
        h2 {{ color: #1e40af; margin-top: 2rem; }}
        pre {{ background: #f3f4f6; padding: 1rem; border-radius: 0.5rem; overflow-x: auto; }}
        .phase {{ display: inline-block; padding: 0.25rem 0.75rem; border-radius: 1rem; font-size: 0.875rem; margin-right: 0.5rem; }}
        .done {{ background: #dcfce7; color: #166534; }}
        .draft {{ background: #fef9c3; color: #854d0e; }}
    </style>
</head>
<body>
    <h1>📋 {} 스펙</h1>
"#,
        name, name
    );

    let files = [
        ("requirements.md", "Plan (기획)"),
        ("design.md", "Design (설계)"),
        ("tasks.md", "Tasks (작업)"),
        ("acceptance.md", "Check (검증)"),
        ("report.md", "Report (완료)"),
    ];

    for (file, title) in &files {
        let file_path = spec_dir.join(file);
        if file_path.exists() {
            if let Ok(content) = fs::read_to_string(&file_path) {
                let status = if content.contains("status: done") {
                    "done"
                } else {
                    "draft"
                };
                html.push_str(&format!(
                    r#"
    <h2>{} <span class="phase {}">{}</span></h2>
    <pre>{}</pre>
"#,
                    title,
                    status,
                    status,
                    html_escape(&content)
                ));
            }
        }
    }

    html.push_str("</body></html>");

    fs::write(output, html).map_err(|e| format!("파일 쓰기 실패: {}", e))?;

    Ok(())
}

fn export_json(spec_dir: &Path, name: &str, output: &Path) -> Result<(), String> {
    let mut json = format!(r#"{{"name": "{}","#, name);

    let files = [
        "requirements.md",
        "design.md",
        "tasks.md",
        "acceptance.md",
        "report.md",
    ];

    for (i, file) in files.iter().enumerate() {
        let file_path = spec_dir.join(file);
        let content = if file_path.exists() {
            fs::read_to_string(&file_path).unwrap_or_default()
        } else {
            String::new()
        };
        let key = file.replace(".md", "");
        json.push_str(&format!(r#""{}": {}"#, key, serde_json_escape(&content)));
        if i < files.len() - 1 {
            json.push(',');
        }
    }

    json.push('}');

    fs::write(output, json).map_err(|e| format!("파일 쓰기 실패: {}", e))?;

    Ok(())
}

fn export_markdown(spec_dir: &Path, name: &str, output: &Path) -> Result<(), String> {
    let mut md = format!("# {} 스펙 통합 문서\n\n", name);

    let files = [
        ("requirements.md", "Plan (기획)"),
        ("design.md", "Design (설계)"),
        ("tasks.md", "Tasks (작업)"),
        ("acceptance.md", "Check (검증)"),
        ("report.md", "Report (완료)"),
    ];

    for (file, title) in &files {
        let file_path = spec_dir.join(file);
        if file_path.exists() {
            if let Ok(content) = fs::read_to_string(&file_path) {
                md.push_str(&format!("\n---\n\n## {}\n\n{}\n", title, content));
            }
        }
    }

    fs::write(output, md).map_err(|e| format!("파일 쓰기 실패: {}", e))?;

    Ok(())
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn serde_json_escape(s: &str) -> String {
    format!(
        "\"{}\"",
        s.replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\n', "\\n")
            .replace('\r', "\\r")
            .replace('\t', "\\t")
    )
}
