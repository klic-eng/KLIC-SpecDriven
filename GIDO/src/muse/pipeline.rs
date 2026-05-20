//! Learning Pipeline
//!
//! 관찰 → 패턴 → 본능 → 스킬 → 색인 → 검색 → 적용 → 피드백 루프 통합

use crate::muse::errordb::ErrorDbStore;
use crate::muse::evolve::{EvolutionGenerator, EvolutionProposal};
use crate::muse::instincts::{Instinct, InstinctStore};
use crate::muse::session_indexer::{ExperimentSummary, SessionIndexer};
use crate::muse::skill_registry::{RegisteredSkill, SkillRegistry};
use serde::{Deserialize, Serialize};

/// 학습 이벤트 (파이프라인 입력)
#[derive(Debug, Clone)]
pub enum LearningEvent {
    /// Sponte 실험 라운드 완료
    ExperimentCompleted(ExperimentOutcome),
    /// 에러 관찰됨
    ErrorObserved(ErrorObservation),
    /// 패턴 감지됨 (분석기에서)
    PatternDetected(PatternInfo),
    ///信念 업데이트됨
    BeliefUpdated(BeliefInfo),
}

/// 실험 결과 (Sponte orchestrator에서 발생)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExperimentOutcome {
    pub round: u32,
    pub verdict: String, // "keep", "discard", "crash"
    pub metric_value: Option<f64>,
    pub hypothesis: String,
    pub belief_update: String,
    pub project: String,
    pub track: String,
}

/// 에러 관찰
#[derive(Debug, Clone)]
pub struct ErrorObservation {
    pub error_type: String,
    pub message: String,
    pub file_path: Option<String>,
    pub resolution: Option<String>,
}

/// 패턴 정보
#[derive(Debug, Clone)]
pub struct PatternInfo {
    pub pattern_id: String,
    pub description: String,
    pub confidence: f64,
    pub domain: String,
}

///信念 정보
#[derive(Debug, Clone)]
pub struct BeliefInfo {
    pub fact: String,
    pub source: String, // "experiment", "manual", "consolidation"
}

/// 학습 파이프라인 출력 (수행할 액션)
#[derive(Debug, Clone)]
pub enum LearningAction {
    /// 새 본능 저장
    StoreInstinct(Instinct),
    /// 스킬 진화 제안
    ProposeEvolution(EvolutionProposal),
    /// 세션 색인 업데이트
    IndexExperiment(ExperimentSummary),
    /// 스킬 레지스트리 등록
    RegisterSkill(RegisteredSkill),
    /// 에러 DB 저장
    StoreError(String, String), // (error_type, resolution)
    /// 정보 로그 (사용자에게 표시)
    Info(String),
}

/// 학습 파이프라인
///
/// 모든 학습 컴포넌트를 이벤트 기반으로 통합
pub struct LearningPipeline {
    instinct_store: InstinctStore,
    skill_registry: SkillRegistry,
    session_indexer: SessionIndexer,
    evolution_generator: EvolutionGenerator,
    #[allow(dead_code)]
    error_db: ErrorDbStore,
}

impl LearningPipeline {
    /// 새 파이프라인 생성
    pub fn new(project_name: &str) -> Result<Self, String> {
        Ok(Self {
            instinct_store: InstinctStore::from_project(),
            skill_registry: SkillRegistry::from_project(),
            session_indexer: SessionIndexer::new(project_name),
            evolution_generator: EvolutionGenerator::new(),
            error_db: ErrorDbStore::new()?,
        })
    }

    /// 학습 이벤트 처리 → 수행할 액션 목록 반환
    pub fn process_event(&mut self, event: LearningEvent) -> Result<Vec<LearningAction>, String> {
        let mut actions = Vec::new();

        match event {
            LearningEvent::ExperimentCompleted(outcome) => {
                actions.extend(self.handle_experiment_completed(&outcome)?);
            }
            LearningEvent::ErrorObserved(obs) => {
                actions.extend(self.handle_error_observed(&obs)?);
            }
            LearningEvent::PatternDetected(info) => {
                actions.extend(self.handle_pattern_detected(&info)?);
            }
            LearningEvent::BeliefUpdated(info) => {
                actions.extend(self.handle_belief_updated(&info));
            }
        }

        // 진화 가능한 도메인 확인
        actions.extend(self.check_evolution_readiness());

        Ok(actions)
    }

    /// 실험 완료 처리
    fn handle_experiment_completed(
        &mut self,
        outcome: &ExperimentOutcome,
    ) -> Result<Vec<LearningAction>, String> {
        let mut actions = Vec::new();

        // 1. 세션 색인에 추가
        let summary = ExperimentSummary {
            session_id: format!("{}/{}", outcome.project, outcome.track),
            round: outcome.round,
            verdict: outcome.verdict.clone(),
            metric_value: outcome.metric_value,
            hypothesis: outcome.hypothesis.clone(),
            timestamp: chrono::Utc::now().to_rfc3339(),
            key_insights: vec![outcome.belief_update.clone()],
        };
        self.session_indexer.index_experiment(summary.clone())?;
        actions.push(LearningAction::IndexExperiment(summary));

        // 2. 결과에 따른 액션
        match outcome.verdict.as_str() {
            "keep" => {
                // 성공 패턴 → 본능 저장
                let instinct = Instinct::new(
                    format!("exp-R{}-{}", outcome.round, &outcome.track),
                    outcome.track.clone(),
                    outcome.hypothesis.clone(),
                    0.7, // 초기 신뢰도
                );
                actions.push(LearningAction::StoreInstinct(instinct));

                actions.push(LearningAction::Info(format!(
                    "R{}: KEEP — '{}' 스킬 후보로 저장",
                    outcome.round, &outcome.hypothesis
                )));
            }
            "discard" => {
                actions.push(LearningAction::Info(format!(
                    "R{}: DISCARD — '{}' 폐기",
                    outcome.round, &outcome.hypothesis
                )));
            }
            "crash" => {
                // 실패 패턴 → 에러 DB 저장
                actions.push(LearningAction::StoreError(
                    format!("experiment-R{}", outcome.round),
                    outcome.hypothesis.clone(),
                ));

                actions.push(LearningAction::Info(format!(
                    "R{}: CRASH — '{}' 실패 패턴 기록",
                    outcome.round, &outcome.hypothesis
                )));
            }
            _ => {}
        }

        Ok(actions)
    }

    /// 에러 관찰 처리
    fn handle_error_observed(
        &mut self,
        obs: &ErrorObservation,
    ) -> Result<Vec<LearningAction>, String> {
        let mut actions = Vec::new();

        if let Some(ref resolution) = obs.resolution {
            actions.push(LearningAction::StoreError(
                obs.error_type.clone(),
                resolution.clone(),
            ));
        }

        actions.push(LearningAction::Info(format!(
            "Error observed: {} ({})",
            obs.error_type,
            obs.file_path.as_deref().unwrap_or("unknown file")
        )));

        Ok(actions)
    }

    /// 패턴 감지 처리
    fn handle_pattern_detected(
        &mut self,
        info: &PatternInfo,
    ) -> Result<Vec<LearningAction>, String> {
        let mut actions = Vec::new();

        let instinct = Instinct::new(
            info.pattern_id.clone(),
            info.domain.clone(),
            info.description.clone(),
            info.confidence,
        );

        self.instinct_store.save(&instinct)?;
        actions.push(LearningAction::StoreInstinct(instinct));

        Ok(actions)
    }

    ///信念 업데이트 처리
    fn handle_belief_updated(&self, info: &BeliefInfo) -> Vec<LearningAction> {
        vec![LearningAction::Info(format!(
            "Belief updated [{}]: {}",
            info.source, info.fact
        ))]
    }

    /// 진화 준비 상태 확인
    fn check_evolution_readiness(&mut self) -> Vec<LearningAction> {
        let instincts = match self.instinct_store.list_all() {
            Ok(list) => list,
            Err(_) => return Vec::new(),
        };

        let proposals = self.evolution_generator.generate(&instincts);
        let mut actions = Vec::new();

        for proposal in proposals {
            actions.push(LearningAction::ProposeEvolution(proposal.clone()));

            // 자동 스킬 생성 (진화 임계치 도달 시 자동 등록)
            if proposal.avg_confidence >= 0.92 && proposal.instinct_count >= 3 {
                let skill = RegisteredSkill {
                    name: format!("muse-{}:{}", proposal.domain, proposal.suggested_skill_name),
                    description: format!(
                        "Auto-evolved from {} {} instincts ({:.0}% confidence)",
                        proposal.instinct_count,
                        proposal.domain,
                        proposal.avg_confidence * 100.0
                    ),
                    skill_type: "muse-evolved".to_string(),
                    domain: proposal.domain.to_string(),
                    confidence: proposal.avg_confidence,
                    occurrences: proposal.instinct_count,
                    content: String::new(),
                    content_loaded: false,
                    file_path: None,
                    created_at: chrono::Utc::now().format("%Y-%m-%d").to_string(),
                };
                self.skill_registry.register(skill.clone());
                actions.push(LearningAction::RegisterSkill(skill));
            }
        }

        actions
    }

    /// 파이프라인 상태 요약
    pub fn status(&self) -> PipelineStatus {
        PipelineStatus {
            instinct_count: self.instinct_store.list_all().unwrap_or_default().len(),
            skill_count: self.skill_registry.count(),
            indexed_sessions: self.session_indexer.summaries_count(),
        }
    }

    /// 세션 검색
    pub async fn search_sessions(
        &self,
        query: &str,
        limit: usize,
    ) -> Result<Vec<ExperimentSummary>, String> {
        self.session_indexer.search_sessions(query, limit).await
    }

    /// 스킬 목록 (Tier 1)
    pub fn list_skills(&self) -> Vec<crate::muse::skill_registry::SkillSummary> {
        self.skill_registry.list_tier1()
    }
}

/// 파이프라인 상태
#[derive(Debug, Clone)]
pub struct PipelineStatus {
    pub instinct_count: usize,
    pub skill_count: usize,
    pub indexed_sessions: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Initialize shared store with a temp file for test isolation.
    /// Uses `init_test_store()` so tests never touch the real
    /// knowledge.muse (which may be locked by a running GIDO server).
    fn setup() {
        crate::muse::shared_store::init_test_store();
    }

    fn make_outcome(round: u32, verdict: &str) -> ExperimentOutcome {
        ExperimentOutcome {
            round,
            verdict: verdict.to_string(),
            metric_value: Some(80.0),
            hypothesis: format!("hypothesis R{}", round),
            belief_update: format!("belief update R{}", round),
            project: "test-project".to_string(),
            track: "code".to_string(),
        }
    }

    fn make_error_obs() -> ErrorObservation {
        ErrorObservation {
            error_type: "CompilationError".to_string(),
            message: "missing semicolon".to_string(),
            file_path: Some("src/main.rs".to_string()),
            resolution: Some("add semicolon".to_string()),
        }
    }

    #[test]
    fn test_experiment_keep_stores_instinct() {
        setup();
        let mut pipeline = LearningPipeline::new("test-project").unwrap();
        let outcome = make_outcome(1, "keep");
        let actions = pipeline
            .process_event(LearningEvent::ExperimentCompleted(outcome))
            .unwrap();

        assert!(actions
            .iter()
            .any(|a| matches!(a, LearningAction::StoreInstinct(_))));
        assert!(actions
            .iter()
            .any(|a| matches!(a, LearningAction::IndexExperiment(_))));
    }

    #[test]
    fn test_experiment_discard_no_instinct() {
        setup();
        let mut pipeline = LearningPipeline::new("test-project").unwrap();
        let outcome = make_outcome(1, "discard");
        let actions = pipeline
            .process_event(LearningEvent::ExperimentCompleted(outcome))
            .unwrap();

        assert!(!actions
            .iter()
            .any(|a| matches!(a, LearningAction::StoreInstinct(_))));
    }

    #[test]
    fn test_experiment_crash_stores_error() {
        setup();
        let mut pipeline = LearningPipeline::new("test-project").unwrap();
        let outcome = make_outcome(1, "crash");
        let actions = pipeline
            .process_event(LearningEvent::ExperimentCompleted(outcome))
            .unwrap();

        assert!(actions
            .iter()
            .any(|a| matches!(a, LearningAction::StoreError(_, _))));
    }

    #[test]
    fn test_error_observation_with_resolution() {
        setup();
        let mut pipeline = LearningPipeline::new("test-project").unwrap();
        let obs = make_error_obs();
        let actions = pipeline
            .process_event(LearningEvent::ErrorObserved(obs))
            .unwrap();

        assert!(actions
            .iter()
            .any(|a| matches!(a, LearningAction::StoreError(_, _))));
    }

    #[test]
    fn test_belief_update_info() {
        setup();
        let mut pipeline = LearningPipeline::new("test-project").unwrap();
        let info = BeliefInfo {
            fact: "test fact".to_string(),
            source: "experiment".to_string(),
        };
        let actions = pipeline
            .process_event(LearningEvent::BeliefUpdated(info))
            .unwrap();

        assert!(actions.iter().any(|a| matches!(a, LearningAction::Info(_))));
    }

    #[test]
    fn test_pipeline_status() {
        setup();
        let pipeline = LearningPipeline::new("test-project").unwrap();
        let status = pipeline.status();

        assert_eq!(status.indexed_sessions, 0);
    }

    #[test]
    fn test_search_sessions_empty() {
        setup();
        let pipeline = LearningPipeline::new("test-project").unwrap();
        let rt = tokio::runtime::Runtime::new().unwrap();
        let results = rt.block_on(pipeline.search_sessions("test", 10)).unwrap();
        assert!(results.is_empty());
    }

    #[test]
    fn test_list_skills_empty() {
        setup();
        let pipeline = LearningPipeline::new("test-project").unwrap();
        let skills = pipeline.list_skills();
        assert!(skills.is_empty());
    }
}
