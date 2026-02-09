//! QMD Docker Client
//!
//! QMD Docker 컨테이너와 docker exec로 통신

use serde::{Deserialize, Serialize};
use std::process::Command;
use std::time::Duration;

/// QMD 설정
#[derive(Debug, Clone)]
pub struct QmdConfig {
    pub container_name: String,
    pub workspace_path: String,
    pub timeout_ms: u64,
}

impl Default for QmdConfig {
    fn default() -> Self {
        Self {
            container_name: "gido-qmd".to_string(),
            workspace_path: "/workspace".to_string(),
            timeout_ms: 30000,
        }
    }
}

/// QMD 컬렉션 정보
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QmdCollection {
    pub name: String,
    pub path: String,
    pub mask: String,
    pub count: usize,
}

/// QMD 상태 정보
#[derive(Debug, Serialize, Deserialize)]
pub struct QmdStatus {
    pub index_path: String,
    pub index_size: String,
    pub total_documents: usize,
    pub total_vectors: usize,
    pub collections: Vec<QmdCollection>,
}

/// QMD 검색 결과
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QmdSearchResult {
    #[serde(alias = "id")]
    pub docid: String,
    pub score: f64,
    #[serde(alias = "content")]
    pub snippet: String,
    pub path: Option<String>,
}

// 호환성을 위한 필드 접근
impl QmdSearchResult {
    /// id 필드 호환 (docid 반환)
    pub fn get_id(&self) -> &str {
        &self.docid
    }

    /// content 필드 호환 (snippet 반환)
    pub fn get_content(&self) -> &str {
        &self.snippet
    }
}

/// QMD Docker 클라이언트
pub struct QmdClient {
    pub config: QmdConfig,
    available: bool,
}

impl QmdClient {
    /// 새 클라이언트 생성
    pub fn new(config: QmdConfig) -> Self {
        Self {
            config,
            available: true,
        }
    }

    /// 프로젝트 루트에서 생성 (기본 설정)
    pub fn from_project() -> Self {
        Self::new(QmdConfig::default())
    }

    /// QMD 컨테이너 실행
    fn exec_qmd(&self, args: &[&str]) -> Result<String, String> {
        let output = Command::new("docker")
            .arg("exec")
            .arg(&self.config.container_name)
            .arg("bun")
            .arg("/app/src/qmd.ts")
            .args(args)
            .output()
            .map_err(|e| format!("docker exec failed: {}", e))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!("QMD command failed: {}", stderr));
        }

        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    }

    /// 헬스체크
    pub async fn health_check(&mut self) -> Result<bool, String> {
        match self.exec_qmd(&["status"]) {
            Ok(_) => {
                self.available = true;
                Ok(true)
            }
            Err(_) => {
                self.available = false;
                Ok(false)
            }
        }
    }

    /// 상태 확인
    pub fn status(&self) -> Result<QmdStatus, String> {
        let output = self.exec_qmd(&["status"])?;

        // 파싱 - 간단한 구현
        let mut index_path = String::new();
        let mut index_size = String::new();
        let mut total_documents = 0;
        let mut total_vectors = 0;

        for line in output.lines() {
            if line.contains("Index:") {
                index_path = line.split("Index:").nth(1)
                    .unwrap_or("")
                    .trim()
                    .to_string();
            } else if line.contains("Size:") {
                index_size = line.split("Size:").nth(1)
                    .unwrap_or("")
                    .trim()
                    .to_string();
            } else if line.contains("Total:") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 3 {
                    total_documents = parts[1].parse().unwrap_or(0);
                }
            } else if line.contains("Vectors:") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 2 {
                    total_vectors = parts[1].parse().unwrap_or(0);
                }
            }
        }

        Ok(QmdStatus {
            index_path,
            index_size,
            total_documents,
            total_vectors,
            collections: vec![],
        })
    }

    /// 컬렉션 목록
    pub fn collections(&self) -> Result<Vec<QmdCollection>, String> {
        let output = self.exec_qmd(&["collection", "list"])?;
        let mut collections = Vec::new();

        // 간단한 파싱
        for line in output.lines() {
            if line.contains(" -> ") {
                let parts: Vec<&str> = line.split(" -> ").collect();
                if parts.len() >= 2 {
                    collections.push(QmdCollection {
                        name: parts[0].trim().to_string(),
                        path: parts[1].trim().to_string(),
                        mask: "**/*.md".to_string(),
                        count: 0,
                    });
                }
            }
        }

        Ok(collections)
    }

    /// 컬렉션 추가
    pub fn add_collection(&self, name: &str, path: &str) -> Result<String, String> {
        self.exec_qmd(&["collection", "add", path, "--name", name])
    }

    /// 검색 요청 (BM25)
    pub async fn search(
        &self,
        query: &str,
        collection: Option<&str>
    ) -> Result<Vec<QmdSearchResult>, String> {
        if !self.available {
            return Err("QMD unavailable".to_string());
        }

        let mut args = vec!["search", query, "--json"];
        if let Some(coll) = collection {
            args.push("-c");
            args.push(coll);
        }

        let output = self.exec_qmd(&args)?;
        self.parse_search_results(&output)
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

        let mut args = vec!["vsearch", query, "--json"];
        if let Some(coll) = collection {
            args.push("-c");
            args.push(coll);
        }

        let output = self.exec_qmd(&args)?;
        self.parse_search_results(&output)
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

        let mut args = vec!["query", query, "--json"];
        if let Some(coll) = collection {
            args.push("-c");
            args.push(coll);
        }

        let output = self.exec_qmd(&args)?;
        self.parse_search_results(&output)
    }

    /// JSON 검색 결과 파싱
    fn parse_search_results(&self, output: &str) -> Result<Vec<QmdSearchResult>, String> {
        // JSON 파싱
        #[derive(Deserialize)]
        struct SearchResult {
            docid: String,
            score: f64,
            snippet: String,
            #[serde(default)]
            path: String,
        }

        let results: Vec<SearchResult> = serde_json::from_str(output)
            .map_err(|e| format!("Failed to parse QMD JSON response: {}", e))?;

        Ok(results.into_iter().map(|r| QmdSearchResult {
            docid: r.docid,
            score: r.score,
            snippet: r.snippet,
            path: if r.path.is_empty() { None } else { Some(r.path) },
        }).collect())
    }

    /// 임베딩 생성
    pub fn create_embeddings(&self) -> Result<String, String> {
        self.exec_qmd(&["embed"])
    }

    /// 인덱스 업데이트
    pub fn update(&self) -> Result<String, String> {
        self.exec_qmd(&["update"])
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_qmd_client_creation() {
        let client = QmdClient::from_project();
        assert_eq!(client.config.container_name, "gido-qmd");
    }

    #[test]
    fn test_qmd_config_default() {
        let config = QmdConfig::default();
        assert_eq!(config.container_name, "gido-qmd");
        assert_eq!(config.workspace_path, "/workspace");
    }
}
