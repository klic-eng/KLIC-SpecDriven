use super::types::*;
use chrono::Utc;
use std::collections::HashMap;

/// Threshold percentage required to unlock the next layer.
const UNLOCK_THRESHOLD: f64 = 70.0;

/// Analyzes a spec's requirements against the 6-layer Diotima ladder.
pub struct DiotimaAnalyzer;

impl DiotimaAnalyzer {
    /// Performs a full Diotima ladder analysis on the given requirements.
    ///
    /// Each requirement is a tuple of (id, priority, is_matched).
    /// Returns a `DiotimaAnalysis` with layer results, deficiencies, and unlock state.
    pub fn analyze(
        spec_name: &str,
        _tier: &str,
        reqs: &[(String, String, bool)],
    ) -> DiotimaAnalysis {
        let mut layer_reqs: HashMap<DiotimaLayer, Vec<(&str, &str, bool)>> = HashMap::new();
        let mut excluded = Vec::new();

        // Classify each requirement into its layer or mark as excluded
        for (id, priority, matched) in reqs {
            match classify_requirement(id) {
                Some(layer) => {
                    layer_reqs
                        .entry(layer)
                        .or_default()
                        .push((id.as_str(), priority.as_str(), *matched));
                }
                None => {
                    excluded.push(id.clone());
                }
            }
        }

        // Build layer results with unlock logic
        let mut layers = Vec::new();
        let mut prev_unlocked = true;

        for layer in DiotimaLayer::all_ordered() {
            let reqs_in_layer = layer_reqs.get(&layer).cloned().unwrap_or_default();
            let is_empty = reqs_in_layer.is_empty();
            let matched_count = reqs_in_layer.iter().filter(|(_, _, m)| *m).count();
            let missing_count = reqs_in_layer.len() - matched_count;
            let match_rate = if is_empty {
                100.0
            } else {
                (matched_count as f64 / reqs_in_layer.len() as f64) * 100.0
            };
            let unlocked = prev_unlocked;
            let requirement_ids: Vec<String> =
                reqs_in_layer.iter().map(|(id, _, _)| id.to_string()).collect();

            layers.push(LayerResult {
                layer,
                match_rate,
                unlocked,
                requirement_ids,
                missing_count,
                matched_count,
                is_empty,
            });

            // Next layer unlocks only if current is unlocked AND meets threshold
            prev_unlocked = unlocked && match_rate >= UNLOCK_THRESHOLD;
        }

        // Determine the current working layer:
        // - First unlocked layer with incomplete match (< 100%), or
        // - Highest unlocked layer if all are complete
        let current_layer = layers
            .iter()
            .find(|l| l.unlocked && l.match_rate < 100.0)
            .map(|l| l.layer)
            .or_else(|| {
                layers
                    .iter()
                    .filter(|l| l.unlocked)
                    .last()
                    .map(|l| l.layer)
            });

        // Generate deficiencies for unmatched requirements
        let mut deficiencies = Vec::new();
        for (id, priority, matched) in reqs {
            if !matched {
                if let Some(layer) = classify_requirement(id) {
                    let severity = match priority.as_str() {
                        "MUST" | "SHALL" => DeficiencySeverity::Must,
                        "SHOULD" => DeficiencySeverity::Should,
                        _ => DeficiencySeverity::May,
                    };
                    deficiencies.push(Deficiency {
                        id: format!("DEF-{}", id),
                        layer,
                        category: id.split('-').take(2).collect::<Vec<_>>().join("-"),
                        description: format!("{} 미구현", id),
                        severity,
                        status: DeficiencyStatus::NewlyDiscovered,
                        discovered_at: Utc::now(),
                        resolved_at: None,
                    });
                }
            }
        }

        DiotimaAnalysis {
            spec_name: spec_name.to_string(),
            current_layer,
            layers,
            deficiencies,
            timestamp: Utc::now(),
            excluded_requirements: excluded,
        }
    }
}
