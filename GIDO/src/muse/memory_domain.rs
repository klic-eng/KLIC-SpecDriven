//! Memory Domain management
//!
//! CRUD operations for MUSE memory domains (skills, specs, tests, ...)

use crate::muse::types::{DomainConfigFile, DomainInfo, MemoryDomain, PromotionConfig, Thresholds};
use std::path::{Path, PathBuf};

pub struct MemoryDomainManager {
    base_dir: PathBuf,
}

impl MemoryDomainManager {
    pub fn new(base_dir: PathBuf) -> Self {
        Self { base_dir }
    }

    pub fn from_project() -> Self {
        Self {
            base_dir: crate::gido_paths::muse_dir(),
        }
    }

    pub fn create(
        &self,
        name: &str,
        description: &str,
        min_occurrences: usize,
        min_confidence: f64,
    ) -> Result<MemoryDomain, String> {
        let domain_dir = memory_domain_path(&self.base_dir, name)?;
        ensure_real_dir(&domain_dir)?;
        ensure_real_dir(&domain_dir.join("skills"))?;
        ensure_real_dir(&domain_dir.join("rules"))?;

        let config = DomainConfigFile {
            version: 1,
            domain: DomainInfo {
                name: name.to_string(),
                description: description.to_string(),
            },
            thresholds: Thresholds {
                min_occurrences,
                min_confidence,
            },
            promotion: PromotionConfig {
                enabled: true,
                target_key: format!("muse-{}", name),
                sync_on_promote: true,
            },
        };

        let toml_str = toml::to_string_pretty(&config).map_err(|e| e.to_string())?;
        write_file_no_follow(&domain_dir.join("config.toml"), toml_str)?;

        // Create empty data files (only if they don't exist, for idempotency)
        for file in &[
            "instincts.jsonl",
            "patterns.jsonl",
            "suggestions.jsonl",
            "proposals.jsonl",
        ] {
            let path = domain_dir.join(file);
            if !path_exists_no_follow(&path) {
                write_file_no_follow(&path, "")?;
            } else if !is_real_file(&path) {
                return Err(format!("Data path is not a real file: {}", path.display()));
            }
        }

        // Create/update memory.md
        let memory_content = format!(
            "# MUSE {} Domain Memory\n\n**Created**: {}\n**Description**: {}\n",
            name,
            chrono::Utc::now().format("%Y-%m-%d"),
            description
        );
        write_file_no_follow(&domain_dir.join("memory.md"), memory_content)?;

        Ok(MemoryDomain {
            name: name.to_string(),
            description: description.to_string(),
            path: domain_dir,
            thresholds: config.thresholds,
            promotion: config.promotion,
        })
    }

    pub fn load(&self, name: &str) -> Result<MemoryDomain, String> {
        let domain_dir = memory_domain_path(&self.base_dir, name)?;
        let config_path = domain_dir.join("config.toml");
        if !is_real_file(&config_path) {
            return Err(format!(
                "Config path is not a real file: {}",
                config_path.display()
            ));
        }
        let content = std::fs::read_to_string(&config_path)
            .map_err(|e| format!("Cannot read {}: {}", config_path.display(), e))?;
        let config: DomainConfigFile =
            toml::from_str(&content).map_err(|e| format!("Invalid config.toml: {}", e))?;

        Ok(MemoryDomain {
            name: config.domain.name,
            description: config.domain.description,
            path: domain_dir,
            thresholds: config.thresholds,
            promotion: config.promotion,
        })
    }

    pub fn list(&self) -> Result<Vec<MemoryDomain>, String> {
        let domains_dir = self.base_dir.join("domains");
        if !path_exists_no_follow(&domains_dir) {
            return Ok(Vec::new());
        }
        if !is_real_dir(&domains_dir) {
            return Ok(Vec::new());
        }
        let mut domains = Vec::new();
        for entry in std::fs::read_dir(&domains_dir).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            if entry.file_type().is_ok_and(|t| t.is_dir()) {
                let name = entry.file_name().to_string_lossy().to_string();
                if let Ok(domain) = self.load(&name) {
                    domains.push(domain);
                }
            }
        }
        domains.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(domains)
    }
}

pub(crate) fn validate_memory_path_segment(value: &str, label: &str) -> Result<(), String> {
    if value.is_empty()
        || value == "."
        || value == ".."
        || value.contains('/')
        || value.contains('\\')
        || value.contains("..")
        || value.chars().any(char::is_control)
    {
        return Err(format!("Invalid {}: {}", label, value));
    }

    Ok(())
}

fn memory_domain_path(base_dir: &Path, name: &str) -> Result<PathBuf, String> {
    validate_memory_path_segment(name, "memory domain")?;
    Ok(base_dir.join("domains").join(name))
}

fn path_file_name_string(path: &Path) -> Option<String> {
    path.file_name()
        .map(|name| name.to_string_lossy().to_string())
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
        return Err(format!("Path is not a real directory: {}", path.display()));
    }

    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        ensure_real_dir(parent)?;
    }
    std::fs::create_dir(path).map_err(|e| e.to_string())
}

fn write_file_no_follow(path: &Path, content: impl AsRef<[u8]>) -> Result<(), String> {
    if path_exists_no_follow(path) && !is_real_file(path) {
        return Err(format!("Path is not a real file: {}", path.display()));
    }
    if let Some(parent) = path.parent() {
        ensure_real_dir(parent)?;
    }
    std::fs::write(path, content).map_err(|e| e.to_string())
}

// === Migration functions ===

/// Migrate flat MUSE directory to domain-based structure.
///
/// Creates a backup, then reorganizes files into `domains/skills/` and `shared/`.
pub fn migrate_to_domains(muse_dir: &Path) -> Result<(), String> {
    if !is_real_dir(muse_dir) {
        return Err(format!(
            "MUSE path is not a real directory: {}",
            muse_dir.display()
        ));
    }

    // 1. Backup
    let backup = muse_dir.parent().unwrap_or(muse_dir).join(format!(
        "{}.bak",
        muse_dir.file_name().unwrap_or_default().to_string_lossy()
    ));
    if !path_exists_no_follow(&backup) {
        copy_dir_recursive(muse_dir, &backup)?;
    } else if !is_real_dir(&backup) {
        return Err(format!(
            "Backup path is not a real directory: {}",
            backup.display()
        ));
    }

    // 2. Create domains/skills/ structure
    let skills_dir = muse_dir.join("domains").join("skills");
    ensure_real_dir(&skills_dir.join("skills"))?;
    ensure_real_dir(&skills_dir.join("rules"))?;

    // 3. Create config.toml for skills domain
    let config = DomainConfigFile {
        version: 1,
        domain: DomainInfo {
            name: "skills".into(),
            description: "Code pattern learning".into(),
        },
        thresholds: Thresholds {
            min_occurrences: 300,
            min_confidence: 0.92,
        },
        promotion: PromotionConfig {
            enabled: true,
            target_key: "muse-skills".into(),
            sync_on_promote: true,
        },
    };
    write_file_no_follow(
        &skills_dir.join("config.toml"),
        toml::to_string_pretty(&config).map_err(|e| e.to_string())?,
    )?;

    // 4. Move data files to skills domain
    move_if_exists(muse_dir, "instincts.jsonl", &skills_dir)?;
    move_if_exists(muse_dir, "memory.md", &skills_dir)?;
    move_if_exists(muse_dir, "patterns.jsonl", &skills_dir)?;
    move_if_exists(muse_dir, "suggestions.jsonl", &skills_dir)?;
    move_if_exists(muse_dir, "proposals.jsonl", &skills_dir)?;

    // 5. Move shared files
    let shared_dir = muse_dir.join("shared");
    ensure_real_dir(&shared_dir)?;
    move_if_exists(muse_dir, "context.jsonl", &shared_dir)?;
    move_if_exists(muse_dir, "observations.jsonl", &shared_dir)?;
    move_if_exists(muse_dir, "errordb.jsonl", &shared_dir)?;

    // 6. Move rules
    let old_rules = muse_dir.join("rules");
    if path_exists_no_follow(&old_rules) {
        if !is_real_dir(&old_rules) {
            return Err(format!(
                "Rules path is not a real directory: {}",
                old_rules.display()
            ));
        }
        copy_dir_recursive(&old_rules, &skills_dir.join("rules"))?;
    }

    // 7. Convert flat skill files to folder structure
    let old_skills = muse_dir.join("skills");
    if path_exists_no_follow(&old_skills) {
        if !is_real_dir(&old_skills) {
            return Err(format!(
                "Skills path is not a real directory: {}",
                old_skills.display()
            ));
        }
        for entry in std::fs::read_dir(&old_skills).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            let filename = entry.file_name().to_string_lossy().to_string();
            let file_type = entry.file_type().map_err(|e| e.to_string())?;
            if filename.starts_with("muse:skill:") && filename.ends_with(".md") {
                if !file_type.is_file() {
                    return Err(format!(
                        "Skill path is not a real file: {}",
                        entry.path().display()
                    ));
                }
                let skill_name = filename
                    .trim_start_matches("muse:skill:")
                    .trim_end_matches(".md");
                if validate_memory_path_segment(skill_name, "skill").is_err() {
                    continue;
                }
                let target_dir = skills_dir.join("skills").join(skill_name);
                ensure_real_dir(&target_dir)?;
                let content = std::fs::read_to_string(entry.path()).map_err(|e| e.to_string())?;
                // Update name field in frontmatter
                let updated = content.replace(
                    &format!("name: {}", skill_name),
                    &format!("name: muse-skills:{}", skill_name),
                );
                write_file_no_follow(&target_dir.join("SKILL.md"), updated)?;
            }
        }
    }

    // 8. Clean up old directories after conversion
    remove_real_dir_all(&old_skills)?;
    remove_real_dir_all(&old_rules)?;

    // 9. Move documents/ to shared/
    let old_docs = muse_dir.join("documents");
    if path_exists_no_follow(&old_docs) {
        if !is_real_dir(&old_docs) {
            return Err(format!(
                "Documents path is not a real directory: {}",
                old_docs.display()
            ));
        }
        let shared_docs = shared_dir.join("documents");
        copy_dir_recursive(&old_docs, &shared_docs)?;
        remove_real_dir_all(&old_docs)?;
    }

    // 10. Move generated/rules/ into domain rules
    let gen_rules = muse_dir.join("generated").join("rules");
    if path_exists_no_follow(&gen_rules) {
        if !is_real_dir(&gen_rules) {
            return Err(format!(
                "Generated rules path is not a real directory: {}",
                gen_rules.display()
            ));
        }
        let domain_rules = skills_dir.join("rules");
        copy_dir_recursive(&gen_rules, &domain_rules)?;
        remove_real_dir_all(&muse_dir.join("generated"))?;
    }

    // 11. Create archive for analysis reports and move stale .md files
    let archive_dir = muse_dir.join("archive");
    ensure_real_dir(&archive_dir)?;

    // Move analysis report *.md files to archive/ (except SOUL.md, HEARTBEAT.md)
    for entry in std::fs::read_dir(muse_dir).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        let file_type = entry.file_type().map_err(|e| e.to_string())?;
        if file_type.is_file() && path.extension().is_some_and(|e| e == "md") {
            let Some(filename) = path_file_name_string(&path) else {
                continue;
            };
            if filename != "SOUL.md" && filename != "HEARTBEAT.md" {
                let dest = archive_dir.join(&filename);
                move_file_no_follow(&path, &dest)?;
            }
        }
    }

    Ok(())
}

/// Move a file from `from_dir/filename` to `to_dir/filename` if it exists.
/// Copies then deletes source to complete the migration.
fn move_if_exists(from_dir: &Path, filename: &str, to_dir: &Path) -> Result<(), String> {
    let src = from_dir.join(filename);
    if path_exists_no_follow(&src) {
        if !is_real_file(&src) {
            return Err(format!("Source path is not a real file: {}", src.display()));
        }
        let dest = to_dir.join(filename);
        copy_file_no_follow(&src, &dest).map_err(|e| format!("Copy {} failed: {}", filename, e))?;
        std::fs::remove_file(&src).map_err(|e| format!("Remove {} failed: {}", filename, e))?;
    }
    Ok(())
}

/// Recursively copy a directory tree.
fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<(), String> {
    if !is_real_dir(src) {
        return Err(format!(
            "Source path is not a real directory: {}",
            src.display()
        ));
    }
    ensure_real_dir(dst)?;
    for entry in std::fs::read_dir(src).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let ty = entry.file_type().map_err(|e| e.to_string())?;
        let dest = dst.join(entry.file_name());
        if ty.is_dir() {
            copy_dir_recursive(&entry.path(), &dest)?;
        } else if ty.is_file() {
            copy_file_no_follow(&entry.path(), &dest)?;
        } else {
            return Err(format!(
                "Source path is not a real file or directory: {}",
                entry.path().display()
            ));
        }
    }
    Ok(())
}

fn copy_file_no_follow(src: &Path, dst: &Path) -> Result<(), String> {
    if !is_real_file(src) {
        return Err(format!("Source path is not a real file: {}", src.display()));
    }
    if path_exists_no_follow(dst) && !is_real_file(dst) {
        return Err(format!(
            "Destination path is not a real file: {}",
            dst.display()
        ));
    }
    if let Some(parent) = dst.parent() {
        ensure_real_dir(parent)?;
    }
    std::fs::copy(src, dst)
        .map(|_| ())
        .map_err(|e| e.to_string())
}

fn move_file_no_follow(src: &Path, dst: &Path) -> Result<(), String> {
    if !is_real_file(src) {
        return Err(format!("Source path is not a real file: {}", src.display()));
    }
    if path_exists_no_follow(dst) && !is_real_file(dst) {
        return Err(format!(
            "Destination path is not a real file: {}",
            dst.display()
        ));
    }
    if let Some(parent) = dst.parent() {
        ensure_real_dir(parent)?;
    }
    match std::fs::rename(src, dst) {
        Ok(()) => Ok(()),
        Err(_) => {
            copy_file_no_follow(src, dst)?;
            std::fs::remove_file(src).map_err(|e| e.to_string())
        }
    }
}

fn remove_real_dir_all(path: &Path) -> Result<(), String> {
    if !path_exists_no_follow(path) {
        return Ok(());
    }
    if !is_real_dir(path) {
        return Err(format!("Path is not a real directory: {}", path.display()));
    }
    std::fs::remove_dir_all(path).map_err(|e| e.to_string())
}

/// Promote a skill from a domain to plugin paths (local mirror + cache).
pub fn promote_skill(muse_dir: &Path, domain: &str, skill_name: &str) -> Result<(), String> {
    let target_key = format!("muse-{}", domain);
    let local_base = crate::gido_paths::muse_promotion_target_local(&target_key);
    let cache_base = crate::gido_paths::muse_promotion_target_cache(&target_key);

    promote_skill_to_paths(
        muse_dir,
        domain,
        skill_name,
        &local_base,
        cache_base.as_deref(),
    )?;

    println!("Promoted {}:{} to plugin paths", domain, skill_name);
    Ok(())
}

fn promote_skill_to_paths(
    muse_dir: &Path,
    domain: &str,
    skill_name: &str,
    local_base: &Path,
    cache_base: Option<&Path>,
) -> Result<(), String> {
    validate_memory_path_segment(domain, "memory domain")?;
    validate_memory_path_segment(skill_name, "skill")?;

    let source = muse_dir
        .join("domains")
        .join(domain)
        .join("skills")
        .join(skill_name)
        .join("SKILL.md");
    if !path_exists_no_follow(&source) {
        return Err(format!("Skill not found: {}", source.display()));
    }
    if !is_real_file(&source) {
        return Err(format!(
            "Skill source is not a real file: {}",
            source.display()
        ));
    }

    // Sync to local mirror
    let local = local_base.join(skill_name);
    ensure_real_dir(&local)?;
    copy_file_no_follow(&source, &local.join("SKILL.md"))?;

    // Sync to plugin cache
    if let Some(cache_base) = cache_base {
        let cache = cache_base.join(skill_name);
        ensure_real_dir(&cache)?;
        copy_file_no_follow(&source, &cache.join("SKILL.md"))?;
    }

    Ok(())
}

/// Demote a skill by removing it from plugin paths.
pub fn demote_skill(domain: &str, skill_name: &str) -> Result<(), String> {
    let target_key = format!("muse-{}", domain);
    let local_base = crate::gido_paths::muse_promotion_target_local(&target_key);
    let cache_base = crate::gido_paths::muse_promotion_target_cache(&target_key);

    demote_skill_from_paths(domain, skill_name, &local_base, cache_base.as_deref())?;

    println!("Demoted {}:{} from plugin paths", domain, skill_name);
    Ok(())
}

fn demote_skill_from_paths(
    domain: &str,
    skill_name: &str,
    local_base: &Path,
    cache_base: Option<&Path>,
) -> Result<(), String> {
    validate_memory_path_segment(domain, "memory domain")?;
    validate_memory_path_segment(skill_name, "skill")?;

    let local = local_base.join(skill_name);
    remove_real_dir_all(&local)?;

    if let Some(cache_base) = cache_base {
        let cache = cache_base.join(skill_name);
        remove_real_dir_all(&cache)?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn path_file_name_string_skips_paths_without_file_name() {
        assert_eq!(path_file_name_string(Path::new("/")), None);
    }

    #[test]
    fn memory_domain_manager_rejects_path_like_domain_names() {
        let dir = TempDir::new().expect("temp dir");
        let manager = MemoryDomainManager::new(dir.path().to_path_buf());

        for name in [
            "",
            ".",
            "..",
            "../outside",
            "nested/domain",
            r"nested\domain",
            "a..b",
        ] {
            assert!(manager.create(name, "desc", 3, 0.7).is_err());
            assert!(manager.load(name).is_err());
        }

        assert!(!dir.path().join("outside").exists());
    }

    #[test]
    fn promotion_rejects_path_like_domain_and_skill_names() {
        let dir = TempDir::new().expect("temp dir");

        for value in [
            "",
            ".",
            "..",
            "../outside",
            "nested/value",
            r"nested\value",
            "a..b",
        ] {
            assert!(promote_skill(dir.path(), value, "skill").is_err());
            assert!(promote_skill(dir.path(), "domain", value).is_err());
            assert!(demote_skill(value, "skill").is_err());
            assert!(demote_skill("domain", value).is_err());
        }
    }

    fn valid_domain_config(name: &str) -> String {
        format!(
            r#"
version = 1

[domain]
name = "{name}"
description = "outside"

[thresholds]
min_occurrences = 1
min_confidence = 0.5

[promotion]
enabled = true
target_key = "muse-{name}"
sync_on_promote = true
"#
        )
    }

    #[cfg(unix)]
    #[test]
    fn load_rejects_symlinked_domain_config() {
        let dir = TempDir::new().expect("temp dir");
        let outside = tempfile::NamedTempFile::new().expect("outside config");
        let domain_dir = dir.path().join("domains").join("linked");
        std::fs::create_dir_all(&domain_dir).unwrap();
        std::fs::write(outside.path(), valid_domain_config("linked")).unwrap();
        std::os::unix::fs::symlink(outside.path(), domain_dir.join("config.toml")).unwrap();
        let manager = MemoryDomainManager::new(dir.path().to_path_buf());

        assert!(manager.load("linked").is_err());
    }

    #[cfg(unix)]
    #[test]
    fn list_ignores_symlinked_domains_root() {
        let dir = TempDir::new().expect("temp dir");
        let outside = TempDir::new().expect("outside domains");
        let domain_dir = outside.path().join("linked");
        std::fs::create_dir_all(&domain_dir).unwrap();
        std::fs::write(
            domain_dir.join("config.toml"),
            valid_domain_config("linked"),
        )
        .unwrap();
        std::os::unix::fs::symlink(outside.path(), dir.path().join("domains")).unwrap();
        let manager = MemoryDomainManager::new(dir.path().to_path_buf());

        assert!(manager.list().unwrap().is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn create_rejects_symlinked_domain_dir() {
        let dir = TempDir::new().expect("temp dir");
        let outside = TempDir::new().expect("outside domain");
        let domains_dir = dir.path().join("domains");
        std::fs::create_dir_all(&domains_dir).unwrap();
        std::os::unix::fs::symlink(outside.path(), domains_dir.join("linked")).unwrap();
        let manager = MemoryDomainManager::new(dir.path().to_path_buf());

        assert!(manager.create("linked", "desc", 1, 0.5).is_err());
        assert!(!outside.path().join("config.toml").exists());
    }

    #[cfg(unix)]
    #[test]
    fn migrate_to_domains_rejects_symlinked_flat_data_file() {
        let dir = TempDir::new().expect("temp dir");
        let outside = tempfile::NamedTempFile::new().expect("outside file");
        std::fs::write(outside.path(), "outside memory").unwrap();
        std::os::unix::fs::symlink(outside.path(), dir.path().join("instincts.jsonl")).unwrap();

        assert!(migrate_to_domains(dir.path()).is_err());
        assert!(!dir.path().join("domains/skills/instincts.jsonl").exists());
    }

    #[cfg(unix)]
    #[test]
    fn promote_skill_to_paths_rejects_symlinked_source() {
        let muse = TempDir::new().expect("muse dir");
        let local = TempDir::new().expect("local dir");
        let outside = tempfile::NamedTempFile::new().expect("outside skill");
        let source_dir = muse.path().join("domains/domain/skills/skill");
        std::fs::create_dir_all(&source_dir).unwrap();
        std::fs::write(outside.path(), "outside skill").unwrap();
        std::os::unix::fs::symlink(outside.path(), source_dir.join("SKILL.md")).unwrap();

        assert!(
            promote_skill_to_paths(muse.path(), "domain", "skill", local.path(), None).is_err()
        );
        assert!(!local.path().join("skill/SKILL.md").exists());
    }

    #[cfg(unix)]
    #[test]
    fn demote_skill_from_paths_rejects_symlinked_target_dir() {
        let local = TempDir::new().expect("local dir");
        let outside = TempDir::new().expect("outside dir");
        std::os::unix::fs::symlink(outside.path(), local.path().join("skill")).unwrap();

        assert!(demote_skill_from_paths("domain", "skill", local.path(), None).is_err());
        assert!(outside.path().exists());
    }
}
