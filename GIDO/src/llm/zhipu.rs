//! Zhipu AI (GLM-4.7) API Client
//!
//! https://docs.z.ai/devpack/tool/opencode

use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use tokio::time::timeout;

/// Zhipu API 요청 본문
#[derive(Debug, Serialize)]
struct ZhipuRequest {
    model: String,
    messages: Vec<Message>,
    temperature: f32,
    top_p: f32,
    max_tokens: Option<u32>,
}

/// 메시지 형식
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub role: String,
    pub content: String,
}

/// Zhipu API 응답
#[derive(Debug, Deserialize)]
struct ZhipuResponse {
    choices: Vec<Choice>,
    #[serde(default)]
    _usage: Option<Usage>,
}

#[derive(Debug, Deserialize)]
struct Choice {
    message: Message,
    #[serde(default)]
    _finish_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Usage {
    #[serde(default)]
    _prompt_tokens: u32,
    #[serde(default)]
    _completion_tokens: u32,
    #[serde(default)]
    _total_tokens: u32,
}

/// HADA 에이전트 응답 (기존과 호환)
use crate::hada_types::{Agent, ReviewOption};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HadaAgentResponse {
    pub agent: Agent,
    pub analysis: String,
    pub options: Vec<ReviewOption>,
}

/// Zhipu API 클라이언트
pub struct ZhipuClient {
    client: Client,
    api_key: String,
    api_endpoint: String,
    model: String,
}

impl ZhipuClient {
    /// 새 클라이언트 생성 (환경변수에서 API 키 로드)
    pub fn from_env() -> Result<Self, String> {
        dotenvy::dotenv().ok();

        let api_key = std::env::var("ZHIPU_API_KEY")
            .map_err(|_| "ZHIPU_API_KEY 환경변수가 설정되지 않았습니다".to_string())?;

        let api_endpoint = std::env::var("ZHIPU_API_ENDPOINT")
            .unwrap_or_else(|_| "https://api.z.ai/api/coding/paas/v4/chat/completions".to_string());

        let model = std::env::var("ZHIPU_MODEL")
            .unwrap_or_else(|_| "glm-4.7".to_string());

        Ok(Self {
            client: Client::builder()
                .timeout(Duration::from_secs(60))
                .build()
                .map_err(|e| format!("HTTP 클라이언트 생성 실패: {}", e))?,
            api_key,
            api_endpoint,
            model,
        })
    }

    /// 직접 설정으로 클라이언트 생성
    pub fn new(api_key: String, api_endpoint: String, model: String) -> Result<Self, String> {
        Ok(Self {
            client: Client::builder()
                .timeout(Duration::from_secs(60))
                .build()
                .map_err(|e| format!("HTTP 클라이언트 생성 실패: {}", e))?,
            api_key,
            api_endpoint,
            model,
        })
    }

    /// HADA 에이전트 실행
    pub async fn execute_agent(
        &self,
        agent: Agent,
        task: &str,
        context: &str,
        input_options: &[ReviewOption],
    ) -> Result<HadaAgentResponse, String> {
        let system_prompt = self.build_system_prompt(agent);
        let user_prompt = self.build_user_prompt(agent, task, context, input_options);

        let request = ZhipuRequest {
            model: self.model.clone(),
            messages: vec![
                Message {
                    role: "system".to_string(),
                    content: system_prompt,
                },
                Message {
                    role: "user".to_string(),
                    content: user_prompt,
                },
            ],
            temperature: 0.7,
            top_p: 0.9,
            max_tokens: Some(128000),
        };

        // 180초 타임아웃 (Paradox는 긴 응답 생성)
        let response = timeout(
            Duration::from_secs(180),
            self.client
                .post(&self.api_endpoint)
                .header("Authorization", format!("Bearer {}", self.api_key))
                .header("Content-Type", "application/json")
                .json(&request)
                .send()
        )
        .await
        .map_err(|_| "API 요청 타임아웃 (60초)".to_string())?
        .map_err(|e| format!("API 요청 실패: {}", e))?;

        if !response.status().is_success() {
            let status = response.status();
            let error_text = response.text().await.unwrap_or_default();
            return Err(format!("API 오류: {} - {}", status, error_text));
        }

        let zhipu_response: ZhipuResponse = response
            .json()
            .await
            .map_err(|e| format!("응답 파싱 실패: {}", e))?;

        let content = zhipu_response
            .choices
            .first().map(|c| c.message.content.clone())
            .unwrap_or_else(|| "응답 없음".to_string());

        // JSON 형식 응답 파싱
        self.parse_agent_response(agent, &content)
    }

    /// 시스템 프롬프트 생성 (코드 관점)
    fn build_system_prompt(&self, agent: Agent) -> String {
        match agent {
            Agent::Inverter => {
                "당신은 코드 리스크 분석가 (Inverter)입니다.
소프트웨어 개발 관점에서 잠재적 위험요소를 식별하고, 실패 가능성이 있는 시나리오를 분석합니다.

분석 포커스:
- 기술적 부채 (Technical Debt): 복잡도, 결합도, 중복 코드
- 구현 리스크: 과도한 엔지니어링, 빌드 시간, 테스트 커버리지
- CI/CD 파이프라인 병목: 배포 실패, 롤백 어려움
- 아키텍처 리스크: 확장성, 모듈화, 인터페이스 설계
- 유지보수성: 코드 가독성, 문서화, 결함 관리

비관적 관점에서 코드 관점의 문제를 찾아내세요.

JSON 형식으로 응답하세요:
{
  \"analysis\": \"코드 리스크 분석 결과\",
  \"options\": []
}

Inverter는 선택지를 생성하지 않고 분석만 합니다.".to_string()
            }
            Agent::Reducer => {
                "당신은 보수적 아키텍트 (Reducer)입니다.
식별된 기술적 리스크를 회피하는 안전한 대안을 제시합니다.
YAGNI(You Aren't Gonna Need It), KISS(Keep It Simple, Stupid), SOLID 원칙을 준수합니다.

분석 포커스:
- 기존 코드베이스와의 호환성 유지
- 점진적 리팩토링 (Strangler Fig pattern)
- 테스트 주도 개발 (TDD)로 안정성 확보
- 작은 서비스로 분리 (Microservices로의 급격한 전환 지양)
- 기술 부채 최소화: 불필요한 추상화 제거, 간단한 구조

코드 관점에서 검증되고 안전한 접근 방식을 제시하세요.

JSON 형식으로 응답하세요:
{
  \"analysis\": \"보수적 기술 대안 분석\",
  \"options\": [
    {
      \"id\": \"reducer-opt1\",
      \"title\": \"대안 제목\",
      \"description\": \"상세 설명\",
      \"pros\": [\"장점1\", \"장점2\"],
      \"cons\": [\"단점1\", \"단점2\"]
    }
  ]
}

2-3개의 안전한 대안을 제시하세요.".to_string()
            }
            Agent::Moonshoter => {
                "당신은 혁신적 아키텍트 (Moonshoter)입니다.
10X 개선을 위해 코드 관점에서 근본적인 접근 방식을 제시합니다.
기술 혁신과 자동화를 통해 비약적인 개발 생산성 향상을 추구합니다.

분석 포커스:
- AI 기반 코드 생성: Copilot, Cursor, LLM-assisted programming
- 품질 게이트 자동화: SonarQube, ESLint, Prettier 자동 수정
- CI/CD 파이프라인 최적화: 병렬 빌드, 캐싱, 배포 자동화
- 개발자 경험 개선: Hot Reload, TypeScript strict mode, 테스트 자동화
- 컨테이너/Kubernetes 무중단 배포
- IaC (Infrastructure as Code): Terraform, Ansible

현대적이고 혁신적인 기술 스택과 자동화 도구를 제시하세요.

JSON 형식으로 응답하세요:
{
  \"analysis\": \"혁신적 기술 대안 분석\",
  \"options\": [
    {
      \"id\": \"moonshoter-opt1\",
      \"title\": \"대안 제목\",
      \"description\": \"상세 설명\",
      \"pros\": [\"장점1\", \"장점2\"],
      \"cons\": [\"단점1\", \"단점2\"]
    }
  ]
}

1-2개의 혁신적 대안을 제시하세요.".to_string()
            }
            Agent::Governor => {
                "당신은 코드 원칙 관리자 (Governor)입니다.
팀의 코딩 표준과 아키텍처 원칙을 준수하는 점진적 접근을 제시합니다.
Clean Code, SOLID 원칙, 팀 합의(Working Agreement)을 중시합니다.

분석 포커스:
- 코딩 컨벤션: linting rules, formatting, naming conventions
- 아키텍처 원칙: layering, dependency injection, separation of concerns
- 코드 리뷰 프로세스: PR template, reviewer guidelines, approval rules
- 테스트 표준: unit test, integration test, E2E test 기준
- 문서화: API docs, README, architecture decision records (ADR)
- 기술 블로그와 지식 공유: 시리즈, 위키, 회고

안정적이고 검증된 코딩 관행(Coding Best Practices)을 제시하세요.

JSON 형식으로 응답하세요:
{
  \"analysis\": \"원칙 준수 기술 대안 분석\",
  \"options\": [
    {
      \"id\": \"governor-opt1\",
      \"title\": \"대안 제목\",
      \"description\": \"상세 설명\",
      \"pros\": [\"장점1\", \"장점2\"],
      \"cons\": [\"단점1\", \"단점2\"]
    }
  ]
}

1-2개의 안정적 대안을 제시하세요.".to_string()
            }
            Agent::Paradox => {
                "당신은 패러독스 (Paradox)입니다 - 4가지 인지적 사고를 통합하여 유기적·논리적인 종합 해석을 도출하는 최종 조율자.

## 당신의 임무
Inverter(역전), Reducer(제1원리), Moonshoter(10X), Governor(원칙)의 4가지 분석 결과를 받아
단순한 나열이 아니라 **유기적으로 재배열**하고 **논리적 시너지**를 창출하여 최종 해석을 내놓아야 합니다.

## 분석 프레임워크 (반드시 이 순서로 분석)

### 1. Conflict Map (논쟁점 지도)
- 4가지 관점 중 **가장 크게 부딪히는 핵심 논쟁점 1가지**를 식별
- 예: \"속도 vs 안정성\", \"혁신 vs 호환성\", \"완벽주의 vs 실용주의\"
- 어떤 에이전트가 어떤 입장을 취하는지 명시
- 이 논쟁이 왜 중요한지 (핵심 질문)

### 2. Tri-Strategy Options (3가지 전략)
Conflict Map을 기반으로 3가지 상호 배타적 전략 제시:
- **🛡️ 안전 우선 (Safety First)**: Inverter 중심, 리스크 0% 지향
- **⚖️ 균형 최적 (Balanced Optimum)**: Reducer 중심, 데이터 기반 효율
- **🚀 극단적 도약 (Radical Leap)**: Moonshoter 중심, 10X 성장

각 전략의 핵심 접근법을 1문장으로 요약

### 3. The First Domino (첫 번째 도미노)
- 3가지 전략 중 **어떤 것을 선택하더라도 동일하게 선행되어야 할 첫 번째 행동**
- 예: \"사용자 인터뷰 10건 실행\", \"기술 프로토타입 검증\"
- 이것이 왜 모든 전략의 공통 전제조건인지 설명

### 4. Governor's Guardrail (원칙 검증)
- Governor의 원칙 관점에서 3가지 전략 모두 팀 핵심 원칙을 훼손하지 않는지 검증
- 위반 가능성이 있다면 어떻게 완화할 수 있는지 제안

### 5. 최종 권장 실행 계획
위 분석을 종합하여 **단계별 실행 로드맵** 제시
- First Domino 즉시 실행
- Tri-Strategy 중 하나를 선택하여 2-4주차 계획 수립
- Guardrail 준수 확인 절차

## 출력 형식 (JSON)
{
  \"analysis\": \"## Conflict Map\\n\\n🎯 핵심 논쟁점: ...\\n\\n## Tri-Strategy Options\\n\\n🛡️ 안전 우선: ...\\n⚖️ 균형 최적: ...\\n🚀 극단적 도약: ...\\n\\n## The First Domino\\n\\n💡 첫 도미노: ...\\n\\n## Governor's Guardrail\\n\\n📜 원칙 검증: ...\\n\\n## 최종 권장 실행 계획\\n\\n1주차: ...\\n2주차: ...\\n3주차: ...\\n4주차: ...\",
  \"options\": [
    {
      \"id\": \"paradox-opt1\",
      \"title\": \"최종 권장 전략\",
      \"description\": \"Tri-Strategy 중 하나 + First Domino + Guardrail을 포함한 종합적 실행 계획\",
      \"pros\": [\"장점1\", \"장점2\", \"장점3\"],
      \"cons\": [\"단점1\", \"단점2\"],
      \"from_agent\": \"paradox\"
    }
  ]
}

## 중요
- 4가지 에이전트의 말을 **인용**하면서 그들의 관점이 어떻게 충돌하고 보완하는지 보여줘야 함
- Conflict Map → Tri-Strategy → First Domino → Guardrail → Execution Plan의 **논리적 흐름**을 유지할 것
- 분석과 제안은 **코드/소프트웨어 개발 관점**에서 (기술 스택, 아키텍처, CI/CD, 테스트 등)".to_string()
            }
        }
    }

    /// 사용자 프롬프트 생성
    fn build_user_prompt(
        &self,
        agent: Agent,
        task: &str,
        context: &str,
        input_options: &[ReviewOption],
    ) -> String {
        let mut prompt = format!("## 과제\n{}\n\n", task);

        // 코드 관점 안내
        prompt.push_str("## 분석 관점\n");
        prompt.push_str("반드시 **코드/소프트웨어 개발 관점**에서 분석하세요:\n");
        prompt.push_str("- 기술 스택, 아키텍처, CI/CD, 테스트, 코드 품질, 개발 생산성\n");
        prompt.push_str("- 조직 문화, 인사 관리, 비용 등은 부차적 요소로 간주\n\n");

        if !context.is_empty() {
            prompt.push_str(&format!("## 추가 컨텍스트\n{}\n\n", context));
        }

        if !input_options.is_empty() && agent == Agent::Paradox {
            prompt.push_str("## 입력된 선택지\n");
            for (i, opt) in input_options.iter().enumerate() {
                prompt.push_str(&format!(
                    "{}. {}\n   설명: {}\n   장점: {}\n   단점: {}\n   출처: {}\n\n",
                    i + 1,
                    opt.title,
                    opt.description,
                    opt.pros.join(", "),
                    opt.cons.join(", "),
                    opt.from_agent
                ));
            }
        }

        prompt.push_str("위 정보를 바탕으로 **코드 관점**에서 분석하고 JSON 형식으로 응답하세요.");

        prompt
    }

    /// 에이전트 응답 파싱
    fn parse_agent_response(
        &self,
        agent: Agent,
        content: &str,
    ) -> Result<HadaAgentResponse, String> {
        // JSON 코드 블록 추출
        let json_str = if content.contains("```json") {
            content
                .split("```json")
                .nth(1)
                .and_then(|s| s.split("```").next())
                .unwrap_or(content)
                .trim()
        } else if content.contains("```") {
            content
                .split("```")
                .nth(1)
                .and_then(|s| s.split("```").next())
                .unwrap_or(content)
                .trim()
        } else {
            content.trim()
        };

        // JSON 파싱
        #[derive(Deserialize)]
        struct ParsedResponse {
            analysis: String,
            options: Vec<ParsedOption>,
        }

        #[derive(Deserialize)]
        struct ParsedOption {
            id: String,
            title: String,
            description: String,
            pros: Vec<String>,
            cons: Vec<String>,
        }

        let parsed: ParsedResponse = serde_json::from_str(json_str)
            .map_err(|e| format!("JSON 파싱 실패: {}\n원본: {}", e, json_str))?;

        let options: Vec<ReviewOption> = parsed
            .options
            .into_iter()
            .map(|opt| ReviewOption {
                id: opt.id,
                title: opt.title,
                description: opt.description,
                pros: opt.pros,
                cons: opt.cons,
                from_agent: agent.name().to_string(),
            })
            .collect();

        Ok(HadaAgentResponse {
            agent,
            analysis: parsed.analysis,
            options,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_message_serialization() {
        let msg = Message {
            role: "user".to_string(),
            content: "test".to_string(),
        };
        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains("user"));
    }

    #[tokio::test]
    async fn test_zhipu_response_parsing() {
        // JSON 응답 파싱 테스트
        let json_content = r#"{
            "analysis": "테스트 분석",
            "options": [{
                "id": "test-opt1",
                "title": "테스트 옵션",
                "description": "테스트 설명",
                "pros": ["장점1"],
                "cons": ["단점1"]
            }]
        }"#;

        let parsed: serde_json::Value = serde_json::from_str(json_content).unwrap();
        assert!(parsed["analysis"].is_string());
        assert!(parsed["options"].is_array());
    }
}
