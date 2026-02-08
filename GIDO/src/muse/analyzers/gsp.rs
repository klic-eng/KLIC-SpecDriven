//! GSP (Generalized Sequential Pattern) Analyzer
//!
//! 툴 호출 시퀀스에서 반복 패턴을 마이닝

use super::{Analyzer, AnalyzerResult};
use std::collections::HashMap;

/// 시퀀스 (순서 있는 아이템 집합)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Sequence {
    items: Vec<String>,
}

impl Sequence {
    /// 새 시퀀스 생성
    pub fn new(items: Vec<String>) -> Self {
        Self { items }
    }

    /// 시퀀스 길이
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// 비어있는지 확인
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// 아이템 포함 확인
    pub fn contains(&self, item: &str) -> bool {
        self.items.iter().any(|i| i == item)
    }

    /// 부분 시퀀스 확인 (contains subsequence)
    pub fn contains_subsequence(&self, other: &Sequence) -> bool {
        if other.is_empty() {
            return true;
        }

        let mut other_idx = 0;
        for item in &self.items {
            if other_idx < other.items.len() && item == &other.items[other_idx] {
                other_idx += 1;
            }
        }

        other_idx == other.items.len()
    }

    /// 반복자
    pub fn iter(&self) -> impl Iterator<Item = &String> {
        self.items.iter()
    }
}

/// GSP 분석기
pub struct GspAnalyzer {
    /// 최소 지지도 (minimum support)
    min_support: usize,
}

impl GspAnalyzer {
    /// 새 분석기 생성
    pub fn new(min_support: usize) -> Self {
        assert!(min_support > 0, "min_support must be > 0");
        Self { min_support }
    }

    /// 패턴의 지지도 계산 (패턴을 포함하는 시퀀스 수)
    pub fn support_count(&self, pattern: &Sequence, database: &[Sequence]) -> usize {
        database
            .iter()
            .filter(|seq| seq.contains_subsequence(pattern))
            .count()
    }

    /// 빈번한 1-시퀀스 찾기 (길이 1인 패턴)
    pub fn find_frequent_1_sequences(&self, database: &[Sequence]) -> Vec<String> {
        let mut item_counts: HashMap<String, usize> = HashMap::new();

        // 각 아이템의 빈도 계산
        for seq in database {
            for item in seq.iter() {
                *item_counts.entry(item.clone()).or_insert(0) += 1;
            }
        }

        // 최소 지지도 이상인 아이템 반환
        item_counts
            .into_iter()
            .filter(|(_, count)| *count >= self.min_support)
            .map(|(item, _)| item)
            .collect()
    }

    /// 빈번한 시퀀스 패턴 찾기 (간단 구현: 2-시퀀스까지)
    pub fn mine_patterns(&self, database: &[Sequence]) -> Vec<Sequence> {
        let mut patterns = Vec::new();

        // 1-시퀀스
        let frequent_1 = self.find_frequent_1_sequences(database);
        for item in &frequent_1 {
            patterns.push(Sequence::new(vec![item.clone()]));
        }

        // 2-시퀀스 (간단 구현)
        for i in 0..frequent_1.len() {
            for j in (i + 1)..frequent_1.len() {
                let candidate = Sequence::new(vec![
                    frequent_1[i].clone(),
                    frequent_1[j].clone(),
                ]);

                if self.support_count(&candidate, database) >= self.min_support {
                    patterns.push(candidate);
                }
            }
        }

        patterns
    }

    /// observations에서 툴 시퀀스 추출
    pub fn extract_tool_sequences(&self, observations: &[serde_json::Value]) -> Vec<Sequence> {
        let mut sequences = Vec::new();
        let mut current_sequence = Vec::new();
        let mut last_id: Option<String> = None;

        for obs in observations {
            // 세션 ID 추출 (있는 경우)
            let session_id = obs.get("session_id")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());

            // 새 세션이면 이전 시퀀스 저장
            if let (Some(last), Some(current)) = (&last_id, &session_id) {
                if last != current {
                    if !current_sequence.is_empty() {
                        sequences.push(Sequence::new(current_sequence.clone()));
                        current_sequence.clear();
                    }
                }
            }

            // 툴 이름 추출
            if let Some(tool) = obs.get("data")
                .and_then(|d| d.get("tool"))
                .and_then(|t| t.as_str())
            {
                current_sequence.push(tool.to_string());
            }

            last_id = session_id;
        }

        // 마지막 시퀀스 추가
        if !current_sequence.is_empty() {
            sequences.push(Sequence::new(current_sequence));
        }

        sequences
    }
}

impl Default for GspAnalyzer {
    fn default() -> Self {
        Self::new(2) // 기본 최소 지지도 2
    }
}

impl Analyzer for GspAnalyzer {
    fn analyze(&self, data: &serde_json::Value) -> Vec<AnalyzerResult> {
        let mut results = Vec::new();

        // observations 배열 추출
        let observations = match data.as_array() {
            Some(arr) => arr,
            None => return results,
        };

        // 툴 시퀀스 추출
        let sequences = self.extract_tool_sequences(observations);

        if sequences.is_empty() {
            return results;
        }

        // 패턴 마이닝
        let patterns = self.mine_patterns(&sequences);

        // 결과 생성 (길이 2 이상만)
        for pattern in patterns {
            if pattern.len() >= 2 {
                let steps = pattern.items.clone();
                let frequency = self.support_count(&pattern, &sequences);

                results.push(AnalyzerResult::SequencePattern {
                    sequence_id: format!("seq-{}", uuid::Uuid::new_v4()),
                    steps,
                    frequency,
                });
            }
        }

        results
    }

    fn name(&self) -> &str {
        "GspAnalyzer"
    }
}
