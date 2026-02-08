//! QMD HTTP Client
//!
//! QMD Docker 컨테이너와 HTTP API 통신

use serde::{Deserialize, Serialize};
use std::time::Duration;

/// QMD 설정
#[derive(Debug, Clone)]
pub struct QmdConfig {
    pub base_url: String,
    pub timeout: u64,
}

impl Default for QmdConfig {
    fn default() -> Self {
        Self {
            base_url: "http://localhost:3719".to_string(),
            timeout: 5000,
        }
    }
}

/// QMD 헬스체크 응답
#[derive(Debug, Deserialize)]
struct HealthResponse {
    status: String,
}

/// QMD 검색 결과
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QmdSearchResult {
    pub id: String,
    pub score: f64,
    pub content: String,
    pub path: Option<String>,
}

/// QMD 검색 응답
#[derive(Debug, Deserialize)]
struct SearchResponse {
    results: Vec<QmdSearchResult>,
    query: String,
}

/// QMD HTTP 클라이언트
pub struct QmdClient {
    pub config: QmdConfig,
    client: reqwest::Client,
    available: bool,
}

impl QmdClient {
    /// 새 클라이언트 생성
    pub fn new(config: QmdConfig) -> Self {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_millis(config.timeout))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());

        Self {
            config,
            client,
            available: true,
        }
    }

    /// 프로젝트 루트에서 생성 (기본 설정)
    pub fn from_project() -> Self {
        Self::new(QmdConfig::default())
    }

    /// 헬스체크
    pub async fn health_check(&mut self) -> Result<bool, String> {
        let url = format!("{}/health", self.config.base_url);

        match self.client.get(&url).send().await {
            Ok(response) => {
                if response.status().is_success() {
                    self.available = true;
                    Ok(true)
                } else {
                    self.available = false;
                    Ok(false)
                }
            }
            Err(_) => {
                self.available = false;
                Ok(false)
            }
        }
    }

    /// 검색 요청
    pub async fn search(
        &self,
        query: &str,
        collection: Option<&str>
    ) -> Result<Vec<QmdSearchResult>, String> {
        if !self.available {
            return Err("QMD unavailable".to_string());
        }

        let mut url = format!("{}/search", self.config.base_url);

        // 쿼리 파라미터 구성
        let mut params = vec![("q", query)];
        if let Some(coll) = collection {
            params.push(("collection", coll));
        }

        // 요청 전송
        let response = self.client
            .get(&url)
            .query(&params)
            .send()
            .await
            .map_err(|e| format!("QMD request failed: {}", e))?;

        if !response.status().is_success() {
            return Err(format!("QMD returned status: {}", response.status()));
        }

        let search_response: SearchResponse = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse QMD response: {}", e))?;

        Ok(search_response.results)
    }

    /// 벡터 검색 (vsearch)
    pub async fn vsearch(
        &self,
        query: &str,
        collection: Option<&str>
    ) -> Result<Vec<QmdSearchResult>, String> {
        if !self.available {
            return Err("QMD unavailable".to_string());
        }

        let mut url = format!("{}/vsearch", self.config.base_url);

        let mut params = vec![("q", query)];
        if let Some(coll) = collection {
            params.push(("collection", coll));
        }

        let response = self.client
            .get(&url)
            .query(&params)
            .send()
            .await
            .map_err(|e| format!("QMD vsearch failed: {}", e))?;

        if !response.status().is_success() {
            return Err(format!("QMD vsearch returned: {}", response.status()));
        }

        let search_response: SearchResponse = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse vsearch response: {}", e))?;

        Ok(search_response.results)
    }

    /// 하이브리드 검색 (query - 최고 품질)
    pub async fn query(
        &self,
        query: &str,
        collection: Option<&str>
    ) -> Result<Vec<QmdSearchResult>, String> {
        if !self.available {
            return Err("QMD unavailable".to_string());
        }

        let mut url = format!("{}/query", self.config.base_url);

        let mut params = vec![("q", query)];
        if let Some(coll) = collection {
            params.push(("collection", coll));
        }

        let response = self.client
            .get(&url)
            .query(&params)
            .send()
            .await
            .map_err(|e| format!("QMD query failed: {}", e))?;

        if !response.status().is_success() {
            return Err(format!("QMD query returned: {}", response.status()));
        }

        let search_response: SearchResponse = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse query response: {}", e))?;

        Ok(search_response.results)
    }

    /// 사용 가능 여부 확인
    pub fn is_available(&self) -> bool {
        self.available
    }
}

impl Default for QmdClient {
    fn default() -> Self {
        Self::new(QmdConfig::default())
    }
}
