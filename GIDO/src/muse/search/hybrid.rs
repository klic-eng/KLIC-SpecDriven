//! Hybrid Search Engine
//!
//! QMD + 내장 키워드 검색 조합

use super::qmd_client::{QmdClient, QmdSearchResult};
use super::korean_tokenizer::KoreanTokenizer;
use std::collections::HashMap;

/// 검색 결과
#[derive(Debug, Clone)]
pub struct SearchResult {
    pub id: String,
    pub content: String,
    pub score: f64,
    pub source: SearchSource,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SearchSource {
    Qmd,
    Fallback,
}

/// 하이브리드 검색
pub struct HybridSearch {
    pub client: QmdClient,
    fallback_enabled: bool,
}

impl HybridSearch {
    /// 새 검색 엔진 생성
    pub fn new(client: QmdClient) -> Self {
        Self {
            client,
            fallback_enabled: true,
        }
    }

    /// QMD 사용 가능 여부
    pub fn qmd_available(&self) -> bool {
        self.client.is_available()
    }

    /// 검색 실행 (QMD → Fallback)
    pub async fn search(&mut self, query: &str) -> Result<Vec<SearchResult>, String> {
        // 1. QMD 헬스체크
        let _ = self.client.health_check().await;

        // 2. QMD 검색 시도
        if self.client.is_available() {
            match self.client.search(query, None).await {
                Ok(results) => {
                    return Ok(results.into_iter()
                        .map(|r| SearchResult {
                            id: r.docid.clone(),
                            content: r.snippet.clone(),
                            score: r.score,
                            source: SearchSource::Qmd,
                        })
                        .collect());
                }
                Err(_) => {
                    // QMD 실패 → 폴백
                    if self.fallback_enabled {
                        return self.fallback_search(query).await;
                    }
                }
            }
        }

        // 3. 폴백 검색
        if self.fallback_enabled {
            self.fallback_search(query).await
        } else {
            Err("Search unavailable".to_string())
        }
    }

    /// 벡터 검색
    pub async fn vsearch(&mut self, query: &str) -> Result<Vec<SearchResult>, String> {
        if !self.client.is_available() {
            return Err("QMD unavailable".to_string());
        }

        let results = self.client.vsearch(query, None).await?;

        Ok(results.into_iter()
            .map(|r| SearchResult {
                id: r.docid.clone(),
                content: r.snippet.clone(),
                score: r.score,
                source: SearchSource::Qmd,
            })
            .collect())
    }

    /// 하이브리드 + 리랭킹 검색
    pub async fn query(&mut self, query: &str) -> Result<Vec<SearchResult>, String> {
        if !self.client.is_available() {
            return Err("QMD unavailable".to_string());
        }

        let results = self.client.query(query, None).await?;

        Ok(results.into_iter()
            .map(|r| SearchResult {
                id: r.docid.clone(),
                content: r.snippet.clone(),
                score: r.score,
                source: SearchSource::Qmd,
            })
            .collect())
    }

    /// 폴백 검색 (내장 키워드 검색)
    async fn fallback_search(&self, query: &str) -> Result<Vec<SearchResult>, String> {
        // 간단한 키워드 매칭 (TODO: 개선 필요)
        use crate::muse::storage::JsonlStorage;
        use crate::gido_paths;

        // patterns.jsonl에서 검색
        let pattern_storage = JsonlStorage::new(
            gido_paths::muse_dir().join("patterns.jsonl")
        );

        let patterns: Vec<serde_json::Value> = pattern_storage.load_all().await.unwrap_or_default();

        let query_lower = query.to_lowercase();

        let results: Vec<_> = patterns
            .into_iter()
            .filter(|p| {
                let json = p.to_string().to_lowercase();
                json.contains(&query_lower)
            })
            .map(|p| SearchResult {
                id: p.get("id").and_then(|v| v.as_str()).unwrap_or("unknown").to_string(),
                content: p.to_string(),
                score: 0.5, // 기본 점수
                source: SearchSource::Fallback,
            })
            .collect();

        Ok(results)
    }

    /// 한국어 검색 (형태소 분석 적용)
    pub async fn search_korean(&mut self, query: &str) -> Result<Vec<SearchResult>, String> {
        let tokenizer = KoreanTokenizer::new()
            .map_err(|e| format!("Tokenizer init failed: {:?}", e))?;

        // 1. 검색 쿼리 정규화 (형태소 + 초성)
        let normalized_queries = tokenizer.normalize_query(query);

        // 2. QMD 헬스체크
        let _ = self.client.health_check().await;

        // 3. 형태소 토큰으로 BM25 검색
        let fts_results = if self.client.is_available() {
            match self.client.search(&normalized_queries[0], Some("tokenized")).await {
                Ok(results) => results,
                Err(_) => {
                    // tokenized 컬렉션 없으면 기본 컬렉션 시도
                    match self.client.search(&normalized_queries[0], None).await {
                        Ok(r) => r,
                        Err(_) => Vec::new(),
                    }
                }
            }
        } else {
            Vec::new()
        };

        // 4. Vector는 원문으로 검색
        let vec_results = if self.client.is_available() {
            match self.client.vsearch(query, Some("original")).await {
                Ok(results) => results,
                Err(_) => {
                    // original 컬렉션 없으면 기본 컬렉션 시도
                    match self.client.vsearch(query, None).await {
                        Ok(r) => r,
                        Err(_) => Vec::new(),
                    }
                }
            }
        } else {
            Vec::new()
        };

        // 5. RRF Fusion
        if fts_results.is_empty() && vec_results.is_empty() {
            // 폴백
            if self.fallback_enabled {
                self.fallback_search(&normalized_queries[0]).await
            } else {
                Ok(Vec::new())
            }
        } else {
            Ok(self.rrf_fusion(fts_results, vec_results))
        }
    }

    /// 초성 검색
    pub async fn search_chosung(&mut self, query: &str) -> Result<Vec<SearchResult>, String> {
        let tokenizer = KoreanTokenizer::new()
            .map_err(|e| format!("Tokenizer init failed: {:?}", e))?;

        let chosung_query = tokenizer.to_chosung(query);

        // 초성으로만 검색 (FTS)
        if self.client.is_available() {
            match self.client.search(&chosung_query, Some("tokenized")).await {
                Ok(results) => {
                    return Ok(results.into_iter()
                        .map(|r| SearchResult {
                            id: r.docid.clone(),
                            content: r.snippet.clone(),
                            score: r.score * 0.9, // 초성 매칭은 약간 페널티
                            source: SearchSource::Qmd,
                        })
                        .collect());
                }
                Err(_) => {}
            }
        }

        // 폴백
        if self.fallback_enabled {
            self.fallback_search(&chosung_query).await
        } else {
            Ok(Vec::new())
        }
    }

    /// RRF (Reciprocal Rank Fusion) 구현
    ///
    /// 여러 검색 결과를 병합할 때 사용하는 알고리즘
    /// k=60이 일반적으로 사용됨
    fn rrf_fusion(
        &self,
        fts_results: Vec<QmdSearchResult>,
        vec_results: Vec<QmdSearchResult>,
    ) -> Vec<SearchResult> {
        const K: f64 = 60.0;

        let mut scores: HashMap<String, f64> = HashMap::new();
        let mut contents: HashMap<String, String> = HashMap::new();

        // FTS 결과 (BM25)
        for (i, result) in fts_results.iter().enumerate() {
            let score = 1.0 / (K + i as f64);
            *scores.entry(result.docid.clone()).or_insert(0.0) += score * 1.0; // BM25 가중치
            contents.entry(result.docid.clone()).or_insert_with(|| result.snippet.clone());
        }

        // Vector 결과
        for (i, result) in vec_results.iter().enumerate() {
            let score = 1.0 / (K + i as f64);
            *scores.entry(result.docid.clone()).or_insert(0.0) += score * 1.2; // Vector 가중치 (약간 높게)
            contents.entry(result.docid.clone()).or_insert_with(|| result.snippet.clone());
        }

        // 결과 변환 및 정렬
        let mut results: Vec<SearchResult> = scores.into_iter()
            .map(|(id, score)| {
                let content = contents.get(&id).cloned().unwrap_or_default();
                SearchResult {
                    id,
                    content,
                    score,
                    source: SearchSource::Qmd,
                }
            })
            .collect();

        results.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));

        results
    }
}
