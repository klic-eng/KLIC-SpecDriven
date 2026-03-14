//! Promote/Demote subcommand handlers

pub async fn handle_promote(spec: &str) -> Result<(), String> {
    let parts: Vec<&str> = spec.splitn(2, ':').collect();
    if parts.len() != 2 {
        return Err(format!(
            "Invalid format '{}'. Use domain:skill-name",
            spec
        ));
    }
    let (domain, skill_name) = (parts[0], parts[1]);
    println!("Promoting {}/{} to plugin path...", domain, skill_name);
    // TODO: implement in Task 10
    println!("(Not yet implemented)");
    Ok(())
}

pub async fn handle_demote(spec: &str) -> Result<(), String> {
    let parts: Vec<&str> = spec.splitn(2, ':').collect();
    if parts.len() != 2 {
        return Err(format!(
            "Invalid format '{}'. Use domain:skill-name",
            spec
        ));
    }
    let (domain, skill_name) = (parts[0], parts[1]);
    println!("Demoting {}/{} from plugin path...", domain, skill_name);
    // TODO: implement in Task 10
    println!("(Not yet implemented)");
    Ok(())
}
