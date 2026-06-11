use std::path::{Component, Path, PathBuf};

pub(crate) fn artifact_path_looks_like_file(path: &str) -> bool {
    let path_ref = Path::new(path);
    path.contains('/') || path.contains('\\') || path_ref.extension().is_some()
}

pub(crate) fn safe_artifact_file_path(path: &str) -> Result<Option<PathBuf>, String> {
    if !artifact_path_looks_like_file(path) {
        return Ok(None);
    }

    let trimmed = path.trim();
    if trimmed.is_empty()
        || trimmed != path
        || path.contains('\\')
        || path.chars().any(char::is_control)
    {
        return Err(unsafe_artifact_path_message(path));
    }

    let path_ref = Path::new(path);
    if path_ref.is_absolute() {
        return Err(unsafe_artifact_path_message(path));
    }

    for component in path_ref.components() {
        match component {
            Component::Normal(_) => {}
            Component::CurDir
            | Component::ParentDir
            | Component::RootDir
            | Component::Prefix(_) => return Err(unsafe_artifact_path_message(path)),
        }
    }

    Ok(Some(path_ref.to_path_buf()))
}

pub(crate) fn artifact_path_matches_file(artifact_path: &str, target: &Path) -> bool {
    match safe_artifact_file_path(artifact_path) {
        Ok(Some(relative_path)) => target.ends_with(relative_path),
        Ok(None) | Err(_) => false,
    }
}

fn unsafe_artifact_path_message(path: &str) -> String {
    format!(
        "unsafe lex artifact path `{}`: expected a relative file path inside the project",
        path
    )
}
