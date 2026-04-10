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

/// Handle memvid migration (JSONL → .muse, mem.md → .sponte)
pub async fn handle_memvid_migrate(
    rollback: bool,
    sponte_track: Option<&str>,
) -> Result<(), String> {
    if rollback {
        println!("Rolling back MUSE memvid migration...");
        gido::muse::migrate::rollback_muse().await?;
        println!("MUSE rollback complete. Restored .jsonl files.");

        if let Some(track) = sponte_track {
            println!("Rolling back Sponte {} track...", track);
            gido::sponte::migrate::rollback_sponte(track)?;
            println!("Sponte rollback complete. Restored mem.md.");
        }
        return Ok(());
    }

    // MUSE migration
    println!("Migrating MUSE JSONL → .muse...");
    let result = gido::muse::migrate::migrate_muse().await?;
    if result.entries.is_empty() && result.total_records == 0 {
        println!("No JSONL files to migrate (or .muse already exists).");
    } else {
        println!(
            "Migrated {} records across {} files → {}",
            result.total_records,
            result.entries.len(),
            result.muse_path.display()
        );
        for entry in &result.entries {
            println!(
                "  {} ({} records, backed up: {})",
                entry.filename, entry.records_imported, entry.backed_up
            );
        }
    }

    // Sponte migration (optional)
    if let Some(track) = sponte_track {
        println!("Migrating Sponte {} track: mem.md → .sponte...", track);
        let count = gido::sponte::migrate::migrate_sponte(track)?;
        if count > 0 {
            println!("Migrated {} beliefs from mem.md.", count);
        } else {
            println!("No mem.md to migrate (or .sponte already exists).");
        }
    }

    println!("Memvid migration complete.");
    Ok(())
}
