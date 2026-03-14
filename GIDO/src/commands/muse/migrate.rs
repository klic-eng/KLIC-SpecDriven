//! Migrate subcommand handler

pub async fn handle_migrate() -> Result<(), String> {
    let muse_dir = gido::gido_paths::muse_dir();
    if muse_dir.join("domains").exists() {
        println!("Already migrated (domains/ directory exists). Skipping.");
        return Ok(());
    }
    if !muse_dir.exists() {
        println!(
            "No MUSE data found at {}. Nothing to migrate.",
            muse_dir.display()
        );
        return Ok(());
    }
    println!("Migrating MUSE to domain-based structure...");
    gido::muse::memory_domain::migrate_to_domains(&muse_dir)?;
    println!(
        "Migration complete. Backup at {}.bak",
        muse_dir.display()
    );
    Ok(())
}
