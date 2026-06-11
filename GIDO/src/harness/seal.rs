use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SealManifest {
    pub sealed_at: String,
    pub entries: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SealViolation {
    pub path: PathBuf,
    pub expected_hash: String,
    pub actual_hash: Option<String>,
    pub kind: ViolationKind,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ViolationKind {
    Modified,
    Deleted,
    Created,
}

#[derive(Debug)]
pub struct SealVerification {
    pub intact: bool,
    pub violations: Vec<SealViolation>,
}

fn compute_file_hash(path: &Path) -> Result<String, String> {
    if !is_real_file_path(path) {
        return Err(format!("파일이 실제 파일이 아님 {}", path.display()));
    }

    let content = fs::read(path).map_err(|e| format!("파일 읽기 실패 {}: {e}", path.display()))?;
    let mut hasher = Sha256::new();
    hasher.update(&content);
    let result = hasher.finalize();
    Ok(hex::encode(result))
}

fn safe_manifest_rel_path(rel_path: &str) -> Result<PathBuf, String> {
    if rel_path.trim().is_empty() || rel_path.contains('\\') {
        return Err(format!("프로젝트 범위 밖 경로: {rel_path}"));
    }

    let path = PathBuf::from(rel_path);
    if path.is_absolute()
        || !path
            .components()
            .all(|component| matches!(component, Component::Normal(_)))
    {
        return Err(format!("프로젝트 범위 밖 경로: {rel_path}"));
    }

    Ok(path)
}

fn path_exists_no_follow(path: &Path) -> bool {
    path.symlink_metadata().is_ok()
}

fn is_real_file_path(path: &Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| metadata.file_type().is_file())
        .unwrap_or(false)
}

fn is_real_dir_path(path: &Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| metadata.file_type().is_dir())
        .unwrap_or(false)
}

fn ensure_real_parent_dir(path: &Path, label: &str) -> Result<(), String> {
    let Some(parent) = path.parent() else {
        return Ok(());
    };

    if path_exists_no_follow(parent) {
        if is_real_dir_path(parent) {
            return Ok(());
        }
        return Err(format!(
            "{} 디렉토리가 실제 디렉토리가 아님: {}",
            label,
            parent.display()
        ));
    }

    fs::create_dir_all(parent).map_err(|e| format!("{} 디렉토리 생성 실패: {e}", label))?;
    if is_real_dir_path(parent) {
        Ok(())
    } else {
        Err(format!(
            "{} 디렉토리가 실제 디렉토리가 아님: {}",
            label,
            parent.display()
        ))
    }
}

fn writable_manifest_file(path: &Path) -> Result<(), String> {
    ensure_real_parent_dir(path, "seals")?;

    match path.symlink_metadata() {
        Ok(_) if is_real_file_path(path) => Ok(()),
        Ok(_) => Err(format!("seals 파일이 실제 파일이 아님: {}", path.display())),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("seals 파일 확인 실패: {e}")),
    }
}

fn existing_manifest_file(path: &Path) -> Result<(), String> {
    match path.symlink_metadata() {
        Ok(_) if is_real_file_path(path) => Ok(()),
        Ok(_) => Err(format!("seals 파일이 실제 파일이 아님: {}", path.display())),
        Err(e) if e.kind() == ErrorKind::NotFound => {
            Err(format!("seals 파일이 존재하지 않음: {}", path.display()))
        }
        Err(e) => Err(format!("seals 파일 확인 실패: {e}")),
    }
}

fn project_relative_existing_path(path: &Path, project_root: &Path) -> Result<PathBuf, String> {
    let root = project_root
        .canonicalize()
        .map_err(|e| format!("프로젝트 루트 확인 실패 {}: {e}", project_root.display()))?;
    let full = path
        .canonicalize()
        .map_err(|e| format!("파일 경로 확인 실패 {}: {e}", path.display()))?;

    if !full.starts_with(&root) {
        return Err(format!("프로젝트 범위 밖 경로: {}", path.display()));
    }

    full.strip_prefix(&root)
        .map(|p| p.to_path_buf())
        .map_err(|_| format!("프로젝트 범위 밖 경로: {}", path.display()))
}

/// 파일 목록의 SHA-256 해시를 계산하여 SealManifest 생성
/// 매칭되는 파일이 없으면 에러 반환
pub fn seal_files(paths: &[PathBuf], project_root: &Path) -> Result<SealManifest, String> {
    let mut entries = HashMap::new();
    let mut unresolved: Vec<String> = Vec::new();

    for path in paths {
        let expanded: Vec<PathBuf> = if path.to_string_lossy().contains('*') {
            let pattern = if path.is_absolute() {
                path.to_string_lossy().to_string()
            } else {
                project_root.join(path).to_string_lossy().to_string()
            };
            glob::glob(&pattern)
                .map_err(|e| format!("glob 패턴 오류 {}: {e}", path.display()))?
                .filter_map(|r| r.ok())
                .filter_map(|p| p.strip_prefix(project_root).ok().map(|r| r.to_path_buf()))
                .collect()
        } else {
            let full = if path.is_absolute() {
                path.to_path_buf()
            } else {
                std::env::current_dir()
                    .unwrap_or_else(|_| project_root.to_path_buf())
                    .join(path)
            };
            let full = if path_exists_no_follow(&full) {
                full
            } else {
                project_root.join(path)
            };

            if is_real_dir_path(&full) {
                let rel_dir = project_relative_existing_path(&full, project_root)?;
                walk_dir(&project_root.join(rel_dir), project_root)?
            } else if is_real_file_path(&full) {
                vec![project_relative_existing_path(&full, project_root)?]
            } else {
                unresolved.push(path.to_string_lossy().to_string());
                vec![]
            }
        };

        for file_path in &expanded {
            let full = project_root.join(file_path);
            if is_real_file_path(&full) {
                let hash = compute_file_hash(&full)?;
                let key = file_path.to_string_lossy().to_string();
                entries.insert(key, hash);
            }
        }
    }

    if entries.is_empty() {
        let hint = if !unresolved.is_empty() {
            format!(" (매칭 실패: {})", unresolved.join(", "))
        } else {
            String::new()
        };
        return Err(format!("실링할 파일을 찾지 못함{hint}"));
    }

    Ok(SealManifest {
        sealed_at: chrono::Utc::now().to_rfc3339(),
        entries,
    })
}

fn walk_dir(dir: &Path, root: &Path) -> Result<Vec<PathBuf>, String> {
    let mut result = Vec::new();
    let entries = fs::read_dir(dir).map_err(|e| format!("디렉토리 읽기 실패: {e}"))?;

    for entry in entries {
        let entry = entry.map_err(|e| format!("디렉토리 엔트리 오류: {e}"))?;
        let path = entry.path();
        // symlink 무시 — 순환 방지
        let is_symlink = path
            .symlink_metadata()
            .map(|m| m.file_type().is_symlink())
            .unwrap_or(false);
        if is_symlink {
            continue;
        }
        if is_real_dir_path(&path) {
            result.extend(walk_dir(&path, root)?);
        } else if is_real_file_path(&path) {
            result.push(path.strip_prefix(root).unwrap_or(&path).to_path_buf());
        }
    }
    Ok(result)
}

/// Manifest를 JSON 파일로 저장
pub fn save_manifest(manifest: &SealManifest, path: &Path) -> Result<(), String> {
    writable_manifest_file(path)?;
    let json =
        serde_json::to_string_pretty(manifest).map_err(|e| format!("seals 직렬화 실패: {e}"))?;
    fs::write(path, json).map_err(|e| format!("seals 저장 실패: {e}"))
}

/// JSON 파일에서 Manifest 로드
pub fn load_manifest(path: &Path) -> Result<SealManifest, String> {
    existing_manifest_file(path)?;
    let content = fs::read_to_string(path).map_err(|e| format!("seals 파일 읽기 실패: {e}"))?;
    serde_json::from_str(&content).map_err(|e| format!("seals 파싱 실패: {e}"))
}

/// 현재 파일 상태와 Manifest 비교하여 변조 감지
/// sealed 디렉토리 하위에 새 파일이 생긴 경우도 감지
pub fn verify_seal(manifest: &SealManifest, project_root: &Path) -> SealVerification {
    let mut violations = Vec::new();
    let mut sealed_dirs: std::collections::HashSet<PathBuf> = std::collections::HashSet::new();

    // manifest의 각 파일 검사 + sealed 디렉토리 수집
    for (rel_path, expected_hash) in &manifest.entries {
        let safe_rel_path = match safe_manifest_rel_path(rel_path) {
            Ok(path) => path,
            Err(_) => {
                violations.push(SealViolation {
                    path: PathBuf::from(rel_path),
                    expected_hash: expected_hash.clone(),
                    actual_hash: None,
                    kind: ViolationKind::Deleted,
                });
                continue;
            }
        };
        let full_path = project_root.join(&safe_rel_path);

        // 부모 디렉토리를 sealed 영역으로 수집 (루트 레벨 파일은 제외)
        if let Some(p) = safe_rel_path.parent() {
            if !p.as_os_str().is_empty() {
                sealed_dirs.insert(p.to_path_buf());
            }
        }

        if !path_exists_no_follow(&full_path) || !is_real_file_path(&full_path) {
            violations.push(SealViolation {
                path: safe_rel_path.clone(),
                expected_hash: expected_hash.clone(),
                actual_hash: None,
                kind: ViolationKind::Deleted,
            });
            continue;
        }

        match compute_file_hash(&full_path) {
            Ok(actual_hash) => {
                if actual_hash != *expected_hash {
                    violations.push(SealViolation {
                        path: safe_rel_path.clone(),
                        expected_hash: expected_hash.clone(),
                        actual_hash: Some(actual_hash),
                        kind: ViolationKind::Modified,
                    });
                }
            }
            Err(_) => {
                violations.push(SealViolation {
                    path: safe_rel_path,
                    expected_hash: expected_hash.clone(),
                    actual_hash: None,
                    kind: ViolationKind::Deleted,
                });
            }
        }
    }

    // sealed 디렉토리 하위에 manifest에 없는 새 파일이 생겼는지 감지
    let manifest_paths: std::collections::HashSet<String> = manifest
        .entries
        .keys()
        .filter(|path| safe_manifest_rel_path(path).is_ok())
        .cloned()
        .collect();
    for dir in &sealed_dirs {
        let full_dir = project_root.join(dir);
        if let Ok(entries) = fs::read_dir(&full_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                let is_created_file = entry
                    .file_type()
                    .map(|file_type| file_type.is_file() || file_type.is_symlink())
                    .unwrap_or(false);
                if is_created_file {
                    if let Ok(rel) = path.strip_prefix(project_root) {
                        let rel_str = rel.to_string_lossy().to_string();
                        if !manifest_paths.contains(&rel_str) {
                            violations.push(SealViolation {
                                path: rel.to_path_buf(),
                                expected_hash: String::new(),
                                actual_hash: None,
                                kind: ViolationKind::Created,
                            });
                        }
                    }
                }
            }
        }
    }

    let intact = violations.is_empty();
    SealVerification { intact, violations }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_seal_and_verify_intact() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("test.txt");
        fs::write(&file, "hello world").unwrap();

        let paths = vec![PathBuf::from("test.txt")];
        let manifest = seal_files(&paths, dir.path()).unwrap();
        assert_eq!(manifest.entries.len(), 1);

        let verification = verify_seal(&manifest, dir.path());
        assert!(verification.intact);
        assert!(verification.violations.is_empty());
    }

    #[test]
    fn seal_files_rejects_absolute_paths_outside_project() {
        let project = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        let outside_file = outside.path().join("secret.txt");
        fs::write(&outside_file, "secret").unwrap();

        let err = seal_files(&[outside_file], project.path()).expect_err("outside path rejected");

        assert!(err.contains("프로젝트 범위 밖"));
    }

    #[test]
    fn seal_files_rejects_relative_parent_paths() {
        let root = tempfile::tempdir().unwrap();
        let project = root.path().join("project");
        fs::create_dir_all(&project).unwrap();
        let outside = root.path().join("outside-seal-test.txt");
        fs::write(&outside, "outside").unwrap();

        let err = seal_files(&[PathBuf::from("../outside-seal-test.txt")], &project)
            .expect_err("parent path rejected");

        assert!(err.contains("프로젝트 범위 밖"));
    }

    #[test]
    fn verify_seal_rejects_unsafe_manifest_paths() {
        let root = tempfile::tempdir().unwrap();
        let project = root.path().join("project");
        fs::create_dir_all(&project).unwrap();
        let outside = root.path().join("outside-verify-test.txt");
        fs::write(&outside, "outside").unwrap();
        let hash = compute_file_hash(&outside).unwrap();
        let mut entries = HashMap::new();
        entries.insert("../outside-verify-test.txt".to_string(), hash);
        let manifest = SealManifest {
            sealed_at: "2026-01-01T00:00:00Z".to_string(),
            entries,
        };

        let verification = verify_seal(&manifest, &project);

        assert!(!verification.intact);
        assert_eq!(verification.violations.len(), 1);
        assert_eq!(
            verification.violations[0].path,
            PathBuf::from("../outside-verify-test.txt")
        );
    }

    #[test]
    fn test_detect_modification() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("test.txt");
        fs::write(&file, "original").unwrap();

        let manifest = seal_files(&[PathBuf::from("test.txt")], dir.path()).unwrap();

        fs::write(&file, "modified").unwrap();
        let verification = verify_seal(&manifest, dir.path());
        assert!(!verification.intact);
        assert_eq!(verification.violations.len(), 1);
        assert!(matches!(
            verification.violations[0].kind,
            ViolationKind::Modified
        ));
    }

    #[test]
    fn test_detect_deletion() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("test.txt");
        fs::write(&file, "content").unwrap();

        let manifest = seal_files(&[PathBuf::from("test.txt")], dir.path()).unwrap();

        fs::remove_file(&file).unwrap();
        let verification = verify_seal(&manifest, dir.path());
        assert!(!verification.intact);
        assert!(matches!(
            verification.violations[0].kind,
            ViolationKind::Deleted
        ));
    }

    #[test]
    fn test_save_and_load_manifest() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("a.txt"), "aaa").unwrap();

        let manifest = seal_files(&[PathBuf::from("a.txt")], dir.path()).unwrap();
        let seals_path = dir.path().join("seals.json");

        save_manifest(&manifest, &seals_path).unwrap();
        let loaded = load_manifest(&seals_path).unwrap();

        assert_eq!(manifest.entries, loaded.entries);
        assert_eq!(manifest.sealed_at, loaded.sealed_at);
    }

    #[test]
    fn test_detect_created_file() {
        let dir = tempfile::tempdir().unwrap();
        // 하위 디렉토리에 파일을 실링 — Created 감지는 하위 디렉토리에만 적용
        let subdir = dir.path().join("src");
        fs::create_dir_all(&subdir).unwrap();
        fs::write(subdir.join("sealed.txt"), "original").unwrap();

        let manifest = seal_files(&[PathBuf::from("src/sealed.txt")], dir.path()).unwrap();

        // 같은 디렉토리에 새 파일 생성
        fs::write(subdir.join("intruder.txt"), "new file").unwrap();

        let verification = verify_seal(&manifest, dir.path());
        assert!(!verification.intact);
        let created: Vec<_> = verification
            .violations
            .iter()
            .filter(|v| matches!(v.kind, ViolationKind::Created))
            .collect();
        assert_eq!(created.len(), 1);
        assert!(created[0].path.ends_with("intruder.txt"));
    }

    #[cfg(unix)]
    #[test]
    fn save_and_load_manifest_reject_symlinked_manifest_file() {
        let dir = tempfile::tempdir().unwrap();
        let outside = tempfile::NamedTempFile::new().unwrap();
        let manifest_path = dir.path().join("seals.json");
        std::os::unix::fs::symlink(outside.path(), &manifest_path).unwrap();
        let manifest = SealManifest {
            sealed_at: "2026-04-20T12:00:00Z".to_string(),
            entries: HashMap::new(),
        };

        assert!(save_manifest(&manifest, &manifest_path).is_err());
        assert!(load_manifest(&manifest_path).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn verify_seal_rejects_symlinked_manifest_entries() {
        let project = tempfile::tempdir().unwrap();
        let outside = tempfile::NamedTempFile::new().unwrap();
        fs::write(outside.path(), "sealed content").unwrap();
        let link = project.path().join("sealed.txt");
        std::os::unix::fs::symlink(outside.path(), &link).unwrap();
        let expected_hash = compute_file_hash(outside.path()).unwrap();
        let mut entries = HashMap::new();
        entries.insert("sealed.txt".to_string(), expected_hash);
        let manifest = SealManifest {
            sealed_at: "2026-04-20T12:00:00Z".to_string(),
            entries,
        };

        let verification = verify_seal(&manifest, project.path());

        assert!(!verification.intact);
        assert_eq!(verification.violations.len(), 1);
    }
}
