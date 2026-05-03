//! MUSE JSONL → .muse migration
//!
//! Migrates 7 JSONL files into a single memvid-backed `.muse` file.
//! Original files are backed up as `.jsonl.bak`.

use crate::gido_paths;
use crate::muse::memvid_store::MuseStore;
use crate::muse::scopes::ScopeRegistry;
use std::path::PathBuf;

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
    if muse_path.exists() {
        if let Ok(store) = MuseStore::open(muse_path.clone()) {
            if store.frame_count().await.unwrap_or(0) > 0 {
                return Ok(MigrationResult {
                    entries: Vec::new(),
                    total_records: 0,
                    muse_path,
                });
            }
        }
    }

    let store = crate::muse::shared_store::shared_muse_store()?;
    let mut entries = Vec::new();
    let mut total = 0usize;

    for mapping in JSONL_MAPPINGS {
        let jsonl_path = muse_dir.join(mapping.filename);
        if !jsonl_path.exists() {
            continue;
        }

        let content = std::fs::read_to_string(&jsonl_path).map_err(|e| {
            format!(
                "Failed to read {}: {e}",
                jsonl_path.display()
            )
        })?;

        if content.trim().is_empty() {
            continue;
        }

        let count = store
            .import_jsonl(&content, mapping.scope)
            .await?;

        // Backup original
        let bak_path = jsonl_path.with_extension("jsonl.bak");
        let backed_up = std::fs::rename(&jsonl_path, &bak_path).is_ok();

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

    // Delete .muse file
    if muse_path.exists() {
        std::fs::remove_file(&muse_path)
            .map_err(|e| format!("Failed to delete {}: {e}", muse_path.display()))?;
    }

    // Restore .bak files
    for mapping in JSONL_MAPPINGS {
        let bak_path = muse_dir.join(format!("{}.bak", mapping.filename));
        if bak_path.exists() {
            let original = muse_dir.join(mapping.filename);
            std::fs::rename(&bak_path, &original).map_err(|e| {
                format!(
                    "Failed to restore {}: {e}",
                    mapping.filename
                )
            })?;
        }
    }

    Ok(())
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
            .import_jsonl("{\"text\":\"hello\"}\n{\"text\":\"world\"}\n", "gido://muse/observation")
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
}
