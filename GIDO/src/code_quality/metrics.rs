// src/code_quality/metrics.rs
use serde::{Deserialize, Serialize};

/// Quality metric categories (TRUST framework)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum QualityMetric {
    /// Test coverage and quality
    Test,
    /// Code complexity and maintainability
    Refactor,
    /// User experience and interface quality
    Usability,
    /// Security vulnerabilities and compliance
    Security,
    /// Time to market and delivery speed
    Time,
}

impl QualityMetric {
    pub fn name(&self) -> &str {
        match self {
            QualityMetric::Test => "Test",
            QualityMetric::Refactor => "Refactor",
            QualityMetric::Usability => "Usability",
            QualityMetric::Security => "Security",
            QualityMetric::Time => "Time",
        }
    }
}

/// Metric value representation
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum MetricValue {
    /// Percentage value (0-100)
    Percentage(f64),
    /// Score value (1-5, 1-10, etc.)
    Score(u8),
}

impl MetricValue {
    /// Convert to percentage (0-100)
    pub fn to_percentage(&self) -> f64 {
        match self {
            MetricValue::Percentage(p) => *p,
            MetricValue::Score(s) => {
                // Assume score is 1-5 scale
                (*s as f64 / 5.0) * 100.0
            }
        }
    }
}

/// TRUST framework quality score
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TRUSTScore {
    pub test: MetricValue,
    pub refactor: MetricValue,
    pub usability: MetricValue,
    pub security: MetricValue,
    pub time: MetricValue,
}

impl TRUSTScore {
    /// Calculate overall quality score (weighted average)
    /// Weights: Test=25%, Refactor=20%, Usability=20%, Security=25%, Time=10%
    pub fn calculate_overall(&self) -> f64 {
        let test_weight = 0.25;
        let refactor_weight = 0.20;
        let usability_weight = 0.20;
        let security_weight = 0.25;
        let time_weight = 0.10;

        self.test.to_percentage() * test_weight
            + self.refactor.to_percentage() * refactor_weight
            + self.usability.to_percentage() * usability_weight
            + self.security.to_percentage() * security_weight
            + self.time.to_percentage() * time_weight
    }

    /// Get individual metric values as a map
    pub fn get_metrics(&self) -> Vec<(QualityMetric, MetricValue)> {
        vec![
            (QualityMetric::Test, self.test),
            (QualityMetric::Refactor, self.refactor),
            (QualityMetric::Usability, self.usability),
            (QualityMetric::Security, self.security),
            (QualityMetric::Time, self.time),
        ]
    }

    /// Get quality grade based on overall score
    pub fn get_grade(&self) -> QualityGrade {
        let overall = self.calculate_overall();
        match overall {
            score if score >= 90.0 => QualityGrade::Excellent,
            score if score >= 80.0 => QualityGrade::Good,
            score if score >= 70.0 => QualityGrade::Fair,
            score if score >= 60.0 => QualityGrade::Poor,
            _ => QualityGrade::Critical,
        }
    }
}

/// Quality grade classification
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum QualityGrade {
    Excellent, // 90-100%
    Good,      // 80-89%
    Fair,      // 70-79%
    Poor,      // 60-69%
    Critical,  // 0-59%
}

impl QualityGrade {
    pub fn as_str(&self) -> &str {
        match self {
            QualityGrade::Excellent => "Excellent",
            QualityGrade::Good => "Good",
            QualityGrade::Fair => "Fair",
            QualityGrade::Poor => "Poor",
            QualityGrade::Critical => "Critical",
        }
    }

    pub fn color(&self) -> &str {
        match self {
            QualityGrade::Excellent => "green",
            QualityGrade::Good => "blue",
            QualityGrade::Fair => "yellow",
            QualityGrade::Poor => "orange",
            QualityGrade::Critical => "red",
        }
    }
}
