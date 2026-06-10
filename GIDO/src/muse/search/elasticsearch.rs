//! Elasticsearch with Korean Analyzer (es-hangul) Integration
//!
//! Elasticsearch의 한글 형태소 분석 기능과 연동

use serde::{Deserialize, Serialize};
use serde_json::json;

/// Elasticsearch 설정
#[derive(Debug, Clone)]
pub struct ElasticsearchConfig {
    pub url: String,
    pub index_prefix: String,
    pub timeout: u64,
}

impl Default for ElasticsearchConfig {
    fn default() -> Self {
        Self {
            url: "http://localhost:9200".to_string(),
            index_prefix: "gido".to_string(),
            timeout: 5000,
        }
    }
}

/// 한글 형태소 분석 결과
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KoreanAnalysis {
    pub tokens: Vec<AnalysisToken>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisToken {
    pub token: String,
    pub start_offset: usize,
    pub end_offset: usize,
    #[serde(default)]
    pub position: usize,
    #[serde(default)]
    pub position_length: usize,
    #[serde(rename = "type")]
    pub token_type: Option<String>,
}

/// 문서 인덱싱 요청
#[derive(Debug, Clone, Serialize)]
pub struct IndexDocument {
    pub id: String,
    pub title: String,
    pub content: String,
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
}

fn bulk_document_line(doc: &IndexDocument) -> Result<String, String> {
    serde_json::to_string(doc).map_err(|e| format!("Bulk document serialization failed: {}", e))
}

/// 검색 결과
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EsDocument {
    #[serde(default)]
    pub _id: String,
    #[serde(default)]
    pub _score: f64,
    pub title: String,
    pub content: String,
    pub path: String,
    #[serde(default)]
    pub tags: Vec<String>,
}

/// 검색 응답
#[derive(Debug, Deserialize)]
struct SearchResponse {
    hits: SearchHits,
}

#[derive(Debug, Deserialize)]
struct SearchHits {
    #[serde(default)]
    _total: HitsTotal,
    hits: Vec<Hit>,
}

#[derive(Debug, Deserialize, Default)]
struct HitsTotal {
    #[serde(default)]
    _value: usize,
}

#[derive(Debug, Deserialize)]
struct Hit {
    _id: String,
    _score: f64,
    _source: EsDocument,
}

/// Elasticsearch HTTP 클라이언트
pub struct ElasticsearchClient {
    pub config: ElasticsearchConfig,
    client: reqwest::Client,
    available: bool,
}

impl ElasticsearchClient {
    /// 새 클라이언트 생성
    pub fn new(config: ElasticsearchConfig) -> Self {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_millis(config.timeout))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());

        Self {
            config,
            client,
            available: true,
        }
    }

    /// 프로젝트 기본 설정으로 생성
    pub fn from_project() -> Self {
        Self::new(ElasticsearchConfig::default())
    }

    /// 인덱스 이름 생성
    fn index_name(&self, suffix: &str) -> String {
        format!("{}_{}", self.config.index_prefix, suffix)
    }

    /// 헬스체크
    pub async fn health_check(&mut self) -> Result<bool, String> {
        let url = format!("{}/_cluster/health", self.config.url);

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
            Err(e) => {
                self.available = false;
                Err(format!("Connection failed: {}", e))
            }
        }
    }

    /// 한글 형태소 분석 (es-hangul nori tokenizer)
    pub async fn analyze_korean(&self, text: &str) -> Result<KoreanAnalysis, String> {
        let url = format!("{}/_analyze", self.config.url);

        let body = json!({
            "analyzer": "korean",
            "text": text
        });

        let response = self
            .client
            .post(&url)
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("Request failed: {}", e))?;

        if !response.status().is_success() {
            return Err(format!("Analysis failed: {}", response.status()));
        }

        #[derive(Deserialize)]
        struct AnalyzeResponse {
            tokens: Vec<AnalysisToken>,
        }

        let result: AnalyzeResponse = response
            .json()
            .await
            .map_err(|e| format!("Parse failed: {}", e))?;

        Ok(KoreanAnalysis {
            tokens: result.tokens,
        })
    }

    /// 한글 형태소 토크나이저 분석 (nori_tokenizer)
    pub async fn tokenize_korean(&self, text: &str) -> Result<Vec<String>, String> {
        let analysis = self.analyze_korean(text).await?;
        Ok(analysis.tokens.into_iter().map(|t| t.token).collect())
    }

    /// 인덱스 생성 (한글 분석기 포함)
    pub async fn create_index(&self, index_suffix: &str) -> Result<bool, String> {
        let index_name = self.index_name(index_suffix);
        let url = format!("{}/{}", self.config.url, index_name);

        let body = json!({
            "settings": {
                "analysis": {
                    "analyzer": {
                        "korean": {
                            "type": "custom",
                            "tokenizer": "nori_tokenizer",
                            "filter": ["nori_posfilter"]
                        }
                    }
                }
            },
            "mappings": {
                "properties": {
                    "title": {
                        "type": "text",
                        "analyzer": "korean"
                    },
                    "content": {
                        "type": "text",
                        "analyzer": "korean"
                    },
                    "path": {
                        "type": "keyword"
                    },
                    "tags": {
                        "type": "keyword"
                    },
                    "category": {
                        "type": "keyword"
                    },
                    "timestamp": {
                        "type": "date"
                    }
                }
            }
        });

        let response = self
            .client
            .put(&url)
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("Request failed: {}", e))?;

        Ok(response.status().is_success() || response.status().as_u16() == 400) // 400 means already exists
    }

    /// 문서 인덱싱
    pub async fn index_document(
        &self,
        index_suffix: &str,
        doc: &IndexDocument,
    ) -> Result<String, String> {
        let index_name = self.index_name(index_suffix);
        let url = format!("{}/{}/_doc/{}", self.config.url, index_name, doc.id);

        let response = self
            .client
            .post(&url)
            .json(doc)
            .send()
            .await
            .map_err(|e| format!("Index failed: {}", e))?;

        if !response.status().is_success() {
            return Err(format!("Index returned: {}", response.status()));
        }

        Ok(doc.id.clone())
    }

    /// 벌크 인덱싱
    pub async fn bulk_index(
        &self,
        index_suffix: &str,
        docs: Vec<IndexDocument>,
    ) -> Result<usize, String> {
        if docs.is_empty() {
            return Ok(0);
        }

        let index_name = self.index_name(index_suffix);
        let url = format!("{}/_bulk", self.config.url);

        let mut bulk_body = String::new();
        for doc in &docs {
            let action = json!({"index": {"_index": index_name, "_id": doc.id}});
            bulk_body.push_str(&action.to_string());
            bulk_body.push('\n');
            bulk_body.push_str(&bulk_document_line(doc)?);
            bulk_body.push('\n');
        }

        let response = self
            .client
            .post(&url)
            .header("Content-Type", "application/x-ndjson")
            .body(bulk_body)
            .send()
            .await
            .map_err(|e| format!("Bulk index failed: {}", e))?;

        if !response.status().is_success() {
            return Err(format!("Bulk index returned: {}", response.status()));
        }

        Ok(docs.len())
    }

    /// 한글 검색 (형태소 분석 기반)
    pub async fn search_korean(
        &self,
        index_suffix: &str,
        query: &str,
        limit: usize,
    ) -> Result<Vec<EsDocument>, String> {
        let index_name = self.index_name(index_suffix);
        let url = format!("{}/{}/_search", self.config.url, index_name);

        let body = json!({
            "query": {
                "multi_match": {
                    "query": query,
                    "fields": ["title^2", "content"],
                    "analyzer": "korean",
                    "type": "best_fields"
                }
            },
            "size": limit,
            "highlight": {
                "fields": {
                    "content": {},
                    "title": {}
                }
            }
        });

        let response = self
            .client
            .post(&url)
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("Search failed: {}", e))?;

        if !response.status().is_success() {
            return Err(format!("Search returned: {}", response.status()));
        }

        let search_response: SearchResponse = response
            .json()
            .await
            .map_err(|e| format!("Parse failed: {}", e))?;

        Ok(search_response
            .hits
            .hits
            .into_iter()
            .map(|hit| {
                let mut doc = hit._source;
                doc._id = hit._id;
                doc._score = hit._score;
                doc
            })
            .collect())
    }

    /// 초성 검색 (norinori tokenizer 활용)
    pub async fn search_chosung(
        &self,
        index_suffix: &str,
        chosung: &str,
        limit: usize,
    ) -> Result<Vec<EsDocument>, String> {
        let index_name = self.index_name(index_suffix);
        let url = format!("{}/{}/_search", self.config.url, index_name);

        // 와일드카드 패턴 검색
        let body = json!({
            "query": {
                "wildcard": {
                    "content": {
                        "value": format!("*{}*", chosung)
                    }
                }
            },
            "size": limit
        });

        let response = self
            .client
            .post(&url)
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("Chosung search failed: {}", e))?;

        if !response.status().is_success() {
            return Err(format!("Chosung search returned: {}", response.status()));
        }

        let search_response: SearchResponse = response
            .json()
            .await
            .map_err(|e| format!("Parse failed: {}", e))?;

        Ok(search_response
            .hits
            .hits
            .into_iter()
            .map(|hit| {
                let mut doc = hit._source;
                doc._id = hit._id;
                doc._score = hit._score;
                doc
            })
            .collect())
    }

    /// 사용 가능 여부 확인
    pub fn is_available(&self) -> bool {
        self.available
    }
}

impl Default for ElasticsearchClient {
    fn default() -> Self {
        Self::new(ElasticsearchConfig::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bulk_document_line_serializes_index_document() {
        let doc = IndexDocument {
            id: "doc-1".to_string(),
            title: "테스트".to_string(),
            content: "본문".to_string(),
            path: "specs/doc-1".to_string(),
            tags: Some(vec!["tag".to_string()]),
            category: Some("spec".to_string()),
        };

        let line = bulk_document_line(&doc).expect("document should serialize");

        assert!(line.contains("\"doc-1\""));
        assert!(line.contains("\"테스트\""));
    }

    #[tokio::test]
    #[ignore] // ES가 실행 중인 경우에만 실행
    async fn test_elasticsearch_connection() {
        let mut client = ElasticsearchClient::from_project();
        let result = client.health_check().await;
        assert!(result.is_ok() || result.unwrap() == false);
    }

    #[tokio::test]
    #[ignore]
    async fn test_korean_analysis() {
        let client = ElasticsearchClient::from_project();
        let result = client.analyze_korean("형태소 분석 테스트").await;
        assert!(result.is_ok());
    }
}
