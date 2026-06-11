//! HADA Think 워크플로우 - 5단계 인지 통합 분석
//!
//! 오프라인 템플릿 + 온라인 LLM 실행 모두 지원

use serde::Serialize;
use std::path::{Path, PathBuf};

use crate::commands::spec::helpers::safe_spec_dir_path;

/// HADA Think 결과
#[derive(Debug, Serialize)]
pub struct HadaThinkResult {
    pub task: String,
    pub phases: Vec<PhaseResult>,
    pub report_path: String,
    pub is_online: bool,
}

#[derive(Debug, Serialize)]
pub struct PhaseResult {
    pub name: String,
    pub icon: String,
    pub content: String,
}

/// HADA Think 실행기
pub struct HadaThinkExecutor;

impl HadaThinkExecutor {
    /// HADA Think 워크플로우 실행 (sync - CLI용)
    pub fn execute(spec_id: &str, task: &str) -> Result<HadaThinkResult, String> {
        // 스펙 파일 읽기
        let spec_path = hada_spec_file_path(spec_id)?;

        let spec_content = std::fs::read_to_string(&spec_path)
            .map_err(|e| format!("스펙 파일을 읽을 수 없습니다: {}", e))?;

        // CLI에서는 오프라인 모드만 지원 (런타임 충돌 방지)
        Self::execute_offline(spec_id, task, &spec_content)
    }

    /// HADA Think 워크플로우 실행 (async - 웹용)
    pub async fn execute_async(spec_id: &str, task: &str) -> Result<HadaThinkResult, String> {
        // 스펙 파일 읽기
        let spec_path = hada_spec_file_path(spec_id)?;

        let spec_content = std::fs::read_to_string(&spec_path)
            .map_err(|e| format!("스펙 파일을 읽을 수 없습니다: {}", e))?;

        // 온라인 상태 확인
        let is_online = std::env::var("LLM_PROVIDER").is_ok()
            && (std::env::var("ZHIPU_API_KEY").is_ok()
                || std::env::var("OPENAI_API_KEY").is_ok()
                || std::env::var("ANTHROPIC_API_KEY").is_ok()
                || std::env::var("GEMINI_API_KEY").is_ok());

        if is_online {
            Self::execute_online_async(spec_id, task, &spec_content).await
        } else {
            Self::execute_offline(spec_id, task, &spec_content)
        }
    }

    /// 오프라인 실행 (템플릿 기반)
    fn execute_offline(
        spec_id: &str,
        task: &str,
        spec_content: &str,
    ) -> Result<HadaThinkResult, String> {
        let phases = vec![
            PhaseResult {
                name: "Inverter".to_string(),
                icon: "🛡️".to_string(),
                content: Self::contra_template(task, spec_content),
            },
            PhaseResult {
                name: "Reducer".to_string(),
                icon: "🔬".to_string(),
                content: Self::radix_template(task, spec_content),
            },
            PhaseResult {
                name: "Moonshoter".to_string(),
                icon: "🚀".to_string(),
                content: Self::astra_template(task, spec_content),
            },
            PhaseResult {
                name: "Governor".to_string(),
                icon: "📜".to_string(),
                content: Self::lex_template(task, spec_content),
            },
            PhaseResult {
                name: "Paradox".to_string(),
                icon: "🧩".to_string(),
                content: Self::summa_template(task),
            },
        ];

        // 보고서 저장
        let docs_dir = Path::new("docs");
        let _ = std::fs::create_dir_all(docs_dir);

        let filename = format!(
            "hada_think_{}.md",
            chrono::Local::now().format("%Y%m%d_%H%M%S")
        );
        let report_path = docs_dir.join(&filename);
        let _ = std::fs::write(
            &report_path,
            format!(
                r#"# HADA Think 분석 보고서

**과제**: {}
**스펙**: {}
**날짜**: {}

{}

"#,
                task,
                spec_id,
                chrono::Local::now().format("%Y-%m-%d"),
                phases
                    .iter()
                    .map(|p| format!("## {} {}\n\n{}", p.icon, p.name, p.content))
                    .collect::<Vec<_>>()
                    .join("\n\n")
            ),
        );

        Ok(HadaThinkResult {
            task: task.to_string(),
            phases,
            report_path: report_path.to_string_lossy().to_string(),
            is_online: false,
        })
    }

    /// 온라인 실행 (LLM API) - async 버전 (웹용)
    async fn execute_online_async(
        spec_id: &str,
        task: &str,
        _spec_content: &str,
    ) -> Result<HadaThinkResult, String> {
        use tokio::time::{timeout, Duration};

        // HADA Think는 각 에이전트별로 90초, 전체 120초 타임아웃
        let phases = match timeout(Duration::from_secs(120), async {
            // 4개 에이전트 병렬 호출
            let (contra, radix, astra, lex) = tokio::join!(
                Self::run_single_agent(
                    "Inverter",
                    task,
                    "리스크 분석 - 모든 계획의 파멸 시나리오 작성"
                ),
                Self::run_single_agent(
                    "Reducer",
                    task,
                    "제1원리 분석 - 관습 해체, 순수 데이터와 물리적 제약 추출"
                ),
                Self::run_single_agent("Moonshoter", task, "10X 사고 - 질적 도약 전략 제안"),
                Self::run_single_agent(
                    "Governor",
                    task,
                    "원칙 관리 - 결정 일관성 유지, 학습 시스템 구축"
                )
            );
            (contra, radix, astra, lex)
        })
        .await
        {
            Ok(phases_tuple) => phases_tuple, // 타임아웃 내에 완료
            Err(_) => {
                // 타임아웃 시 오프라인 모드로 폴백
                return Self::execute_offline(spec_id, task, _spec_content);
            }
        };

        let phase_results = vec![
            PhaseResult {
                name: "Inverter".to_string(),
                icon: "🛡️".to_string(),
                content: match phases.0 {
                    Ok(r) => r.analysis,
                    Err(e) => format!("❌ Inverter 실패: {}", e),
                },
            },
            PhaseResult {
                name: "Reducer".to_string(),
                icon: "🔬".to_string(),
                content: match &phases.1 {
                    Ok(r) => {
                        format!(
                            "{}\n\n**대안:**\n{}",
                            r.analysis,
                            r.options
                                .iter()
                                .enumerate()
                                .map(|(i, opt)| format!(
                                    "[{}] {} - {}",
                                    i + 1,
                                    opt.title,
                                    opt.description
                                ))
                                .collect::<Vec<_>>()
                                .join("\n")
                        )
                    }
                    Err(e) => format!("❌ Reducer 실패: {}", e),
                },
            },
            PhaseResult {
                name: "Moonshoter".to_string(),
                icon: "🚀".to_string(),
                content: match &phases.2 {
                    Ok(r) => {
                        format!(
                            "{}\n\n**혁신적 대안:**\n{}",
                            r.analysis,
                            r.options
                                .iter()
                                .enumerate()
                                .map(|(i, opt)| format!(
                                    "[{}] {} - {}",
                                    i + 1,
                                    opt.title,
                                    opt.description
                                ))
                                .collect::<Vec<_>>()
                                .join("\n")
                        )
                    }
                    Err(e) => format!("❌ Moonshoter 실패: {}", e),
                },
            },
            PhaseResult {
                name: "Governor".to_string(),
                icon: "📜".to_string(),
                content: match &phases.3 {
                    Ok(r) => {
                        format!(
                            "{}\n\n**점진적 대안:**\n{}",
                            r.analysis,
                            r.options
                                .iter()
                                .enumerate()
                                .map(|(i, opt)| format!(
                                    "[{}] {} - {}",
                                    i + 1,
                                    opt.title,
                                    opt.description
                                ))
                                .collect::<Vec<_>>()
                                .join("\n")
                        )
                    }
                    Err(e) => format!("❌ Governor 실패: {}", e),
                },
            },
        ];

        // 보고서 저장
        let docs_dir = Path::new("docs");
        let _ = std::fs::create_dir_all(docs_dir);

        let filename = format!(
            "hada_think_{}_online.md",
            chrono::Local::now().format("%Y%m%d_%H%M%S")
        );
        let report_path = docs_dir.join(&filename);

        let _ = std::fs::write(
            &report_path,
            format!(
                r#"## 🧩 HADA Think 온라인 분석 완료

**과제**: {}
**스펙**: {}
**날짜**: {}

### 🛡️ Phase 1: Inverter (역전 사고)

{}

### 🔬 Phase 2: Reducer (제1원리)

{}

### 🚀 Phase 3: Moonshoter (10X 사고)

{}

### 📜 Phase 4: Governor (원칙 관리)

{}

---

✅ **LLM 기반 실시간 분석 완료**
"#,
                task,
                spec_id,
                chrono::Local::now().format("%Y-%m-%d"),
                phase_results[0].content,
                phase_results[1].content,
                phase_results[2].content,
                phase_results[3].content
            ),
        );

        Ok(HadaThinkResult {
            task: task.to_string(),
            phases: phase_results,
            report_path: report_path.to_string_lossy().to_string(),
            is_online: true,
        })
    }

    /// 단일 에이전트 실행 (타임아웃 방지용)
    async fn run_single_agent(
        agent_name: &str,
        task: &str,
        context: &str,
    ) -> Result<crate::hada_types::AgentResponse, String> {
        use crate::hada_agents::execute_agent;
        use crate::hada_types::{Agent, AgentRequest};

        let agent = match agent_name {
            "Contra" | "Inverter" => Agent::Contra,
            "Radix" | "Reducer" => Agent::Radix,
            "Astra" | "Moonshoter" => Agent::Astra,
            "Lex" | "Governor" => Agent::Lex,
            "Summa" | "Paradox" => Agent::Summa,
            _ => return Err("Unknown agent".to_string()),
        };

        execute_agent(&AgentRequest {
            agent,
            task: task.to_string(),
            context: context.to_string(),
            input_options: vec![],
        })
        .await
    }

    /// 에이전트 실행 헬퍼 (async 함수)
    async fn run_agents(
        task: &str,
    ) -> (
        Result<crate::hada_types::AgentResponse, String>,
        Result<crate::hada_types::AgentResponse, String>,
        Result<crate::hada_types::AgentResponse, String>,
        Result<crate::hada_types::AgentResponse, String>,
    ) {
        use crate::hada_agents::execute_agent;
        use crate::hada_types::{Agent, AgentRequest};

        let contra = execute_agent(&AgentRequest {
            agent: Agent::Contra,
            task: task.to_string(),
            context: "리스크 분석 - 모든 계획의 파멸 시나리오 작성".to_string(),
            input_options: vec![],
        })
        .await;

        let radix = execute_agent(&AgentRequest {
            agent: Agent::Radix,
            task: task.to_string(),
            context: "제1원리 분석 - 관습 해체, 순수 데이터와 물리적 제약 추출".to_string(),
            input_options: vec![],
        })
        .await;

        let astra = execute_agent(&AgentRequest {
            agent: Agent::Astra,
            task: task.to_string(),
            context: "10X 사고 - 질적 도약 전략 제안".to_string(),
            input_options: vec![],
        })
        .await;

        let lex = execute_agent(&AgentRequest {
            agent: Agent::Lex,
            task: task.to_string(),
            context: "원칙 관리 - 결정 일관성 유지, 학습 시스템 구축".to_string(),
            input_options: vec![],
        })
        .await;

        (contra, radix, astra, lex)
    }

    // 템플릿 함수들
    fn contra_template(task: &str, spec: &str) -> String {
        format!(
            r#"🛡️ The Inverter (역전 사고)

**과제:** {}

**⚠️ 파멸적 시나리오:**

1. **형식주의의 함정**
   - 검증 지표를 충족시키기 위한 '가짜 활동'이 양산될 수 있습니다.
   - 실제 품질 개선이 아닌 지표 달성에만 집중하게 됩니다.

2. **생산성의 마비**
   - 검증 프로세스가 개발 워크플로우의 병목이 될 수 있습니다.

3. **보안 리스크**
   - 긴급한 상황에서 신속한 대응이 불가능해질 수 있습니다.

**오프라인 모드 분석** (스펙 내용):
```markdown
{}
```"#,
            task,
            spec.trim()
        )
    }

    fn radix_template(task: &str, spec: &str) -> String {
        format!(
            r#"🔬 The Reducer (제1원리)

**과제:** {}

**분석 접근:**

1. **핵심 구조 식별**
   - 기존 코드베이스와의 호환성을 유지합니다.
   - 새로운 검증 시스템을 최소한의 변경으로 통합합니다.

2. **점진적 도입**
   - Phase 1: 핵심 모듈에만 적용
   - Phase 2: 전체 시스템으로 확장

3. **롤백 기반 검증**
   - 개발자가 아닌 시스템이 검증 결과를 신뢰성 있게 수집합니다.

**오프라인 모드 분석** (스펙 내용):
```markdown
{}
```"#,
            task,
            spec.trim()
        )
    }

    fn astra_template(task: &str, spec: &str) -> String {
        format!(
            r#"🚀 The Moonshoter (10X 사고)

**과제:** {}

**10X 접근 전략:**

1. **AI 자동화 검증**
   - LLM을 활용하여 요구사항과 코드의 자동 매칭 검증.
   - Pull Request 시 자동 검증 봇을 통과하도록 설정.

2. **시각적 피드백**
   - 대시보드에서 실시간으로 매치율과 진행 상황을 표시.
   - 개발자에게 즉각적인 피드백을 제공합니다.

3. **지속적 통합**
   - 기존 테스트 스위트와 통합하여 CI 파이프라인에 포함.

**오프라인 모드 분석** (스펙 내용):
```markdown
{}
```"#,
            task,
            spec.trim()
        )
    }

    fn lex_template(task: &str, spec: &str) -> String {
        format!(
            r#"📜 The Governor (원칙 관리)

**과제:** {}

**거버넌스 원칙:**

1. **투명성**
   - 모든 검증 결과를 공개합니다.
   - 실패 사례와 해결 방법을 문서화합니다.

2. **일관성**
   - 동일한 기준이 모든 스펙에 적용됩니다.
   - 예외 사례는 명확한 사유와 함께 승인 절차를 거칩니다.

3. **진정성**
   - 새로운 검증 도구를 점진적으로 도입합니다.
   - 팀의 학습 곡선을 고려하여 속도를 조절합니다.

**오프라인 모드 분석** (스펙 내용):
```markdown
{}
```"#,
            task,
            spec.trim()
        )
    }

    fn summa_template(task: &str) -> String {
        format!(
            r#"🧩 The Paradox Orchestrator (패러독스 조율)

**과제:** {}

**종합 분석:**

| 관점 | Inverter (회피) | Reducer (보수) | Moonshoter (혁신) | Governor (점진) |
|------|---------------|---------------|----------------|---------------|
| **형식주의 vs 실질** | 메트릭 중심 팽창 경계 | 정적 분석 강제 | AI 자동화로 해결 | 점진적 도입 |
| **리스크 vs 혁신** | 안정성 우선 | 최소 변경 | 10X 추구 | 균형 접근 |

**권장 전략:** ⭐ 균형적 접근
- MVP: 핵심 모듈에만 적용 (Reducer + Governor)
- 성장: 단계적 확장
- 혁신: Moonshoter 아이디어 통합
"#,
            task
        )
    }
}

fn hada_spec_file_path(spec_id: &str) -> Result<PathBuf, String> {
    safe_spec_dir_path(&crate::gido_paths::specs_dir(), spec_id)
        .map(|path| path.join("requirements.md"))
        .map_err(|_| format!("유효하지 않은 스펙 ID입니다: {}", spec_id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hada_spec_file_path_rejects_traversal_ids() {
        for spec_id in ["", "../outside", "spec/../../outside", "/tmp/outside"] {
            assert!(hada_spec_file_path(spec_id).is_err());
        }
    }
}
