use std::path::{Component, Path, PathBuf};

pub fn safe_mapping_file_path(file_path: &str) -> Result<PathBuf, String> {
    let trimmed = file_path.trim();
    if trimmed.is_empty() || trimmed.contains('\\') {
        return Err(format!("Unsafe mapping file path: {}", file_path));
    }

    let relative = PathBuf::from(trimmed);
    let mut has_normal_component = false;
    let safe = relative.components().all(|component| match component {
        Component::Normal(_) => {
            has_normal_component = true;
            true
        }
        Component::CurDir => true,
        _ => false,
    });

    if safe && has_normal_component {
        Ok(relative)
    } else {
        Err(format!("Unsafe mapping file path: {}", file_path))
    }
}

pub fn normalize_mapping_file_path(file_path: &str) -> Result<String, String> {
    let relative = safe_mapping_file_path(file_path)?;
    let parts: Vec<String> = relative
        .components()
        .filter_map(|component| match component {
            Component::Normal(part) => Some(part.to_string_lossy().to_string()),
            _ => None,
        })
        .collect();

    Ok(parts.join("/"))
}

pub fn resolve_mapping_file_path(project_root: &Path, file_path: &str) -> Result<PathBuf, String> {
    Ok(project_root.join(safe_mapping_file_path(file_path)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_mapping_file_path_accepts_project_relative_paths() {
        assert_eq!(
            normalize_mapping_file_path(" ./src/main.rs ").expect("safe path"),
            "src/main.rs"
        );
        assert_eq!(
            normalize_mapping_file_path("src//main.rs").expect("safe path"),
            "src/main.rs"
        );
    }

    #[test]
    fn normalize_mapping_file_path_rejects_escape_paths() {
        for path in [
            "",
            ".",
            "../src/main.rs",
            "src/../main.rs",
            "/tmp/main.rs",
            r"src\main.rs",
        ] {
            assert!(normalize_mapping_file_path(path).is_err());
        }
    }

    #[test]
    fn resolve_mapping_file_path_stays_under_project_root() {
        let root = Path::new("/repo/project");

        assert_eq!(
            resolve_mapping_file_path(root, "src/main.rs").expect("safe path"),
            root.join("src").join("main.rs")
        );
        assert!(resolve_mapping_file_path(root, "../main.rs").is_err());
    }
}
