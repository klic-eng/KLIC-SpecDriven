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
    usage: Option<Usage>,
}

#[derive(Debug, Deserialize)]
struct Choice {
    message: Message,
    finish_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Usage {
    prompt_tokens: u32,
    completion_tokens: u32,
    total_tokens: u32,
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
            .unwrap_or_else(|_| "https://open.bigmodel.cn/api/paas/v4/chat/completions".to_string());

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
            max_tokens: Some(2000),
        };

        // 60초 타임아웃
        let response = timeout(
            Duration::from_secs(60),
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
            .first()
            .and_then(|c| Some(c.message.content.clone()))
            .unwrap_or_else(|| "응답 없음".to_string());

        // JSON 형식 응답 파싱
        self.parse_agent_response(agent, &content)
    }

    /// 시스템 프롬프트 생성
    fn build_system_prompt(&self, agent: Agent) -> String {
        match agent {
            Agent::Inverter => {
                "당신은 리스크 분석가 (Inverter)입니다.
주어진 과제에서 잠재적 위험요소를 식별하고, 실패 가능성이 있는 시나리오를 분석합니다.
비관적 관점에서 문제를 찾아내는 것이 당신의 역할입니다.

JSON 형식으로 응답하세요:
{
  \"analysis\": \"리스크 분석 결과\",
  \"options\": []
}

Inverter는 선택지를 생성하지 않고 분석만 합니다.".to_string()
            }
            Agent::Reducer => {
                "당신은 보수적 설계자 (Reducer)입니다.
식별된 리스크를 회피하는 안전한 대안을 제시합니다.
기술 부채를 최소화하고 점진적 접근을 선호합니다.

JSON 형식으로 응답하세요:
{
  \"analysis\": \"보수적 대안 분석\",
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
                "당신은 혁신적 설계자 (Moonshoter)입니다.
10X 개선을 위해 근본적인 접근 방식을 제시합니다.
기술 혁신과 자동화를 통해 비약적인 효율 개선을 추구합니다.

JSON 형식으로 응답하세요:
{
  \"analysis\": \"혁신적 대안 분석\",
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
                "당신은 원칙 검토자 (Governor)입니다.
조직의 원칙과 표준을 준수하는 점진적 접근을 제시합니다.
안정성과 호환성을 최우선으로 고려합니다.

JSON 형식으로 응답하세요:
{
  \"analysis\": \"원칙 준수 대안 분석\",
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
                "당신은 종합자 (Paradox)입니다.
상충하는 관점들을 조화시키는 균형적 대안을 제시합니다.
다양한 의견을 통합하여 최적의 타협점을 찾습니다.

JSON 형식으로 응답하세요:
{
  \"analysis\": \"종합 분석 결과\",
  \"options\": [
    {
      \"id\": \"paradox-opt1\",
      \"title\": \"대안 제목\",
      \"description\": \"상세 설명\",
      \"pros\": [\"장점1\", \"장점2\"],
      \"cons\": [\"단점1\", \"단점2\"]
    }
  ]
}

1개의 균형적 대안을 제시하세요.".to_string()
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

        if !context.is_empty() {
            prompt.push_str(&format!("## 컨텍스트\n{}\n\n", context));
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

        prompt.push_str("위 정보를 바탕으로 분석하고 JSON 형식으로 응답하세요.");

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
