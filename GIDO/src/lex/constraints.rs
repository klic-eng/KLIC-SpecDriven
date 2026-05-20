pub fn maybe_has_forbidden_import(source: &str, import_name: &str) -> bool {
    let import_name = import_name.trim();
    if import_name.is_empty() {
        return false;
    }

    let rust_prefix = import_name
        .rsplit_once("::")
        .map(|(prefix, _)| prefix)
        .unwrap_or(import_name);

    source.lines().any(|line| {
        let trimmed = line.trim();

        if let Some(rest) = trimmed.strip_prefix("use ") {
            let candidate = rest.trim_end_matches(';').trim();
            return candidate == import_name
                || candidate.starts_with(&format!("{}::", import_name));
        }

        if let Some(rest) = trimmed.strip_prefix("import ") {
            return rest
                .split(',')
                .map(|part| part.split_whitespace().next().unwrap_or(""))
                .any(|part| part == import_name || part == rust_prefix);
        }

        if let Some(rest) = trimmed.strip_prefix("from ") {
            let module = rest.split_whitespace().next().unwrap_or("");
            return module == import_name || module == rust_prefix;
        }

        false
    })
}
