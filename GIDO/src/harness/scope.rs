use crate::harness::git_ops;
use std::path::{Path, PathBuf};

pub struct ScopeEnforcer {
    patterns: Vec<glob::Pattern>,
}

impl ScopeEnforcer {
    /// scope glob 패턴 컴파일. `../` 경로 차단.
    pub fn new(scope_globs: &[String]) -> Result<Self, String> {
        let patterns: Vec<glob::Pattern> = scope_globs
            .iter()
            .map(|g| {
                if g.contains("..") {
                    return Err(format!(
                        "scope 패턴에 상위 디렉토리 참조 금지: '{}'",
                        g
                    ));
                }
                glob::Pattern::new(g)
                    .map_err(|e| format!("glob 패턴 컴파일 실패 '{}': {e}", g))
            })
            .collect::<Result<_, _>>()?;
        Ok(Self { patterns })
    }

    /// 경로가 scope 내에 있는지 확인
    pub fn is_in_scope(&self, path: &Path) -> bool {
        let path_str = path.to_string_lossy();
        self.patterns.iter().any(|p| p.matches(&path_str))
    }

    /// 경로 목록에서 scope 내 파일만 필터링
    pub fn filter_in_scope(&self, paths: &[PathBuf]) -> Vec<PathBuf> {
        paths.iter().filter(|p| self.is_in_scope(p)).cloned().collect()
    }

    /// 작업 트리에서 변경된 파일 중 scope 내 파일만 반환
    pub fn get_changed_in_scope(&self, dir: &Path) -> Result<Vec<PathBuf>, String> {
        let changed = git_ops::working_changed_files(dir)?;
        Ok(self.filter_in_scope(&changed))
    }

    /// scope 내 변경 파일만 `git add` (절대 `-A`나 `.` 사용 안 함)
    pub fn stage_scoped(&self, dir: &Path) -> Result<Vec<PathBuf>, String> {
        let to_stage = self.get_changed_in_scope(dir)?;
        if !to_stage.is_empty() {
            git_ops::safe_add(&to_stage, dir)?;
        }
        Ok(to_stage)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_in_scope() {
        let enforcer = ScopeEnforcer::new(&[
            "src/**/*.rs".to_string(),
            "tests/**/*.rs".to_string(),
        ]).unwrap();

        assert!(enforcer.is_in_scope(Path::new("src/main.rs")));
        assert!(enforcer.is_in_scope(Path::new("src/harness/mod.rs")));
        assert!(enforcer.is_in_scope(Path::new("tests/integration.rs")));
        assert!(!enforcer.is_in_scope(Path::new("Cargo.toml")));
        assert!(!enforcer.is_in_scope(Path::new("README.md")));
        assert!(!enforcer.is_in_scope(Path::new("web/src/App.tsx")));
    }

    #[test]
    fn test_filter_in_scope() {
        let enforcer = ScopeEnforcer::new(&["src/**/*.rs".to_string()]).unwrap();

        let paths = vec![
            PathBuf::from("src/main.rs"),
            PathBuf::from("Cargo.toml"),
            PathBuf::from("src/lib.rs"),
            PathBuf::from("README.md"),
        ];

        let filtered = enforcer.filter_in_scope(&paths);
        assert_eq!(filtered, vec![PathBuf::from("src/main.rs"), PathBuf::from("src/lib.rs")]);
    }

    #[test]
    fn test_invalid_pattern() {
        let result = ScopeEnforcer::new(&["[invalid".to_string()]);
        assert!(result.is_err());
    }
}
