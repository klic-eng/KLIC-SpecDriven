use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Insight {
    pub source_track: String,
    pub target_track: String,
    pub source_round: String,
    pub description: String,
    pub relevance: f64, // 0.0 ~ 1.0
}

/// Extract cross-track insights from one track's confirmed facts.
/// Simple heuristic: facts mentioning architectural patterns or module-level changes
/// may be relevant to the other track.
pub fn extract_insights(
    confirmed_facts: &[String],
    source_track: &str,
    target_track: &str,
) -> Vec<Insight> {
    let cross_track_keywords = [
        "모듈",
        "분리",
        "구조",
        "패턴",
        "아키텍처",
        "인터페이스",
        "module",
        "separate",
        "structure",
        "pattern",
        "architecture",
        "interface",
    ];

    confirmed_facts
        .iter()
        .filter_map(|fact| {
            let is_relevant = cross_track_keywords
                .iter()
                .any(|kw| fact.to_lowercase().contains(kw));

            if is_relevant {
                // Extract round tag
                let round = fact
                    .split(']')
                    .next()
                    .and_then(|s| s.strip_prefix('['))
                    .unwrap_or("?")
                    .to_string();

                Some(Insight {
                    source_track: source_track.to_string(),
                    target_track: target_track.to_string(),
                    source_round: round,
                    description: format!("{source_track} 트랙에서 발견: {fact}"),
                    relevance: 0.5, // default; could be refined
                })
            } else {
                None
            }
        })
        .collect()
}

pub fn append_insight(path: &Path, insight: &Insight) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("cross_track 디렉토리 생성 실패: {e}"))?;
    }

    let json = serde_json::to_string(insight).map_err(|e| format!("insight 직렬화 실패: {e}"))?;

    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|e| format!("insights 파일 열기 실패: {e}"))?;

    writeln!(file, "{json}").map_err(|e| format!("insights 쓰기 실패: {e}"))?;

    Ok(())
}

pub fn load_insights(path: &Path) -> Result<Vec<Insight>, String> {
    if !path.exists() {
        return Ok(vec![]);
    }

    let content = fs::read_to_string(path).map_err(|e| format!("insights 읽기 실패: {e}"))?;

    content
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str(line).map_err(|e| format!("insight 파싱 실패: {e}")))
        .collect()
}
