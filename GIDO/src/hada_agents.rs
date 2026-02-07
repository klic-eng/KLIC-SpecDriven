//! HADA 에이전트 실행 모듈
//!
//! Zhipu AI (GLM-4.7) API 연동 + 캐싱

use crate::hada_types::{AgentRequest, AgentResponse, ReviewOption, Agent};
use crate::llm::zhipu::ZhipuClient;
use std::time::Duration;
use lru::LruCache;
use std::sync::Mutex;
use lazy_static::lazy_static;
use std::num::NonZeroUsize;

// LLM 캐시 (100개)
lazy_static! {
    static ref AGENT_CACHE: Mutex<LruCache<String, AgentResponse>> =
        Mutex::new(LruCache::new(NonZeroUsize::new(100).unwrap()));
}

/// 에이전트 실행 (캐시 포함)
pub async fn execute_agent(request: &AgentRequest) -> Result<AgentResponse, String> {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    // 캐시 키 생성 (간단한 해시 사용)
    let mut hasher = DefaultHasher::new();
    format!("{}{}", request.context, request.task).hash(&mut hasher);
    (request.agent as u32).hash(&mut hasher);
    let context_hash = hasher.finish();

    let cache_key = format!("{}:{}",
        request.agent as u32,  // Agent enum을 u32로 변환
        context_hash
    );

    // 캐시 확인
    {
        let mut cache = AGENT_CACHE.lock().unwrap();
        if let Some(cached) = cache.get(&cache_key) {
            println!("    📦 캐시 적중: {} {}", cached.agent.emoji(), cached.agent.name());
            return Ok(cached.clone());
        }
    }

    println!("    🔄 LLM 호출: {} {}", request.agent.emoji(), request.agent.name());

    // Zhipu API 클라이언트 생성 및 호출
    let client = ZhipuClient::from_env()?;

    let hada_response = client
        .execute_agent(
            request.agent,
            &request.task,
            &request.context,
            &request.input_options,
        )
        .await?;

    let response = AgentResponse {
        agent: hada_response.agent,
        analysis: hada_response.analysis,
        options: hada_response.options,
    };

    // 캐시 저장 (1시간 TTL)
    {
        let mut cache = AGENT_CACHE.lock().unwrap();
        cache.put(cache_key, response.clone());
    }

    Ok(response)
}

/// Mock 에이전트 응답 (API 연동 실패 시 폴백)
async fn mock_agent_response(request: &AgentRequest) -> AgentResponse {
    use tokio::time::sleep;
    sleep(Duration::from_millis(500)).await; // 시뮬레이션

    match request.agent {
        Agent::Inverter => {
            // Inverter: 리스크 식별 (선택지 없음)
            AgentResponse {
                agent: Agent::Inverter,
                analysis: format!("과제 '{}'의 리스크 식별 완료", request.task),
                options: vec![],  // Inverter는 선택지 안 만듦
            }
        }
        Agent::Reducer => {
            // Reducer: Inverter의 리스크 분석 결과를 보고 보수적 대안 생성 (Phase 3: 품질 게이트 통합)
            let risks = extract_risks_from_context(&request.context);
            AgentResponse {
                agent: Agent::Reducer,
                analysis: format!("식별된 리스크 회피 대안 생성 완료"),
                options: vec![
                    ReviewOption {
                        id: format!("{}-opt1", Agent::Reducer.name()),
                        title: "품질 게이트 도입".to_string(),
                        description: format!("CI/CD 파이프라인에 품질 게이트 추가. {}", risks.join(", ")),
                        pros: vec![
                            "코드 품질 강제".to_string(),
                            "자동화된 검증".to_string(),
                            format!("{} 리스크 완화", risks[0]),
                        ],
                        cons: vec![
                            "빌드 시간 증가".to_string(),
                            "거부할 수 있는 코드 반영".to_string(),
                        ],
                        from_agent: Agent::Reducer.name().to_string(),
                    },
                    ReviewOption {
                        id: format!("{}-opt2", Agent::Reducer.name()),
                        title: "보수적 접근".to_string(),
                        description: format!("{}. MVP 범위 축소 후 검증", risks.join(", ")),
                        pros: vec![
                            format!("{} 회피", risks[0]),
                            "기술 부채 최소화".to_string(),
                        ],
                        cons: vec![
                            "시간 소요".to_string(),
                            "초기 기능 제한".to_string(),
                        ],
                        from_agent: Agent::Reducer.name().to_string(),
                    },
                ],
            }
        }
        Agent::Moonshoter => {
            // Moonshoter: 혁신적 대안 생성 (Phase 3: 품질 시스템 자동화)
            AgentResponse {
                agent: Agent::Moonshoter,
                analysis: format!("10X 달성 방안 분석 완료"),
                options: vec![ReviewOption {
                    id: format!("{}-opt1", Agent::Moonshoter.name()),
                    title: "AI 기반 품질 자동화".to_string(),
                    description: "LLM으로 스펙→코드 자동 생성 + 품질 게이트 자동 검증".to_string(),
                    pros: vec![
                        "10배 빠른 개발".to_string(),
                        "인건 실수 최소화".to_string(),
                        "품질 일관성 보장".to_string(),
                    ],
                    cons: vec![
                        "LLM API 비용".to_string(),
                        "품질 기준 설정 필요".to_string(),
                        "거대참 위험".to_string(),
                    ],
                    from_agent: Agent::Moonshoter.name().to_string(),
                }],
            }
        }
        Agent::Governor => {
            // Governor: 원칙 검토 후 점진적 대안 생성
            AgentResponse {
                agent: Agent::Governor,
                analysis: "원칙 준수 점진적 대안 생성 완료".to_string(),
                options: vec![ReviewOption {
                    id: format!("{}-opt1", Agent::Governor.name()),
                    title: "점진적 접근".to_string(),
                    description: "기존 UI 개선, 점진적 기능 추가".to_string(),
                    pros: vec![
                        "안정성".to_string(),
                        "낮은 리스크".to_string(),
                    ],
                    cons: vec![
                        "경쟁사 대비 열위".to_string(),
                        "점진적 개선".to_string(),
                    ],
                    from_agent: Agent::Governor.name().to_string(),
                }],
            }
        }
        Agent::Paradox => {
            // Paradox: 4개 선택지 종합 분석 → 균형적 대안
            let (_conflicts, best_option) = analyze_conflicts(&request.input_options);
            AgentResponse {
                agent: Agent::Paradox,
                analysis: format!("Conflict Map + Tri-Strategy 종합 완료. 최종: {}", best_option.title),
                options: vec![best_option],
            }
        }
    }
}

/// 컨텍스트에서 리스크 추출 (Reducer용)
fn extract_risks_from_context(context: &str) -> Vec<String> {
    // TODO: 추후 LLM으로 실제 분석
    // 현재는 하드코딩된 리스크 반환
    if !context.is_empty() {
        vec![
            "기술 부채".to_string(),
            "시장 타이밍 부적".to_string(),
            "리소스 고갈".to_string(),
        ]
    } else {
        vec!["일반적 리스크".to_string()]
    }
}

/// 충돌 분석 (Paradox용)
fn analyze_conflicts(_options: &[ReviewOption]) -> (Vec<String>, ReviewOption) {
    let conflicts = vec![
        "속도 vs 안정성".to_string(),
        "혁신 vs 안정성".to_string(),
    ];

    let best_option = ReviewOption {
        id: format!("{}-opt1", Agent::Paradox.name()),
        title: "균형적 접근".to_string(),
        description: "MVP + 핵심 혁신 조합, 리스크 관리 + 성장 동시 달성".to_string(),
        pros: vec![
            "속도와 안정성 균형".to_string(),
            "리스크 관리".to_string(),
            "성장 동력".to_string(),
        ],
        cons: vec![
            "균형 맞추기 난이도".to_string(),
        ],
        from_agent: Agent::Paradox.name().to_string(),
    };

    (conflicts, best_option)
}
