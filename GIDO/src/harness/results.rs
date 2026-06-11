use serde::{Deserialize, Serialize};
use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Read as IoRead, Write};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HarnessResult {
    pub iteration: u32,
    pub commit_sha: String,
    pub verdict: String,
    pub metric_value: f64,
    pub guard_results: Vec<GuardCheck>,
    pub timestamp: String,
    pub scope_violations: Vec<String>,
    pub seal_intact: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuardCheck {
    pub name: String,
    pub value: f64,
    pub passed: bool,
}

const TSV_HEADER: &str = "iteration\tcommit_sha\tverdict\tmetric_value\tguards\ttimestamp\tscope_violations\tseal_intact\n";

/// 구분자로 `\x1f` (Unit Separator) 사용 — 파일명에 절대 나오지 않는 제어 문자
const VIOLATION_SEP: char = '\x1f';

fn guard_summary(guards: &[GuardCheck]) -> String {
    guards
        .iter()
        .map(|g| {
            format!(
                "{}={}:{}",
                g.name,
                g.value,
                if g.passed { "1" } else { "0" }
            )
        })
        .collect::<Vec<_>>()
        .join(";")
}

fn parse_guards(s: &str) -> Vec<GuardCheck> {
    if s.is_empty() {
        return vec![];
    }
    s.split(';')
        .filter_map(|pair| {
            // name=value:passed
            let outer: Vec<&str> = pair.splitn(2, '=').collect();
            if outer.len() != 2 {
                return None;
            }
            let inner: Vec<&str> = outer[1].splitn(2, ':').collect();
            if inner.len() != 2 {
                return None;
            }
            Some(GuardCheck {
                name: outer[0].to_string(),
                value: inner[0].parse().unwrap_or(0.0),
                passed: inner[1] == "1",
            })
        })
        .collect()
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

fn ensure_results_parent(path: &Path) -> Result<(), String> {
    let Some(parent) = path.parent() else {
        return Ok(());
    };

    if path_exists_no_follow(parent) {
        if is_real_dir(parent) {
            return Ok(());
        }
        return Err(format!(
            "results 디렉토리가 실제 디렉토리가 아님: {}",
            parent.display()
        ));
    }

    fs::create_dir_all(parent).map_err(|e| format!("results 디렉토리 생성 실패: {e}"))?;
    if is_real_dir(parent) {
        Ok(())
    } else {
        Err(format!(
            "results 디렉토리가 실제 디렉토리가 아님: {}",
            parent.display()
        ))
    }
}

fn writable_results_file(path: &Path) -> Result<(), String> {
    ensure_results_parent(path)?;

    match path.symlink_metadata() {
        Ok(_) if is_real_file(path) => Ok(()),
        Ok(_) => Err(format!(
            "results 파일이 실제 파일이 아님: {}",
            path.display()
        )),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("results 파일 확인 실패: {e}")),
    }
}

fn existing_results_file(path: &Path) -> Result<(), String> {
    match path.symlink_metadata() {
        Ok(_) if is_real_file(path) => Ok(()),
        Ok(_) => Err(format!(
            "results 파일이 실제 파일이 아님: {}",
            path.display()
        )),
        Err(e) if e.kind() == ErrorKind::NotFound => {
            Err(format!("results 파일이 존재하지 않음: {}", path.display()))
        }
        Err(e) => Err(format!("results 파일 확인 실패: {e}")),
    }
}

/// 파일이 이미 존재하고 내용이 있으면 헤더를 덮어쓰지 않음
pub fn write_header_tsv(path: &Path) -> Result<(), String> {
    writable_results_file(path)?;

    if is_real_file(path) {
        let mut content = String::new();
        File::open(path)
            .map_err(|e| format!("results 파일 열기 실패: {e}"))?
            .read_to_string(&mut content)
            .map_err(|e| format!("results 파일 읽기 실패: {e}"))?;
        if !content.trim().is_empty() {
            // 기존 결과 있으면 덮어쓰지 않음
            return Ok(());
        }
    }

    let mut file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(path)
        .map_err(|e| format!("results 파일 생성 실패: {e}"))?;
    file.write_all(TSV_HEADER.as_bytes())
        .map_err(|e| format!("header 작성 실패: {e}"))?;
    Ok(())
}

/// 결과를 TSV에 한 줄 추가. 파일이 없으면 header 자동 생성.
pub fn append_result_tsv(path: &Path, result: &HarnessResult) -> Result<(), String> {
    if !path_exists_no_follow(path) {
        write_header_tsv(path)?;
    } else {
        writable_results_file(path)?;
    }
    let scope_violations = if result.scope_violations.is_empty() {
        "none".to_string()
    } else {
        result.scope_violations.join(&VIOLATION_SEP.to_string())
    };

    let line = format!(
        "{}\t{}\t{}\t{:.6}\t{}\t{}\t{}\t{}\n",
        result.iteration,
        result.commit_sha,
        result.verdict,
        result.metric_value,
        guard_summary(&result.guard_results),
        result.timestamp,
        scope_violations,
        result.seal_intact,
    );

    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|e| format!("results 파일 열기 실패: {e}"))?;
    file.write_all(line.as_bytes())
        .map_err(|e| format!("results 작성 실패: {e}"))?;
    Ok(())
}

/// TSV 파일에서 결과 목록 로드
pub fn load_results_tsv(path: &Path) -> Result<Vec<HarnessResult>, String> {
    existing_results_file(path)?;
    let content = fs::read_to_string(path).map_err(|e| format!("results 파일 읽기 실패: {e}"))?;

    let mut results = Vec::new();
    for line in content.lines().skip(1) {
        if line.trim().is_empty() {
            continue;
        }
        let fields: Vec<&str> = line.split('\t').collect();
        if fields.len() < 8 {
            continue;
        }

        let metric_value = fields[3].parse::<f64>().unwrap_or(0.0);
        let seal_intact = fields[7].parse::<bool>().unwrap_or(false);
        let scope_violations = if fields[6] == "none" {
            vec![]
        } else {
            fields[6].split(VIOLATION_SEP).map(String::from).collect()
        };

        let guard_results = parse_guards(fields[4]);

        results.push(HarnessResult {
            iteration: fields[0].parse().unwrap_or(0),
            commit_sha: fields[1].to_string(),
            verdict: fields[2].to_string(),
            metric_value,
            guard_results,
            timestamp: fields[5].to_string(),
            scope_violations,
            seal_intact,
        });
    }
    Ok(results)
}

/// 결과를 JSONL에 한 줄 추가 (sponte/results.rs 패턴)
pub fn append_result_jsonl(path: &Path, result: &HarnessResult) -> Result<(), String> {
    writable_results_file(path)?;
    let json = serde_json::to_string(result).map_err(|e| format!("results 직렬화 실패: {e}"))?;
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|e| format!("results 파일 열기 실패: {e}"))?;
    writeln!(file, "{json}").map_err(|e| format!("results 작성 실패: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_result(iteration: u32, verdict: &str) -> HarnessResult {
        HarnessResult {
            iteration,
            commit_sha: "abc123def456789".to_string(),
            verdict: verdict.to_string(),
            metric_value: 42.5,
            guard_results: vec![GuardCheck {
                name: "test".to_string(),
                value: 1.0,
                passed: true,
            }],
            timestamp: "2026-04-20T12:00:00Z".to_string(),
            scope_violations: vec![],
            seal_intact: true,
        }
    }

    #[test]
    fn test_tsv_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("results.tsv");

        write_header_tsv(&path).unwrap();
        append_result_tsv(&path, &sample_result(1, "KEEP")).unwrap();
        append_result_tsv(&path, &sample_result(2, "DISCARD")).unwrap();

        let results = load_results_tsv(&path).unwrap();
        assert_eq!(results.len(), 2);
        assert_eq!(results[0].iteration, 1);
        assert_eq!(results[0].verdict, "KEEP");
        assert_eq!(results[0].guard_results[0].value, 1.0);
        assert_eq!(results[0].guard_results[0].passed, true);
        assert_eq!(results[1].iteration, 2);
        assert_eq!(results[1].verdict, "DISCARD");
    }

    #[test]
    fn test_jsonl_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("results.jsonl");

        let r1 = sample_result(1, "KEEP");
        append_result_jsonl(&path, &r1).unwrap();

        let content = fs::read_to_string(&path).unwrap();
        let parsed: HarnessResult = serde_json::from_str(content.trim()).unwrap();
        assert_eq!(parsed.iteration, 1);
        assert_eq!(parsed.verdict, "KEEP");
        assert_eq!(parsed.guard_results[0].value, 1.0);
    }

    #[test]
    fn test_scope_violations_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("results.tsv");

        let mut r = sample_result(3, "CRASH");
        r.scope_violations = vec!["src/main.rs".to_string(), "Cargo.toml".to_string()];

        write_header_tsv(&path).unwrap();
        append_result_tsv(&path, &r).unwrap();

        let results = load_results_tsv(&path).unwrap();
        assert_eq!(
            results[0].scope_violations,
            vec!["src/main.rs", "Cargo.toml"]
        );
    }

    #[test]
    fn test_write_header_idempotent() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("results.tsv");

        write_header_tsv(&path).unwrap();
        append_result_tsv(&path, &sample_result(1, "KEEP")).unwrap();

        // 두 번째 호출해도 기존 결과 보존
        write_header_tsv(&path).unwrap();
        append_result_tsv(&path, &sample_result(2, "DISCARD")).unwrap();

        let results = load_results_tsv(&path).unwrap();
        assert_eq!(results.len(), 2);
    }

    #[cfg(unix)]
    #[test]
    fn results_tsv_rejects_symlinked_result_file() {
        let dir = tempfile::tempdir().unwrap();
        let outside = tempfile::NamedTempFile::new().unwrap();
        fs::write(outside.path(), TSV_HEADER).unwrap();
        let path = dir.path().join("results.tsv");
        std::os::unix::fs::symlink(outside.path(), &path).unwrap();

        assert!(write_header_tsv(&path).is_err());
        assert!(append_result_tsv(&path, &sample_result(1, "KEEP")).is_err());
        assert!(load_results_tsv(&path).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn results_jsonl_rejects_symlinked_result_file() {
        let dir = tempfile::tempdir().unwrap();
        let outside = tempfile::NamedTempFile::new().unwrap();
        let path = dir.path().join("results.jsonl");
        std::os::unix::fs::symlink(outside.path(), &path).unwrap();

        assert!(append_result_jsonl(&path, &sample_result(1, "KEEP")).is_err());
    }
}
