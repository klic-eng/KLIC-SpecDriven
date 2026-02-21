//! 스킬 라우터 모듈
//! 동적 스킬 레지스트리 기반 - 스킬 추가/삭제/활성화 지원

pub mod handlers;
pub mod helpers;
pub mod install;
pub mod registry;
pub mod types;

pub use types::{SkillAction, SkillArgs};

use handlers::*;
use install::*;

/// 스킬 핸들러
pub fn handle_skill(args: SkillArgs) -> Result<(), String> {
    match args.action {
        SkillAction::Add {
            name,
            path,
            description,
            enable,
            agent,
        } => handle_add(&name, &path, description, enable, agent),
        SkillAction::Remove { name, force } => handle_remove(&name, force),
        SkillAction::Enable { name } => handle_enable(&name),
        SkillAction::Disable { name } => handle_disable(&name),
        SkillAction::Run { command, args } => handle_run(&command, args),
        SkillAction::List { enabled, json } => handle_list(enabled, json),
        SkillAction::Info { name } => handle_info(&name),
        SkillAction::Doctor => handle_doctor(),
        SkillAction::Init { force } => handle_init(force),
        SkillAction::Scan { register, enable } => handle_scan(register, enable),
        SkillAction::Install {
            name,
            global,
            local,
            link,
            copy,
            dir,
            agent,
        } => handle_install(&name, global, local, link, copy, dir, agent),
        SkillAction::Uninstall { name, force } => handle_uninstall(&name, force),
        SkillAction::Update { name, pull, force } => handle_update(&name, pull, force),
        SkillAction::Find {
            keyword,
            registry,
            local,
            verbose,
        } => handle_find(keyword, registry, local, verbose),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use registry::SkillRegistry;
    use types::SkillEntry;

    #[test]
    fn test_skill_registry_default() {
        let registry = SkillRegistry::default();
        assert!(registry.skills.is_empty());
    }

    #[test]
    fn test_skill_entry_default() {
        let entry = SkillEntry::default();
        assert!(!entry.enabled);
        assert_eq!(entry.skill_type, "workflow");
    }

    #[test]
    fn test_skill_registry_add_remove() {
        let mut registry = SkillRegistry::default();

        // Add
        let entry = SkillEntry {
            path: "/test/path".to_string(),
            enabled: true,
            installed: false,
            install_location: None,
            install_method: None,
            target_agent: None,
            description: "Test skill".to_string(),
            skill_type: "workflow".to_string(),
            commands: vec!["cmd1".to_string()],
            install_script: None,
        };

        // 메모리에서만 테스트 (save 호출 안함)
        registry.skills.insert("test".to_string(), entry);
        assert!(registry.get("test").is_some());

        // Remove
        registry.skills.remove("test");
        assert!(registry.get("test").is_none());
    }

    #[test]
    fn test_core_reserved() {
        let mut registry = SkillRegistry::default();
        let entry = SkillEntry::default();

        // core는 예약된 이름
        let result = registry.add("core", entry);
        assert!(result.is_err());
    }

    #[test]
    fn test_extract_command_from_line() {
        use helpers::extract_command_from_line;
        let line = "| `/gsd:progress` | 프로젝트 진행 상황 |";
        let cmd = extract_command_from_line(line);
        assert_eq!(cmd, Some("gsd:progress".to_string()));
    }
}
