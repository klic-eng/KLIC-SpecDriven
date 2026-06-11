//! 스킬 레지스트리 관리

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io::ErrorKind;
use std::io::Write;
use std::path::{Path, PathBuf};

use super::helpers::{find_install_script, scan_skill_commands};
use super::types::SkillEntry;

fn default_true() -> bool {
    true
}

/// 스킬 레지스트리 (skills.toml)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillRegistry {
    /// 코어 활성화 여부 (항상 true)
    #[serde(default = "default_true")]
    pub core_enabled: bool,
    /// 등록된 스킬들
    #[serde(default)]
    pub skills: HashMap<String, SkillEntry>,
}

impl Default for SkillRegistry {
    fn default() -> Self {
        Self {
            core_enabled: true,
            skills: HashMap::new(),
        }
    }
}

impl SkillRegistry {
    /// 레지스트리 파일 경로
    pub fn registry_path() -> PathBuf {
        crate::gido_paths::skills_toml()
    }

    /// 레지스트리 로드
    pub fn load() -> Self {
        let path = Self::registry_path();
        Self::load_from_path(&path).unwrap_or_default()
    }

    /// 레지스트리 저장
    pub fn save(&self) -> Result<(), String> {
        let path = Self::registry_path();
        self.save_to_path(&path)
    }

    fn load_from_path(path: &Path) -> Result<Self, String> {
        match existing_registry_file(path)? {
            Some(path) => {
                let content =
                    fs::read_to_string(&path).map_err(|e| format!("파일 읽기 실패: {}", e))?;
                toml::from_str(&content).map_err(|e| format!("TOML 파싱 실패: {}", e))
            }
            None => Ok(SkillRegistry::default()),
        }
    }

    fn save_to_path(&self, path: &Path) -> Result<(), String> {
        let path = writable_registry_file(path)?;
        let content =
            toml::to_string_pretty(self).map_err(|e| format!("TOML 직렬화 실패: {}", e))?;

        let mut file = fs::File::create(&path).map_err(|e| format!("파일 생성 실패: {}", e))?;
        file.write_all(content.as_bytes())
            .map_err(|e| format!("파일 쓰기 실패: {}", e))?;

        Ok(())
    }

    /// 스킬 추가 (Create)
    pub fn add(&mut self, name: &str, entry: SkillEntry) -> Result<(), String> {
        if name == "core" {
            return Err("'core'는 예약된 이름입니다.".to_string());
        }
        if self.skills.contains_key(name) {
            return Err(format!("이미 존재하는 스킬: {}", name));
        }
        self.skills.insert(name.to_string(), entry);
        self.save()
    }

    /// 스킬 조회 (Read)
    pub fn get(&self, name: &str) -> Option<&SkillEntry> {
        self.skills.get(name)
    }

    /// 스킬 업데이트 (Update)
    pub fn update(&mut self, name: &str, entry: SkillEntry) -> Result<(), String> {
        if !self.skills.contains_key(name) {
            return Err(format!("존재하지 않는 스킬: {}", name));
        }
        self.skills.insert(name.to_string(), entry);
        self.save()
    }

    /// 스킬 삭제 (Delete)
    pub fn remove(&mut self, name: &str) -> Result<SkillEntry, String> {
        if name == "core" {
            return Err("'core'는 삭제할 수 없습니다.".to_string());
        }
        self.skills
            .remove(name)
            .ok_or_else(|| format!("존재하지 않는 스킬: {}", name))
            .and_then(|entry| {
                self.save()?;
                Ok(entry)
            })
    }

    /// 스킬 활성화
    pub fn enable(&mut self, name: &str) -> Result<(), String> {
        let entry = self
            .skills
            .get_mut(name)
            .ok_or_else(|| format!("존재하지 않는 스킬: {}", name))?;
        entry.enabled = true;
        self.save()
    }

    /// 스킬 비활성화
    pub fn disable(&mut self, name: &str) -> Result<(), String> {
        let entry = self
            .skills
            .get_mut(name)
            .ok_or_else(|| format!("존재하지 않는 스킬: {}", name))?;
        entry.enabled = false;
        self.save()
    }

    /// 활성화된 스킬 목록
    pub fn enabled_skills(&self) -> Vec<(&String, &SkillEntry)> {
        self.skills.iter().filter(|(_, e)| e.enabled).collect()
    }

    /// 기본 스킬로 초기화
    pub fn init_default(&mut self) {
        self.core_enabled = true;

        // 서브모듈 디렉토리 스캔하여 기본 스킬 등록
        let workflow_dir = crate::gido_paths::submodules_dir().join("workflow");
        let submodule_entries: Vec<(&str, &str, &str)> = vec![
            ("get-shit-done", "gsd", "Get-Shit-Done 워크플로우"),
            ("moai-adk", "moai", "MoAI 멀티에이전트"),
            ("superpowers", "sp", "Superpowers 스킬"),
            ("everything-claude-code", "ecc", "Everything Claude Code"),
        ];

        for (dir_name, name, desc) in submodule_entries {
            let path = workflow_dir.join(dir_name);
            if is_real_dir(&path) {
                let path_str = path.to_string_lossy().to_string();
                // 설치 스크립트 탐색
                let install_script = find_install_script(&path_str);

                self.skills.insert(
                    name.to_string(),
                    SkillEntry {
                        path: path_str.clone(),
                        enabled: false,
                        installed: false,
                        install_location: None,
                        install_method: None,
                        target_agent: None,
                        description: desc.to_string(),
                        skill_type: "workflow".to_string(),
                        commands: scan_skill_commands(&path_str),
                        install_script,
                    },
                );
            }
        }
    }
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

fn ensure_real_parent(path: &Path) -> Result<(), String> {
    let Some(parent) = path.parent() else {
        return Ok(());
    };

    match parent.symlink_metadata() {
        Ok(_) if is_real_dir(parent) => Ok(()),
        Ok(_) => Err(format!(
            "디렉토리 경로가 실제 디렉토리가 아닙니다: {}",
            parent.display()
        )),
        Err(e) if e.kind() == ErrorKind::NotFound => {
            fs::create_dir_all(parent).map_err(|e| format!("디렉토리 생성 실패: {}", e))?;
            if is_real_dir(parent) {
                Ok(())
            } else {
                Err(format!(
                    "디렉토리 경로가 실제 디렉토리가 아닙니다: {}",
                    parent.display()
                ))
            }
        }
        Err(e) => Err(format!("디렉토리 경로 확인 실패: {}", e)),
    }
}

fn existing_registry_file(path: &Path) -> Result<Option<PathBuf>, String> {
    match path.symlink_metadata() {
        Ok(_) if is_real_file(path) => Ok(Some(path.to_path_buf())),
        Ok(_) => Err(format!(
            "레지스트리 파일 경로가 실제 파일이 아닙니다: {}",
            path.display()
        )),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("레지스트리 파일 확인 실패: {}", e)),
    }
}

fn writable_registry_file(path: &Path) -> Result<PathBuf, String> {
    ensure_real_parent(path)?;

    match path.symlink_metadata() {
        Ok(_) if is_real_file(path) => Ok(path.to_path_buf()),
        Ok(_) => Err(format!(
            "레지스트리 파일 경로가 실제 파일이 아닙니다: {}",
            path.display()
        )),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(path.to_path_buf()),
        Err(e) => Err(format!("레지스트리 파일 확인 실패: {}", e)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_from_path_returns_default_when_registry_is_missing() {
        let dir = tempfile::tempdir().unwrap();
        let registry = SkillRegistry::load_from_path(&dir.path().join("skills.toml")).unwrap();

        assert!(registry.skills.is_empty());
        assert!(registry.core_enabled);
    }

    #[cfg(unix)]
    #[test]
    fn load_from_path_rejects_symlinked_registry_file() {
        let dir = tempfile::tempdir().unwrap();
        let outside = dir.path().join("outside.toml");
        let registry_path = dir.path().join("skills.toml");
        fs::write(
            &outside,
            r#"
core_enabled = true

[skills.leak]
path = "/outside"
enabled = true
installed = false
description = "leaked"
skill_type = "workflow"
commands = []
"#,
        )
        .unwrap();
        std::os::unix::fs::symlink(&outside, &registry_path).unwrap();

        let result = SkillRegistry::load_from_path(&registry_path);

        assert!(result.is_err());
    }

    #[cfg(unix)]
    #[test]
    fn save_to_path_rejects_symlinked_registry_file() {
        let dir = tempfile::tempdir().unwrap();
        let outside = dir.path().join("outside.toml");
        let registry_path = dir.path().join("skills.toml");
        fs::write(&outside, "unchanged").unwrap();
        std::os::unix::fs::symlink(&outside, &registry_path).unwrap();

        let result = SkillRegistry::default().save_to_path(&registry_path);

        assert!(result.is_err());
        assert_eq!(fs::read_to_string(outside).unwrap(), "unchanged");
    }

    #[cfg(unix)]
    #[test]
    fn save_to_path_rejects_symlinked_parent_dir() {
        let dir = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        let linked_parent = dir.path().join(".gido");
        std::os::unix::fs::symlink(outside.path(), &linked_parent).unwrap();

        let result = SkillRegistry::default().save_to_path(&linked_parent.join("skills.toml"));

        assert!(result.is_err());
        assert!(!outside.path().join("skills.toml").exists());
    }
}
