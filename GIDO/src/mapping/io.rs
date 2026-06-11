// src/mapping/io.rs
use super::types::MappingFile;
use std::path::{Path, PathBuf};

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

        if !path_exists_no_follow(&path) {
            return Ok(MappingFile {
                mappings: Default::default(),
            });
        }
        if !is_real_file(&path) {
            return Err(format!(
                "Mapping path is not a real file: {}",
                path.display()
            ));
        }

        let content = std::fs::read_to_string(&path)
            .map_err(|e| format!("Failed to read mapping file: {}", e))?;

        MappingFile::from_toml(&content)
    }

    pub fn save(&self, mapping_file: &MappingFile) -> std::result::Result<(), String> {
        let path = self.mapping_path();

        writable_mapping_file(&path)?;

        let content = toml::to_string_pretty(mapping_file)
            .map_err(|e| format!("Failed to serialize mapping file: {}", e))?;

        std::fs::write(&path, content)
            .map_err(|e| format!("Failed to write mapping file: {}", e))?;

        Ok(())
    }

    pub fn exists(&self) -> bool {
        is_real_file(&self.mapping_path())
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

fn ensure_real_dir(path: &Path) -> Result<(), String> {
    if path_exists_no_follow(path) {
        if is_real_dir(path) {
            return Ok(());
        }
        return Err(format!(
            "Mappings directory is not a real directory: {}",
            path.display()
        ));
    }

    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        ensure_real_dir(parent)?;
    }
    std::fs::create_dir(path).map_err(|e| format!("Failed to create mappings directory: {}", e))
}

fn writable_mapping_file(path: &Path) -> Result<(), String> {
    let parent = path
        .parent()
        .ok_or_else(|| format!("Invalid path: {}", path.display()))?;
    ensure_real_dir(parent)?;
    if path_exists_no_follow(path) && !is_real_file(path) {
        return Err(format!(
            "Mapping path is not a real file: {}",
            path.display()
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::types::MappingEntry;
    use super::*;
    use std::collections::HashMap;

    #[cfg(unix)]
    #[test]
    fn load_rejects_symlinked_mapping_file() {
        let dir = tempfile::TempDir::new().unwrap();
        let mappings_dir = dir.path().join("mappings");
        let outside = tempfile::NamedTempFile::new().unwrap();
        std::fs::create_dir_all(&mappings_dir).unwrap();
        std::fs::write(outside.path(), "[G-SFR-TEST-001]\nfiles = []\n").unwrap();
        std::os::unix::fs::symlink(outside.path(), mappings_dir.join("requirements.toml")).unwrap();

        let manager = MappingManager::with_root(dir.path().to_path_buf());

        assert!(manager.load().is_err());
    }

    #[cfg(unix)]
    #[test]
    fn save_rejects_symlinked_mapping_file() {
        let dir = tempfile::TempDir::new().unwrap();
        let mappings_dir = dir.path().join("mappings");
        let outside = tempfile::NamedTempFile::new().unwrap();
        std::fs::create_dir_all(&mappings_dir).unwrap();
        std::fs::write(outside.path(), "outside").unwrap();
        std::os::unix::fs::symlink(outside.path(), mappings_dir.join("requirements.toml")).unwrap();
        let manager = MappingManager::with_root(dir.path().to_path_buf());
        let mapping_file = MappingFile {
            mappings: HashMap::<String, MappingEntry>::new(),
        };

        assert!(manager.save(&mapping_file).is_err());
        assert_eq!(std::fs::read_to_string(outside.path()).unwrap(), "outside");
    }

    #[cfg(unix)]
    #[test]
    fn exists_is_false_for_symlinked_mapping_file() {
        let dir = tempfile::TempDir::new().unwrap();
        let mappings_dir = dir.path().join("mappings");
        let outside = tempfile::NamedTempFile::new().unwrap();
        std::fs::create_dir_all(&mappings_dir).unwrap();
        std::os::unix::fs::symlink(outside.path(), mappings_dir.join("requirements.toml")).unwrap();
        let manager = MappingManager::with_root(dir.path().to_path_buf());

        assert!(!manager.exists());
    }
}
