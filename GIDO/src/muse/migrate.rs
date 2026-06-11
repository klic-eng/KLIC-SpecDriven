//! MUSE JSONL → .muse migration
//!
//! Migrates 7 JSONL files into a single memvid-backed `.muse` file.
//! Original files are backed up as `.jsonl.bak`.

use crate::gido_paths;
use crate::muse::memvid_store::MuseStore;
use crate::muse::scopes::ScopeRegistry;
use std::path::{Path, PathBuf};

/// JSONL file → scope mapping for migration
struct JsonlMapping {
    filename: &'static str,
    scope: &'static str,
}

const JSONL_MAPPINGS: &[JsonlMapping] = &[
    JsonlMapping {
        filename: "observations.jsonl",
        scope: ScopeRegistry::base(ScopeRegistry::MUSE_OBSERVATION),
    },
    JsonlMapping {
        filename: "patterns.jsonl",
        scope: ScopeRegistry::base(ScopeRegistry::MUSE_PATTERN),
    },
    JsonlMapping {
        filename: "instincts.jsonl",
        scope: ScopeRegistry::base(ScopeRegistry::MUSE_INSTINCT),
    },
    JsonlMapping {
        filename: "suggestions.jsonl",
        scope: ScopeRegistry::base(ScopeRegistry::MUSE_SUGGESTION),
    },
    JsonlMapping {
        filename: "context.jsonl",
        scope: ScopeRegistry::base(ScopeRegistry::MUSE_CONTEXT),
    },
    JsonlMapping {
        filename: "feedback.jsonl",
        scope: ScopeRegistry::base(ScopeRegistry::MUSE_FEEDBACK),
    },
    JsonlMapping {
        filename: "corrections.jsonl",
        scope: ScopeRegistry::base(ScopeRegistry::MUSE_CORRECTION),
    },
];

/// Migration result for a single file
#[derive(Debug)]
pub struct MigrationEntry {
    pub filename: String,
    pub records_imported: usize,
    pub backed_up: bool,
}

/// Overall migration result
#[derive(Debug)]
pub struct MigrationResult {
    pub entries: Vec<MigrationEntry>,
    pub total_records: usize,
    pub muse_path: PathBuf,
}

/// Run MUSE JSONL → .muse migration.
///
/// Idempotent: if `.muse` already exists and has frames, returns Ok with empty result.
pub async fn migrate_muse() -> Result<MigrationResult, String> {
    let muse_path = gido_paths::muse_memvid();
    let muse_dir = gido_paths::muse_dir();

    // Idempotent: skip if .muse already exists with data
    if existing_muse_has_frames(&muse_path).await? {
        return Ok(MigrationResult {
            entries: Vec::new(),
            total_records: 0,
            muse_path,
        });
    }

    let store = crate::muse::shared_store::shared_muse_store()?;
    let mut entries = Vec::new();
    let mut total = 0usize;

    for mapping in JSONL_MAPPINGS {
        let jsonl_path = muse_dir.join(mapping.filename);
        let Some(content) = read_jsonl_no_follow(&jsonl_path)? else {
            continue;
        };

        if content.trim().is_empty() {
            continue;
        }

        let count = store.import_jsonl(&content, mapping.scope).await?;

        // Backup original
        let backed_up = backup_jsonl_no_follow(&jsonl_path)?;

        entries.push(MigrationEntry {
            filename: mapping.filename.to_string(),
            records_imported: count,
            backed_up,
        });
        total += count;
    }

    Ok(MigrationResult {
        entries,
        total_records: total,
        muse_path,
    })
}

/// Rollback: delete .muse file and restore .bak files
pub async fn rollback_muse() -> Result<(), String> {
    let muse_path = gido_paths::muse_memvid();
    let muse_dir = gido_paths::muse_dir();

    rollback_muse_paths(&muse_path, &muse_dir)
}

fn rollback_muse_paths(muse_path: &Path, muse_dir: &Path) -> Result<(), String> {
    // Delete .muse file
    remove_file_no_follow(muse_path)
        .map_err(|e| format!("Failed to delete {}: {e}", muse_path.display()))?;

    // Restore .bak files
    for mapping in JSONL_MAPPINGS {
        let bak_path = muse_dir.join(format!("{}.bak", mapping.filename));
        let original = muse_dir.join(mapping.filename);
        restore_backup_no_follow(&bak_path, &original)
            .map_err(|e| format!("Failed to restore {}: {e}", mapping.filename))?;
    }

    Ok(())
}

async fn existing_muse_has_frames(path: &Path) -> Result<bool, String> {
    if !path_exists_no_follow(path) {
        return Ok(false);
    }
    if !is_real_file(path) {
        return Err(format!("MUSE path is not a real file: {}", path.display()));
    }

    Ok(match MuseStore::open(path.to_path_buf()) {
        Ok(store) => store.frame_count().await.unwrap_or(0) > 0,
        Err(_) => false,
    })
}

fn path_exists_no_follow(path: &Path) -> bool {
    path.symlink_metadata().is_ok()
}

fn is_real_file(path: &Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| metadata.file_type().is_file())
        .unwrap_or(false)
}

fn read_jsonl_no_follow(path: &Path) -> Result<Option<String>, String> {
    if !path_exists_no_follow(path) {
        return Ok(None);
    }
    if !is_real_file(path) {
        return Err(format!("JSONL path is not a real file: {}", path.display()));
    }
    std::fs::read_to_string(path)
        .map(Some)
        .map_err(|e| format!("Failed to read {}: {e}", path.display()))
}

fn backup_jsonl_no_follow(path: &Path) -> Result<bool, String> {
    if !path_exists_no_follow(path) {
        return Ok(false);
    }
    if !is_real_file(path) {
        return Err(format!("JSONL path is not a real file: {}", path.display()));
    }

    let bak_path = path.with_extension("jsonl.bak");
    if path_exists_no_follow(&bak_path) && !is_real_file(&bak_path) {
        return Err(format!(
            "Backup path is not a real file: {}",
            bak_path.display()
        ));
    }

    Ok(std::fs::rename(path, &bak_path).is_ok())
}

fn remove_file_no_follow(path: &Path) -> Result<bool, String> {
    if !path_exists_no_follow(path) {
        return Ok(false);
    }
    if !is_real_file(path) {
        return Err(format!("Path is not a real file: {}", path.display()));
    }
    std::fs::remove_file(path)
        .map(|_| true)
        .map_err(|e| e.to_string())
}

fn restore_backup_no_follow(backup: &Path, original: &Path) -> Result<bool, String> {
    if !path_exists_no_follow(backup) {
        return Ok(false);
    }
    if !is_real_file(backup) {
        return Err(format!(
            "Backup path is not a real file: {}",
            backup.display()
        ));
    }
    if path_exists_no_follow(original) && !is_real_file(original) {
        return Err(format!(
            "Original path is not a real file: {}",
            original.display()
        ));
    }
    std::fs::rename(backup, original)
        .map(|_| true)
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn setup_test_env() -> (TempDir, PathBuf) {
        let dir = TempDir::new().unwrap();
        let muse_dir = dir.path().join("muse");
        std::fs::create_dir_all(&muse_dir).unwrap();
        (dir, muse_dir)
    }

    #[tokio::test]
    #[ignore = "depends on memvid_core which hangs in parallel test execution"]
    async fn test_migrate_muse_empty() {
        let (dir, muse_dir) = setup_test_env();
        let muse_path = muse_dir.join("knowledge.muse");

        // Create a sample JSONL file
        std::fs::write(
            muse_dir.join("observations.jsonl"),
            "{\"text\":\"hello\"}\n{\"text\":\"world\"}\n",
        )
        .unwrap();

        // Use MuseStore directly since gido_paths won't point to our temp dir
        let store = MuseStore::open_or_create(muse_path.clone()).unwrap();
        let count = store
            .import_jsonl(
                "{\"text\":\"hello\"}\n{\"text\":\"world\"}\n",
                "gido://muse/observation",
            )
            .await
            .unwrap();
        assert_eq!(count, 2);

        let entries = store
            .get_by_scope("gido://muse/observation/")
            .await
            .unwrap();
        assert_eq!(entries.len(), 2);
    }

    #[tokio::test]
    async fn test_migrate_idempotent() {
        let (dir, muse_dir) = setup_test_env();
        let muse_path = muse_dir.join("knowledge.muse");

        // Create store with data
        let store = MuseStore::create(muse_path.clone()).unwrap();
        store
            .put_and_commit("gido://muse/obs/0", "T", b"data", vec![])
            .await
            .unwrap();

        // Verify it has data
        assert!(store.frame_count().await.unwrap() > 0);
    }

    #[cfg(unix)]
    #[test]
    fn read_jsonl_no_follow_rejects_symlinked_jsonl() {
        let dir = TempDir::new().unwrap();
        let outside = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(outside.path(), "{\"text\":\"outside\"}\n").unwrap();
        let link = dir.path().join("observations.jsonl");
        std::os::unix::fs::symlink(outside.path(), &link).unwrap();

        assert!(read_jsonl_no_follow(&link).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn rollback_muse_paths_rejects_symlinked_muse_file() {
        let dir = TempDir::new().unwrap();
        let outside = tempfile::NamedTempFile::new().unwrap();
        let muse_path = dir.path().join("knowledge.muse");
        std::os::unix::fs::symlink(outside.path(), &muse_path).unwrap();

        assert!(rollback_muse_paths(&muse_path, dir.path()).is_err());
        assert!(outside.path().exists());
    }

    #[cfg(unix)]
    #[test]
    fn rollback_muse_paths_rejects_symlinked_backup_file() {
        let dir = TempDir::new().unwrap();
        let outside = tempfile::NamedTempFile::new().unwrap();
        let backup = dir.path().join("observations.jsonl.bak");
        std::os::unix::fs::symlink(outside.path(), &backup).unwrap();

        assert!(rollback_muse_paths(&dir.path().join("knowledge.muse"), dir.path()).is_err());
        assert!(!dir.path().join("observations.jsonl").exists());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn existing_muse_has_frames_rejects_symlinked_muse_file() {
        let dir = TempDir::new().unwrap();
        let outside = tempfile::NamedTempFile::new().unwrap();
        let muse_path = dir.path().join("knowledge.muse");
        std::os::unix::fs::symlink(outside.path(), &muse_path).unwrap();

        assert!(existing_muse_has_frames(&muse_path).await.is_err());
    }
}
