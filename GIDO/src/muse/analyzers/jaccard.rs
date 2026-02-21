//! Jaccard Similarity Analyzer
//!
//! 프롬프트 클러스터링을 위한 Jaccard 유사도 계산

use super::{Analyzer, AnalyzerResult};
use std::collections::{HashMap, HashSet};

/// 토크나이저
pub struct Tokenizer;

impl Tokenizer {
    /// 텍스트를 토큰으로 분리 (소문자, 알파벳/숫자만)
    pub fn tokenize(text: &str) -> HashSet<String> {
        text.to_lowercase()
            .split_whitespace()
            .map(|word| {
                // 알파벳/숫자만 추출
                word.chars()
                    .filter(|c| c.is_alphanumeric())
                    .collect::<String>()
            })
            .filter(|word| word.len() >= 3)
            .collect()
    }
}

/// Jaccard 유사도 분석기
pub struct JaccardAnalyzer {
    /// 클러스터링 임계값 (0.0 ~ 1.0)
    threshold: f64,
}

impl JaccardAnalyzer {
    /// 새 분석기 생성
    pub fn new(threshold: f64) -> Self {
        assert!(
            (0.0..=1.0).contains(&threshold),
            "threshold must be 0.0 ~ 1.0"
        );
        Self { threshold }
    }

    /// 두 텍스트 간 Jaccard 유사도 계산
    /// J(A,B) = |A ∩ B| / |A ∪ B|
    pub fn similarity(text1: &str, text2: &str) -> f64 {
        let tokens1 = Tokenizer::tokenize(text1);
        let tokens2 = Tokenizer::tokenize(text2);

        if tokens1.is_empty() && tokens2.is_empty() {
            return 1.0;
        }

        let intersection = tokens1.intersection(&tokens2).count();
        let union = tokens1.union(&tokens2).count();

        if union == 0 {
            return 0.0;
        }

        intersection as f64 / union as f64
    }

    /// 프롬프트 클러스터링
    pub fn cluster(&self, prompts: &[(&str, &str)]) -> HashMap<String, Vec<String>> {
        let mut clusters: HashMap<String, Vec<String>> = HashMap::new();
        let mut assigned = HashSet::new();

        for (i, (id_i, prompt_i)) in prompts.iter().enumerate() {
            if assigned.contains(*id_i) {
                continue;
            }

            let cluster_id = format!("cluster-{}", i);
            let mut cluster = vec![(*id_i).to_string()];
            assigned.insert(*id_i);

            // 유사한 프롬프트 찾기
            for (id_j, prompt_j) in prompts.iter().skip(i + 1) {
                if !assigned.contains(*id_j) {
                    let sim = Self::similarity(prompt_i, prompt_j);
                    if sim >= self.threshold {
                        cluster.push((*id_j).to_string());
                        assigned.insert(*id_j);
                    }
                }
            }

            clusters.insert(cluster_id, cluster);
        }

        clusters
    }
}

impl Default for JaccardAnalyzer {
    fn default() -> Self {
        Self::new(0.4) // 기본 임계값 0.4 (낮은 단어 중복 허용)
    }
}

impl Analyzer for JaccardAnalyzer {
    fn analyze(&self, data: &serde_json::Value) -> Vec<AnalyzerResult> {
        let mut results = Vec::new();

        // observations 배열 추출
        let observations = match data.as_array() {
            Some(arr) => arr,
            None => return results,
        };

        // 패턴 데이터 추출 (observations/instincts 포맷 지원)
        // pattern + trigger + domain을 조합해서 유사도 계산
        let mut patterns: Vec<(String, String)> = Vec::new();
        for obs in observations {
            let id = obs
                .get("id")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown")
                .to_string();

            // 새 포맷: pattern + trigger + domain
            if let (Some(pattern), Some(trigger)) = (
                obs.get("pattern").and_then(|v| v.as_str()),
                obs.get("trigger").and_then(|v| v.as_str()),
            ) {
                let domain = obs.get("domain").and_then(|v| v.as_str()).unwrap_or("");
                // pattern + trigger + domain 조합으로 유사도 계산
                let combined = format!("{} {} {}", pattern, trigger, domain);
                patterns.push((id, combined));
            }
            // 레거시 포맷: event_type + data.prompt
            else if let Some(event_type) = obs.get("event_type").and_then(|v| v.as_str()) {
                if event_type == "UserPromptSubmit" {
                    if let Some(prompt) = obs
                        .get("data")
                        .and_then(|d| d.get("prompt"))
                        .and_then(|p| p.as_str())
                    {
                        patterns.push((id.to_string(), prompt.to_string()));
                    }
                }
            }
        }

        // 클러스터링 (String → &str 변환)
        let pattern_refs: Vec<(&str, &str)> = patterns
            .iter()
            .map(|(id, text)| (id.as_str(), text.as_str()))
            .collect();
        let clusters = self.cluster(&pattern_refs);

        // 결과 생성
        for (cluster_id, ids) in clusters {
            if ids.len() >= 2 {
                // 2개 이상의 항목이 있는 클러스터만 패턴으로 간주
                let confidence = (ids.len() as f64 / patterns.len() as f64).min(1.0);
                results.push(AnalyzerResult::PatternDetected {
                    pattern_id: cluster_id,
                    confidence,
                    description: format!("Similar patterns cluster ({} items)", ids.len()),
                });
            }
        }

        results
    }

    fn name(&self) -> &str {
        "JaccardAnalyzer"
    }
}
