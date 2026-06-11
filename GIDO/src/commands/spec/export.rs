//! 스펙 내보내기

use colored::Colorize;
use std::fs;

use super::helpers::{get_specs_base_dir, safe_spec_dir_path};

/// 스펙 내보내기
pub fn handle_export(name: Option<&str>, format: &str, output: Option<&str>) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       📤 스펙 내보내기".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let specs_dir = get_specs_base_dir();

    if let Some(spec_name) = name {
        // Export single spec
        let spec_dir = safe_spec_dir_path(&specs_dir, spec_name)?;
        if !spec_dir.exists() {
            return Err(format!("스펙이 존재하지 않습니다: {}", spec_name));
        }
        export_spec(&spec_dir, spec_name, format, output)?;
    } else {
        // Export all specs
        let mut count = 0;
        if let Ok(entries) = fs::read_dir(&specs_dir) {
            for entry in entries.flatten() {
                if entry.path().is_dir() {
                    if let Some(spec_name) = entry.file_name().to_str() {
                        export_spec(&entry.path(), spec_name, format, output)?;
                        count += 1;
                    }
                }
            }
        }
        println!("\n  {} {} 개 스펙 내보내기 완료", "✓".green(), count);
    }

    Ok(())
}

fn export_spec(
    spec_dir: &std::path::Path,
    name: &str,
    format: &str,
    output: Option<&str>,
) -> Result<(), String> {
    let req_path = spec_dir.join("requirements.md");
    if !req_path.exists() {
        return Ok(()); // Skip specs without requirements
    }

    let content = fs::read_to_string(&req_path).map_err(|e| e.to_string())?;

    let (output_content, ext) = match format {
        "json" => {
            // Simple JSON export - escape the content properly
            let escaped = content
                .replace('\\', "\\\\")
                .replace('"', "\\\"")
                .replace('\n', "\\n");
            (
                format!("{{\"name\": \"{}\", \"content\": \"{}\"}}", name, escaped),
                "json",
            )
        }
        "html" => {
            let escaped = content
                .replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;");
            (
                format!(
                    "<html><head><title>{}</title></head><body><pre>{}</pre></body></html>",
                    name, escaped
                ),
                "html",
            )
        }
        "csv" => (
            format!(
                "name,content\n\"{}\",\"{}\"",
                name,
                content.replace('"', "\"\"")
            ),
            "csv",
        ),
        _ => (content, "md"),
    };

    if let Some(out_path) = output {
        let out_file = if out_path.contains("{}") {
            out_path.replace("{}", name)
        } else {
            format!(
                "{}_{}.{}",
                out_path.trim_end_matches(std::path::MAIN_SEPARATOR),
                name,
                ext
            )
        };
        fs::write(&out_file, output_content).map_err(|e| format!("파일 쓰기 실패: {}", e))?;
        println!("  {} {} → {}", "✓".green(), name, out_file);
    } else {
        println!("\n  {} {}:", "📄".cyan(), name);
        println!("{}", output_content);
    }

    Ok(())
}
