//! CSV 내보내기 모듈
//!
//! 요구사항을 CSV 형식으로 내보내기

use colored::Colorize;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use super::helpers::{
    collect_spec_names, extract_requirements, find_specs_dir, is_real_dir, truncate,
};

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
        write_csv_output(Path::new(out_path), &csv)?;
        println!("  {} → {}", "✅".green(), out_path);
    } else {
        let default_path = spec_dir.join("requirements.csv");
        write_csv_output(&default_path, &csv)?;
        println!("  {} → {}", "✅".green(), default_path.display());
    }

    println!(
        "\n  {} 총 {} 개 요구사항 내보냄",
        "📊".cyan(),
        all_reqs.len()
    );

    Ok(())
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

fn write_csv_output(path: &Path, content: &str) -> Result<(), String> {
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
    fn write_csv_output_rejects_symlinked_output_file() {
        let dir = tempfile::tempdir().unwrap();
        let outside = dir.path().join("outside.csv");
        let output = dir.path().join("requirements.csv");
        fs::write(&outside, "unchanged").unwrap();
        std::os::unix::fs::symlink(&outside, &output).unwrap();

        assert!(write_csv_output(&output, "changed").is_err());
        assert_eq!(fs::read_to_string(outside).unwrap(), "unchanged");
    }
}
