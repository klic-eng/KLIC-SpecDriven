//! Instinct Export/Import (Homunculus 영감)
//!
//! 팀 간 본능 공유를 위한 tar.gz 아카이빙

use crate::muse::instincts::{Instinct, InstinctSource};
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;
use std::path::Path;
use std::io::Read;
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

        // tar.gz 생성
        let tar_gz = std::fs::File::create(output_path)
            .map_err(|e| format!("Failed to create export file: {}", e))?;

        let enc = GzEncoder::new(tar_gz, Compression::default());
        let mut builder = Builder::new(enc);

        // 각 본능을 tar에 추가
        for instinct in &instincts {
            let json = instinct.to_json()?;
            let mut header = tar::Header::new_gnu();
            header.set_path(format!("instincts/{}.json", instinct.id))
                .map_err(|e| format!("Failed to set header path: {}", e))?;
            header.set_size(json.len() as u64);
            header.set_mode(0o644);
            header.set_cksum();

            builder.append(&header, json.as_bytes())
                .map_err(|e| format!("Failed to append to tar: {}", e))?;
        }

        builder.into_inner()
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
        let tar_gz = std::fs::File::open(archive_path)
            .map_err(|e| format!("Failed to open archive: {}", e))?;

        let decoder = GzDecoder::new(tar_gz);
        let mut archive = Archive::new(decoder);

        let mut imported_instincts = Vec::new();

        for entry in archive.entries()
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
                    entry.read_to_string(&mut json)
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
