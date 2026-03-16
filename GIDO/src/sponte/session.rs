use std::path::Path;

#[derive(Debug, Clone)]
pub struct Session {
    pub target: String,
    pub track: String,
    pub started_at: String,
    pub current_strategy_round: u32,
    pub best_score: Option<f64>,
    pub current_strategy: String,
    pub experiments: Vec<ExperimentRecord>,
    pub next_candidates: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct ExperimentRecord {
    pub id: String,
    pub score_before: Option<f64>,
    pub score_after: f64,
    pub status: String,
    pub description: String,
    pub retrieval_reasoning: String,
    pub belief_update: String,
}

impl Session {
    pub fn new(target: &str, track: &str) -> Self {
        Self {
            target: target.to_string(),
            track: track.to_string(),
            started_at: chrono::Local::now().to_rfc3339(),
            current_strategy_round: 0,
            best_score: None,
            current_strategy: "초기".to_string(),
            experiments: vec![],
            next_candidates: vec![],
        }
    }

    /// Veritas only issues KEEP when score strictly improves, so unconditional update is safe.
    pub fn append_experiment(&mut self, record: ExperimentRecord) {
        if record.status == "KEEP" {
            self.best_score = Some(record.score_after);
        }
        self.experiments.push(record);
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let mut out = String::new();

        out.push_str("# Sponte Session\n\n");
        out.push_str(&format!("## 대상: {}\n", self.target));
        out.push_str(&format!("## 트랙: {}\n", self.track));
        out.push_str(&format!("## 시작: {}\n\n", self.started_at));

        out.push_str("## 전략 사이클 상태\n");
        out.push_str(&format!(
            "- 현재 전략 라운드: {}\n",
            self.current_strategy_round
        ));
        out.push_str(&format!(
            "- 최고 점수: {}\n",
            self.best_score
                .map(|s| format!("{s}"))
                .unwrap_or_else(|| "-".to_string())
        ));
        out.push_str(&format!("- 현재 전략: {}\n\n", self.current_strategy));

        out.push_str("## 실험 기록\n\n");
        for exp in &self.experiments {
            out.push_str(&format!("### Experiment {}\n", exp.id));
            out.push_str(&format!(
                "Score: {} → {}\n\n",
                exp.score_before
                    .map(|s| format!("{s}"))
                    .unwrap_or_else(|| "baseline".to_string()),
                exp.score_after
            ));
            out.push_str("#### Retrieval Reasoning\n");
            out.push_str(&format!("{}\n\n", exp.retrieval_reasoning));
            out.push_str("#### Experiment\n");
            out.push_str(&format!("- What: {}\n", exp.description));
            out.push_str(&format!("- Status: {}\n\n", exp.status));
            out.push_str("#### Belief Update\n");
            out.push_str(&format!("{}\n\n", exp.belief_update));
        }

        if !self.next_candidates.is_empty() {
            out.push_str("## 다음 시도 후보\n");
            for c in &self.next_candidates {
                out.push_str(&format!("- {c}\n"));
            }
        }

        std::fs::write(path, out).map_err(|e| format!("session.md 저장 실패: {e}"))
    }

    pub fn load(path: &Path) -> Result<Self, String> {
        let content =
            std::fs::read_to_string(path).map_err(|e| format!("session.md 읽기 실패: {e}"))?;
        Self::parse(&content)
    }

    pub fn parse(content: &str) -> Result<Self, String> {
        let target = extract_field(content, "## 대상:").unwrap_or_default();
        let track = extract_field(content, "## 트랙:").unwrap_or_else(|| "code".to_string());
        let started_at = extract_field(content, "## 시작:").unwrap_or_default();
        let strategy_round = extract_field(content, "- 현재 전략 라운드:")
            .and_then(|s| s.trim().parse().ok())
            .unwrap_or(0);
        let best_score =
            extract_field(content, "- 최고 점수:").and_then(|s| s.trim().parse().ok());
        let current_strategy =
            extract_field(content, "- 현재 전략:").unwrap_or_else(|| "초기".to_string());

        let experiments = parse_experiment_blocks(content);

        Ok(Self {
            target,
            track,
            started_at,
            current_strategy_round: strategy_round,
            best_score,
            current_strategy,
            experiments,
            next_candidates: vec![],
        })
    }
}

fn extract_field(content: &str, prefix: &str) -> Option<String> {
    content
        .lines()
        .find(|line| line.starts_with(prefix))
        .map(|line| line[prefix.len()..].trim().to_string())
}

fn parse_experiment_blocks(content: &str) -> Vec<ExperimentRecord> {
    let mut records = vec![];
    let mut current_id: Option<String> = None;
    let mut current_section: Option<&str> = None;
    let mut reasoning_buf = String::new();
    let mut update_buf = String::new();
    let mut description = String::new();
    let mut status = String::new();
    let mut score_before: Option<f64> = None;
    let mut score_after: f64 = 0.0;

    for line in content.lines() {
        let trimmed = line.trim();

        if let Some(rest) = trimmed.strip_prefix("### Experiment ") {
            // Flush previous
            if let Some(id) = current_id.take() {
                records.push(ExperimentRecord {
                    id,
                    score_before,
                    score_after,
                    status: status.clone(),
                    description: description.clone(),
                    retrieval_reasoning: reasoning_buf.trim().to_string(),
                    belief_update: update_buf.trim().to_string(),
                });
            }
            current_id = Some(rest.to_string());
            current_section = None;
            reasoning_buf.clear();
            update_buf.clear();
            description.clear();
            status.clear();
            score_before = None;
            score_after = 0.0;
        } else if let Some(score_line) = trimmed.strip_prefix("Score:") {
            // Parse "Score: baseline → 42.5" or "Score: 40.0 → 42.5"
            let parts: Vec<&str> = score_line.splitn(2, '\u{2192}').collect();
            if parts.len() == 2 {
                let before_str = parts[0].trim();
                score_before = before_str.parse().ok();
                score_after = parts[1].trim().parse().unwrap_or(0.0);
            }
        } else if trimmed == "#### Retrieval Reasoning" {
            current_section = Some("reasoning");
        } else if trimmed == "#### Experiment" {
            current_section = Some("experiment");
        } else if trimmed == "#### Belief Update" {
            current_section = Some("update");
        } else if trimmed.starts_with("#### ")
            || trimmed.starts_with("### ")
            || trimmed.starts_with("## ")
        {
            current_section = None;
        } else {
            match current_section {
                Some("reasoning") => {
                    reasoning_buf.push_str(trimmed);
                    reasoning_buf.push('\n');
                }
                Some("update") => {
                    update_buf.push_str(trimmed);
                    update_buf.push('\n');
                }
                Some("experiment") => {
                    if let Some(what) = trimmed.strip_prefix("- What:") {
                        description = what.trim().to_string();
                    } else if let Some(st) = trimmed.strip_prefix("- Status:") {
                        status = st.trim().to_string();
                    }
                }
                _ => {}
            }
        }
    }

    // Flush last
    if let Some(id) = current_id {
        records.push(ExperimentRecord {
            id,
            score_before,
            score_after,
            status,
            description,
            retrieval_reasoning: reasoning_buf.trim().to_string(),
            belief_update: update_buf.trim().to_string(),
        });
    }

    records
}
