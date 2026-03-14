//! Domain subcommand handler

use gido::muse::memory_domain::MemoryDomainManager;

pub async fn handle_domain(cmd: super::DomainCommand) -> Result<(), String> {
    let mgr = MemoryDomainManager::from_project();
    match cmd {
        super::DomainCommand::List => {
            let domains = mgr.list()?;
            if domains.is_empty() {
                println!(
                    "No memory domains found. Create one with: gido muse domain create <name>"
                );
                return Ok(());
            }
            println!("\n## Memory Domains ({})\n", domains.len());
            for d in &domains {
                println!(
                    "  {} — {} (threshold: {}+, {:.0}%+)",
                    d.name,
                    d.description,
                    d.thresholds.min_occurrences,
                    d.thresholds.min_confidence * 100.0
                );
            }
            Ok(())
        }
        super::DomainCommand::Create {
            name,
            description,
            min_occurrences,
            min_confidence,
        } => {
            let desc = if description.is_empty() {
                format!("{} pattern learning", name)
            } else {
                description
            };
            let domain = mgr.create(&name, &desc, min_occurrences, min_confidence)?;
            println!(
                "Created memory domain '{}' at {}",
                domain.name,
                domain.path.display()
            );
            Ok(())
        }
        super::DomainCommand::Status { name } => {
            let domain = mgr.load(&name)?;
            println!("\n## Domain: {}\n", domain.name);
            println!("  Description: {}", domain.description);
            println!("  Path: {}", domain.path.display());
            println!(
                "  Thresholds: {}+ occurrences, {:.0}%+ confidence",
                domain.thresholds.min_occurrences,
                domain.thresholds.min_confidence * 100.0
            );
            println!(
                "  Promotion: {} (target: {})",
                if domain.promotion.enabled {
                    "enabled"
                } else {
                    "disabled"
                },
                domain.promotion.target_key
            );
            Ok(())
        }
    }
}
