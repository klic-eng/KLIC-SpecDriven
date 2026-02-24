use sha2::{Digest, Sha256};
use std::fs;
use std::path::Path;

/// SHA256 해시 계산 (앞 16자리 = 64-bit, 생일 한계 ~40억)
pub fn compute_checksum(content: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(content.as_bytes());
    let result = hasher.finalize();
    hex::encode(&result[..8])
}

/// 파일 읽기 + 체크섬 포함
#[derive(Debug)]
pub struct FileReadResult {
    pub content: String,
    pub checksum: String,
    pub lines: usize,
}

impl FileReadResult {
    pub fn new(content: String) -> Self {
        let checksum = compute_checksum(&content);
        let lines = content.lines().count();
        Self {
            content,
            checksum,
            lines,
        }
    }
}

/// 파일 읽기 (체크섬 포함)
pub fn read_file_with_checksum(path: &Path) -> Result<FileReadResult, String> {
    let content = fs::read_to_string(path).map_err(|e| format!("파일 읽기 실패: {}", e))?;
    Ok(FileReadResult::new(content))
}

/// 편집 종류
#[derive(Debug, Clone)]
pub enum EditKind {
    /// 문자열 치환
    Replace { old: String, new: String },
    /// 지정 라인 뒤에 삽입
    /// NOTE: 라인 인덱스는 `str::lines()` 기준 0-based입니다.
    /// trailing newline은 별도 라인으로 계산되지 않습니다.
    InsertAfter { line: usize, content: String },
    /// 라인 범위 삭제 (inclusive)
    /// NOTE: 라인 인덱스는 `str::lines()` 기준 0-based입니다.
    DeleteLines { start: usize, end: usize },
}

/// 개별 편집 항목
#[derive(Debug, Clone)]
pub struct Edit {
    pub kind: EditKind,
    pub description: String,
}

/// 편집 요청
#[derive(Debug)]
pub struct EditRequest {
    pub path: std::path::PathBuf,
    pub old_checksum: String,
    pub edits: Vec<Edit>,
}

/// 편집 결과
#[derive(Debug)]
pub struct EditResult {
    pub success: bool,
    pub new_checksum: String,
    pub lines_changed: usize,
}

/// 편집 에러
#[derive(Debug)]
pub enum EditError {
    StaleFile { expected: String, actual: String },
    ContentNotFound(String),
    IoError(String),
}

impl std::fmt::Display for EditError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StaleFile { expected, actual } => {
                write!(
                    f,
                    "파일이 변경되었습니다. 예상: {}, 실제: {}",
                    expected, actual
                )
            }
            Self::ContentNotFound(s) => write!(f, "내용을 찾을 수 없습니다: {}", s),
            Self::IoError(e) => write!(f, "IO 에러: {}", e),
        }
    }
}

impl std::error::Error for EditError {}

/// 검증된 편집 적용
pub fn apply_edits(request: EditRequest) -> Result<EditResult, EditError> {
    // Validate path: reject paths containing ".." components to prevent traversal
    let path_str = request.path.to_string_lossy();
    if path_str.contains("..") {
        return Err(EditError::IoError(
            "경로에 '..'가 포함될 수 없습니다".to_string(),
        ));
    }

    // 1. 현재 파일 읽기
    let current = read_file_with_checksum(&request.path).map_err(EditError::IoError)?;

    // 2. 체크섬 검증
    if current.checksum != request.old_checksum {
        return Err(EditError::StaleFile {
            expected: request.old_checksum,
            actual: current.checksum,
        });
    }

    // 3. 편집이 없으면 불필요한 쓰기 방지
    if request.edits.is_empty() {
        return Ok(EditResult {
            success: true,
            new_checksum: current.checksum,
            lines_changed: 0,
        });
    }

    // 4. 편집 적용
    let mut content = current.content;
    let trailing_newline = content.ends_with('\n');
    let mut lines_changed = 0;

    for edit in &request.edits {
        match &edit.kind {
            EditKind::Replace { old, new } => {
                if !content.contains(old.as_str()) {
                    return Err(EditError::ContentNotFound(old.clone()));
                }
                let old_line_count = content.lines().count();
                content = content.replacen(old.as_str(), new.as_str(), 1);
                let new_line_count = content.lines().count();
                lines_changed += 1 + old_line_count.abs_diff(new_line_count);
            }
            EditKind::InsertAfter {
                line,
                content: new_content,
            } => {
                let mut lines: Vec<String> = content.lines().map(String::from).collect();
                if *line >= lines.len() {
                    return Err(EditError::ContentNotFound(format!("Line {}", line)));
                }
                lines.insert(line + 1, new_content.clone());
                content = lines.join("\n");
                lines_changed += new_content.lines().count().max(1);
            }
            EditKind::DeleteLines { start, end } => {
                if start > end {
                    return Err(EditError::ContentNotFound(format!(
                        "Invalid range: start({}) > end({})",
                        start, end
                    )));
                }
                let mut lines: Vec<String> = content.lines().map(String::from).collect();
                if *end >= lines.len() {
                    return Err(EditError::ContentNotFound(format!(
                        "Lines {}-{}",
                        start, end
                    )));
                }
                lines.drain(*start..=*end);
                content = lines.join("\n");
                lines_changed += end - start + 1;
            }
        }
    }

    // trailing newline 보존
    if trailing_newline && !content.ends_with('\n') {
        content.push('\n');
    }

    // 5. 파일 저장
    fs::write(&request.path, &content).map_err(|e| EditError::IoError(e.to_string()))?;

    // 6. 새 체크섬 계산
    let new_checksum = compute_checksum(&content);

    Ok(EditResult {
        success: true,
        new_checksum,
        lines_changed,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_compute_checksum_returns_16_chars() {
        let checksum = compute_checksum("hello world");
        assert_eq!(checksum.len(), 16);
    }

    #[test]
    fn test_different_content_different_checksum() {
        let checksum1 = compute_checksum("hello");
        let checksum2 = compute_checksum("world");
        assert_ne!(checksum1, checksum2);
    }

    #[test]
    fn test_same_content_same_checksum() {
        let checksum1 = compute_checksum("test content");
        let checksum2 = compute_checksum("test content");
        assert_eq!(checksum1, checksum2);
    }

    #[test]
    fn test_file_read_with_checksum() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("test.md");
        fs::write(&file_path, "test content").unwrap();

        let result = read_file_with_checksum(&file_path).unwrap();
        assert_eq!(result.content, "test content");
        assert_eq!(result.lines, 1);
        assert!(!result.checksum.is_empty());
    }

    #[test]
    fn test_stale_file_detection() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("test.md");
        fs::write(&file_path, "original").unwrap();

        let old_checksum = compute_checksum("original");

        // 파일 변경 (외부에서 수정된 상황 시뮬레이션)
        fs::write(&file_path, "modified").unwrap();

        let request = EditRequest {
            path: file_path.clone(),
            old_checksum,
            edits: vec![Edit {
                kind: EditKind::Replace {
                    old: "modified".to_string(),
                    new: "changed".to_string(),
                },
                description: "should fail before reaching this edit".to_string(),
            }],
        };

        let result = apply_edits(request);
        assert!(matches!(result, Err(EditError::StaleFile { .. })));
    }

    #[test]
    fn test_empty_edits_no_write() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("test.md");
        fs::write(&file_path, "original").unwrap();
        let old_checksum = compute_checksum("original");

        let request = EditRequest {
            path: file_path.clone(),
            old_checksum: old_checksum.clone(),
            edits: vec![],
        };

        let result = apply_edits(request).unwrap();
        assert!(result.success);
        assert_eq!(result.new_checksum, old_checksum);
        assert_eq!(result.lines_changed, 0);
    }

    #[test]
    fn test_replace_edit() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("test.md");
        fs::write(&file_path, "hello world").unwrap();

        let old_checksum = compute_checksum("hello world");

        let request = EditRequest {
            path: file_path.clone(),
            old_checksum,
            edits: vec![Edit {
                kind: EditKind::Replace {
                    old: "hello".to_string(),
                    new: "hi".to_string(),
                },
                description: "replace hello with hi".to_string(),
            }],
        };

        let result = apply_edits(request).unwrap();
        assert!(result.success);

        let new_content = fs::read_to_string(&file_path).unwrap();
        assert_eq!(new_content, "hi world");
    }

    #[test]
    fn test_insert_after_line() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("test.md");
        fs::write(&file_path, "line0\nline1\nline2").unwrap();

        let old_checksum = compute_checksum("line0\nline1\nline2");

        let request = EditRequest {
            path: file_path.clone(),
            old_checksum,
            edits: vec![Edit {
                kind: EditKind::InsertAfter {
                    line: 1,
                    content: "inserted".to_string(),
                },
                description: "insert after line 1".to_string(),
            }],
        };

        let result = apply_edits(request).unwrap();
        assert!(result.success);

        let new_content = fs::read_to_string(&file_path).unwrap();
        assert_eq!(new_content, "line0\nline1\ninserted\nline2");
    }

    #[test]
    fn test_insert_after_last_line() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("test.md");
        fs::write(&file_path, "line0\nline1").unwrap();

        let old_checksum = compute_checksum("line0\nline1");

        let request = EditRequest {
            path: file_path.clone(),
            old_checksum,
            edits: vec![Edit {
                kind: EditKind::InsertAfter {
                    line: 1,
                    content: "appended".to_string(),
                },
                description: "insert after last line".to_string(),
            }],
        };

        let result = apply_edits(request).unwrap();
        assert!(result.success);

        let new_content = fs::read_to_string(&file_path).unwrap();
        assert_eq!(new_content, "line0\nline1\nappended");
    }

    #[test]
    fn test_trailing_newline_preserved() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("test.md");
        fs::write(&file_path, "hello\nworld\n").unwrap();

        let old_checksum = compute_checksum("hello\nworld\n");

        let request = EditRequest {
            path: file_path.clone(),
            old_checksum,
            edits: vec![Edit {
                kind: EditKind::Replace {
                    old: "hello".to_string(),
                    new: "hi".to_string(),
                },
                description: "replace preserving trailing newline".to_string(),
            }],
        };

        let _result = apply_edits(request).unwrap();
        let new_content = fs::read_to_string(&file_path).unwrap();
        assert!(
            new_content.ends_with('\n'),
            "trailing newline should be preserved"
        );
    }

    #[test]
    fn test_delete_lines() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("test.md");
        fs::write(&file_path, "line0\nline1\nline2\nline3").unwrap();
        let old_checksum = compute_checksum("line0\nline1\nline2\nline3");

        let request = EditRequest {
            path: file_path.clone(),
            old_checksum,
            edits: vec![Edit {
                kind: EditKind::DeleteLines { start: 1, end: 2 },
                description: "delete lines 1-2".to_string(),
            }],
        };

        let result = apply_edits(request).unwrap();
        assert!(result.success);
        assert_eq!(result.lines_changed, 2);

        let content = fs::read_to_string(&file_path).unwrap();
        assert_eq!(content, "line0\nline3");
    }

    #[test]
    fn test_delete_lines_invalid_range() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("test.md");
        fs::write(&file_path, "line0\nline1").unwrap();
        let old_checksum = compute_checksum("line0\nline1");

        let request = EditRequest {
            path: file_path.clone(),
            old_checksum,
            edits: vec![Edit {
                kind: EditKind::DeleteLines { start: 2, end: 1 },
                description: "invalid range".to_string(),
            }],
        };

        assert!(matches!(
            apply_edits(request),
            Err(EditError::ContentNotFound(_))
        ));
    }

    #[test]
    fn test_path_traversal_rejected() {
        let request = EditRequest {
            path: std::path::PathBuf::from("/tmp/../../../etc/passwd"),
            old_checksum: "abcd1234".to_string(),
            edits: vec![],
        };

        let result = apply_edits(request);
        assert!(matches!(result, Err(EditError::IoError(_))));
    }
}
