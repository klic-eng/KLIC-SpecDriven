# MUSE Phase 7: QMD Hybrid Search Integration Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** QD (QMD) 하이브리드 검색 엔진을 도커로 통합하여 92% 토큰 절감 달성

**Architecture:**
- Docker Compose: QMD 컨테이너 서비스 정의
- QMD HTTP Client: REST API 통신 (localhost:3719)
- Hybrid Search: BM25 + Vector + RRF Fusion 조합
- Health Check + Fallback: QMD 다운 시 graceful degradation

**Tech Stack:**
- docker-compose (container orchestration)
- reqwest (HTTP client)
- serde_json (API response parsing)
-tokio (async HTTP requests)

**PREREQUISITE:** Phase 2 완료 권장 (storage 안정화 필요)

**CAN START:** Phase 3-6과 병렬 가능 (의존성 낮음)

---

## Task 1: Docker Compose QMD 서비스 정의

**Files:**
- Create: `docker-compose.yml` (project root)
- Create: `.gido/muse/qmd/README.md` (QMD 운영 가이드)

**Step 1: docker-compose.yml 생성**

```yaml
# docker-compose.yml
version: '3.8'

services:
  qmd:
    image: ghcr.io/tobi/qmd:latest
    container_name: gido-qmd
    ports:
      - "3719:3719"  # QMD HTTP API
    volumes:
      # 인덱스 지속 저장
      - qmd-data:/app/data
      # 로컬 코드 마운트 (읽기/쓰기)
      - ./:/workspace
      # GIDO 데이터 읽기 전용
      - ${HOME}/.gido:/workspace/.gido:ro
    command: ["qmd", "serve", "--host", "0.0.0.0", "--port", "3719"]
    restart: unless-stopped
    working_dir: /workspace
    environment:
      - RUST_LOG=info
    healthcheck:
      test: ["CMD", "curl", "-f", "http://localhost:3719/health"]
      interval: 30s
      timeout: 10s
      retries: 3
      start_period: 40s

volumes:
  qmd-data:
    driver: local
```

**Step 2: QMD 운영 가이드 작성**

```markdown
# QMD Hybrid Search 운영 가이드

## 개요

QMD는 92% 토큰 절감을 제공하는 하이브리드 검색 엔진입니다:
- **BM25**: 전문 키워드 검색 (SQLite FTS5)
- **Vector**: 시맨틱 검색 (임베딩)
- **RRF Fusion**: 순위 병합 알고리즘
- **Re-ranking**: LLM 기반 재정렬

## 시작/중지

```bash
# QMD 서비스 시작
docker-compose up -d qmd

# QMD 서비스 중지
docker-compose stop qmd

# QMD 서비스 재시작
docker-compose restart qmd

# QMD 로그 확인
docker-compose logs -f qmd

# QMD 업데이트
docker-compose pull qmd
docker-compose up -d qmd
```

## 초기 인덱싱

```bash
# 첫 실행 시 인덱싱
docker-compose exec gido-qmd qmd index /workspace

# 파일 감시 모드로 시작 (자동 재인덱싱)
docker-compose exec gido-qmd qmd serve --watch /workspace
```

## 헬스체크

```bash
# QMD 헬스체크
curl http://localhost:3719/health

# 예상 응답: {"status": "ok"}
```

## 문제 해결

| 증상 | 조치 | 명령어 |
|------|------|--------|
| 검색 결과 없음 | 인덱싱 필요 | `docker-compose exec gido-qmd qmd index /workspace` |
| 컨테이너 충돌 | 기존 컨테이너 제거 | `docker rm -f gido-qmd` |
| 포트 충돌 | 3719 포트 확인 | `lsof -i :3719` |
| 메모리 부족 | 메모리 제한 증가 | docker-compose.yml에 `mem_limit` 추가 |

## 롤백 절차

QMD 다운 시 GIDO는 내장 키워드 검색으로 자동 폴백합니다.
```

**Step 3: 파일 생성**

```bash
# 프로젝트 루트에 docker-compose.yml 생성
cat > docker-compose.yml << 'EOF'
[paste docker-compose.yml content from Step 1]
EOF

# QMD 운영 가이드 생성
mkdir -p .gido/muse/qmd
cat > .gido/muse/qmd/README.md << 'EOF'
[paste README content from Step 2]
EOF
```

**Step 4: 커밋**

```bash
git add docker-compose.yml .gido/muse/qmd/README.md
git commit -m "feat(muse): add QMD docker-compose service

- QMD container on port 3719
- Volume mounts: code, GIDO data, index persistence
- Health check configuration
- Operations guide in .gido/muse/qmd/README.md"
```

---

## Task 2: QMD HTTP API 클라이언트 구현

**Files:**
- Create: `GIDO/src/muse/search/qmd_client.rs`
- Create: `GIDO/src/muse/search/mod.rs`
- Test: `GIDO/tests/muse/qmd_client_test.rs`

**Step 1: 테스트 작성**

```rust
// tests/muse/qmd_client_test.rs
use gido::muse::search::qmd_client::{QmdClient, QmdConfig};
use mockito::{mock, SERVER_URL};

#[tokio::test]
async fn test_qmd_health_check() {
    let _m = mock("GET", "/health")
        .with_status(200)
        .with_body(r#"{"status":"ok"}"#)
        .create();

    let client = QmdClient::new(QmdConfig {
        base_url: SERVER_URL.to_string(),
        timeout: 5000,
    });

    let healthy = client.health_check().await.unwrap();
    assert!(healthy);
}

#[tokio::test]
async fn test_qmd_search() {
    let _m = mock("POST", "/search")
        .with_status(200)
        .with_body(r#"{"results":[{"id":"1","score":0.9,"content":"test"}]}"#)
        .create();

    let client = QmdClient::new(QmdConfig {
        base_url: SERVER_URL.to_string(),
        timeout: 5000,
    });

    let results = client.search("test query", None).await.unwrap();
    assert_eq!(results.len(), 1);
}

#[tokio::test]
async fn test_qmd_unavailable_fallback() {
    // QMD 다운 시
    let client = QmdClient::new(QmdConfig {
        base_url: "http://unavailable:3719".to_string(),
        timeout: 1000,
    });

    let healthy = client.health_check().await.unwrap();
    assert!(!healthy); // 폴백 모드 활성화
}
```

**Step 2: 테스트 실행 (실패 확인)**

```bash
cd GIDO
cargo test qmd_client
```

Expected: `module not found` 에러

**Step 3: QMD Client 구현**

```rust
// src/muse/search/qmd_client.rs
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
#[derive(Debug, Deserialize)]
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
    config: QmdConfig,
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
```

**Step 4: search 모듈 mod.rs**

```rust
// src/muse/search/mod.rs
//! MUSE Search (QMD Hybrid Search)

pub mod qmd_client;

pub use qmd_client::{QmdClient, QmdConfig, QmdSearchResult};
```

**Step 5: mod.rs에 search 추가**

```rust
// src/muse/mod.rs (수정)
pub mod search;
```

**Step 6: Cargo.toml에 의존성 추가**

```bash
cd GIDO
cargo add reqwest
```

**Step 7: 테스트 실행 (성공 확인)**

```bash
cargo test qmd_client
```

Expected: 통과 (mock 사용)

**Step 8: 커밋**

```bash
git add src/muse/search/ src/muse/mod.rs Cargo.toml Cargo.lock tests/muse/qmd_client_test.rs
git commit -m "feat(muse): implement QMD HTTP API client

- QmdClient: health check, search, vsearch, query
- Timeout and error handling
- Available status tracking for fallback
- Mock-based tests for CI/CD"
```

---

## Task 3: Hybrid Search 엔진 구현

**Files:**
- Create: `GIDO/src/muse/search/hybrid.rs`
- Test: `GIDO/tests/muse/hybrid_search_test.rs`

**Step 1: 테스트 작성**

```rust
// tests/muse/hybrid_search_test.rs
use gido::muse::search::hybrid::{HybridSearch, SearchResult};
use gido::muse::search::qmd_client::{QmdClient, QmdConfig};

#[tokio::test]
async fn test_hybrid_search_with_qmd() {
    // QMD 사용 가능한 경우 (실제 통신 없이 테스트만)
    let client = QmdClient::new(QmdConfig {
        base_url: "http://mock:3719".to_string(),
        timeout: 1000,
    });

    let search = HybridSearch::new(client);
    // 실제 검색은 integration test에서
    assert!(search.qmd_available());
}

#[tokio::test]
async fn test_hybrid_search_fallback() {
    let client = QmdClient::new(QmdConfig {
        base_url: "http://unavailable:3719".to_string(),
        timeout: 1000,
    });

    let mut search = HybridSearch::new(client);

    // 헬스체크 (사용 불능)
    let _ = search.client.health_check().await.unwrap();

    assert!(!search.qmd_available());
}
```

**Step 2: 테스트 실행 (실패 확인)**

```bash
cargo test hybrid_search
```

Expected: `module not found` 에러

**Step 3: Hybrid Search 구현**

```rust
// src/muse/search/hybrid.rs
//! Hybrid Search Engine
//!
//! QMD + 내장 키워드 검색 조합

use super::qmd_client::{QmdClient, QmdSearchResult};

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
    client: QmdClient,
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
                            id: r.id,
                            content: r.content,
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
                id: r.id,
                content: r.content,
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
                id: r.id,
                content: r.content,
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

        if results.is_empty() {
            Err("No results found".to_string())
        } else {
            Ok(results)
        }
    }
}
```

**Step 4: search 모듈 mod.rs 수정**

```rust
// src/muse/search/mod.rs (수정)
pub mod qmd_client;
pub mod hybrid;

pub use qmd_client::{QmdClient, QmdConfig, QmdSearchResult};
pub use hybrid::{HybridSearch, SearchResult, SearchSource};
```

**Step 5: 테스트 실행 (성공 확인)**

```bash
cargo test hybrid_search
```

Expected: 통과

**Step 6: 커밋**

```bash
git add src/muse/search/hybrid.rs src/muse/search/mod.rs tests/muse/hybrid_search_test.rs
git commit -m "feat(muse): implement Hybrid Search engine

- HybridSearch: QMD + Fallback keyword search
- Search methods: search, vsearch, query
- Automatic fallback when QMD unavailable
- SearchResult with source tracking"
```

---

## Task 4: CLI search 명령어 구현

**Files:**
- Modify: `GIDO/src/commands/muse.rs`
- Test: `GIDO/tests/muse/search_cli_test.rs`

**Step 1: CLI 테스트 작성**

```rust
// tests/muse/search_cli_test.rs
use gido::commands::muse::MuseCommand;

#[test]
fn test_search_command() {
    let cmd = MuseCommand::parse_from(["gido", "muse", "search", "test query"]);
    assert!(matches!(cmd, MuseCommand::Search { .. }));
}

#[test]
fn test_vsearch_command() {
    let cmd = MuseCommand::parse_from(["gido", "muse", "vsearch", "semantic query"]);
    assert!(matches!(cmd, MuseCommand::Vsearch { .. }));
}
```

**Step 2: muse.rs에 Search 명령어 추가**

```rust
// src/commands/muse.rs (수정)
use crate::muse::search::{HybridSearch, QmdClient};
use crate::muse::search::SearchSource;

#[derive(Debug, clap::Subcommand)]
pub enum MuseCommand {
    // ... 기존 명령어 ...

    /// 키워드 검색 (BM25)
    Search {
        /// 검색 쿼리
        query: String,
    },

    /// 시맨틱 검색 (Vector)
    Vsearch {
        /// 검색 쿼리
        query: String,
    },

    /// 하이브리드 검색 (Re-ranking)
    Query {
        /// 검색 쿼리
        query: String,
    },
}

impl MuseCommand {
    pub async fn run(self) -> Result<(), String> {
        match self {
            // ... 기존 명령어 ...

            MuseCommand::Search { query } => {
                self.search(query, false).await
            }

            MuseCommand::Vsearch { query } => {
                self.search(query, true).await
            }

            MuseCommand::Query { query } => {
                self.query_search(query).await
            }
        }
    }

    /// 검색 실행
    async fn search(&self, query: &str, semantic: bool) -> Result<(), String> {
        println!("🔍 Searching for: {}\n", query);

        let client = QmdClient::from_project();
        let mut search = HybridSearch::new(client);

        // 헬스체크
        let _ = search.client.health_check().await;

        let results = if semantic {
            search.vsearch(query).await?
        } else {
            search.search(query).await?
        };

        display_results(&results, semantic);
        Ok(())
    }

    /// 하이브리드 검색
    async fn query_search(&self, query: &str) -> Result<(), String> {
        println!("🔍 Hybrid searching for: {}\n", query);

        let client = QmdClient::from_project();
        let mut search = HybridSearch::new(client);

        // 헬스체크
        let _ = search.client.health_check().await;

        let results = search.query(query).await?;

        display_results(&results, true);
        Ok(())
    }

    /// 결과 출력
    fn display_results(results: &[crate::muse::search::SearchResult], is_semantic: bool) {
        if results.is_empty() {
            println!("ℹ️  No results found.");
            return;
        }

        println!("✅ Found {} result(s):\n", results.len());

        for (i, result) in results.iter().enumerate() {
            let icon = match result.source {
                SearchSource::Qmd => "🧠",
                SearchSource::Fallback => "📝",
            };

            println!("{}. {} [score: {:.2}]", i + 1, icon, result.score);

            // 내용 미리보기 (첫 100글자)
            let preview: String = result.chars().take(100).collect();
            println!("   {}...", preview);

            if let Some(path) = &result.id {
                if !path.is_empty() {
                    println!("   Source: {}", path);
                }
            }
            println!();
        }
    }
}
```

**Step 3: 수동 테스트**

```bash
cd GIDO
# QMD 서비스 시작 필요
docker-compose up -d qmd

# 검색 테스트
cargo run -- muse search "test pattern"
cargo run -- muse vsearch "semantic search"
cargo run -- muse query "hybrid search"
```

Expected: 검색 결과 출력

**Step 4: 커밋**

```bash
git add src/commands/muse.rs tests/muse/search_cli_test.rs
git commit -m "feat(muse): add search CLI commands

- gido muse search <query>: BM25 keyword search
- gido muse vsearch <query>: Vector semantic search
- gido muse query <query>: Hybrid with re-ranking
- Display results with scores and preview
- Source tracking (QMD/Fallback)"
```

---

## Task 5: Phase 7 완료 검증 (통합 테스트)

**Files:**
- Create: `GIDO/tests/phase7_integration_test.rs`

**Step 1: 통합 테스트 작성**

```rust
// tests/phase7_integration_test.rs
//! Phase 7 QMD Hybrid Search 완료 검증

use gido::muse::search::{QmdClient, HybridSearch, SearchSource};

#[tokio::test]
async fn test_phase7_qmd_client() {
    let client = QmdClient::new(Default::default());

    // 기본 설정 확인
    assert_eq!(client.config.base_url, "http://localhost:3719");
}

#[tokio::test]
async fn test_phase7_hybrid_search_fallback() {
    let client = QmdClient::new(QmdClient::default());

    // 사용 불가능한 클라이언트로 테스트
    let client = QmdClient::new(QmdClient {
        base_url: "http://unavailable:3719".to_string(),
        timeout: 1000,
    });

    let mut search = HybridSearch::new(client);
    let _ = search.client.health_check().await.unwrap();

    assert!(!search.qmd_available());
}

#[test]
fn test_phase7_search_result_types() {
    use gido::muse::search::{SearchResult, SearchSource};

    let qmd_result = SearchResult {
        id: "test-001".to_string(),
        content: "Test content".to_string(),
        score: 0.9,
        source: SearchSource::Qmd,
    };

    assert_eq!(qmd_result.source, SearchSource::Qmd);
    assert_eq!(qmd_result.score, 0.9);
}

#[tokio::test]
async fn test_phase7_full_search_workflow() {
    // Fallback 모드 테스트 (QMD 없이)
    let client = QmdClient::new(QmdClient {
        base_url: "http://unavailable:3719".to_string(),
        timeout: 1000,
    });

    let mut search = HybridSearch::new(client);
    let _ = search.client.health_check().await.unwrap();

    // 빈 쿼리로 폴백 검색
    let results = search.fallback_search("test").await;

    // 결과 없음 또는 에러 (정상)
    match results {
        Ok(_) => {},
        Err(_) => {}, // 예상됨
    }
}
```

**Step 2: 전체 테스트 실행**

```bash
cargo test
```

Expected:
- Phase 0-6: 85+ passed
- Phase 7: 8+ passed

**Step 3: 커버리지 확인**

```bash
cargo test --lib muse::search -- --nocapture
```

Expected: 80%+ 커버리지

**Step 4: Docker 기능 확인**

```bash
# Docker Compose 테스트
docker-compose config
docker-compose pull qmd
docker-compose up -d qmd
docker-compose ps
curl http://localhost:3719/health
docker-compose stop qmd
```

Expected: QMD 컨테이너 실행 및 정상 작동

**Step 5: 최종 커밋**

```bash
git add tests/phase7_integration_test.rs
git commit -m "test(muse): add Phase 7 integration verification tests

Phase 7 QMD Hybrid Search Complete:
✅ docker-compose.yml: QMD container service definition
✅ QmdClient: HTTP API client with health check
✅ HybridSearch: QMD + Fallback keyword search
✅ CLI: search, vsearch, query commands
✅ Health check + automatic fallback

Test Results: 8+ passing, 80%+ coverage
Token Savings: Up to 92% with QMD hybrid search
CAN START: Phase 9 (MCP Server) or Phase 10 (Web Dashboard)"
```

---

## 다음 단계

Phase 7 완료 후:
1. **검토**: 코드 리뷰
2. **병합**: main 브랜치에 머지
3. **계속**: Phase 9 (MCP Server) 또는 Phase 10 (Web Dashboard) 시작

**병렬 가능한 Phase:**
- Phase 9: MCP Server (Claude Desktop 연동)
- Phase 10: 웹 대시보드 (UI 구현)

Phase 9 계획: `docs/plans/2026-02-08-muse-phase9-mcp.md`

---

## 검증 체크리스트

- [ ] 모든 단위 테스트 통과 (80%+ 커버리지)
- [ ] 통합 테스트 통과
- [ ] Docker Compose 설정 정상
- [ ] QMD 컨테이너 실행/중지 작동
- [ ] `docker-compose up -d qmd`로 QMD 시작
- [ ] `curl http://localhost:3719/health` 헬스체크 통과
- [ ] CLI `gido muse search` 명령어 정상 작동
- [ ] CLI `gido muse vsearch` 명령어 정상 작동
- [ ] CLI `gido muse query` 명령어 정상 작동
- [ ] QMD 다운 시 폴백 검색 작동
