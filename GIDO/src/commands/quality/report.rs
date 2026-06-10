// src/commands/quality/report.rs
//! 품질 리포트 생성 모듈
//!
//! TRUST10 분석 결과를 다양한 포맷(JSON/Markdown/HTML/PDF)으로 출력

use crate::analyzers::spec_trust10::SpecTrust10Analyzer;
use chrono::Local;
use serde::{Deserialize, Serialize};
use std::fs;

/// 리포트 포맷
#[derive(Debug, Clone, Copy)]
pub enum ReportFormat {
    Json,
    Markdown,
    Html,
    Pdf,
}

impl std::str::FromStr for ReportFormat {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "json" => Ok(ReportFormat::Json),
            "markdown" | "md" => Ok(ReportFormat::Markdown),
            "html" => Ok(ReportFormat::Html),
            "pdf" => Ok(ReportFormat::Pdf),
            _ => Err(format!("지원하지 않는 포맷: {}", s)),
        }
    }
}

/// 품질 리포트 데이터
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QualityReport {
    pub generated_at: String,
    pub summary: ReportSummary,
    pub trust10_scores: Trust10Scores,
    pub violations: Vec<ViolationItem>,
    pub recommendations: Vec<String>,
    pub analyzed_specs: Vec<SpecSummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportSummary {
    pub total_specs: usize,
    pub overall_score: f64,
    pub total_violations: usize,
    pub critical_issues: usize,
    pub high_issues: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trust10Scores {
    pub traceability: f64,
    pub tested: f64,
    pub rapid: f64,
    pub readable: f64,
    pub user_centric: f64,
    pub unified: f64,
    pub standard: f64,
    pub secured: f64,
    pub test_driven: f64,
    pub trackable: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ViolationItem {
    pub spec_id: String,
    pub rule_id: String,
    pub severity: String,
    pub message: String,
    pub location: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpecSummary {
    pub spec_id: String,
    pub title: String,
    pub trust10_score: f64,
    pub violation_count: usize,
}

/// 품질 리포트 생성기
pub struct QualityReportGenerator {
    specs_dir: std::path::PathBuf,
}

impl QualityReportGenerator {
    pub fn new(specs_dir: std::path::PathBuf) -> Self {
        Self { specs_dir }
    }

    /// 분석 실행 및 리포트 생성
    pub fn generate(&self) -> Result<QualityReport, String> {
        let mut analyzed_specs = Vec::new();
        let mut total_traceability = 0.0;
        let mut total_tested = 0.0;
        let mut total_rapid = 0.0;
        let mut total_readable = 0.0;
        let mut total_user_centric = 0.0;
        let mut total_unified = 0.0;
        let mut total_standard = 0.0;
        let mut total_secured = 0.0;
        let mut total_test_driven = 0.0;
        let mut total_trackable = 0.0;
        let mut spec_count = 0;

        // 모든 스펙 분석
        if self.specs_dir.exists() {
            for entry in
                fs::read_dir(&self.specs_dir).map_err(|e| format!("디렉토리 읽기 실패: {}", e))?
            {
                let entry = entry.map_err(|e| format!("엔트리 읽기 실패: {}", e))?;
                let path = entry.path();

                if path.is_dir() && path.join("requirements.md").exists() {
                    let analyzer = SpecTrust10Analyzer::new(path.clone());
                    let analysis = analyzer.analyze();

                    let spec_id = path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("unknown")
                        .to_string();

                    let title = fs::read_to_string(path.join("requirements.md"))
                        .ok()
                        .and_then(|c| {
                            c.lines()
                                .next()
                                .and_then(|l| l.strip_prefix("# "))
                                .map(str::to_string)
                        })
                        .unwrap_or_else(|| spec_id.clone());

                    let score = (analysis.traceability
                        + analysis.tested
                        + analysis.rapid
                        + analysis.readable
                        + analysis.user_centric
                        + analysis.unified
                        + analysis.standard
                        + analysis.secured
                        + analysis.test_driven
                        + analysis.trackable)
                        / 10.0;

                    analyzed_specs.push(SpecSummary {
                        spec_id: spec_id.clone(),
                        title,
                        trust10_score: score,
                        violation_count: 0,
                    });

                    total_traceability += analysis.traceability;
                    total_tested += analysis.tested;
                    total_rapid += analysis.rapid;
                    total_readable += analysis.readable;
                    total_user_centric += analysis.user_centric;
                    total_unified += analysis.unified;
                    total_standard += analysis.standard;
                    total_secured += analysis.secured;
                    total_test_driven += analysis.test_driven;
                    total_trackable += analysis.trackable;
                    spec_count += 1;
                }
            }
        }

        let (
            avg_traceability,
            avg_tested,
            avg_rapid,
            avg_readable,
            avg_user_centric,
            avg_unified,
            avg_standard,
            avg_secured,
            avg_test_driven,
            avg_trackable,
        ) = if spec_count > 0 {
            (
                total_traceability / spec_count as f64,
                total_tested / spec_count as f64,
                total_rapid / spec_count as f64,
                total_readable / spec_count as f64,
                total_user_centric / spec_count as f64,
                total_unified / spec_count as f64,
                total_standard / spec_count as f64,
                total_secured / spec_count as f64,
                total_test_driven / spec_count as f64,
                total_trackable / spec_count as f64,
            )
        } else {
            (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0)
        };

        let overall_score = (avg_traceability
            + avg_tested
            + avg_rapid
            + avg_readable
            + avg_user_centric
            + avg_unified
            + avg_standard
            + avg_secured
            + avg_test_driven
            + avg_trackable)
            / 10.0;

        let recommendations = Self::generate_recommendations(&Trust10Scores {
            traceability: avg_traceability,
            tested: avg_tested,
            rapid: avg_rapid,
            readable: avg_readable,
            user_centric: avg_user_centric,
            unified: avg_unified,
            standard: avg_standard,
            secured: avg_secured,
            test_driven: avg_test_driven,
            trackable: avg_trackable,
        });

        Ok(QualityReport {
            generated_at: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
            summary: ReportSummary {
                total_specs: spec_count,
                overall_score,
                total_violations: 0,
                critical_issues: 0,
                high_issues: 0,
            },
            trust10_scores: Trust10Scores {
                traceability: avg_traceability,
                tested: avg_tested,
                rapid: avg_rapid,
                readable: avg_readable,
                user_centric: avg_user_centric,
                unified: avg_unified,
                standard: avg_standard,
                secured: avg_secured,
                test_driven: avg_test_driven,
                trackable: avg_trackable,
            },
            violations: vec![],
            recommendations,
            analyzed_specs,
        })
    }

    fn generate_recommendations(scores: &Trust10Scores) -> Vec<String> {
        let mut recommendations = Vec::new();

        if scores.traceability < 50.0 {
            recommendations
                .push("추적성 향상: 요구사항 ID를 코드에 명시적으로 매핑하세요".to_string());
        }
        if scores.tested < 50.0 {
            recommendations
                .push("테스트 커버리지: 모든 요구사항에 대한 테스트를 작성하세요".to_string());
        }
        if scores.secured < 50.0 {
            recommendations.push("보안 강화: G-SER-* 보안 요구사항을 정의하세요".to_string());
        }
        if scores.readable < 50.0 {
            recommendations
                .push("가독성 개선: EARS 형식으로 요구사항을 명확히 작성하세요".to_string());
        }
        if scores.unified < 50.0 {
            recommendations
                .push("통일성 확보: 템플릿을 사용하여 일관된 구조를 유지하세요".to_string());
        }

        if recommendations.is_empty() {
            recommendations.push("품질이 양호합니다. 현재 수준을 유지하세요.".to_string());
        }

        recommendations
    }
}

/// JSON 포맷으로 변환
pub fn to_json(report: &QualityReport) -> Result<String, String> {
    serde_json::to_string_pretty(report).map_err(|e| format!("JSON 변환 실패: {}", e))
}

fn json_string<T: Serialize>(value: &T) -> Result<String, String> {
    serde_json::to_string(value).map_err(|e| format!("JSON 변환 실패: {}", e))
}

/// Markdown 포맷으로 변환
pub fn to_markdown(report: &QualityReport) -> String {
    let mut md = String::new();

    md.push_str("# 📊 GIDO 품질 리포트\n\n");
    md.push_str(&format!("**생성일**: {}\n\n", report.generated_at));

    md.push_str("## 📈 요약\n\n");
    md.push_str(&format!(
        "- **전체 스펙**: {}개\n",
        report.summary.total_specs
    ));
    md.push_str(&format!(
        "- **종합 점수**: {:.1}/100\n",
        report.summary.overall_score
    ));
    md.push_str(&format!(
        "- **총 위반 사항**: {}건\n\n",
        report.summary.total_violations
    ));

    md.push_str("## 🎯 TRUST+ 5 점수\n\n");
    md.push_str("| 항목 | 점수 | 상태 |\n");
    md.push_str("|------|------|------|\n");

    let scores = &[
        (
            "추적성",
            report.trust10_scores.traceability,
            report.trust10_scores.trackable,
        ),
        (
            "검증됨",
            report.trust10_scores.tested,
            report.trust10_scores.test_driven,
        ),
        ("신속성", report.trust10_scores.rapid, 0.0),
        ("가독성", report.trust10_scores.readable, 0.0),
        ("사용자 중심", report.trust10_scores.user_centric, 0.0),
        ("통일성", report.trust10_scores.unified, 0.0),
        ("표준 준수", report.trust10_scores.standard, 0.0),
        ("보안성", report.trust10_scores.secured, 0.0),
    ];

    for (name, score, _) in scores {
        let status = if *score >= 80.0 {
            "✅ 양호"
        } else if *score >= 50.0 {
            "⚠️ 보통"
        } else {
            "❌ 개선 필요"
        };
        md.push_str(&format!("| {} | {:.1} | {} |\n", name, score, status));
    }
    md.push('\n');

    md.push_str("## 💡 추천사항\n\n");
    for (i, rec) in report.recommendations.iter().enumerate() {
        md.push_str(&format!("{}. {}\n", i + 1, rec));
    }
    md.push('\n');

    md.push_str("## 📋 스펙별 현황\n\n");
    for spec in &report.analyzed_specs {
        md.push_str(&format!("### {}\n", spec.spec_id));
        md.push_str(&format!("- **제목**: {}\n", spec.title));
        md.push_str(&format!("- **TRUST10 점수**: {:.1}\n", spec.trust10_score));
        md.push_str(&format!("- **위반 사항**: {}건\n\n", spec.violation_count));
    }

    md
}

/// HTML 포맷으로 변환 (개선된 스타일과 차트)
pub fn to_html(report: &QualityReport) -> Result<String, String> {
    let mut html = String::new();

    html.push_str("<!DOCTYPE html>\n<html lang='ko'>\n<head>\n");
    html.push_str("  <meta charset='UTF-8'>\n");
    html.push_str("  <meta name='viewport' content='width=device-width, initial-scale=1.0'>\n");
    html.push_str("  <title>GIDO 품질 리포트</title>\n");
    html.push_str("  <style>\n");
    html.push_str("    * { box-sizing: border-box; }\n");
    html.push_str("    body { font-family: 'Segoe UI', system-ui, -apple-system, sans-serif; margin: 0; padding: 20px; background: linear-gradient(135deg, #667eea 0%, #764ba2 100%); min-height: 100vh; }\n");
    html.push_str("    .container { max-width: 1400px; margin: 0 auto; background: white; border-radius: 16px; padding: 40px; box-shadow: 0 20px 60px rgba(0,0,0,0.3); }\n");
    html.push_str("    h1 { color: #2c3e50; border-bottom: 4px solid #667eea; padding-bottom: 15px; margin-bottom: 30px; font-size: 2em; }\n");
    html.push_str("    h2 { color: #34495e; margin-top: 40px; margin-bottom: 20px; font-size: 1.5em; border-left: 4px solid #667eea; padding-left: 15px; }\n");
    html.push_str("    .header-info { color: #7f8c8d; font-size: 0.9em; margin-bottom: 30px; }\n");

    // Summary cards
    html.push_str("    .summary { display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 20px; margin: 30px 0; }\n");
    html.push_str("    .metric { background: linear-gradient(135deg, #667eea 0%, #764ba2 100%); color: white; padding: 25px; border-radius: 12px; text-align: center; box-shadow: 0 4px 15px rgba(102, 126, 234, 0.4); transition: transform 0.3s; }\n");
    html.push_str("    .metric:hover { transform: translateY(-5px); }\n");
    html.push_str(
        "    .metric-value { font-size: 2.5em; font-weight: bold; margin-bottom: 5px; }\n",
    );
    html.push_str("    .metric-label { font-size: 0.9em; opacity: 0.9; text-transform: uppercase; letter-spacing: 1px; }\n");

    // Score bars with animation
    html.push_str("    .score-bar-container { margin: 15px 0; }\n");
    html.push_str("    .score-bar-header { display: flex; justify-content: space-between; margin-bottom: 5px; }\n");
    html.push_str("    .score-bar { height: 35px; background: #ecf0f1; border-radius: 20px; overflow: hidden; position: relative; }\n");
    html.push_str("    .score-fill { height: 100%; transition: width 1s ease-out; display: flex; align-items: center; justify-content: flex-end; padding-right: 15px; color: white; font-weight: bold; }\n");
    html.push_str("    .score-high { background: linear-gradient(90deg, #27ae60, #2ecc71); }\n");
    html.push_str("    .score-medium { background: linear-gradient(90deg, #f39c12, #f1c40f); }\n");
    html.push_str("    .score-low { background: linear-gradient(90deg, #e74c3c, #c0392b); }\n");

    // Table styling
    html.push_str("    table { width: 100%; border-collapse: collapse; margin: 20px 0; box-shadow: 0 2px 10px rgba(0,0,0,0.1); border-radius: 8px; overflow: hidden; }\n");
    html.push_str("    th { background: linear-gradient(135deg, #667eea 0%, #764ba2 100%); color: white; padding: 15px; text-align: left; font-weight: 600; }\n");
    html.push_str("    td { padding: 15px; border-bottom: 1px solid #dee2e6; }\n");
    html.push_str("    tr:last-child td { border-bottom: none; }\n");
    html.push_str("    tr:nth-child(even) { background: #f8f9fa; }\n");

    // Radar chart container
    html.push_str("    .chart-container { display: grid; grid-template-columns: repeat(auto-fit, minmax(300px, 1fr)); gap: 30px; margin: 30px 0; }\n");
    html.push_str("    .chart-box { background: #f8f9fa; border-radius: 12px; padding: 20px; text-align: center; }\n");
    html.push_str("    .chart-title { font-size: 1.1em; font-weight: 600; margin-bottom: 15px; color: #2c3e50; }\n");

    // Spec cards
    html.push_str("    .spec-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(280px, 1fr)); gap: 20px; margin: 20px 0; }\n");
    html.push_str("    .spec-card { background: white; border: 1px solid #e0e0e0; border-radius: 12px; padding: 20px; transition: all 0.3s; }\n");
    html.push_str("    .spec-card:hover { box-shadow: 0 8px 25px rgba(0,0,0,0.15); border-color: #667eea; }\n");
    html.push_str("    .spec-card h3 { margin: 0 0 10px 0; color: #667eea; font-size: 1.2em; }\n");
    html.push_str("    .spec-card p { margin: 5px 0; color: #555; }\n");
    html.push_str("    .spec-score { font-size: 1.5em; font-weight: bold; color: #2c3e50; margin: 10px 0; }\n");

    // Recommendations
    html.push_str("    .recommendations { background: #fff9e6; border-left: 4px solid #f39c12; padding: 20px; border-radius: 8px; margin: 20px 0; }\n");
    html.push_str("    .recommendations li { margin: 10px 0; line-height: 1.6; }\n");

    html.push_str("    @media print { .no-print { display: none; } body { background: white; } .container { box-shadow: none; } }\n");
    html.push_str("  </style>\n");

    // Chart.js for visualization
    html.push_str("  <script src='https://cdn.jsdelivr.net/npm/chart.js@4.4.0/dist/chart.umd.min.js'></script>\n");
    html.push_str("</head>\n<body>\n");
    html.push_str("  <div class='container'>\n");
    html.push_str("    <h1>📊 GIDO 품질 리포트</h1>\n");
    html.push_str(&format!("    <div class='header-info'><strong>생성일:</strong> {} | <strong>분석된 스펙:</strong> {}개</div>\n",
        report.generated_at, report.summary.total_specs));

    // Summary cards
    html.push_str("    <div class='summary'>\n");

    let overall_class = if report.summary.overall_score >= 80.0 {
        "background: linear-gradient(135deg, #27ae60, #2ecc71);"
    } else if report.summary.overall_score >= 50.0 {
        "background: linear-gradient(135deg, #f39c12, #f1c40f);"
    } else {
        "background: linear-gradient(135deg, #e74c3c, #c0392b);"
    };

    html.push_str(&format!("      <div class='metric' style='{}'><div class='metric-value'>{}</div><div class='metric-label'>전체 스펙</div></div>\n",
        "background: linear-gradient(135deg, #3498db, #2980b9);", report.summary.total_specs));
    html.push_str(&format!("      <div class='metric' style='{}'><div class='metric-value'>{:.0}</div><div class='metric-label'>종합 점수</div></div>\n",
        overall_class, report.summary.overall_score));
    html.push_str(&format!("      <div class='metric' style='{}'><div class='metric-value'>{}</div><div class='metric-label'>위반 사항</div></div>\n",
        if report.summary.total_violations == 0 { "background: linear-gradient(135deg, #27ae60, #2ecc71);" } else { "background: linear-gradient(135deg, #e74c3c, #c0392b);" },
        report.summary.total_violations));
    html.push_str("    </div>\n");

    // Charts section
    html.push_str("    <div class='chart-container'>\n");
    html.push_str("      <div class='chart-box'>\n");
    html.push_str("        <div class='chart-title'>📈 TRUST+ 점수 분포</div>\n");
    html.push_str("        <canvas id='scoresChart'></canvas>\n");
    html.push_str("      </div>\n");
    html.push_str("      <div class='chart-box'>\n");
    html.push_str("        <div class='chart-title'>🎯 품질 등급 비율</div>\n");
    html.push_str("        <canvas id='gradeChart'></canvas>\n");
    html.push_str("      </div>\n");
    html.push_str("    </div>\n");

    // TRUST+ 5 Scores table
    html.push_str("    <h2>🎯 TRUST+ 5 점수 상세</h2>\n");

    let score_items = [
        ("추적성 (T)", report.trust10_scores.traceability),
        ("검증됨 (T)", report.trust10_scores.tested),
        ("신속성 (R)", report.trust10_scores.rapid),
        ("가독성 (R)", report.trust10_scores.readable),
        ("사용자 중심 (U)", report.trust10_scores.user_centric),
        ("통일성 (U)", report.trust10_scores.unified),
        ("표준 준수 (S)", report.trust10_scores.standard),
        ("보안성 (S)", report.trust10_scores.secured),
        ("TDD (T)", report.trust10_scores.test_driven),
        ("추적 가능 (T)", report.trust10_scores.trackable),
    ];

    for (name, score) in score_items {
        let class = if score >= 80.0 {
            "score-high"
        } else if score >= 50.0 {
            "score-medium"
        } else {
            "score-low"
        };
        html.push_str("    <div class='score-bar-container'>\n");
        html.push_str(&format!(
            "      <div class='score-bar-header'><span>{}</span><span>{:.1}점</span></div>\n",
            name, score
        ));
        html.push_str(&format!("      <div class='score-bar'><div class='score-fill {}' style='width: {}%'>{:.0}%</div></div>\n", class, score, score));
        html.push_str("    </div>\n");
    }

    // Recommendations
    html.push_str("    <h2>💡 추천사항</h2>\n");
    html.push_str("    <div class='recommendations'>\n");
    html.push_str("    <ul>\n");
    for rec in &report.recommendations {
        html.push_str(&format!("      <li>{}</li>\n", rec));
    }
    html.push_str("    </ul>\n");
    html.push_str("    </div>\n");

    // Spec details
    html.push_str("    <h2>📋 스펙별 현황</h2>\n");
    html.push_str("    <div class='spec-grid'>\n");
    for spec in &report.analyzed_specs {
        let score_class = if spec.trust10_score >= 80.0 {
            "color: #27ae60;"
        } else if spec.trust10_score >= 50.0 {
            "color: #f39c12;"
        } else {
            "color: #e74c3c;"
        };
        html.push_str("      <div class='spec-card'>\n");
        html.push_str(&format!("        <h3>{}</h3>\n", spec.spec_id));
        html.push_str(&format!(
            "        <p><strong>제목:</strong> {}</p>\n",
            spec.title
        ));
        html.push_str(&format!(
            "        <div class='spec-score' style='{}'>{:.1}점</div>\n",
            score_class, spec.trust10_score
        ));
        html.push_str(&format!(
            "        <p><strong>위반 사항:</strong> {}건</p>\n",
            spec.violation_count
        ));
        html.push_str("      </div>\n");
    }
    html.push_str("    </div>\n");

    html.push_str("  </div>\n");

    // Chart.js initialization
    let score_labels = score_items
        .iter()
        .map(|(n, _)| n.to_string())
        .collect::<Vec<_>>();
    let score_values = score_items.iter().map(|(_, s)| *s).collect::<Vec<_>>();

    html.push_str("  <script>\n");
    html.push_str("    const scoresData = {\n");
    html.push_str(&format!("      labels: {},\n", json_string(&score_labels)?));
    html.push_str("      datasets: [{\n");
    html.push_str("        label: 'TRUST+ 점수',\n");
    html.push_str(&format!("        data: {},\n", json_string(&score_values)?));
    html.push_str("        backgroundColor: 'rgba(102, 126, 234, 0.8)',\n");
    html.push_str("        borderColor: 'rgba(102, 126, 234, 1)',\n");
    html.push_str("        borderWidth: 2\n");
    html.push_str("      }]\n");
    html.push_str("    };\n");

    // Calculate grade distribution
    let high = report
        .analyzed_specs
        .iter()
        .filter(|s| s.trust10_score >= 80.0)
        .count();
    let medium = report
        .analyzed_specs
        .iter()
        .filter(|s| s.trust10_score >= 50.0 && s.trust10_score < 80.0)
        .count();
    let low = report
        .analyzed_specs
        .iter()
        .filter(|s| s.trust10_score < 50.0)
        .count();

    html.push_str("    const gradeData = {\n");
    html.push_str("      labels: ['양호 (80+)', '보통 (50-79)', '개선 필요 (<50)'],\n");
    html.push_str("      datasets: [{\n");
    html.push_str(&format!("        data: [{}, {}, {}],\n", high, medium, low));
    html.push_str("        backgroundColor: ['rgba(39, 174, 96, 0.8)', 'rgba(243, 156, 18, 0.8)', 'rgba(231, 76, 60, 0.8)']\n");
    html.push_str("      }]\n");
    html.push_str("    };\n");

    html.push_str("    new Chart(document.getElementById('scoresChart'), {\n");
    html.push_str("      type: 'bar',\n");
    html.push_str("      data: scoresData,\n");
    html.push_str(
        "      options: { responsive: true, scales: { y: { beginAtZero: true, max: 100 } } }\n",
    );
    html.push_str("    });\n");

    html.push_str("    new Chart(document.getElementById('gradeChart'), {\n");
    html.push_str("      type: 'doughnut',\n");
    html.push_str("      data: gradeData,\n");
    html.push_str(
        "      options: { responsive: true, plugins: { legend: { position: 'bottom' } } }\n",
    );
    html.push_str("    });\n");
    html.push_str("  </script>\n");

    html.push_str("</body>\n");
    html.push_str("</html>\n");

    Ok(html)
}

/// PDF 포맷으로 변환
///
/// 참고: 실제 PDF 생성을 위해서는 외부 도구가 필요합니다:
/// 1. wkhtmltopdf: `wkhtmltopdf input.html output.pdf`
/// 2. Chrome headless: `chrome --headless --print-to-pdf=output.pdf input.html`
/// 3. 이 함수는 HTML을 파일로 저장하고 변환 명령어를 안내합니다.
pub fn to_pdf(report: &QualityReport) -> Result<Vec<u8>, String> {
    use std::env;
    use std::process::Command;

    // HTML 생성
    let html = to_html(report)?;

    // 임시 파일 경로 생성
    let temp_dir = env::temp_dir();
    let timestamp = chrono::Local::now().format("%Y%m%d_%H%M%S");
    let html_path = temp_dir.join(format!("gido_report_{}.html", timestamp));
    let pdf_path = temp_dir.join(format!("gido_report_{}.pdf", timestamp));

    // HTML 파일 저장
    fs::write(&html_path, &html).map_err(|e| format!("HTML 파일 저장 실패: {}", e))?;

    // PDF 변환 시도
    let pdf_generated = if cfg!(target_os = "windows") {
        // Windows: Chrome headless
        Command::new("cmd")
            .args(["/C", "chrome", "--headless", "--print-to-pdf="])
            .arg(&pdf_path)
            .arg(&html_path)
            .output()
            .ok()
            .and_then(|o| if o.status.success() { Some(()) } else { None })
            .is_some()
    } else {
        // Linux/Mac: wkhtmltopdf 또는 Chrome headless
        Command::new("wkhtmltopdf")
            .arg(&html_path)
            .arg(&pdf_path)
            .output()
            .ok()
            .and_then(|o| if o.status.success() { Some(()) } else { None })
            .is_some()
            || Command::new("google-chrome")
                .args(["--headless", "--print-to-pdf="])
                .arg(&pdf_path)
                .arg(&html_path)
                .output()
                .ok()
                .and_then(|o| if o.status.success() { Some(()) } else { None })
                .is_some()
    };

    if pdf_generated {
        // PDF 파일 읽기
        let pdf_bytes = fs::read(&pdf_path).map_err(|e| format!("PDF 파일 읽기 실패: {}", e))?;

        // 임시 파일 정리
        let _ = fs::remove_file(&html_path);
        let _ = fs::remove_file(&pdf_path);

        Ok(pdf_bytes)
    } else {
        // PDF 변환 실패 시 HTML 반환 및 안내 메시지
        let mut html_with_note = html.clone();
        html_with_note.push_str(r#"
        <div style='position: fixed; top: 0; left: 0; right: 0; background: #ffecb3; padding: 15px; text-align: center; z-index: 1000;'>
            <strong>PDF 생성 도구가 설치되지 않았습니다.</strong>
            설치 후 다시 실행하거나, 브라우저 인쇄 기능으로 PDF 저장하세요.<br>
            <small>권장: wkhtmltopdf 또는 Chrome headless 모드</small>
        </div>
        <script>
          // 브라우저 인쇄 시 자동으로 PDF 다운로드
          window.onload = function() {
            if (window.location.search.includes('print=1')) {
              window.print();
            }
          };
        </script>
        "#);
        Ok(html_with_note.into_bytes())
    }
}

/// PDF 파일로 직접 저장
pub fn save_to_pdf_file(
    report: &QualityReport,
    output_path: &std::path::Path,
) -> Result<(), String> {
    use std::process::Command;

    let html = to_html(report)?;
    let html_path = output_path.with_extension("html");

    // HTML 파일 저장
    fs::write(&html_path, &html).map_err(|e| format!("HTML 파일 저장 실패: {}", e))?;

    // wkhtmltopdf 시도
    let result = Command::new("wkhtmltopdf")
        .arg(&html_path)
        .arg(output_path)
        .output();

    match result {
        Ok(output) if output.status.success() => {
            let _ = fs::remove_file(&html_path);
            Ok(())
        }
        _ => {
            // 실패 시 안내 메시지
            Err(format!(
                "PDF 생성 실패. wkhtmltopdf가 설치되지 않았습니다.\n\
                 HTML 파일: {}\n\
                 수동 변환: wkhtmltopdf \"{}\" \"{}\"",
                html_path.display(),
                html_path.display(),
                output_path.display()
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_report() -> QualityReport {
        QualityReport {
            generated_at: "2026-06-11T00:00:00+09:00".to_string(),
            summary: ReportSummary {
                total_specs: 1,
                overall_score: 88.0,
                total_violations: 0,
                critical_issues: 0,
                high_issues: 0,
            },
            trust10_scores: Trust10Scores {
                traceability: 90.0,
                tested: 80.0,
                rapid: 75.0,
                readable: 85.0,
                user_centric: 82.0,
                unified: 87.0,
                standard: 91.0,
                secured: 89.0,
                test_driven: 78.0,
                trackable: 93.0,
            },
            violations: Vec::new(),
            recommendations: vec!["품질이 양호합니다.".to_string()],
            analyzed_specs: vec![SpecSummary {
                spec_id: "sample-spec".to_string(),
                title: "Sample Spec".to_string(),
                trust10_score: 88.0,
                violation_count: 0,
            }],
        }
    }

    #[test]
    fn to_html_serializes_chart_data() {
        let html = to_html(&sample_report()).expect("html should serialize chart data");

        assert!(html.contains("const scoresData"));
        assert!(html.contains("\"추적성 (T)\""));
        assert!(html.contains("90.0"));
    }
}
