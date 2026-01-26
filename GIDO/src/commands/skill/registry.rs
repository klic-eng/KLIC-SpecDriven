//! 스킬 레지스트리 관리

use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use serde::{Deserialize, Serialize};

use super::types::SkillEntry;
use super::helpers::{find_install_script, scan_skill_commands};

fn default_true() -> bool {
    true
}

/// 스킬 레지스트리 (skills.toml)
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SkillRegistry {
    /// 코어 활성화 여부 (항상 true)
    #[serde(default = "default_true")]
    pub core_enabled: bool,
    /// 등록된 스킬들
    #[serde(default)]
    pub skills: HashMap<String, SkillEntry>,
}

impl SkillRegistry {
    /// 레지스트리 파일 경로
    pub fn registry_path() -> PathBuf {
        // .gido/skills.toml 우선, 없으면 .gido-dev/skills.toml
        let paths = vec![
            PathBuf::from(".gido/skills.toml"),
            PathBuf::from(".gido-dev/skills.toml"),
        ];

        for path in &paths {
            if path.exists() {
                return path.clone();
            }
        }

        // 기본 경로
        if Path::new(".gido").exists() {
            PathBuf::from(".gido/skills.toml")
        } else {
            PathBuf::from(".gido-dev/skills.toml")
        }
    }

    /// 레지스트리 로드
    pub fn load() -> Self {
        let path = Self::registry_path();
        if path.exists() {
            if let Ok(content) = fs::read_to_string(&path) {
                if let Ok(registry) = toml::from_str(&content) {
                    return registry;
                }
            }
        }
        // 파일이 없으면 빈 레지스트리
        SkillRegistry::default()
    }

    /// 레지스트리 저장
    pub fn save(&self) -> Result<(), String> {
        let path = Self::registry_path();

        // 부모 디렉토리 생성
        if let Some(parent) = path.parent() {
            if !parent.exists() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("디렉토리 생성 실패: {}", e))?;
            }
        }

        let content = toml::to_string_pretty(self)
            .map_err(|e| format!("TOML 직렬화 실패: {}", e))?;

        let mut file = fs::File::create(&path)
            .map_err(|e| format!("파일 생성 실패: {}", e))?;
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
        let entry = self.skills
            .get_mut(name)
            .ok_or_else(|| format!("존재하지 않는 스킬: {}", name))?;
        entry.enabled = true;
        self.save()
    }

    /// 스킬 비활성화
    pub fn disable(&mut self, name: &str) -> Result<(), String> {
        let entry = self.skills
            .get_mut(name)
            .ok_or_else(|| format!("존재하지 않는 스킬: {}", name))?;
        entry.enabled = false;
        self.save()
    }

    /// 활성화된 스킬 목록
    pub fn enabled_skills(&self) -> Vec<(&String, &SkillEntry)> {
        self.skills
            .iter()
            .filter(|(_, e)| e.enabled)
            .collect()
    }

    /// 기본 스킬로 초기화
    pub fn init_default(&mut self) {
        self.core_enabled = true;

        // 서브모듈 디렉토리 스캔하여 기본 스킬 등록
        let submodule_paths = [
            (".gido/sub-modules/workflow/get-shit-done", "gsd", "Get-Shit-Done 워크플로우"),
            (".gido/sub-modules/workflow/moai-adk", "moai", "MoAI 멀티에이전트"),
            (".gido/sub-modules/workflow/superpowers", "sp", "Superpowers 스킬"),
            (".gido/sub-modules/workflow/everything-claude-code", "ecc", "Everything Claude Code"),
        ];

        for (path, name, desc) in submodule_paths {
            if Path::new(path).exists() {
                // 설치 스크립트 탐색
                let install_script = find_install_script(path);

                self.skills.insert(name.to_string(), SkillEntry {
                    path: path.to_string(),
                    enabled: false,
                    installed: false,
                    install_location: None,
                    description: desc.to_string(),
                    skill_type: "workflow".to_string(),
                    commands: scan_skill_commands(path),
                    install_script,
                });
            }
        }
    }
}
