//! JSON 내보내기 모듈
//!
//! 스펙을 JSON 형식으로 내보내기

use colored::Colorize;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use super::helpers::{
    collect_spec_names, escape_json, export_spec_dir_path, extract_requirements, find_specs_dir,
    is_real_dir, is_real_file,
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
    if !is_real_dir(&spec_dir) {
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
        write_json_output(Path::new(out_path), &json)?;
        println!("  {} → {}", "✅".green(), out_path);
    } else {
        println!("\n{}", json);
    }

    Ok(())
}

/// JSON 데이터 생성
fn generate_json_data(spec_dir: &Path, name: &str) -> Result<String, String> {
    let spec_path = export_spec_dir_path(spec_dir, name)?;
    let has_real_spec_dir = is_real_dir(&spec_path);
    let reqs = if has_real_spec_dir {
        extract_requirements(spec_dir, name)?
    } else {
        Vec::new()
    };
    let has_design = has_real_spec_dir && is_real_file(&spec_path.join("design.md"));
    let has_tasks = has_real_spec_dir && is_real_file(&spec_path.join("tasks.md"));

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

fn ensure_output_parent(path: &Path) -> Result<(), String> {
    let Some(parent) = path.parent() else {
        return Ok(());
    };

    match parent.symlink_metadata() {
        Ok(metadata) if metadata.file_type().is_dir() => Ok(()),
        Ok(_) => Err(format!(
            "출력 디렉토리가 실제 디렉토리가 아닙니다: {}",
            parent.display()
        )),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("출력 디렉토리 확인 실패: {}", e)),
    }
}

fn write_json_output(path: &Path, content: &str) -> Result<(), String> {
    ensure_output_parent(path)?;

    match path.symlink_metadata() {
        Ok(metadata) if metadata.file_type().is_file() => {}
        Ok(_) => {
            return Err(format!(
                "출력 파일이 실제 파일이 아닙니다: {}",
                path.display()
            ));
        }
        Err(e) if e.kind() == ErrorKind::NotFound => {}
        Err(e) => return Err(format!("출력 파일 확인 실패: {}", e)),
    }

    fs::write(path, content).map_err(|e| format!("파일 쓰기 실패: {}", e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn generate_json_data_ignores_symlinked_spec_dir() {
        let dir = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        fs::write(outside.path().join("design.md"), "# Outside").unwrap();
        fs::write(outside.path().join("tasks.md"), "# Outside").unwrap();
        fs::write(
            outside.path().join("requirements.md"),
            "**REQ-001**: THE SYSTEM MUST not leak",
        )
        .unwrap();
        std::os::unix::fs::symlink(outside.path(), dir.path().join("demo")).unwrap();

        let json = generate_json_data(dir.path(), "demo").unwrap();

        assert!(json.contains(r#""hasDesign":false"#));
        assert!(json.contains(r#""hasTasks":false"#));
        assert!(!json.contains("REQ-001"));
    }

    #[cfg(unix)]
    #[test]
    fn write_json_output_rejects_symlinked_output_file() {
        let dir = tempfile::tempdir().unwrap();
        let outside = dir.path().join("outside.json");
        let output = dir.path().join("out.json");
        fs::write(&outside, "unchanged").unwrap();
        std::os::unix::fs::symlink(&outside, &output).unwrap();

        assert!(write_json_output(&output, "{}").is_err());
        assert_eq!(fs::read_to_string(outside).unwrap(), "unchanged");
    }
}
