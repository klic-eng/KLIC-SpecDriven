//! Promote/Demote subcommand handlers

pub async fn handle_promote(spec: &str) -> Result<(), String> {
    let parts: Vec<&str> = spec.splitn(2, ':').collect();
    if parts.len() != 2 {
        return Err(format!(
            "Invalid format '{}'. Use domain:skill-name",
            spec
        ));
    }
    let muse_dir = gido::gido_paths::muse_dir();
    gido::muse::memory_domain::promote_skill(&muse_dir, parts[0], parts[1])
}

pub async fn handle_demote(spec: &str) -> Result<(), String> {
    let parts: Vec<&str> = spec.splitn(2, ':').collect();
    if parts.len() != 2 {
        return Err(format!(
            "Invalid format '{}'. Use domain:skill-name",
            spec
        ));
    }
    gido::muse::memory_domain::demote_skill(parts[0], parts[1])
}
