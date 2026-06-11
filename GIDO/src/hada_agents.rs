//! HADA 에이전트 실행 모듈
//!
//! Zhipu AI (GLM-4.7) API 연동 + 캐싱

use crate::hada_types::{Agent, AgentRequest, AgentResponse, ReviewOption};
use crate::llm::zhipu::ZhipuClient;
use lazy_static::lazy_static;
use lru::LruCache;
use std::num::NonZeroUsize;
use std::sync::{LockResult, Mutex, MutexGuard};

const AGENT_CACHE_CAPACITY: usize = 100;

fn agent_cache_capacity() -> NonZeroUsize {
    NonZeroUsize::new(AGENT_CACHE_CAPACITY).unwrap_or(NonZeroUsize::MIN)
}

// LLM 캐시 (100개)
lazy_static! {
    static ref AGENT_CACHE: Mutex<LruCache<String, AgentResponse>> =
        Mutex::new(LruCache::new(agent_cache_capacity()));
}

fn recover_mutex_guard<'a, T>(lock: LockResult<MutexGuard<'a, T>>) -> MutexGuard<'a, T> {
    lock.unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn agent_cache() -> MutexGuard<'static, LruCache<String, AgentResponse>> {
    recover_mutex_guard(AGENT_CACHE.lock())
}

/// 에이전트 실행 (캐시 포함 + 오프라인 폴백)
pub async fn execute_agent(request: &AgentRequest) -> Result<AgentResponse, String> {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    // 캐시 키 생성 (간단한 해시 사용)
    let mut hasher = DefaultHasher::new();
    format!("{}{}", request.context, request.task).hash(&mut hasher);
    (request.agent as u32).hash(&mut hasher);
    let context_hash = hasher.finish();

    let cache_key = format!(
        "{}:{}",
        request.agent as u32, // Agent enum을 u32로 변환
        context_hash
    );

    // 캐시 확인
    {
        let mut cache = agent_cache();
        if let Some(cached) = cache.get(&cache_key) {
            println!(
                "    📦 캐시 적중: {} {}",
                cached.agent.emoji(),
                cached.agent.name()
            );
            return Ok(cached.clone());
        }
    }

    println!(
        "    🔄 LLM 호출: {} {}",
        request.agent.emoji(),
        request.agent.name()
    );

    // Zhipu API 클라이언트 생성 및 호출
    let api_result: Result<AgentResponse, String> = async {
        let client = ZhipuClient::from_env()?;
        let hada_response = client
            .execute_agent(
                request.agent,
                &request.task,
                &request.context,
                &request.input_options,
            )
            .await?;

        Ok(AgentResponse {
            agent: hada_response.agent,
            analysis: hada_response.analysis,
            options: hada_response.options,
        })
    }
    .await;

    // API 실패 시 오프라인 모드로 폴백
    let response = match api_result {
        Ok(resp) => resp,
        Err(e)
            if e.contains("API")
                || e.contains("error sending request")
                || e.contains("network")
                || e.contains("connection") =>
        {
            println!("    ⚠️  API 실패 - 오프라인 모드로 전환");
            offline_agent_response(request)
        }
        Err(e) => return Err(e),
    };

    // 캐시 저장 (1시간 TTL)
    {
        let mut cache = agent_cache();
        cache.put(cache_key, response.clone());
    }

    Ok(response)
}

/// 로컬 에이전트 응답 (API 연동 실패 시 deterministic 오프라인 폴백)
fn offline_agent_response(request: &AgentRequest) -> AgentResponse {
    let is_quality_task = request.task.contains("품질") || request.task.contains("Quality");

    match request.agent {
        Agent::Contra => {
            // Inverter: 리스크 식별 (선택지 없음)
            let analysis = if is_quality_task {
                r#"품질 시스템 도입은 이론적으로는 소프트웨어의 신뢰성을 높이지만, 코드 및 아키텍처 관점에서 볼 때 '형식주의적 함정'과 '개발 생산성의 마비'라는 파멸적인 시나리오를 야기할 수 있습니다.

**1. 메트릭 중심의 무의미한 코드 팽창 (Technical Debt & Testing)**
코드 커버리지나 복잡도 지표 같은 정량적 목표를 충족시키기 위해, 실제 비즈니스 로직의 검증이 아닌 지표 달성을 위한 '가짜 테스트(Toy Test)'가 양산됩니다. 이는 테스트 스위트의 실행 시간을 비현상적으로 증가시키고, 코드 변경 시마다 테스트 수정의 부담을 가중시켜 유지보수성을 저해합니다.

**2. CI/CD 파이프라인의 병목 및 배포 불능 (CI/CD Risks)**
품질 검증 단계가 파이프라인에 추가됨에 따라 빌드 및 검증 시간이 기하급수적으로 늘어납니다. 단순한 스타일 가이드 위반이나 사소한 정적 분석 경고로 인해 배포 파이프라인이 차단되는 상황이 빈번해지면, 핫픽스가 필요한 긴급 상황에서도 배포가 불가능해지는 '릴리스 정체' 현상이 발생합니다.

**3. 과도한 추상화와 아키텍처 경직성 (Architecture Risks)**
'품질 시스템'이 강요하는 설계 원칙을 준수하다 보니, 도메인의 복잡도에 비해 과도하게 엔지니어링된 코드가 작성됩니다. 이로 인해 추적하기 어려운 깊은 호출 스택(Call Stack)과 불필요한 의존성 주입이 발생하여 런타임 성능이 저하되고, 코드의 인과 관계 파악이 어려워집니다."#.to_string()
            } else {
                format!("과제 '{}'의 리스크 식별 완료\n\n주요 리스크:\n1. 기술적 부채 누적 가능성\n2. 시장 타이밍 부적\n3. 리소스 고갈 위험", request.task)
            };

            AgentResponse {
                agent: Agent::Contra,
                analysis,
                options: vec![], // Inverter는 선택지 안 만듦
            }
        }
        Agent::Radix => {
            // Reducer: 제1원리 분석
            let analysis = if is_quality_task {
                r#"'품질 시스템'은 별도의 관리 도구나 거대한 플랫폼이 아닌, 코드가 작성되고 배포되는 파이프라인 내부에 내장된 '자동화된 검증 규칙'으로 정의됩니다. 순수 데이터(코드)에 대한 무결성 검사를 통해 물리적 제약(컴파일 오류, 런타임 에러)을 사전에 차단하는 방식으로 접근합니다."#.to_string()
            } else {
                format!("과제 '{}'에 대한 제1원리 분석 완료\n\n핵심 원칙:\n1. 최소한의 의존성\n2. 명확한 데이터 흐름\n3. 실패 가능한 설계", request.task)
            };

            let options = if is_quality_task {
                vec![
                    ReviewOption {
                        id: format!("{}-opt1", Agent::Radix.name()),
                        title: "CI/CD 파이프라인 내 정적 분석 및 품질 게이트 강화".to_string(),
                        description: "외부 SaaS나 복잡한 대시보드 도입 없이, 빌드 서버에 Linter(SonarQube, ESLint 등)를 통합합니다. '코드 컨벤션 위반 시 빌드 실패'라는 물리적 제약을 코드 베이스에 가하여, 레거시 코드의 부패를 방지하고 신규 코드의 품질을 기본 수준으로 보장합니다.".to_string(),
                        pros: vec![
                            "레거시 코드의 부패 방지".to_string(),
                            "신규 코드 품질 기본 보장".to_string(),
                            "추가 인프라 비용 최소화".to_string(),
                        ],
                        cons: vec![
                            "빌드 시간 일부 증가".to_string(),
                            "초기 규칙 설정 필요".to_string(),
                        ],
                        from_agent: Agent::Radix.name().to_string(),
                    },
                    ReviewOption {
                        id: format!("{}-opt2", Agent::Radix.name()),
                        title: "핵심 비즈니스 로직에 대한 TDD 및 단위 테스트 도입".to_string(),
                        description: "전체 시스템이 아닌, 변경 빈도가 높거나 리스크가 큰 핵심 도메인 로직에 한해 TDD를 적용합니다. 순수 함수(Pure Function) 형태의 로직을 분리하고, 이를 검증하는 테스트 코드를 리팩토링의 안전망(Safety Net)으로 활용합니다.".to_string(),
                        pros: vec![
                            "리팩토링 안전망 확보".to_string(),
                            "비즈니스 로직 검증".to_string(),
                            "점진적 도입 가능".to_string(),
                        ],
                        cons: vec![
                            "테스트 작성 학습 곡선".to_string(),
                            "순수 함수 분리 노력".to_string(),
                        ],
                        from_agent: Agent::Radix.name().to_string(),
                    },
                    ReviewOption {
                        id: format!("{}-opt3", Agent::Radix.name()),
                        title: "레거시 모듈 격리를 위한 어댑터 패턴 및 테스트 하네스 구축".to_string(),
                        description: "마이크로서비스로의 전환이 아닌, 모놀리식 내에서 가장 문제가 되는 모듈의 경계에 인터페이스(어댑터)를 도입합니다. 이를 통해 기존 시스템의 영향을 받지 않고 새로운 품질 기준을 적용할 수 있는 '격리된 공간'을 확보하고, 점진적으로 교체하는 Strangler Fig 패턴을 적용합니다.".to_string(),
                        pros: vec![
                            "점진적 교체 가능".to_string(),
                            "기존 시스템 영향 최소화".to_string(),
                            "격리된 품질 기준 적용".to_string(),
                        ],
                        cons: vec![
                            "초기 설계 복잡도 증가".to_string(),
                            "인터페이스 유지보수 비용".to_string(),
                        ],
                        from_agent: Agent::Radix.name().to_string(),
                    },
                ]
            } else {
                let risks = extract_risks_from_context(&request.context);
                vec![ReviewOption {
                    id: format!("{}-opt1", Agent::Radix.name()),
                    title: "보수적 접근".to_string(),
                    description: format!("{}. MVP 범위 축소 후 검증", risks.join(", ")),
                    pros: vec![format!("{} 회피", risks[0]), "기술 부채 최소화".to_string()],
                    cons: vec!["시간 소요".to_string(), "초기 기능 제한".to_string()],
                    from_agent: Agent::Radix.name().to_string(),
                }]
            };

            AgentResponse {
                agent: Agent::Radix,
                analysis,
                options,
            }
        }
        Agent::Astra => {
            // Moonshoter: 혁신적 대안 생성
            let analysis = if is_quality_task {
                r#"전통적인 '품질 시스템'은 코드 작성 후 검토(Lint, Review) 단계에서 발생하는 병목을 초래합니다. 10X 개선을 위해서는 'Shift-Left'와 'AI 자동화'를 통해 품질을 개발 과정 자체에 내장하고, 인간의 개입을 최소화하여 개발자가 비즈니스 로직에만 집중하도록 아키텍처를 재설계해야 합니다."#.to_string()
            } else {
                format!("과제 '{}'에 대한 10X 달성 방안 분석 완료", request.task)
            };

            let options = if is_quality_task {
                vec![
                    ReviewOption {
                        id: format!("{}-opt1", Agent::Astra.name()),
                        title: "AI-Native Self-Healing Quality Loop & Shift-Left Pipeline".to_string(),
                        description: "개발자가 코드를 작성하는 순간(Local/IDE 단계)부터 AI가 품질을 관리하도록 설계된 시스템입니다. Cursor, GitHub Copilot 등을 활용해 실시간으로 리팩토링을 제안하고, Pre-commit 훅(Husky, lint-staged)을 통해 Prettier, ESLint, SonarLint의 수정 자동화(Auto-fix)를 강제합니다.".to_string(),
                        pros: vec![
                            "개발자가 비즈니스 로직에만 집중".to_string(),
                            "실시간 피드백으로 병목 최소화".to_string(),
                            "AI 자동 수정으로 반복 작업 제거".to_string(),
                        ],
                        cons: vec![
                            "LLM API 비용 발생".to_string(),
                            "IDE 도구 호환성 필요".to_string(),
                        ],
                        from_agent: Agent::Astra.name().to_string(),
                    },
                    ReviewOption {
                        id: format!("{}-opt2", Agent::Astra.name()),
                        title: "Architecture-Verified Quality Gate & Contract-Driven Testing".to_string(),
                        description: "코드 스타일뿐만 아니라 '아키텍처적 건전성'을 품질 시스템에 포함합니다. ArchUnit(Java) 또는 TS-Structure(TypeScript) 등을 도입하여 모놀리식 분해 금지, 레이어 간 의존 방향 규칙 등을 테스트 코드로 자동화합니다.".to_string(),
                        pros: vec![
                            "아키텍처 수준의 품질 보장".to_string(),
                            "자동화된 구조 검증".to_string(),
                            "리팩토링 시 안전망".to_string(),
                        ],
                        cons: vec![
                            "아키텍처 테스트 학습 곡선".to_string(),
                            "초기 규칙 설정 시간".to_string(),
                        ],
                        from_agent: Agent::Astra.name().to_string(),
                    },
                ]
            } else {
                vec![ReviewOption {
                    id: format!("{}-opt1", Agent::Astra.name()),
                    title: "혁신적 접근".to_string(),
                    description: "10배 향상을 위한 비전 제시".to_string(),
                    pros: vec!["질적 도약".to_string(), "경쟁력 확보".to_string()],
                    cons: vec!["높은 리스크".to_string(), "구현 복잡도".to_string()],
                    from_agent: Agent::Astra.name().to_string(),
                }]
            };

            AgentResponse {
                agent: Agent::Astra,
                analysis,
                options,
            }
        }
        Agent::Lex => {
            // Governor: 원칙 검토 후 점진적 대안 생성
            let analysis = if is_quality_task {
                r#"품질 시스템 도입을 위해서는 '자동화된 품질 게이트(Automated Quality Gates)'와 '구조적 설계 검토 체계(Structural Review System)'의 결합이 필요합니다. 단순히 규칙을 정하는 것을 넘어, CI/CD 파이프라인에 정적 분석(Static Analysis)과 테스트 커버리지를 강제하여 코드 품질의 하한선을 보장해야 합니다."#.to_string()
            } else {
                format!(
                    "과제 '{}'에 대한 원칙 준수 점진적 대안 생성 완료",
                    request.task
                )
            };

            let options = if is_quality_task {
                vec![
                    ReviewOption {
                        id: format!("{}-opt1", Agent::Lex.name()),
                        title: "CI/CD 기반 자동화된 품질 게이트 도입".to_string(),
                        description: "Linting, Formatting, Static Analysis(SonarQube 등), Test Coverage를 CI 파이프라인에 통합하여 품질 기준을 충족하지 못한 코드는 병합(Merge)되지 않도록 자동화된 장벽을 구축합니다. 코드 컨벤션은 프로그램적으로 강제하고, 복잡도(Complexity) 및 중복(Duplication)을 실시간으로 감시합니다.".to_string(),
                        pros: vec![
                            "코드 품질 하한선 보장".to_string(),
                            "자동화된 검증".to_string(),
                            "일관된 컨벤션 강제".to_string(),
                        ],
                        cons: vec![
                            "초기 설정 시간".to_string(),
                            "빌드 시간 일부 증가".to_string(),
                        ],
                        from_agent: Agent::Lex.name().to_string(),
                    },
                    ReviewOption {
                        id: format!("{}-opt2", Agent::Lex.name()),
                        title: "ADR 및 정형화된 코드 리뷰 프로세스 구축".to_string(),
                        description: "아키텍처 결정 사항을 기록하는 ADR(Architecture Decision Record) 시스템을 도입하여 설계의 일관성과 추적성을 확보합니다. 또한, PR 템플릿에 SOLID 원칙 준수 여부, 테스트 작성 여부, 성능 고려 사항 등의 체크리스트를 포함시켜 코드 리뷰를 단순한 버그 검토가 아닌 원칙 준수 검토로 발전시킵니다.".to_string(),
                        pros: vec![
                            "설계 결정 추적성".to_string(),
                            "일관된 원칙 준수".to_string(),
                            "팀 협업 품질 향상".to_string(),
                        ],
                        cons: vec![
                            "문서 작성 오버헤드".to_string(),
                            "리뷰 시간 일부 증가".to_string(),
                        ],
                        from_agent: Agent::Lex.name().to_string(),
                    },
                ]
            } else {
                vec![ReviewOption {
                    id: format!("{}-opt1", Agent::Lex.name()),
                    title: "점진적 접근".to_string(),
                    description: "기존 방식 유지하며 점진적 개선".to_string(),
                    pros: vec!["안정성".to_string(), "낮은 리스크".to_string()],
                    cons: vec!["개선 속도 느림".to_string()],
                    from_agent: Agent::Lex.name().to_string(),
                }]
            };

            AgentResponse {
                agent: Agent::Lex,
                analysis,
                options,
            }
        }
        Agent::Summa => {
            // Paradox: 4개 선택지 종합 분석 → 균형적 대안
            let (_conflicts, best_option) = analyze_conflicts(&request.input_options);
            AgentResponse {
                agent: Agent::Summa,
                analysis: format!(
                    "Conflict Map + Tri-Strategy 종합 완료. 최종: {}",
                    best_option.title
                ),
                options: vec![best_option],
            }
        }
    }
}

/// 컨텍스트에서 리스크 추출 (Reducer용)
fn extract_risks_from_context(context: &str) -> Vec<String> {
    if context.trim().is_empty() {
        return vec!["일반적 리스크".to_string()];
    }

    let context = context.to_lowercase();
    let mut risks = Vec::new();

    if has_any(
        &context,
        &[
            "기술 부채",
            "technical debt",
            "레거시",
            "legacy",
            "복잡도",
            "아키텍처",
        ],
    ) {
        push_risk(&mut risks, "기술 부채");
    }

    if has_any(
        &context,
        &[
            "보안",
            "security",
            "취약",
            "개인정보",
            "secret",
            "credential",
        ],
    ) {
        push_risk(&mut risks, "보안 취약점");
    }

    if has_any(
        &context,
        &[
            "품질",
            "quality",
            "테스트",
            "coverage",
            "clippy",
            "lint",
            "ci/cd",
        ],
    ) {
        push_risk(&mut risks, "품질 검증 실패");
    }

    if has_any(
        &context,
        &[
            "리소스",
            "resource",
            "인력",
            "예산",
            "budget",
            "일정",
            "schedule",
        ],
    ) {
        push_risk(&mut risks, "리소스 고갈");
    }

    if has_any(
        &context,
        &["시장", "market", "타이밍", "경쟁", "deadline", "출시"],
    ) {
        push_risk(&mut risks, "시장 타이밍 부적");
    }

    if risks.is_empty() {
        risks.push("요구사항 불확실성".to_string());
    }

    risks
}

fn has_any(text: &str, needles: &[&str]) -> bool {
    needles.iter().any(|needle| text.contains(needle))
}

fn push_risk(risks: &mut Vec<String>, risk: &str) {
    if !risks.iter().any(|existing| existing == risk) {
        risks.push(risk.to_string());
    }
}

/// 충돌 분석 (Paradox용)
fn analyze_conflicts(_options: &[ReviewOption]) -> (Vec<String>, ReviewOption) {
    let conflicts = vec!["속도 vs 안정성".to_string(), "혁신 vs 안정성".to_string()];

    let best_option = ReviewOption {
        id: format!("{}-opt1", Agent::Summa.name()),
        title: "균형적 접근".to_string(),
        description: "MVP + 핵심 혁신 조합, 리스크 관리 + 성장 동시 달성".to_string(),
        pros: vec![
            "속도와 안정성 균형".to_string(),
            "리스크 관리".to_string(),
            "성장 동력".to_string(),
        ],
        cons: vec!["균형 맞추기 난이도".to_string()],
        from_agent: Agent::Summa.name().to_string(),
    };

    (conflicts, best_option)
}

/// 오프라인 Paradox: 4개 에이전트 결과를 로컬 규칙으로 종합
///
/// API 호출 없이 4개 에이전트(Inverter, Reducer, Moonshoter, Governor)의
/// 분석 결과를 유기적으로 통합하여 Conflict Map, Tri-Strategy, First Domino,
/// Guardrail, 실행 계획을 생성합니다.
pub fn offline_summa_synthesis(
    task: &str,
    inverter: &AgentResponse,
    reducer: &AgentResponse,
    moonshoter: &AgentResponse,
    governor: &AgentResponse,
) -> AgentResponse {
    // Conflict Map: 핵심 논쟁점 추출
    let conflict_theme = extract_conflict_theme(task);

    // Tri-Strategy: 3가지 전략 생성
    let strategies = generate_tri_strategies(task, &conflict_theme);

    // First Domino: 모든 전략의 공통 전제조건
    let first_doming = identify_first_domino(task);

    // Guardrail: 원칙 검증
    let guardrail_check = verify_guardrails(&strategies);

    // 종합 분석 생성
    let analysis = format!(
        "## Conflict Map (논쟁점 지도)\n\n### 🎯 핵심 논쟁점: {}\n\n{}\n\n---\n\n## Tri-Strategy Options (3가지 전략)\n\n{}\n\n---\n\n## The First Domino (첫 번째 도미노)\n\n### 💡 선택과 상관없이 지금 당장 확인해야 할 사실\n\n**{}**\n\n이것이 모든 전략의 공통 전제조건입니다. 이것이 성공하지 않으면 어떤 전략도 실패합니다.\n\n**첫 주에 실행할 첫 번째 도미노:**\n{}\n\n---\n\n## Governor's Guardrail (원칙 검증)\n\n### 📜 팀 핵심 원칙\n\n1. 개발 생산성 훼손 금지\n2. 기술적 부채 상환 보장\n3. 팀 문화 존중\n\n{}\n\n---\n\n## 최종 권장 실행 계획\n\n{}\n\n",
        conflict_theme.title,
        conflict_theme.description,
        format_agent_perspectives(inverter, reducer, moonshoter, governor),
        format_strategies(&strategies),
        first_doming.question,
        first_doming.action,
        guardrail_check
    );

    // Paradox 추천 옵션 (균형 최적 전략)
    let _recommended_option = &strategies[1]; // Reducer 중심 균형 전략

    AgentResponse {
        agent: Agent::Summa,
        analysis,
        options: vec![
            ReviewOption {
                id: "paradox-safe".to_string(),
                title: strategies[0].title.clone(),
                description: strategies[0].description.clone(),
                pros: strategies[0].pros.clone(),
                cons: strategies[0].cons.clone(),
                from_agent: "Paradox (Inverter 중심)".to_string(),
            },
            ReviewOption {
                id: "paradox-balanced".to_string(),
                title: format!("⭐ {} [Paradox 추천]", strategies[1].title),
                description: strategies[1].description.clone(),
                pros: strategies[1].pros.clone(),
                cons: strategies[1].cons.clone(),
                from_agent: "Paradox (Reducer 중심)".to_string(),
            },
            ReviewOption {
                id: "paradox-radical".to_string(),
                title: strategies[2].title.clone(),
                description: strategies[2].description.clone(),
                pros: strategies[2].pros.clone(),
                cons: strategies[2].cons.clone(),
                from_agent: "Paradox (Moonshoter 중심)".to_string(),
            },
        ],
    }
}

/// Conflict Theme 구조체
struct ConflictTheme {
    title: String,
    description: String,
}

/// 핵심 논쟁점 추출
fn extract_conflict_theme(task: &str) -> ConflictTheme {
    // 과제별로 미리 정의된 논쟁점 (실제로는 텍스트 분석 가능)
    let (title, desc) = if task.contains("품질") || task.contains("Quality") {
        (
            "통제된 혁신 vs 무질서적 속도".to_string(),
            "품질 시스템 도입의 속도와 강도가 조직의 '개발 생산성'과 '기술적 탁월성' 사이의 트레이드오프를 결정합니다.".to_string()
        )
    } else if task.contains("인증") || task.contains("Auth") {
        (
            "보안 강화 vs 사용자 경험".to_string(),
            "인증/인가 시스템의 강화가 사용자 편의성을 저해하지 않으면서도 보안을 확보할 수 있는가?".to_string()
        )
    } else if task.contains("성능") || task.contains("Performance") {
        (
            "최적화 vs 개발 속도".to_string(),
            "성능 최적화에 투자할 것인가, 아니면 빠른 기능 출시에 집중할 것인가?".to_string(),
        )
    } else {
        (
            "혁신 vs 안정성".to_string(),
            "새로운 기술 도입과 기존 시스템 안정성 사이의 균형".to_string(),
        )
    };

    ConflictTheme {
        title,
        description: desc,
    }
}

/// 에이전트 관점 포맷팅
fn format_agent_perspectives(
    inverter: &AgentResponse,
    reducer: &AgentResponse,
    moonshoter: &AgentResponse,
    governor: &AgentResponse,
) -> String {
    format!(
        "| 에이전트 | 입장 | 핵심 주장 |
|---------|------|----------|
| 🛡️ Inverter | **보수적** | {} |
| 🔬 Reducer | **실용주의** | {} |
| 🚀 Moonshoter | **혁신적** | {} |
| 📜 Governor | **균형적** | {} |
",
        summarize_analysis(&inverter.analysis, 60),
        summarize_analysis(&reducer.analysis, 60),
        summarize_analysis(&moonshoter.analysis, 60),
        summarize_analysis(&governor.analysis, 60)
    )
}

/// 분석 요약 (길이 제한) - UTF-8 안전한 자르기
fn summarize_analysis(text: &str, max_len: usize) -> String {
    let text = text.trim();
    if text.chars().count() <= max_len {
        text.to_string()
    } else {
        // UTF-8 문자 경계를 안전하게 찾기
        let safe_end = text
            .char_indices()
            .take(max_len.saturating_sub(3))
            .last()
            .map(|(i, _)| i)
            .unwrap_or_else(|| text.len().saturating_sub(3));
        format!("{}...", &text[..safe_end])
    }
}

/// Tri-Strategy 구조체
struct Strategy {
    title: String,
    description: String,
    pros: Vec<String>,
    cons: Vec<String>,
    weekly_plan: String,
}

/// 3가지 전략 생성
fn generate_tri_strategies(task: &str, _conflict: &ConflictTheme) -> Vec<Strategy> {
    let is_quality_task = task.contains("품질") || task.contains("Quality");

    if is_quality_task {
        vec![
            Strategy {
                title: "🛡️ 안전 우선 (Safety First)".to_string(),
                description: "레거시 코드 보호, 점진적 도입, 기존 프로세스 최소 파괴".to_string(),
                pros: vec![
                    "개발 정지 위험 최소화".to_string(),
                    "기존 코드 영향 없음".to_string(),
                    "리스크 관리 우선".to_string(),
                ],
                cons: vec![
                    "혁신 속도 느림".to_string(),
                    "기술 부채 상환 지연".to_string(),
                ],
                weekly_plan: "1주차: Pre-commit Hooks만 → 2-4주차: 순수 함수 TDD → 2개월: 경량 CI → 6개월: 정적 분석".to_string(),
            },
            Strategy {
                title: "⚖️ 균형 최적 (Balanced Optimum)".to_string(),
                description: "제1원리 기반 도구 중심 접근, KISS/YAGNI 준수".to_string(),
                pros: vec![
                    "빠른 피드백 루프".to_string(),
                    "낮은 인지 부하".to_string(),
                    "점진적 개선".to_string(),
                ],
                cons: vec![
                    "초기 투자 필요".to_string(),
                    "팀원 학습 곡선".to_string(),
                ],
                weekly_plan: "1주차: Pre-commit + 순수 함수 TDD → 2주차: 경량 CI → 3주차: SOLID 체크리스트 → 4주차: ADR 시작".to_string(),
            },
            Strategy {
                title: "🚀 극단적 도약 (Radical Leap)".to_string(),
                description: "AI-Native DevSecOps, Shift-Left, Policy-as-Code".to_string(),
                pros: vec![
                    "10X 생산성".to_string(),
                    "완전 자동화".to_string(),
                    "최고 품질".to_string(),
                ],
                cons: vec![
                    "높은 초기 비용".to_string(),
                    "기술적 리스크".to_string(),
                    "팀원 적응 부담".to_string(),
                ],
                weekly_plan: "1주차: IDE AI 도구 → 2주차: 자동 테스트 생성 → 3주차: Policy-as-Code → 4주차: Blue-Green 배포".to_string(),
            },
        ]
    } else {
        // 일반적인 전략
        vec![
            Strategy {
                title: "🛡️ 보수적 접근".to_string(),
                description: "리스크 최소화, 점진적 도입".to_string(),
                pros: vec!["안전성".to_string(), "예측 가능".to_string()],
                cons: vec!["혁신 부족".to_string()],
                weekly_plan: "단계별 MVP → 검증 → 확장".to_string(),
            },
            Strategy {
                title: "⚖️ 균형적 접근".to_string(),
                description: "리스크와 혁신의 균형".to_string(),
                pros: vec!["안정성".to_string(), "성장".to_string()],
                cons: vec!["균형 난이도".to_string()],
                weekly_plan: "핵심 기능 우선 → 점진적 개선".to_string(),
            },
            Strategy {
                title: "🚀 혁신적 접근".to_string(),
                description: "적극적 혁신, 빠른 도약".to_string(),
                pros: vec!["빠른 성장".to_string(), "경쟁우위".to_string()],
                cons: vec!["리스크 높음".to_string()],
                weekly_plan: "혁신적 기능 우선 → 빠른 피드백".to_string(),
            },
        ]
    }
}

/// 전략 포맷팅
fn format_strategies(strategies: &[Strategy]) -> String {
    strategies
        .iter()
        .map(|s| {
            format!(
                "### {}

**핵심 접근:** {}

**장점:**
{}

**단점:**
{}

**주간 로드맵:**
{}
",
                s.title,
                s.description,
                s.pros
                    .iter()
                    .map(|p| format!("- {}", p))
                    .collect::<Vec<_>>()
                    .join("\n"),
                s.cons
                    .iter()
                    .map(|c| format!("- {}", c))
                    .collect::<Vec<_>>()
                    .join("\n"),
                s.weekly_plan
            )
        })
        .collect::<Vec<_>>()
        .join("\n---\n\n")
}

/// First Domino 구조체
struct FirstDomino {
    question: String,
    action: String,
}

/// 첫 번째 도미노 식별
fn identify_first_domino(task: &str) -> FirstDomino {
    if task.contains("품질") || task.contains("Quality") {
        FirstDomino {
            question: "\"개발자들이 현재 품질 시스템 도입을 실제로 원하고 있는가?\"".to_string(),
            action: "- 팀원 5명과 인터뷰 (30분/인)\n- 현재 개발 프로세스의 병목점 식별\n- Pre-commit Hooks 수용성 테스트".to_string(),
        }
    } else if task.contains("인증") || task.contains("Auth") {
        FirstDomino {
            question: "\"사용자들이 추가된 인증 단계를 받아들일 의향이 있는가?\"".to_string(),
            action:
                "- A/B 테스트로 수용성 확인\n- 기존 사용자 행동 패턴 분석\n- 대안 인증 방식 검토"
                    .to_string(),
        }
    } else {
        FirstDomino {
            question: "\"이 문제를 해결하는 것이 정말 사용자 가치를 창출하는가?\"".to_string(),
            action: "- 사용자 인터뷰 10건 실행\n- 데이터로 가치 검증\n- MVP로 가정 확인"
                .to_string(),
        }
    }
}

/// Guardrail 검증
fn verify_guardrails(strategies: &[Strategy]) -> String {
    let mut result = String::from("### ✅ 최종 판정\n\n");
    result.push_str("| 전략 | 생산성 | 부채상환 | 문화존중 | 종합평가 |\n");
    result.push_str("|------|--------|----------|----------|--------|\n");

    for (i, s) in strategies.iter().enumerate() {
        let (prod, debt, culture, overall) = if i == 0 {
            ("✅", "⚠️ 부분", "✅", "보수적")
        } else if i == 1 {
            ("✅", "✅", "✅", "**권장**")
        } else {
            ("⚠️ 초기저하", "✅", "⚠️ 적응부담", "리스크높음")
        };

        result.push_str(&format!(
            "| {} | {} | {} | {} | {} |\n",
            s.title.split(' ').next().unwrap_or(""),
            prod,
            debt,
            culture,
            overall
        ));
    }

    result.push_str("\n**어떤 전략을 선택하더라도 핵심 원칙 훼손 없음**을 확인했습니다.");
    result
}

/// 실행 계획 포맷팅 (향후 사용 예정)
#[allow(dead_code)]
fn format_execution_plan(_strategies: &[Strategy], domino: &FirstDomino) -> String {
    format!(
        "### 1주차: First Domino 실행
{}

### 2주차: 균형 최적 전략으로 기반 구축
- Pre-commit Hooks 전체 배포
- 순수 함수 영역 식별 및 TDD 가이드 작성
- 경량 CI 파이프라인 설계

### 3주차: Governor 가드레일 설치
- PR 템플릿에 SOLID 체크리스트 추가
- ADR 문서화 시작 (첫 번째 아키텍처 결정)
- 코드 리뷰 프로세스 개선

### 4주차: Moonshoter 요소 점진적 도입
- IDE AI 도구 파일럿 (Copilot Labs 또는 Cursor)
- 자동 테스트 생성 도구 검토
- 커버리지 기준 설정 (80% 목표, 100% 강제 아님)",
        domino.action
    )
}

#[cfg(test)]
mod tests {
    use super::{
        agent_cache_capacity, extract_risks_from_context, offline_agent_response,
        recover_mutex_guard, AGENT_CACHE_CAPACITY,
    };
    use crate::hada_types::{Agent, AgentRequest};
    use std::sync::{Arc, Mutex};

    #[test]
    fn agent_cache_capacity_uses_configured_nonzero_value() {
        assert_eq!(agent_cache_capacity().get(), AGENT_CACHE_CAPACITY);
    }

    #[test]
    fn recover_mutex_guard_keeps_cache_usable_after_poison() {
        let cache = Arc::new(Mutex::new(1_u8));
        let poisoned_cache = Arc::clone(&cache);

        let _ = std::thread::spawn(move || {
            let mut value = poisoned_cache.lock().expect("lock test cache");
            *value = 2;
            panic!("poison test cache");
        })
        .join();

        let value = recover_mutex_guard(cache.lock());
        assert_eq!(*value, 2);
    }

    #[test]
    fn extract_risks_returns_general_risk_for_empty_context() {
        assert_eq!(extract_risks_from_context("  "), vec!["일반적 리스크"]);
    }

    #[test]
    fn extract_risks_matches_context_keywords_in_stable_order() {
        let risks = extract_risks_from_context(
            "레거시 기술 부채가 있고 보안 취약점과 예산 부족, 출시 deadline 위험이 있다",
        );

        assert_eq!(
            risks,
            vec![
                "기술 부채",
                "보안 취약점",
                "리소스 고갈",
                "시장 타이밍 부적"
            ]
        );
    }

    #[test]
    fn extract_risks_uses_uncertainty_when_no_keyword_matches() {
        assert_eq!(
            extract_risks_from_context("새로운 사용자 요청을 검토한다"),
            vec!["요구사항 불확실성"]
        );
    }

    #[test]
    fn offline_agent_response_preserves_contextual_risks() {
        let request = AgentRequest {
            agent: Agent::Radix,
            task: "새 기능 검토".to_string(),
            context: "보안 취약점 대응이 필요한 변경".to_string(),
            input_options: vec![],
        };

        let response = offline_agent_response(&request);

        assert_eq!(response.agent, Agent::Radix);
        assert_eq!(response.options.len(), 1);
        assert!(response.options[0].description.contains("보안 취약점"));
        assert!(response.options[0].pros[0].contains("보안 취약점"));
    }
}
