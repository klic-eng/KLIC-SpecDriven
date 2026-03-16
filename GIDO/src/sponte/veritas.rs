use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Verdict {
    Keep,
    Discard,
    Crash,
}

impl Verdict {
    pub fn as_str(&self) -> &'static str {
        match self {
            Verdict::Keep => "KEEP",
            Verdict::Discard => "DISCARD",
            Verdict::Crash => "CRASH",
        }
    }
}

/// keep_threshold=0.0 means "any strict improvement keeps."
/// keep_threshold=0.05 means "5% or more improvement required."
/// best=None means no baseline yet (first round -> always Keep).
pub fn judge(
    best: Option<f64>,
    current: f64,
    direction: &str,
    keep_threshold: f64,
) -> Verdict {
    let best = match best {
        Some(b) => b,
        None => return Verdict::Keep, // first round, no baseline
    };

    if best == 0.0 && direction == "lower_is_better" {
        // Already at zero (ideal for lower_is_better) -- can't improve
        return Verdict::Discard;
    }

    let improvement_ratio = match direction {
        "lower_is_better" => if best != 0.0 { (best - current) / best.abs() } else { 0.0 },
        "higher_is_better" => if best != 0.0 { (current - best) / best.abs() } else { 0.0 },
        _ => return Verdict::Discard,
    };

    // Strict greater-than: threshold=0.0 requires actual improvement (not noise)
    if improvement_ratio > keep_threshold {
        Verdict::Keep
    } else {
        Verdict::Discard
    }
}
