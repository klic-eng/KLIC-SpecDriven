// src/mapping/io.rs
use super::types::MappingFile;
use std::path::PathBuf;

impl Default for MappingManager {
    fn default() -> Self {
        Self::new()
    }
}

pub struct MappingManager {
    test_root: Option<PathBuf>,
}

impl MappingManager {
    pub fn new() -> Self {
        Self { test_root: None }
    }

    /// 테스트용: 지정된 경로를 사용하는 매니저 생성
    pub fn with_root(root: PathBuf) -> Self {
        Self {
            test_root: Some(root),
        }
    }

    fn mapping_path(&self) -> PathBuf {
        if let Some(root) = &self.test_root {
            root.join("mappings/requirements.toml")
        } else {
            crate::gido_paths::mappings_dir().join("requirements.toml")
        }
    }

    pub fn load(&self) -> std::result::Result<MappingFile, String> {
        let path = self.mapping_path();

        if !path.exists() {
            return Ok(MappingFile {
                mappings: Default::default(),
            });
        }

        let content = std::fs::read_to_string(&path)
            .map_err(|e| format!("Failed to read mapping file: {}", e))?;

        MappingFile::from_toml(&content)
    }

    pub fn save(&self, mapping_file: &MappingFile) -> std::result::Result<(), String> {
        let path = self.mapping_path();

        let parent = path
            .parent()
            .ok_or_else(|| format!("Invalid path: {}", path.display()))?;
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create mappings directory: {}", e))?;

        let content = toml::to_string_pretty(mapping_file)
            .map_err(|e| format!("Failed to serialize mapping file: {}", e))?;

        std::fs::write(&path, content)
            .map_err(|e| format!("Failed to write mapping file: {}", e))?;

        Ok(())
    }

    pub fn exists(&self) -> bool {
        self.mapping_path().exists()
    }
}
