//! Instinct Export/Import (Homunculus 영감)
//!
//! 팀 간 본능 공유를 위한 tar.gz 아카이빙

use crate::muse::instincts::{safe_instinct_file_name, Instinct, InstinctSource};
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;
use std::fs::File;
use std::io::Read;
use std::path::Path;
use tar::{Archive, Builder};

/// 본능 내보내기
pub struct InstinctExporter {
    base_dir: std::path::PathBuf,
}

impl InstinctExporter {
    /// 새 내보내기 생성
    pub fn new(base_dir: &Path) -> Self {
        Self {
            base_dir: base_dir.to_path_buf(),
        }
    }

    /// 본능들을 tar.gz로 내보내기
    pub async fn export(&self, output_path: &Path) -> Result<(), String> {
        use crate::muse::instincts::InstinctStore;

        let store = InstinctStore::new(&self.base_dir);
        let instincts = store.list_all()?;

        if instincts.is_empty() {
            return Ok(()); // 내보낼 본능 없음
        }

        let mut entries = Vec::with_capacity(instincts.len());
        for instinct in &instincts {
            entries.push((safe_instinct_file_name(&instinct.id)?, instinct.to_json()?));
        }

        // tar.gz 생성
        let tar_gz = create_archive_file_no_follow(output_path)?;

        let enc = GzEncoder::new(tar_gz, Compression::default());
        let mut builder = Builder::new(enc);

        // 각 본능을 tar에 추가
        for (file_name, json) in entries {
            let mut header = tar::Header::new_gnu();
            header
                .set_path(Path::new("instincts").join(file_name))
                .map_err(|e| format!("Failed to set header path: {}", e))?;
            header.set_size(json.len() as u64);
            header.set_mode(0o644);
            header.set_cksum();

            builder
                .append(&header, json.as_bytes())
                .map_err(|e| format!("Failed to append to tar: {}", e))?;
        }

        builder
            .into_inner()
            .map_err(|e| format!("Failed to finish tar: {}", e))?
            .finish()
            .map_err(|e| format!("Failed to finish gzip: {}", e))?;

        Ok(())
    }
}

/// 본능 가져오기
pub struct InstinctImporter {
    target_dir: std::path::PathBuf,
}

impl InstinctImporter {
    /// 새 가져오기 생성
    pub fn new(target_dir: &Path) -> Self {
        Self {
            target_dir: target_dir.to_path_buf(),
        }
    }

    /// tar.gz에서 본능 가져오기
    pub async fn import(&self, archive_path: &Path) -> Result<Vec<Instinct>, String> {
        let tar_gz = open_archive_file_no_follow(archive_path)?;

        let decoder = GzDecoder::new(tar_gz);
        let mut archive = Archive::new(decoder);

        let mut imported_instincts = Vec::new();

        for entry in archive
            .entries()
            .map_err(|e| format!("Failed to read archive entries: {}", e))?
        {
            let mut entry = entry.map_err(|e| format!("Failed to read entry: {}", e))?;

            // instincts/*.json 파일만 처리
            let path_result = entry.path();
            let path = match path_result {
                Ok(p) => p,
                Err(_) => continue,
            };

            if let Some(path_str) = path.to_str() {
                if path_str.contains("instincts/") && path_str.ends_with(".json") {
                    let mut json = String::new();
                    entry
                        .read_to_string(&mut json)
                        .map_err(|e| format!("Failed to read file: {}", e))?;

                    let mut instinct = Instinct::from_json(&json)?;

                    // 가져온 본능은 Inherited로 표시
                    instinct.source = InstinctSource::Inherited;
                    instinct.id = format!("imported-{}", instinct.id); // ID 충돌 방지

                    // 저장
                    let store = crate::muse::instincts::InstinctStore::new(&self.target_dir);
                    store.save(&instinct)?;

                    imported_instincts.push(instinct);
                }
            }
        }

        Ok(imported_instincts)
    }
}

fn path_exists_no_follow(path: &Path) -> bool {
    path.symlink_metadata().is_ok()
}

fn is_real_file(path: &Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| metadata.file_type().is_file())
        .unwrap_or(false)
}

fn is_real_dir(path: &Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| metadata.file_type().is_dir())
        .unwrap_or(false)
}

fn ensure_archive_parent(path: &Path) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        if !is_real_dir(parent) {
            return Err(format!(
                "Archive parent is not a real directory: {}",
                parent.display()
            ));
        }
    }
    Ok(())
}

fn create_archive_file_no_follow(path: &Path) -> Result<File, String> {
    ensure_archive_parent(path)?;
    if path_exists_no_follow(path) && !is_real_file(path) {
        return Err(format!(
            "Archive path is not a real file: {}",
            path.display()
        ));
    }
    File::create(path).map_err(|e| format!("Failed to create export file: {}", e))
}

fn open_archive_file_no_follow(path: &Path) -> Result<File, String> {
    if !is_real_file(path) {
        return Err(format!(
            "Archive path is not a real file: {}",
            path.display()
        ));
    }
    File::open(path).map_err(|e| format!("Failed to open archive: {}", e))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use tempfile::TempDir;

    fn instinct(id: &str) -> Instinct {
        Instinct {
            id: id.to_string(),
            category: "testing".to_string(),
            memory_domain: "skills".to_string(),
            trigger: String::new(),
            action: "Write tests first".to_string(),
            confidence: 0.8,
            occurrences: 1,
            evidence: String::new(),
            source: InstinctSource::AutoDiscovered,
            created_at: Utc::now(),
            last_used: None,
        }
    }

    fn write_archive(path: &Path, entry_path: &str, json: &str) {
        let tar_gz = std::fs::File::create(path).expect("archive file");
        let enc = GzEncoder::new(tar_gz, Compression::default());
        let mut builder = Builder::new(enc);
        let mut header = tar::Header::new_gnu();
        header.set_path(entry_path).expect("entry path");
        header.set_size(json.len() as u64);
        header.set_mode(0o644);
        header.set_cksum();
        builder
            .append(&header, json.as_bytes())
            .expect("append archive entry");
        builder
            .into_inner()
            .expect("finish tar")
            .finish()
            .expect("finish gzip");
    }

    #[tokio::test]
    async fn export_rejects_unsafe_legacy_instinct_ids() {
        let dir = TempDir::new().expect("temp dir");
        let base_dir = dir.path().join("instincts");
        std::fs::create_dir_all(&base_dir).expect("base dir");
        std::fs::write(
            dir.path().join("instincts.jsonl"),
            serde_json::to_string(&instinct("../outside")).expect("instinct json"),
        )
        .expect("legacy instincts");

        let output_path = dir.path().join("instincts.tar.gz");
        let err = InstinctExporter::new(&base_dir)
            .export(&output_path)
            .await
            .expect_err("unsafe instinct id should fail export");

        assert!(err.contains("Unsafe instinct id"));
        assert!(!output_path.exists());
    }

    #[tokio::test]
    async fn import_rejects_unsafe_instinct_ids_from_archive() {
        let dir = TempDir::new().expect("temp dir");
        let archive_path = dir.path().join("instincts.tar.gz");
        write_archive(
            &archive_path,
            "instincts/bad.json",
            &instinct("../outside").to_json().expect("instinct json"),
        );

        let target_dir = dir.path().join("target");
        let err = InstinctImporter::new(&target_dir)
            .import(&archive_path)
            .await
            .expect_err("unsafe imported instinct id should fail");

        assert!(err.contains("Unsafe instinct id"));
        assert!(!target_dir.join("outside.json").exists());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn export_rejects_symlinked_output_archive() {
        let dir = TempDir::new().expect("temp dir");
        let base_dir = dir.path().join("instincts");
        let store = crate::muse::instincts::InstinctStore::new(&base_dir);
        store.save(&instinct("safe")).expect("save instinct");
        let outside = tempfile::NamedTempFile::new().expect("outside archive");
        std::fs::write(outside.path(), "outside").unwrap();
        let output_path = dir.path().join("instincts.tar.gz");
        std::os::unix::fs::symlink(outside.path(), &output_path).unwrap();

        assert!(InstinctExporter::new(&base_dir)
            .export(&output_path)
            .await
            .is_err());
        assert_eq!(std::fs::read_to_string(outside.path()).unwrap(), "outside");
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn import_rejects_symlinked_archive() {
        let dir = TempDir::new().expect("temp dir");
        let outside = tempfile::NamedTempFile::new().expect("outside archive");
        write_archive(
            outside.path(),
            "instincts/good.json",
            &instinct("good").to_json().expect("instinct json"),
        );
        let archive_path = dir.path().join("instincts.tar.gz");
        std::os::unix::fs::symlink(outside.path(), &archive_path).unwrap();

        let target_dir = dir.path().join("target");
        assert!(InstinctImporter::new(&target_dir)
            .import(&archive_path)
            .await
            .is_err());
    }
}
