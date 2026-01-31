//! Command Loader
//!
//! .gido/modules/main/gido/commands/ 디렉토리에서 마크다운 명령어를 런타임에 동적 로딩

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use serde::{Deserialize, Serialize};

/// 명령어 정의
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandDefinition {
    /// 명령어 이름
    pub name: String,
    /// 명령어 설명
    pub description: String,
    /// 프론트매터 메타데이터
    pub metadata: HashMap<String, String>,
    /// 명령어 본문 (마크다운)
    pub content: String,
}

impl CommandDefinition {
    /// 마크다운 파일 내용에서 CommandDefinition 파싱
    pub fn parse(name: &str, markdown: &str) -> Result<Self, String> {
        let content = markdown.trim();

        // YAML 프론트매터 파싱 (--- ... --- 형식)
        let (metadata, body) = if content.starts_with("---") {
            if let Some(end_idx) = content[3..].find("---") {
                let frontmatter = &content[3..3 + end_idx].trim();
                let body = content[3 + end_idx + 3..].trim();

                let mut metadata = HashMap::new();
                for line in frontmatter.lines() {
                    if let Some((key, value)) = line.split_once(':') {
                        metadata.insert(
                            key.trim().to_string(),
                            value.trim().trim_matches('"').to_string()
                        );
                    }
                }
                (metadata, body.to_string())
            } else {
                (HashMap::new(), content.to_string())
            }
        } else {
            (HashMap::new(), content.to_string())
        };

        // description 추출: 첫 번째 단락 또는 metadata에서
        let description = metadata.get("description")
            .cloned()
            .unwrap_or_else(|| {
                body.lines()
                    .find(|line| !line.is_empty() && !line.starts_with('#'))
                    .unwrap_or("No description")
                    .to_string()
            });

        Ok(Self {
            name: name.to_string(),
            description,
            metadata,
            content: body,
        })
    }
}

/// 명령어 로더
pub struct CommandLoader {
    /// 명령어 디렉토리 경로
    base_path: PathBuf,
}

impl CommandLoader {
    /// 새 CommandLoader 생성
    pub fn new<P: AsRef<Path>>(base_path: P) -> Self {
        Self {
            base_path: base_path.as_ref().to_path_buf(),
        }
    }

    /// 기본 경로로 CommandLoader 생성 (.gido/modules/main/gido/commands/)
    pub fn default_path() -> Self {
        let base = std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."));
        Self::new(base.join(".gido/modules/main/gido/commands"))
    }

    /// 명령어 로드
    pub fn load(&self, command: &str) -> Result<CommandDefinition, String> {
        let path = self.base_path.join(format!("{}.md", command));

        if !path.exists() {
            return Err(format!("Command '{}' not found at {:?}", command, path));
        }

        let content = fs::read_to_string(&path)
            .map_err(|e| format!("Failed to read command file: {}", e))?;

        CommandDefinition::parse(command, &content)
    }

    /// 사용 가능한 모든 명령어 목록 반환
    pub fn list_commands(&self) -> Vec<CommandInfo> {
        let mut commands = Vec::new();

        if let Ok(entries) = fs::read_dir(&self.base_path) {
            for entry in entries.filter_map(|e| e.ok()) {
                let path = entry.path();
                if path.extension().map_or(false, |ext| ext == "md") {
                    if let Some(name) = path.file_stem().and_then(|s| s.to_str()) {
                        // index.md는 제외 (인덱스 파일)
                        if name == "index" {
                            continue;
                        }

                        if let Ok(cmd) = self.load(name) {
                            commands.push(CommandInfo {
                                name: cmd.name,
                                description: cmd.description,
                            });
                        }
                    }
                }
            }
        }

        commands.sort_by(|a, b| a.name.cmp(&b.name));
        commands
    }

    /// 명령어 존재 여부 확인
    pub fn exists(&self, command: &str) -> bool {
        self.base_path.join(format!("{}.md", command)).exists()
    }
}

/// 명령어 정보 (목록용)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandInfo {
    /// 명령어 이름
    pub name: String,
    /// 명령어 설명
    pub description: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_command() {
        let markdown = r#"---
description: "테스트 명령어"
---

# Test Command

This is a test command.
"#;

        let cmd = CommandDefinition::parse("test", markdown).unwrap();
        assert_eq!(cmd.name, "test");
        assert_eq!(cmd.description, "테스트 명령어");
        assert!(cmd.content.contains("# Test Command"));
    }

    #[test]
    fn test_parse_without_frontmatter() {
        let markdown = r#"# Simple Command

Just a simple command without frontmatter.
"#;

        let cmd = CommandDefinition::parse("simple", markdown).unwrap();
        assert_eq!(cmd.name, "simple");
        assert!(cmd.metadata.is_empty());
    }
}
