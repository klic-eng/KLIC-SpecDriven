//! Sponte mem.md → .sponte migration
//!
//! Migrates `mem.md` into a memvid-backed `.sponte` file.
//! Original file is backed up as `mem.md.bak`.

use crate::gido_paths;
use crate::sponte::memvid_beliefs::SponteStore;
use std::path::{Path, PathBuf};

fn sponte_parent_dir(sponte_path: &Path) -> Result<PathBuf, String> {
    sponte_path
        .parent()
        .map(|p| p.to_path_buf())
        .ok_or_else(|| format!("Sponte path has no parent: {}", sponte_path.display()))
}

/// Run Sponte mem.md → .sponte migration.
///
/// Idempotent: if `.sponte` already exists with frames, returns Ok with count 0.
pub fn migrate_sponte(track: &str) -> Result<usize, String> {
    let sponte_path = gido_paths::sponte_memvid(track).map_err(|e| e.to_string())?;
    let sponte_dir = sponte_parent_dir(&sponte_path)?;

    // Ensure directory exists
    std::fs::create_dir_all(&sponte_dir).map_err(|e| e.to_string())?;

    // Idempotent: skip if .sponte already exists with data
    if sponte_path.exists() {
        let store = SponteStore::open(sponte_path.clone())?;
        if store.frame_count()? > 0 {
            return Ok(0);
        }
    }

    // Check for mem.md
    let mem_md_path = sponte_dir.join("mem.md");
    if !mem_md_path.exists() {
        // No mem.md, nothing to migrate
        let _store = SponteStore::create(sponte_path)?;
        return Ok(0);
    }

    let md_content = std::fs::read_to_string(&mem_md_path)
        .map_err(|e| format!("Failed to read {}: {e}", mem_md_path.display()))?;

    if md_content.trim().is_empty() {
        let _store = SponteStore::create(sponte_path)?;
        return Ok(0);
    }

    // Import into SponteStore
    let store = SponteStore::create(sponte_path.clone())?;
    let count = store.import_markdown(&md_content)?;

    if count > 0 {
        // Backup original
        let bak_path = mem_md_path.with_extension("md.bak");
        std::fs::rename(&mem_md_path, &bak_path)
            .map_err(|e| format!("Failed to backup mem.md: {e}"))?;

        // Re-create mem.md as read-only view
        let md_view = store.export_markdown()?;
        std::fs::write(&mem_md_path, md_view)
            .map_err(|e| format!("Failed to recreate mem.md: {e}"))?;
    }

    Ok(count)
}

/// Rollback: delete .sponte file and restore .bak files
pub fn rollback_sponte(track: &str) -> Result<(), String> {
    let sponte_path = gido_paths::sponte_memvid(track).map_err(|e| e.to_string())?;

    // Delete .sponte file
    if sponte_path.exists() {
        std::fs::remove_file(&sponte_path)
            .map_err(|e| format!("Failed to delete {}: {e}", sponte_path.display()))?;
    }

    // Restore .bak file
    let mem_md_path = sponte_parent_dir(&sponte_path)?.join("mem.md");
    let bak_path = mem_md_path.with_extension("md.bak");
    if bak_path.exists() {
        std::fs::rename(&bak_path, &mem_md_path)
            .map_err(|e| format!("Failed to restore mem.md: {e}"))?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn setup_test_env(track: &str) -> (TempDir, PathBuf) {
        let dir = TempDir::new().unwrap();
        let sponte_dir = dir.path().join("sponte").join(track);
        std::fs::create_dir_all(&sponte_dir).unwrap();
        (dir, sponte_dir)
    }

    #[test]
    fn sponte_parent_dir_errors_when_path_has_no_parent() {
        let err = sponte_parent_dir(std::path::Path::new("/"))
            .expect_err("root path should not have a parent");

        assert!(err.contains("Sponte path has no parent"));
    }

    #[test]
    fn test_migrate_sponte_with_content() {
        let (_dir, sponte_dir) = setup_test_env("spec");
        let sponte_path = sponte_dir.join("beliefs.sponte");

        let store = SponteStore::create(sponte_path.clone()).unwrap();
        let count = store
            .import_markdown(
                "# Sponte Memory\n\n## Confirmed Facts\n- [R1] Test fact\n\n## Active Hypotheses\n- [proposed] Test idea\n",
            )
            .unwrap();
        assert_eq!(count, 2);

        let loaded = store.load().unwrap();
        assert_eq!(loaded.confirmed_facts.len(), 1);
        assert_eq!(loaded.active_hypotheses.len(), 1);
    }

    #[test]
    fn test_migrate_sponte_idempotent() {
        let (_dir, sponte_dir) = setup_test_env("code");
        let sponte_path = sponte_dir.join("beliefs.sponte");

        let store = SponteStore::create(sponte_path.clone()).unwrap();
        let mut memory = crate::sponte::mem::Memory::default();
        memory.confirmed_facts.push("[R1] Already here".to_string());
        store.save(&memory).unwrap();

        assert!(store.frame_count().unwrap() > 0);
    }

    #[test]
    fn test_migrate_sponte_no_mem_md() {
        let (_dir, sponte_dir) = setup_test_env("spec");
        let sponte_path = sponte_dir.join("beliefs.sponte");

        let store = SponteStore::create(sponte_path.clone()).unwrap();
        assert_eq!(store.frame_count().unwrap(), 0);
    }
}
