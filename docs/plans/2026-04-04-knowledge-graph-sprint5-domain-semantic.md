# Sprint 5: 도메인 지식 + 멀티 임베딩 의미 매핑

> **기간**: 4주 | **출처**: UA `domain-analyzer.md`, `embedding-search.ts`
> **상태**: **DEFERRED (연기)** | **선행 조건**: Sprint 4 완료
>
> **연기 사유**:
> 1. `ort` 크레이트 stable 버전 전부 yanked, v2.0.0-rc.12만 존재 (Radix BLOCKER)
> 2. `fastembed 5.13.0`이 `ort =2.0.0-rc.11`에 핀되어 CI 빌드 불안정
> 3. 임베딩 ROI 불확실 — S2 퍼지 검색으로 대부분의 use case 커버
>
> **재개 조건**:
> - `ort` 크레이트 stable 버전 릴리스
> - 사용자 피드백으로 임베딩 의미 검색의 실제 필요성 확인
>
> **도메인 추출(Phase 1)만 선발 구현 검토**: S3 완료 후 1주로 분리 가능
>
> **변경 사항**: 임베딩을 단일 API 의존에서 트레이트 기반 멀티 프로바이더로 변경.
> Local → API → Hybrid 순서로 폴백. 임베딩 없이도 키워드 검색으로 동작 보장.
> K-LAW_030 대응: 외부 API 사용 시 `--allow-external-api` 명시적 opt-in 필수.
>
> **⚠ WARNING**: S5 재개 시 `ort` 크레이트 직접 의존 금지. `fastembed` 래핑만 사용.
> Cargo.toml에 `ort = ...` 직접 추가하지 말 것. `fastembed`가 내부적으로 `ort`를 관리함.

## 목표

1. 코드베이스에서 비즈니스 도메인/플로우/스텝 자동 추출
2. 도메인과 스펙 요구사항을 연결하여 도메인 중심 뷰 제공
3. **멀티 임베딩 프로바이더** 기반 의미적 스펙-코드 매핑 (local/API/hybrid)

## 출처 매핑

| GIDO 산출물 | UA 참조 | 차용 내용 |
|-------------|---------|----------|
| `analyzers/domain_extractor.rs` | `domain-analyzer.md` | 3계층 도메인 추출 (Domain -> Flow -> Step) |
| `analyzers/semantic_search.rs` | `embedding-search.ts` | **트레이트 기반 멀티 임베딩** (아래 S5-08~S5-12) |
| `analyzers/embedding/providers.rs` | — | 로컬/API 임베딩 프로바이더 추상화 |
| `GIDO/web/src/components/graph/DomainView.tsx` | `packages/dashboard/DomainView` | 도메인 뷰 시각화 (LR 레이아웃) |

## Phase 1: 도메인 추출

### S5-01: 도메인 컨텍스트 생성

**파일**: `GIDO/src/analyzers/domain_extractor.rs` (신규)

UA `domain-analyzer.md` Path 1 (Lightweight) 패턴 - 기존 그래프 없을 때 저비용으로 도메인 추출:

```rust
/// 파일 트리 + 엔트리포인트 + 샘플 코드 수집
pub struct DomainContext {
    pub file_tree: Vec<String>,
    pub entry_points: Vec<EntryPoint>,
    pub code_samples: Vec<CodeSample>,
}

pub struct EntryPoint {
    pub path: String,
    pub entry_type: EntryType,  // http | cli | event | cron | manual
}

pub struct CodeSample {
    pub file_path: String,
    pub lines: String,  // 최대 50줄
}
```

### S5-02: LLM 도메인 분석 프롬프트

```rust
/// LLM에게 도메인 분석을 요청하는 프롬프트 빌더
pub fn build_domain_analysis_prompt(context: &DomainContext) -> String {
    // UA domain-analyzer.md 프롬프트 구조:
    // 1. 프로젝트 파일 구조 제공
    // 2. 엔트리포인트 정보 제공
    // 3. 코드 샘플 제공 (최대 2000 토큰)
    // 4. 도출 지시: Domain(2-6개) -> Flow(2-5개) -> Step(3-8개)
}

/// LLM 응답 파싱
pub fn parse_domain_response(response: &str) -> Result<Vec<DomainNode>> {
    // 방어적 파싱 (Sprint 2의 parse_llm_json_response 활용)
}
```

### S5-03: domain-graph.json 생성

UA 패턴: 도메인 그래프는 별도 파일이지만 동일 KnowledgeGraph 타입 사용

```rust
/// 도메인 그래프 생성 + 저장
pub async fn generate_domain_graph(
    project_dir: &Path,
    llm: &LlmClient,
) -> Result<GidoKnowledgeGraph> {
    // 1. DomainContext 수집 (스크립트)
    // 2. LLM 도메인 분석 (LLM)
    // 3. GidoKnowledgeGraph 타입으로 변환
    // 4. .gido/data/domain-graph.json 저장
    // layers/tour는 빈 배열 (대시보드에서 별도 렌더링)
}
```

### S5-04: `gido analyze domain` 명령어

```rust
pub async fn handle_analyze_domain(project_dir: &Path) -> Result<()> {
    let llm = create_llm_client()?;
    let graph = generate_domain_graph(project_dir, &*llm).await?;
    println!("도메인 그래프 생성 완료: {}개 도메인, {}개 플로우, {}개 스텝",
        count_domains(&graph), count_flows(&graph), count_steps(&graph));
    Ok(())
}
```

## Phase 2: 도메인-스펙 연결

### S5-05: Step -> Requirement 매핑

UA 패턴: `implements` 엣지로 도메인 스텝과 구조 그래프 노드 연결

```rust
/// LLM이 도메인 스텝을 GIDO 스펙 요구사항에 연결
pub async fn map_domain_to_specs(
    domain_graph: &GidoKnowledgeGraph,
    spec_graph: &GidoKnowledgeGraph,
    llm: &LlmClient,
) -> Result<Vec<GidoEdge>> {
    // 각 Step 노드의 summary를 기반으로
    // spec_graph의 Requirement 노드 중 의미적으로 유사한 것을 매핑
    // implements 엣지 생성
}
```

### S5-06: 도메인 뷰 시각화

**파일**: `GIDO/web/src/components/graph/DomainView.tsx` (신규)

UA `packages/dashboard/src/components/DomainView.tsx` 패턴:

```
[Domain 클러스터] --cross_domain--> [Domain 클러스터]
       |
       +-- [Flow 1] --flow_step--> [Step] --flow_step--> [Step]
       |
       +-- [Flow 2] --flow_step--> [Step] --flow_step--> [Step]
```

- **Domain 클러스터**: 320x180, 엔티티/비즈니스 규칙/플로우 수 표시
- **Flow 노드**: 260x120, 진입점 정보 + step 수
- **Step 노드**: 200x90, 파일 경로 참조 + 연결된 스펙 ID
- LR (좌->우) 레이아웃 (UA 구조 뷰는 TB, 도메인 뷰는 LR)

### S5-07: 도메인 커버리지 리포트

```rust
pub struct DomainCoverage {
    pub domain_name: String,
    pub total_steps: usize,
    pub mapped_specs: usize,
    pub unmapped_steps: Vec<String>,
    pub coverage_pct: f64,
}

/// "Order Management 도메인: 스펙 12/15 구현됨 (80%)"
pub fn generate_domain_coverage_report(
    domain_graph: &GidoKnowledgeGraph,
    mapping_edges: &[GidoEdge],
) -> Vec<DomainCoverage>
```

## Phase 3: 멀티 임베딩 아키텍처

### S5-08: EmbeddingProvider 트레이트 정의

**파일**: `GIDO/src/analyzers/embedding/mod.rs` (신규)

```rust
use async_trait::async_trait;

/// 임베딩 제공자 공통 트레이트
/// 모든 임베딩 백엔드(로컬, API, 하이브리드)가 구현
#[async_trait]
pub trait EmbeddingProvider: Send + Sync {
    /// 제공자 이름 (설정/로그용)
    fn name(&self) -> &str;

    /// 단일 텍스트 임베딩 생성
    async fn embed(&self, text: &str) -> Result<Vec<f32>>;

    /// 배치 임베딩 (효율적 일괄 처리)
    async fn embed_batch(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>> {
        // 기본 구현: 순차 호출 (오버라이드로 병렬 최적화)
        let mut results = Vec::with_capacity(texts.len());
        for text in texts {
            results.push(self.embed(text).await?);
        }
        Ok(results)
    }

    /// 벡터 차원
    fn dimension(&self) -> usize;

    /// 제공자 사용 가능 여부 (API 키 확인, 모델 로드 가능 등)
    async fn is_available(&self) -> bool;

    /// 예상 비용 (USD per 1K tokens). 로컬 모델은 0.0
    fn cost_per_1k_tokens(&self) -> f64;
}

/// 임베딩 설정
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EmbeddingConfig {
    /// 로컬 ONNX 모델 (fastembed / ort)
    Local(LocalEmbeddingConfig),
    /// OpenAI text-embedding-3-small/large
    OpenAi(OpenAiEmbeddingConfig),
    /// Anthropic Voyage 임베딩 (future)
    Anthropic(AnthropicEmbeddingConfig),
    /// HuggingFace Inference API
    HuggingFace(HfEmbeddingConfig),
    /// 자동 선택: Local → OpenAI → 키워드 폴백
    /// K-LAW_030: external_api_allowed=false면 외부 API 전송 차단
    Auto {
        openai_api_key: Option<String>,
        /// 명시적 외부 API 허용 (--allow-external-api 플래그)
        external_api_allowed: bool,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalEmbeddingConfig {
    pub model: LocalModel,         // 모델 선택
    pub cache_dir: Option<PathBuf>, // 캐시 디렉토리 (기본: ~/.cache/gido/embeddings/)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LocalModel {
    /// fastembed: all-MiniLM-L6-v2 (22MB, 384차원, 빠름)
    MiniLm,
    /// fastembed: bge-small-en-v1.5 (130MB, 384차원, 균형)
    BgeSmall,
    /// fastembed: multilingual-e5-small (~130MB, 384차원, 한국어 지원)
    MultilingualE5,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAiEmbeddingConfig {
    pub api_key: String,
    pub model: OpenAiModel,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpenAiModel {
    TextEmbedding3Small,  // 1536차원, $0.02/1M tokens
    TextEmbedding3Large,  // 3072차원, $0.13/1M tokens
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnthropicEmbeddingConfig {
    pub api_key: String,
    pub model: String,  // "voyage-3" 등
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HfEmbeddingConfig {
    pub api_token: Option<String>,
    pub model_id: String,  // "BAAI/bge-small-en-v1.5" 등
    pub base_url: Option<String>,  // 커스텀 엔드포인트 (로컬 TGI 등)
}
```

### S5-09: LocalEmbeddingProvider (ONNX Runtime)

**파일**: `GIDO/src/analyzers/embedding/local.rs` (신규)

```rust
// ⚠ WARNING: ort 직접 사용 금지. 아래는 fastembed로 대체 필요.
// use ort::session::Session;  // 금지 — ort RC 불안정
// use tokenizers::Tokenizer;  // fastembed가 내부 관리
use fastembed::{TextEmbedding, InitOptions, EmbeddingModel};

/// ONNX Runtime 기반 로컬 임베딩
/// 외부 API 호출 없이 로컬에서 임베딩 생성
pub struct LocalEmbeddingProvider {
    session: Session,
    tokenizer: Tokenizer,
    model_name: String,
    dimension: usize,
}

impl LocalEmbeddingProvider {
    /// 모델 다운로드 (최초 1회) + 세션 생성
    pub async fn new(config: &LocalEmbeddingConfig) -> Result<Self> {
        // 1. 모델 파일 확인 (없으면 HuggingFace에서 다운로드)
        let model_dir = config.cache_dir
            .unwrap_or_else(|| dirs::cache_dir().unwrap().join("gido").join("embedding_models"));
        let model_path = download_model_if_needed(&model_dir, &config.model).await?;

        // 2. ONNX 세션 + 토크나이저 로드
        let session = Session::builder()?.commit_from_file(&model_path)?;
        let tokenizer = load_tokenizer(&model_dir, &config.model)?;

        Ok(Self {
            session,
            tokenizer,
            model_name: format!("{:?}", config.model),
            dimension: match config.model {
                LocalModel::MiniLm | LocalModel::BgeSmall | LocalModel::MultilingualE5 => 384,
            },
        })
    }
}

#[async_trait]
impl EmbeddingProvider for LocalEmbeddingProvider {
    fn name(&self) -> &str { &self.model_name }

    async fn embed(&self, text: &str) -> Result<Vec<f32>> {
        // 1. 토크나이즈
        // 2. ONNX InferenceSession 실행
        // 3. 마지막 은닉 상태 → 평균 풀링 → 정규화
        // 4. Vec<f32> 반환
    }

    fn dimension(&self) -> usize { self.dimension }

    async fn is_available(&self) -> bool { true } // 로컬은 항상 사용 가능

    fn cost_per_1k_tokens(&self) -> f64 { 0.0 } // 무료
}
```

**의존성** (`Cargo.toml`):
```toml
[dependencies]
# ⚠ ort 직접 의존 금지 — stable 전부 yanked. fastembed만 사용.
fastembed = "5"
# ort, tokenizers는 fastembed가 내부 관리하므로 직접 추가하지 않음
# fastembed = "5"
```

**대안**: `fastembed` 크레이트 사용 시 ONNX 직접 제어 불필요:
```rust
use fastembed::{TextEmbedding, InitOptions, EmbeddingModel};

pub struct FastembedProvider {
    model: TextEmbedding,
}

impl FastembedProvider {
    pub fn new(model: LocalModel) -> Result<Self> {
        let embed_model = match model {
            LocalModel::MiniLm => EmbeddingModel::AllMiniLML6V2,
            LocalModel::BgeSmall => EmbeddingModel::BGESmallENV15,
            LocalModel::MultilingualE5 => EmbeddingModel::MultilingualE5Small,
        };
        let model = TextEmbedding::try_new(InitOptions::new(embed_model).with_show_download_progress(true))?;
        Ok(Self { model })
    }
}
```

### S5-10: OpenAiEmbeddingProvider

**파일**: `GIDO/src/analyzers/embedding/openai.rs` (신규)

```rust
/// OpenAI Embeddings API (text-embedding-3-small/large)
pub struct OpenAiEmbeddingProvider {
    client: reqwest::Client,
    api_key: String,
    model: OpenAiModel,
    base_url: String,  // 기본: "https://api.openai.com/v1"
}

#[async_trait]
impl EmbeddingProvider for OpenAiEmbeddingProvider {
    fn name(&self) -> &str { "openai" }

    async fn embed(&self, text: &str) -> Result<Vec<f32>> {
        // POST {base_url}/embeddings
        // { "model": "text-embedding-3-small", "input": text }
        // → data[0].embedding (Vec<f32>)
    }

    async fn embed_batch(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>> {
        // OpenAI는 최대 2048개 입력의 배치 지원
        // 응답의 usage.total_tokens로 비용 추적
    }

    fn dimension(&self) -> usize {
        match self.model {
            OpenAiModel::TextEmbedding3Small => 1536,
            OpenAiModel::TextEmbedding3Large => 3072,
        }
    }

    async fn is_available(&self) -> bool {
        // API 키가 설정되어 있고, 네트워크 연결 확인
        !self.api_key.is_empty()
    }

    fn cost_per_1k_tokens(&self) -> f64 {
        match self.model {
            OpenAiModel::TextEmbedding3Small => 0.00002,  // $0.02/1M tokens
            OpenAiModel::TextEmbedding3Large => 0.00013,  // $0.13/1M tokens
        }
    }
}
```

### S5-11: HuggingFaceEmbeddingProvider

**파일**: `GIDO/src/analyzers/embedding/huggingface.rs` (신규)

```rust
/// HuggingFace Inference API / 로컬 TGI / TEI 엔드포인트
/// 프라이빗 배포 환경에서 로컬 서버를 가리킬 수 있음
pub struct HfEmbeddingProvider {
    client: reqwest::Client,
    api_token: Option<String>,
    base_url: String,       // "https://api-inference.huggingface.co" 또는 로컬
    model_id: String,
    dimension: usize,
}

#[async_trait]
impl EmbeddingProvider for HfEmbeddingProvider {
    fn name(&self) -> &str { "huggingface" }

    async fn embed(&self, text: &str) -> Result<Vec<f32>> {
        // POST {base_url}/models/{model_id}
        // Headers: Authorization: Bearer {api_token} (옵션)
        // Body: { "inputs": text }
    }

    fn dimension(&self) -> usize { self.dimension }

    async fn is_available(&self) -> bool {
        // base_url ping
        self.ping_endpoint().await
    }

    fn cost_per_1k_tokens(&self) -> f64 {
        // 로컬 엔드포인트 → 0.0, HF API → 프리티어 내 무료
        0.0
    }
}
```

### S5-12: EmbeddingOrchestrator (폴백 체인)

**파일**: `GIDO/src/analyzers/embedding/orchestrator.rs` (신규)

```rust
/// 임베딩 제공자 폴백 체인 관리
/// 설정된 프로바이더 순서로 시도 → 실패 시 다음 프로바이더로 폴백
///
/// **K-LAW_030 대응**:
/// - `EmbeddingConfig::Auto`에서 외부 API(OpenAI, HuggingFace)로 소스코드 전송 금지
/// - 외부 API 사용 시 `--allow-external-api` 명시적 opt-in 필수
/// - 기본 Auto 모드: Local만 시도 → 실패 시 키워드 폴백 (외부 전송 없음)
/// - `external_api_allowed: true`인 경우에만 OpenAI/HuggingFace 시도
pub struct EmbeddingOrchestrator {
    providers: Vec<Box<dyn EmbeddingProvider>>,
    active_provider_idx: usize,
    fallback_log: Vec<FallbackEvent>,
}

pub struct FallbackEvent {
    pub from_provider: String,
    pub to_provider: String,
    pub reason: String,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

impl EmbeddingOrchestrator {
    /// 설정에서 자동 구성
    pub async fn from_config(config: &EmbeddingConfig) -> Result<Self> {
        let providers: Vec<Box<dyn EmbeddingProvider>> = match config {
            EmbeddingConfig::Local(c) => {
                vec![Box::new(LocalEmbeddingProvider::new(c).await?)]
            }
            EmbeddingConfig::OpenAi(c) => {
                vec![Box::new(OpenAiEmbeddingProvider::new(c)?)]
            }
            EmbeddingConfig::HuggingFace(c) => {
                vec![Box::new(HfEmbeddingProvider::new(c)?)]
            }
            EmbeddingConfig::Auto { openai_api_key, external_api_allowed } => {
                // 폴백 체인: Local → (명시적 opt-in 시에만) OpenAI → 키워드 검색
                let mut chain: Vec<Box<dyn EmbeddingProvider>> = vec![];

                // 1차: 로컬 모델 시도
                if let Ok(local) = LocalEmbeddingProvider::new(&LocalEmbeddingConfig {
                    model: LocalModel::MultilingualE5,
                    cache_dir: None,
                }).await {
                    chain.push(Box::new(local));
                }

                // 2차: OpenAI — K-LAW_030: 명시적 opt-in 없으면 차단
                if external_api_allowed {
                    if let Some(key) = openai_api_key {
                        let openai = OpenAiEmbeddingProvider::new(&OpenAiEmbeddingConfig {
                            api_key: key.clone(),
                            model: OpenAiModel::TextEmbedding3Small,
                        })?;
                        chain.push(Box::new(openai));
                    }
                }

                // 체인이 비어있으면 에러 (키워드 검색은 SemanticSearchEngine에서 처리)
                if chain.is_empty() {
                    return Err(anyhow::anyhow!(
                        "사용 가능한 임베딩 제공자가 없습니다. \
                         local 설치 또는 API 키를 설정하세요."
                    ));
                }
                chain
            }
            _ => vec![],
        };

        Ok(Self {
            providers,
            active_provider_idx: 0,
            fallback_log: Vec::new(),
        })
    }

    /// 현재 활성 프로바이더의 이름
    pub fn active_provider_name(&self) -> &str {
        self.providers[self.active_provider_idx].name()
    }

    /// 임베딩 생성 (폴백 포함)
    pub async fn embed(&mut self, text: &str) -> Result<Vec<f32>> {
        let mut last_error = None;
        for idx in self.active_provider_idx..self.providers.len() {
            match self.providers[idx].embed(text).await {
                Ok(vec) => {
                    if idx != self.active_provider_idx {
                        self.fallback_log.push(FallbackEvent {
                            from_provider: self.providers[self.active_provider_idx].name().to_string(),
                            to_provider: self.providers[idx].name().to_string(),
                            reason: "primary unavailable".into(),
                            timestamp: chrono::Utc::now(),
                        });
                        self.active_provider_idx = idx;
                    }
                    return Ok(vec);
                }
                Err(e) => {
                    warn!("Embedding provider {} failed: {}", self.providers[idx].name(), e);
                    last_error = Some(e);
                }
            }
        }
        Err(last_error.unwrap_or_else(|| anyhow::anyhow!("No embedding providers available")))
    }

    /// 배치 임베딩 (폴백 포함)
    pub async fn embed_batch(&mut self, texts: &[&str]) -> Result<Vec<Vec<f32>>> {
        // embed()와 동일한 폴백 로직을 배치에 적용
    }
}

/// `gido config embedding` — 임베딩 제공자 설정/확인
pub fn handle_config_embedding(config: &EmbeddingConfig) -> Result<String> {
    let mut report = String::new();
    match config {
        EmbeddingConfig::Local(c) => {
            report.push_str(&format!("로컬 임베딩: {:?}\n", c.model));
        }
        EmbeddingConfig::OpenAi(c) => {
            report.push_str(&format!("OpenAI 임베딩: {:?}\n", c.model));
        }
        EmbeddingConfig::Auto { .. } => {
            report.push_str("자동 모드: Local → OpenAI → 키워드 폴백\n");
        }
        _ => {}
    }
    Ok(report)
}
```

### S5-13: SemanticSearchEngine (멀티 임베딩 적용)

**파일**: `GIDO/src/analyzers/semantic_search.rs` (신규)

```rust
pub struct SemanticSearchEngine {
    nodes: Vec<SemanticNode>,
    embeddings: HashMap<String, Vec<f32>>,
    orchestrator: EmbeddingOrchestrator,
}

impl SemanticSearchEngine {
    /// 임베딩 생성 (멀티 프로바이더)
    pub async fn build_index(
        nodes: Vec<GidoNode>,
        orchestrator: EmbeddingOrchestrator,
    ) -> Result<Self> {
        let mut embeddings = HashMap::new();
        let texts: Vec<String> = nodes.iter()
            .map(|n| format!("{} {} {}", n.name, n.summary, n.tags.join(" ")))
            .collect();
        let text_refs: Vec<&str> = texts.iter().map(|s| s.as_str()).collect();

        // 배치 임베딩 (프로바이더 폴백 포함)
        let mut orch = orchestrator;
        let vectors = orch.embed_batch(&text_refs).await?;

        for (node, vector) in nodes.iter().zip(vectors.into_iter()) {
            embeddings.insert(node.id.clone(), vector);
        }

        Ok(Self {
            nodes: nodes.into_iter().map(|n| SemanticNode::from(n)).collect(),
            embeddings,
            orchestrator: orch,
        })
    }

    /// 코사인 유사도 검색
    pub async fn search(
        &mut self,
        query: &str,
        options: &SemanticSearchOptions,
    ) -> Vec<SemanticSearchResult> {
        // 1. 쿼리 임베딩 (프로바이더 폴백)
        let query_vec = self.orchestrator.embed(query).await;
        match query_vec {
            Ok(qv) => {
                // 임베딩 기반 코사인 유사도 검색
                self.cosine_search(&qv, options)
            }
            Err(_) => {
                // 최종 폴백: 키워드 검색 (임베딩 불가)
                warn!("임베딩 실패, 키워드 검색으로 폴백");
                self.keyword_fallback_search(query, options)
            }
        }
    }

    /// 키워드 폴백 검색 (임베딩 완전 불가 시)
    fn keyword_fallback_search(
        &self,
        query: &str,
        options: &SemanticSearchOptions,
    ) -> Vec<SemanticSearchResult> {
        // S2의 FuzzySearchEngine을 사용한 키워드 검색
        // 임베딩 결과와 동일한 SearchResult 타입으로 변환
    }
}
```

### S5-14: 임베딩 캐시 (증분)

```rust
/// .gido/data/embeddings.json 영속화
pub struct EmbeddingCache {
    pub version: String,
    pub git_commit: String,
    pub provider_name: String,        // 사용한 프로바이더 기록
    pub provider_model: String,       // 모델명 기록 (다른 모델이면 재생성)
    pub embeddings: HashMap<String, Vec<f32>>,
}

pub fn load_embedding_cache(gido_dir: &Path) -> Result<EmbeddingCache>
pub fn save_embedding_cache(gido_dir: &Path, cache: &EmbeddingCache) -> Result<()>

/// 변경된 노드만 임베딩 재생성 (Sprint 1 fingerprint 활용)
pub async fn update_embeddings_incremental(
    cache: &mut EmbeddingCache,
    changed_nodes: &[String],
    orchestrator: &mut EmbeddingOrchestrator,
) -> Result<()> {
    // 1. 프로바이더/모델 변경 시 전체 재생성
    if orchestrator.active_provider_name() != cache.provider_name {
        info!("임베딩 프로바이더 변경됨 ({} → {}), 전체 재생성",
              cache.provider_name, orchestrator.active_provider_name());
        // 전체 재생성...
        return Ok(());
    }
    // 2. 변경된 노드만 재생성
    for node_id in changed_nodes {
        let text = /* 노드 텍스트 구성 */;
        let vec = orchestrator.embed(&text).await?;
        cache.embeddings.insert(node_id.clone(), vec);
    }
    cache.git_commit = current_git_commit()?;
    Ok(())
}
```

### S5-15: `analyze reverse` 의미 강화

```rust
/// 코드 -> 의미적으로 유사한 스펙 요구사항 자동 추천
pub async fn suggest_specs_for_code(
    code_path: &str,
    code_content: &str,
    engine: &mut SemanticSearchEngine,
) -> Vec<SpecSuggestion> {
    // 1. 코드 content를 검색 쿼리로 변환 (함수명 + 주석 + docstring)
    let query = extract_semantic_query(code_content);
    // 2. 의미 검색 (임베딩 → 키워드 폴백 자동)
    let results = engine.search(&query, &SemanticSearchOptions::default()).await;
    // 3. threshold 이상의 결과 반환
    results.into_iter()
        .filter(|r| r.score > 0.5)
        .map(|r| SpecSuggestion { spec_id: r.node_id, score: r.score, reason: r.matches_to_string() })
        .collect()
}
```

### S5-16: `gido config embedding` 명령어

```rust
/// 임베딩 설정 확인/변경
pub async fn handle_config_embedding(action: ConfigAction) -> Result<()> {
    match action {
        ConfigAction::Status => {
            // 현재 설정 + 프로바이더 가용성 확인
            println!("임베딩 설정:");
            println!("  제공자: {}", config.provider_name());
            println!("  모델: {}", config.model_name());
            println!("  차원: {}", config.dimension());
            println!("  비용: ${}/1K tokens", config.cost_per_1k_tokens());
        }
        ConfigAction::Test => {
            // "hello world" 임베딩 테스트
            let provider = build_provider(&config)?;
            let vec = provider.embed("hello world").await?;
            println!("테스트 성공: {}차원 벡터 생성", vec.len());
        }
        ConfigAction::Set { provider, model } => {
            // .gido/config/embedding.toml 저장
        }
        ConfigAction::Download { model } => {
            // 로컬 모델 사전 다운로드
            println!("{} 모델 다운로드 중...", model);
            LocalEmbeddingProvider::new(&LocalEmbeddingConfig { model, cache_dir: None }).await?;
            println!("다운로드 완료");
        }
    }
}
```
```

## 검증 기준

- [ ] GIDO 프로젝트에서 도메인 2개 이상 자동 추출
- [ ] 도메인 그래프 JSON이 Sprint 0 스키마 검증 통과
- [ ] 도메인-스펙 매핑 정확도 70%+ (수동 검증 20개 샘플)
- [ ] 도메인 뷰가 LR 레이아웃으로 렌더링 성공
- [ ] 도메인 커버리지 리포트가 올바른 퍼센트 표시
- [ ] **LocalEmbeddingProvider**: 로컬 모델 로드 + 임베딩 생성 성공 (API 키 없이)
- [ ] **OpenAiEmbeddingProvider**: API 호출 + 배치 처리 성공
- [ ] **HuggingFaceEmbeddingProvider**: 커스텀 엔드포인트 호출 성공
- [ ] **폴백 체인**: Local 실패 → OpenAI 전환 → 로그에 기록됨
- [ ] **키워드 폴백**: 모든 임베딩 프로바이더 실패 시 키워드 검색으로 동작
- [ ] `gido config embedding status` → 현재 제공자/모델/차원/비용 표시
- [ ] `gido config embedding test` → 테스트 임베딩 성공
- [ ] `gido config embedding download multilingual-e5` → 모델 다운로드 성공
- [ ] 임베딩 캐시 증분 업데이트가 전체 재생성 대비 80%+ 시간 절감
- [ ] 의미 검색이 키워드 검색이 놓치는 매핑 20%+ 추가 발견
- [ ] 프로바이더 변경 시 캐시 자동 재생성 (차원 불일치 감지)

## 의존성

- **선행**: Sprint 4 (그래프 빌더, 웹 시각화)
- **후속**: Sprint 6 (파이프라인 통합)
- **신규 Cargo 의존성**: `ort` (ONNX Runtime), `tokenizers`, `fastembed` (선택)
- **기존 의존성 재사용**: `reqwest` (API 호출), `serde_json` (캐시)

## 기대 효과

| 기능 | 기존 | 개선 후 |
|------|------|---------|
| 도메인 이해 | 수동 문서 | `gido analyze domain`으로 자동 추출 |
| 스펙-코드 매핑 | 키워드 + 수동 | 멀티 임베딩 + 도메인 기반 연결 |
| `analyze reverse` | grep 기반 | 임베딩 코사인 유사도 + 키워드 폴백 |
| 임베딩 | OpenAI API만 | Local(무료) → API → 키워드 폴백 |
| 커버리지 | 스펙 단위 | 도메인 단위 비즈니스 커버리지 |
| 비용 제어 | 추적 없음 | 프로바이더별 비용 표시 + `--dry-run` |

## 파일 구조

```
GIDO/src/analyzers/
├── domain_extractor.rs          # Phase 1: 도메인 추출
├── semantic_search.rs           # Phase 3: 검색 엔진 (멀티 임베딩)
└── embedding/                   # ★ 신규 모듈: 임베딩 프로바이더
    ├── mod.rs                   # EmbeddingProvider 트레이트 + EmbeddingConfig
    ├── local.rs                 # ONNX Runtime / fastembed 로컬 임베딩
    ├── openai.rs                # OpenAI Embeddings API
    ├── huggingface.rs           # HF Inference API / 로컬 TEI
    ├── orchestrator.rs          # 폴백 체인 관리
    └── cache.rs                 # 임베딩 캐시 (.gido/data/embeddings.json)

GIDO/web/src/components/graph/
└── DomainView.tsx               # 도메인 뷰 (LR 레이아웃)
```
