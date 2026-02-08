//! GSP (Sequential Pattern) Analyzer
//! Placeholder for Task 3

use super::Analyzer;

pub struct GspAnalyzer {
    min_support: usize,
}

impl GspAnalyzer {
    pub fn new(min_support: usize) -> Self {
        Self { min_support }
    }
}

impl Default for GspAnalyzer {
    fn default() -> Self {
        Self::new(2)
    }
}

impl Analyzer for GspAnalyzer {
    fn analyze(&self, _data: &serde_json::Value) -> Vec<super::AnalyzerResult> {
        Vec::new()
    }
}
