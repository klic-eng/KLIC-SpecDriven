//! DeficiencyLearner - Analyzes deficiency event history to generate MUSE instincts.
//!
//! Reads StoredDeficiencyEvents from the store and finds recurring patterns
//! (e.g., "Security layer deficiencies appear in 80% of specs") to generate
//! Instinct structs for the MUSE self-improvement engine.

use super::types::*;
use crate::muse::instincts::{Instinct, InstinctSource};
use std::collections::{HashMap, HashSet};

/// Minimum number of distinct specs that must have deficiencies in a layer
/// before an instinct is generated.
const MIN_SPEC_THRESHOLD: usize = 3;

/// Minimum confidence (ratio of affected specs to total specs) required
/// for instinct generation.
const MIN_CONFIDENCE: f64 = 0.5;

/// Analyzes deficiency event history and generates MUSE instincts for
/// recurring deficiency patterns across specs.
pub struct DeficiencyLearner;

impl DeficiencyLearner {
    pub fn new() -> Self {
        Self
    }

    /// Analyze events and generate instincts for recurring deficiency patterns.
    ///
    /// The algorithm:
    /// 1. Filter to only Discovered events (ignore Resolved/Escalated).
    /// 2. Group by layer, counting distinct specs per layer.
    /// 3. For each layer with >= MIN_SPEC_THRESHOLD specs and confidence >= MIN_CONFIDENCE,
    ///    generate an instinct with the most common category as the recommendation.
    /// 4. Sort results by confidence descending.
    pub fn learn_from_events(&self, events: &[StoredDeficiencyEvent]) -> Vec<Instinct> {
        // Only look at Discovered events
        let discovered: Vec<_> = events
            .iter()
            .filter(|e| matches!(e.event_type, DeficiencyEventType::Discovered))
            .collect();

        if discovered.is_empty() {
            return Vec::new();
        }

        // Count distinct specs per layer
        let mut layer_specs: HashMap<DiotimaLayer, HashSet<String>> = HashMap::new();
        let mut all_specs: HashSet<String> = HashSet::new();

        for event in &discovered {
            layer_specs
                .entry(event.layer)
                .or_default()
                .insert(event.spec_name.clone());
            all_specs.insert(event.spec_name.clone());
        }

        let total_specs = all_specs.len();
        let mut instincts = Vec::new();

        for (layer, specs) in &layer_specs {
            let spec_count = specs.len();
            if spec_count < MIN_SPEC_THRESHOLD {
                continue;
            }

            let confidence = spec_count as f64 / total_specs as f64;
            if confidence < MIN_CONFIDENCE {
                continue;
            }

            // Find the most common category prefix in this layer
            let mut category_counts: HashMap<String, usize> = HashMap::new();
            for event in &discovered {
                if event.layer == *layer {
                    *category_counts
                        .entry(event.deficiency.category.clone())
                        .or_default() += 1;
                }
            }
            let top_category = category_counts
                .iter()
                .max_by_key(|(_, count)| *count)
                .map(|(cat, _)| cat.clone())
                .unwrap_or_default();

            let mut instinct = Instinct::new(
                format!("deficiency-{}", layer.order()),
                "spec-deficiency".to_string(),
                format!(
                    "{}({}) 결핍이 {}개 스펙 중 {}개에서 반복 발견됨 - 새 스펙 작성 시 {} 요구사항을 먼저 포함하세요",
                    layer.label_kr(),
                    top_category,
                    total_specs,
                    spec_count,
                    top_category
                ),
                confidence,
            );
            instinct.occurrences = spec_count;
            instinct.source = InstinctSource::AutoDiscovered;
            instinct.evidence = format!(
                "{}개 스펙에서 Layer {} ({}) 결핍 패턴 발견: {:?}",
                spec_count,
                layer.order(),
                layer.label_kr(),
                specs
            );

            instincts.push(instinct);
        }

        // Sort by confidence descending
        instincts.sort_by(|a, b| {
            b.confidence
                .partial_cmp(&a.confidence)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        instincts
    }
}

impl Default for DeficiencyLearner {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_discovered(
        spec: &str,
        layer: DiotimaLayer,
        category: &str,
    ) -> StoredDeficiencyEvent {
        StoredDeficiencyEvent {
            event_id: format!("evt-{}-{}", spec, layer.order()),
            spec_name: spec.into(),
            event_type: DeficiencyEventType::Discovered,
            deficiency: Deficiency {
                id: format!("DEF-{}-{}", spec, layer.order()),
                layer,
                category: category.into(),
                description: "test deficiency".into(),
                severity: DeficiencySeverity::Must,
                status: DeficiencyStatus::Open,
                discovered_at: chrono::Utc::now(),
                resolved_at: None,
            },
            layer,
            timestamp: chrono::Utc::now(),
            cycle: 1,
        }
    }

    #[test]
    fn test_empty_events_returns_empty() {
        let learner = DeficiencyLearner::new();
        assert!(learner.learn_from_events(&[]).is_empty());
    }

    #[test]
    fn test_below_threshold_returns_empty() {
        let events = vec![
            make_discovered("spec-1", DiotimaLayer::Security, "G-SER"),
            make_discovered("spec-2", DiotimaLayer::Security, "G-SER"),
        ];
        let learner = DeficiencyLearner::new();
        assert!(learner.learn_from_events(&events).is_empty());
    }

    #[test]
    fn test_default_trait() {
        let learner = DeficiencyLearner::default();
        assert!(learner.learn_from_events(&[]).is_empty());
    }
}
