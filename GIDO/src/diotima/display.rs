use super::types::*;

/// Renders a DiotimaAnalysis as a colored ladder string for terminal output.
pub fn render_ladder(analysis: &DiotimaAnalysis) -> String {
    let mut lines = Vec::new();

    lines.push(format!("📊 디오티마 사다리: {}", analysis.spec_name));
    lines.push("━".repeat(45));

    // Render layers in reverse order (top to bottom = compliance to functional)
    for layer_result in analysis.layers.iter().rev() {
        let label = layer_result.layer.label_kr();

        let status = if !layer_result.unlocked {
            "⬜ 잠김".to_string()
        } else if layer_result.is_empty {
            "🟢 100% (빈 레이어)".to_string()
        } else if layer_result.match_rate >= 90.0 {
            format!("🟢 {:.0}%", layer_result.match_rate)
        } else if layer_result.match_rate >= 70.0 {
            format!("🟡 {:.0}%", layer_result.match_rate)
        } else {
            format!("🔴 {:.0}%", layer_result.match_rate)
        };

        lines.push(format!(
            "  Layer {}: {:16} {}",
            layer_result.layer.order(),
            label,
            status
        ));
    }

    // Open deficiencies summary
    let open_defs: Vec<_> = analysis
        .deficiencies
        .iter()
        .filter(|d| matches!(d.status, DeficiencyStatus::Open | DeficiencyStatus::NewlyDiscovered))
        .collect();

    if !open_defs.is_empty() {
        lines.push(String::new());
        lines.push(format!("🔍 결핍 {}건:", open_defs.len()));
        for def in open_defs.iter().take(10) {
            let severity = match def.severity {
                DeficiencySeverity::Must => "MUST",
                DeficiencySeverity::Should => "SHOULD",
                DeficiencySeverity::May => "MAY",
            };
            lines.push(format!("  ❌ [{}] {} ({})", severity, def.id, def.description));
        }
        if open_defs.len() > 10 {
            lines.push(format!("  ... 외 {}건", open_defs.len() - 10));
        }
    }

    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    #[test]
    fn test_render_ladder_basic() {
        let analysis = DiotimaAnalysis {
            spec_name: "test-spec".into(),
            current_layer: Some(DiotimaLayer::Functional),
            layers: vec![
                LayerResult {
                    layer: DiotimaLayer::Functional,
                    match_rate: 85.0,
                    unlocked: true,
                    requirement_ids: vec!["G-SFR-001".into()],
                    missing_count: 1,
                    matched_count: 2,
                    is_empty: false,
                },
                LayerResult {
                    layer: DiotimaLayer::Data,
                    match_rate: 100.0,
                    unlocked: true,
                    requirement_ids: vec![],
                    missing_count: 0,
                    matched_count: 0,
                    is_empty: true,
                },
                LayerResult {
                    layer: DiotimaLayer::NonFunctional,
                    match_rate: 0.0,
                    unlocked: true,
                    requirement_ids: vec![],
                    missing_count: 0,
                    matched_count: 0,
                    is_empty: true,
                },
                LayerResult {
                    layer: DiotimaLayer::Security,
                    match_rate: 0.0,
                    unlocked: true,
                    requirement_ids: vec![],
                    missing_count: 0,
                    matched_count: 0,
                    is_empty: true,
                },
                LayerResult {
                    layer: DiotimaLayer::Verification,
                    match_rate: 0.0,
                    unlocked: true,
                    requirement_ids: vec![],
                    missing_count: 0,
                    matched_count: 0,
                    is_empty: true,
                },
                LayerResult {
                    layer: DiotimaLayer::Compliance,
                    match_rate: 0.0,
                    unlocked: true,
                    requirement_ids: vec![],
                    missing_count: 0,
                    matched_count: 0,
                    is_empty: true,
                },
            ],
            deficiencies: vec![],
            timestamp: Utc::now(),
            excluded_requirements: vec![],
        };

        let output = render_ladder(&analysis);
        assert!(output.contains("디오티마 사다리"));
        assert!(output.contains("Layer 0"));
        assert!(output.contains("🟡 85%")); // 70-89% range
        assert!(output.contains("🟢 100% (빈 레이어)"));
    }

    #[test]
    fn test_render_ladder_with_deficiencies() {
        let analysis = DiotimaAnalysis {
            spec_name: "def-test".into(),
            current_layer: Some(DiotimaLayer::Functional),
            layers: DiotimaLayer::all_ordered()
                .into_iter()
                .map(|l| LayerResult {
                    layer: l,
                    match_rate: 50.0,
                    unlocked: l.order() == 0,
                    requirement_ids: vec![],
                    missing_count: 1,
                    matched_count: 1,
                    is_empty: false,
                })
                .collect(),
            deficiencies: vec![Deficiency {
                id: "DEF-G-SFR-001".into(),
                layer: DiotimaLayer::Functional,
                category: "G-SFR".into(),
                description: "기능 미구현".into(),
                severity: DeficiencySeverity::Must,
                status: DeficiencyStatus::Open,
                discovered_at: Utc::now(),
                resolved_at: None,
            }],
            timestamp: Utc::now(),
            excluded_requirements: vec![],
        };

        let output = render_ladder(&analysis);
        assert!(output.contains("결핍 1건"));
        assert!(output.contains("DEF-G-SFR-001"));
    }
}
