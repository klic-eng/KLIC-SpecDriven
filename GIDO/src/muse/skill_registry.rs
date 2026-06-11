//! Progressive Skill Disclosure Registry
//!
//! 3-tier skill loading: Tier 1 (summaries for context injection),
//! Tier 2 (full content on demand), Tier 3 (disk-backed lazy load).

use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// A registered MUSE skill with lazy-loaded content.
#[derive(Debug, Clone)]
pub struct RegisteredSkill {
    pub name: String,
    pub description: String,
    pub skill_type: String,
    pub domain: String,
    pub confidence: f64,
    pub occurrences: usize,
    pub content: String,
    pub content_loaded: bool,
    pub file_path: Option<PathBuf>,
    pub created_at: String,
}

/// Tier 1 summary — minimal info for initial context injection.
#[derive(Debug, Clone)]
pub struct SkillSummary {
    pub name: String,
    pub description: String,
    pub domain: String,
    pub confidence: f64,
}

/// Registry providing progressive skill disclosure.
pub struct SkillRegistry {
    skills: HashMap<String, RegisteredSkill>,
    base_dir: PathBuf,
}

impl SkillRegistry {
    pub fn new(base_dir: &Path) -> Self {
        Self {
            skills: HashMap::new(),
            base_dir: base_dir.to_path_buf(),
        }
    }

    /// Create registry from the project's MUSE skills directory.
    pub fn from_project() -> Self {
        Self::new(&crate::gido_paths::muse_dir().join("skills"))
    }

    pub fn register(&mut self, skill: RegisteredSkill) {
        self.skills.insert(skill.name.clone(), skill);
    }

    /// Parse SKILL.md frontmatter + body, then register.
    pub fn register_from_content(&mut self, name: &str, content: &str) -> Result<(), String> {
        let (meta, body) = parse_frontmatter(content)?;
        let get = |key: &str| meta.get(key).cloned().unwrap_or_default();
        let skill = RegisteredSkill {
            name: name.to_string(),
            description: get("description"),
            skill_type: meta
                .get("type")
                .cloned()
                .unwrap_or_else(|| "muse-generated".to_string()),
            domain: meta
                .get("memory_domain")
                .or_else(|| meta.get("domain"))
                .cloned()
                .unwrap_or_default(),
            confidence: meta
                .get("confidence")
                .and_then(|v| v.parse::<f64>().ok())
                .unwrap_or(0.0),
            occurrences: meta
                .get("occurrences")
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(0),
            content: body,
            content_loaded: true,
            file_path: None,
            created_at: get("created_at"),
        };
        self.skills.insert(skill.name.clone(), skill);
        Ok(())
    }

    pub fn unregister(&mut self, name: &str) -> bool {
        self.skills.remove(name).is_some()
    }

    /// Tier 1: name + description only (cheap context injection).
    pub fn list_tier1(&self) -> Vec<SkillSummary> {
        self.skills
            .values()
            .map(|s| SkillSummary {
                name: s.name.clone(),
                description: s.description.clone(),
                domain: s.domain.clone(),
                confidence: s.confidence,
            })
            .collect()
    }

    /// Tier 2: full skill metadata (content on demand via load_content).
    pub fn view_tier2(&self, name: &str) -> Option<&RegisteredSkill> {
        self.skills.get(name)
    }

    /// Ensure content is loaded from disk if not yet available.
    pub fn load_content(&mut self, name: &str) -> Result<&str, String> {
        let skill = self
            .skills
            .get_mut(name)
            .ok_or_else(|| format!("skill '{}' not found", name))?;
        if !skill.content_loaded {
            let path = skill
                .file_path
                .as_ref()
                .ok_or_else(|| format!("no file_path for '{}'", name))?;
            let raw = read_skill_file_no_follow(path)?;
            let (_, body) = parse_frontmatter(&raw)?;
            skill.content = body;
            skill.content_loaded = true;
        }
        Ok(&skill.content)
    }

    /// Substring search across name and description.
    pub fn search(&self, query: &str) -> Vec<SkillSummary> {
        let q = query.to_lowercase();
        self.skills
            .values()
            .filter(|s| {
                s.name.to_lowercase().contains(&q) || s.description.to_lowercase().contains(&q)
            })
            .map(|s| SkillSummary {
                name: s.name.clone(),
                description: s.description.clone(),
                domain: s.domain.clone(),
                confidence: s.confidence,
            })
            .collect()
    }

    pub fn count(&self) -> usize {
        self.skills.len()
    }

    pub fn by_domain(&self, domain: &str) -> Vec<SkillSummary> {
        self.skills
            .values()
            .filter(|s| s.domain == domain)
            .map(|s| SkillSummary {
                name: s.name.clone(),
                description: s.description.clone(),
                domain: s.domain.clone(),
                confidence: s.confidence,
            })
            .collect()
    }

    pub fn base_dir(&self) -> &Path {
        &self.base_dir
    }
}

fn is_real_file(path: &Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| metadata.file_type().is_file())
        .unwrap_or(false)
}

fn read_skill_file_no_follow(path: &Path) -> Result<String, String> {
    if !is_real_file(path) {
        return Err(format!("skill file is not a real file: {}", path.display()));
    }
    std::fs::read_to_string(path).map_err(|e| format!("read {}: {}", path.display(), e))
}

/// Parse YAML frontmatter (between --- markers) from SKILL.md content.
pub fn parse_frontmatter(content: &str) -> Result<(HashMap<String, String>, String), String> {
    let trimmed = content.trim_start();
    if !trimmed.starts_with("---") {
        return Ok((HashMap::new(), content.to_string()));
    }
    let end = trimmed[3..]
        .find("\n---")
        .ok_or("frontmatter closing '---' not found")?;
    let yaml_block = &trimmed[3..3 + end];
    let body = trimmed[3 + end + 4..].trim_start().to_string();

    let mut meta = HashMap::new();
    for line in yaml_block
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        if let Some((key, value)) = line.split_once(':') {
            meta.insert(
                key.trim().to_string(),
                value.trim().trim_matches('"').to_string(),
            );
        }
    }
    Ok((meta, body))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_skill_md() -> String {
        "---\nname: muse-skills:rust-error-handling\ndescription: Handle Rust errors with Result and ?\ntype: muse-generated\nmemory_domain: skills\nconfidence: 0.85\noccurrences: 12\ncreated_at: 2026-04-06\n---\n\n# Rust Error Handling\n\nUse Result and ? operator."
            .to_string()
    }

    #[test]
    fn test_parse_frontmatter_valid() {
        let content = sample_skill_md();
        let (meta, body) = parse_frontmatter(&content).unwrap();
        assert_eq!(meta.get("name").unwrap(), "muse-skills:rust-error-handling");
        assert_eq!(meta.get("confidence").unwrap(), "0.85");
        assert!(body.contains("# Rust Error Handling"));
    }

    #[test]
    fn test_parse_frontmatter_no_frontmatter() {
        let content = "just body text";
        let (meta, body) = parse_frontmatter(content).unwrap();
        assert!(meta.is_empty());
        assert_eq!(body, "just body text");
    }

    #[test]
    fn test_parse_frontmatter_unclosed() {
        let content = "---\nname: test\nno closing marker";
        let result = parse_frontmatter(content);
        assert!(result.is_err());
    }

    #[test]
    fn test_register_and_list_tier1() {
        let mut reg = SkillRegistry::new(Path::new("/tmp/muse/skills"));
        reg.register_from_content("muse-skills:rust-error-handling", &sample_skill_md())
            .unwrap();
        let summaries = reg.list_tier1();
        assert_eq!(summaries.len(), 1);
        assert_eq!(summaries[0].name, "muse-skills:rust-error-handling");
        assert_eq!(summaries[0].confidence, 0.85);
    }

    #[test]
    fn test_view_tier2_returns_full_skill() {
        let mut reg = SkillRegistry::new(Path::new("/tmp/muse/skills"));
        reg.register_from_content("muse-skills:rust-error-handling", &sample_skill_md())
            .unwrap();
        let skill = reg.view_tier2("muse-skills:rust-error-handling").unwrap();
        assert!(skill.content.contains("# Rust Error Handling"));
        assert_eq!(skill.occurrences, 12);
    }

    #[test]
    fn test_search_finds_matching() {
        let mut reg = SkillRegistry::new(Path::new("/tmp/muse/skills"));
        reg.register_from_content("muse-skills:rust-error-handling", &sample_skill_md())
            .unwrap();
        let results = reg.search("error");
        assert_eq!(results.len(), 1);
        let empty = reg.search("nonexistent");
        assert!(empty.is_empty());
    }

    #[test]
    fn test_by_domain_filters() {
        let mut reg = SkillRegistry::new(Path::new("/tmp/muse/skills"));
        reg.register_from_content("muse-skills:rust-error-handling", &sample_skill_md())
            .unwrap();
        let by_skills = reg.by_domain("skills");
        assert_eq!(by_skills.len(), 1);
        let by_other = reg.by_domain("other");
        assert!(by_other.is_empty());
    }

    #[test]
    fn test_unregister() {
        let mut reg = SkillRegistry::new(Path::new("/tmp/muse/skills"));
        reg.register_from_content("muse-skills:rust-error-handling", &sample_skill_md())
            .unwrap();
        assert_eq!(reg.count(), 1);
        assert!(reg.unregister("muse-skills:rust-error-handling"));
        assert_eq!(reg.count(), 0);
        assert!(!reg.unregister("nonexistent"));
    }

    #[cfg(unix)]
    #[test]
    fn load_content_rejects_symlinked_skill_file() {
        let dir = tempfile::TempDir::new().expect("temp dir");
        let outside = tempfile::NamedTempFile::new().expect("outside skill");
        std::fs::write(outside.path(), sample_skill_md()).unwrap();
        let link = dir.path().join("SKILL.md");
        std::os::unix::fs::symlink(outside.path(), &link).unwrap();

        let mut reg = SkillRegistry::new(dir.path());
        reg.register(RegisteredSkill {
            name: "muse-skills:linked".to_string(),
            description: "linked".to_string(),
            skill_type: "muse-generated".to_string(),
            domain: "skills".to_string(),
            confidence: 0.9,
            occurrences: 1,
            content: String::new(),
            content_loaded: false,
            file_path: Some(link),
            created_at: String::new(),
        });

        assert!(reg.load_content("muse-skills:linked").is_err());
    }
}
