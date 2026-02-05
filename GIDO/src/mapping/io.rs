// src/mapping/io.rs
use super::types::MappingFile;
use std::path::PathBuf;

pub struct MappingManager {
    project_root: PathBuf,
}

impl MappingManager {
    pub fn new(project_root: PathBuf) -> Self {
        Self { project_root }
    }

    fn mapping_path(&self) -> PathBuf {
        self.project_root.join(".gido/mappings/requirements.toml")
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

        std::fs::create_dir_all(path.parent().unwrap())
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
