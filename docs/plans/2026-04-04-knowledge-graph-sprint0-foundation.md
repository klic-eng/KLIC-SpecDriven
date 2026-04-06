# Sprint 0: Knowledge Graph 기반 설계

> **기간**: 2주 | **출처**: Understand-Anything 프로젝트 분석 차용
> **상태**: draft | **선행 조건**: 없음
>
> **v2 변경** (2026-04-05 재검토 반영):
> - 기간 1주→2주 (타입 + lib.rs 등록 + Tier/SpecStatus 통합 + analyze/ 리팩토링)
> - Tier: `planning/types.rs` 기존 정의 재사용 (`use crate::planning::types::Tier`)
> - **SpecStatus: `knowledge_graph/`에 독립 `GraphSpecStatus` 정의 + 기존 모듈에 대한 변환 함수 제공** (3에이전트 합의)
>   - 이유: 기존 SpecStatus 3변종(`reverse/types.rs`, `progress.rs`)이 서로 다른 의미 체계를 가짐.
>     통합하면 범위가 S0을 넘어선. 독립 enum + 변환 함수로 축소.
> - `commands/analyze.rs` → `commands/analyze/` 디렉토리 리팩토링 추가 (S3+S4 병렬 전제조건)

## 목표

Understand-Anything(UA)의 지식 그래프 패턴을 GIDO 아키텍처에 맞게 설계 정의.
모든 후속 스프린트의 타입 시스템과 인터페이스 기반을 확립한다.

## 출처 매핑

| GIDO 산출물 | UA 참조 파일 | 차용 내용 |
|-------------|-------------|----------|
| `knowledge_graph/types.rs` | `packages/core/src/types.ts` | NodeType(16→6), EdgeType(29→6), Complexity, Direction, KnowledgeGraph |
| `knowledge_graph/schema.rs` | `packages/core/src/schema.ts` | Zod 검증 → serde 검증, alias 정규화 |
| `analyzers/fingerprint.rs` | `packages/core/src/fingerprint.ts` | FileFingerprint, ChangeLevel, FunctionFingerprint |
| `analyzers/change_classifier.rs` | `packages/core/src/change-classifier.ts` | UpdateDecision, 결정 행렬 |

## 작업 목록

### S0-01: GIDO Knowledge Graph 타입 정의

**파일**: `GIDO/src/knowledge_graph/types.rs` (신규)

> **주의**: `GIDO/src/analyzers/graph.rs`(68.9K, 바이너리 분석 그래프 생성기)가 이미 존재하므로
> 모듈명을 `graph/`가 아닌 `knowledge_graph/`로 명명. (Ratio CRITICAL 반영)

**설계**: UA의 16종 노드/29종 엣지를 GIDO 맞춤으로 축소·확장

```rust
// Tier: 기존 planning/types.rs 재사용
use crate::planning::types::Tier;

// GraphSpecStatus: knowledge_graph/ 내 독립 정의
// 기존 SpecStatus 3변종과는 의미 체계가 다름:
//   - reverse/types.rs: 스펙 리뷰 상태 (Draft/Reviewed/Approved)
//   - progress.rs: 작업 진행 상태 (Pending/InProgress/Completed/Blocked)
//   - 그래프 컨텍스트: draft/review/approved/implemented
// 따라서 통합 대신 독립 enum + 변환 함수 제공
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum GraphSpecStatus {
    Draft,
    Review,
    Approved,
    Implemented,
}

impl GraphSpecStatus {
    /// 기존 reverse/types.rs::SpecStatus에서 변환
    pub fn from_review_status(status: &str) -> Option<Self> {
        match status {
            "Draft" => Some(Self::Draft),
            "Reviewed" => Some(Self::Review),
            "Approved" => Some(Self::Approved),
            _ => None,
        }
    }

    /// 기존 commands/progress.rs::SpecStatus에서 변환
    pub fn from_progress_status(status: &str) -> Option<Self> {
        match status {
            "Completed" => Some(Self::Implemented),
            "InProgress" => Some(Self::Review),
            "Pending" => Some(Self::Draft),
            _ => None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum GidoNodeType {
    Spec,           // 스펙 파일 (tier, status 포함)
    Requirement,    // 개별 요구사항 (G-SFR-AUTH-001 등)
    CodeFile,       // 구현 파일
    CodeFunction,   // 구현 함수/클래스/메서드
    Test,           // 테스트 파일
    Config,         // 설정 파일
}

// GIDO Edge Types (6종 — UA 29종에서 스펙-코드 관계에 맞게 축소)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum GidoEdgeType {
    Implements,     // requirement → code-function (구현 관계)
    TestedBy,       // code-function → test (테스트 커버리지)
    DependsOn,      // requirement → requirement (요구사항 의존)
    TierGroups,     // spec → spec (동일 티어 그룹핑)
    Violates,       // code-function → requirement (위반 관계)
    Covers,         // test → requirement (테스트 커버리지)
}

// 복잡도 (S0-01에서 누락된 타입 보완)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Complexity {
    Simple,     // 단일 함수, 50줄 이하
    Moderate,   // 여러 함수/클래스, 50-200줄
    Complex,    // 복잡한 로직, 200줄 이상 또는 다수 의존
}

// 방향 (엣지 방향)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    Forward,
    Backward,
    Bidirectional,
}

// 노드
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GidoNode {
    pub id: String,
    #[serde(rename = "type")]
    pub node_type: GidoNodeType,
    pub name: String,
    pub file_path: Option<String>,
    pub line_range: Option<(u32, u32)>,
    pub summary: String,
    pub tags: Vec<String>,
    pub complexity: Complexity, // simple | moderate | complex
    // GIDO 확장 필드
    pub tier: Option<Tier>,          // MVP | Core | Product | RFP
    pub status: Option<GraphSpecStatus>,  // draft | review | approved | implemented
    pub spec_id: Option<String>,     // G-SFR-AUTH-001
}

// 엣지
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GidoEdge {
    pub source: String,
    pub target: String,
    #[serde(rename = "type")]
    pub edge_type: GidoEdgeType,
    pub direction: Direction, // forward | backward | bidirectional
    pub description: Option<String>,
    pub weight: f64, // 0.0 - 1.0
}

// 레이어 (티어 기반)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GidoLayer {
    pub id: String,
    pub name: String,
    pub description: String,
    pub node_ids: Vec<String>,
}

// 루트 그래프
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GidoKnowledgeGraph {
    pub version: String,
    pub project: ProjectMeta,
    pub nodes: Vec<GidoNode>,
    pub edges: Vec<GidoEdge>,
    pub layers: Vec<GidoLayer>,
    pub tour: Vec<TourStep>,
}
```

### S0-02: 그래프 스키마 검증

**파일**: `GIDO/src/knowledge_graph/schema.rs` (신규)

**설계**: UA의 4단계 검증 파이프라인 (sanitize → normalize → auto-fix → validate)을 serde 기반으로 구현

```rust
// 검증 결과
pub struct ValidationResult {
    pub success: bool,
    pub data: Option<GidoKnowledgeGraph>,
    pub issues: Vec<GraphIssue>,
    pub fatal: Option<String>,
}

pub struct GraphIssue {
    pub level: IssueLevel, // auto_corrected | dropped | fatal
    pub category: String,
    pub message: String,
    pub path: Option<String>,
}

// UA의 alias 정규화 패턴 차용
pub fn normalize_node_type(raw: &str) -> Option<GidoNodeType> {
    match raw.to_lowercase().as_str() {
        "spec" | "requirement" | "feature" => Some(GidoNodeType::Spec),
        "code_file" | "file" | "source" => Some(GidoNodeType::CodeFile),
        "code_function" | "function" | "class" | "method" => Some(GidoNodeType::CodeFunction),
        "test" | "test_file" => Some(GidoNodeType::Test),
        "config" | "configuration" | "setting" => Some(GidoNodeType::Config),
        _ => None,
    }
}
```

### S0-03: Fingerprint 타입 설계

**파일**: `GIDO/src/analyzers/fingerprint.rs` (신규)

```rust
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ChangeLevel {
    None,       // 변경 없음
    Cosmetic,   // 내부 로직만 수정 (공개 API不变)
    Structural, // 함수 시그니처/클래스/임포트 변경
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionFingerprint {
    pub name: String,
    pub params: Vec<String>,
    pub return_type: Option<String>,
    pub exported: bool,
    pub line_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassFingerprint {
    pub name: String,
    pub methods: Vec<String>,
    pub properties: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileFingerprint {
    pub content_hash: String,          // 전체 파일 해시
    pub functions: Vec<FunctionFingerprint>,
    pub classes: Vec<ClassFingerprint>,
    pub imports: Vec<String>,          // import 경로
    pub exports: Vec<String>,          // export 이름
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FingerprintStore {
    pub version: String,
    pub git_commit: String,
    pub fingerprints: HashMap<String, FileFingerprint>,
}
```

### S0-04: ChangeClassifier 설계

**파일**: `GIDO/src/analyzers/change_classifier.rs` (신규)

```rust
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum UpdateAction {
    Skip,                 // 변경 없음 — 아무 작업 안함
    PartialUpdate,        // 일부 파일 변경 — 관련 스펙만 재검증
    ArchitectureUpdate,   // 디렉토리/구조 변화 — 레이어 재계산 + 매핑 재생성
    FullUpdate,           // 대규모 변경 — 전체 재분석
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateDecision {
    pub action: UpdateAction,
    pub files_to_reanalyze: Vec<String>,
    pub rerun_architecture: bool,
    pub rerun_tour: bool,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChangeAnalysis {
    pub new_files: Vec<String>,
    pub deleted_files: Vec<String>,
    pub structurally_changed: Vec<String>,
    pub cosmetic_only: Vec<String>,
}

// UA change-classifier.ts 결정 행렬
// structural_count == 0 && !dir_changed → SKIP
// structural_count > 30 || structural_ratio > 0.5 → FULL
// dir_changed || structural_count > 10 → ARCHITECTURE
// else → PARTIAL
```

### S0-05: 기존 모듈 인터페이스 명세

**목적**: 새 `graph/` 모듈이 기존 코드와 충돌하지 않도록 인터페이스 정의

```rust
// === 기존 모듈과의 경계 ===

// analyzers/treesitter.rs — 이미 AST 파싱 수행
// → fingerprint.rs는 treesitter의 결과를 재사용, 중복 파싱 금지
// trait AstProvider { fn parse(&self, path: &Path, lang: &str) -> AstResult; }

// mapping/ — 이미 스펙-코드 매핑 관리
// → knowledge_graph/builder.rs는 mapping의 결과를 입력으로 소비
// 절대 mapping 모듈을 우회해서 직접 매핑 생성하지 않음

// commands/analyze.rs — analyze 하위명령어 진입점
// → 각 스프린트에서 handler 함수를 추가하는 형태로 확장
// 기존 handle_analyze_sync 등의 시그니처 변경 금지

// sponte/ — 이미 오케스트레이션/디스패치 패턴 보유
// → S6 파이프라인은 sponte의 패턴을 재사용 (재발명 금지)
// SponteAgent trait, dispatch 모듈 참조

// === 순환 참조 방지 규칙 ===
// 단방향 의존성: analyzers/ → knowledge_graph/ (X)
//                 knowledge_graph/ → analyzers/ (O)
//                 knowledge_graph/ → mapping/ (O)
//                 mapping/ → knowledge_graph/ (X)
// knowledge_graph/은 다른 모듈의 결과를 소비하기만 하고,
// 다른 모듈은 knowledge_graph/의 타입을 직접 import하지 않음.
// 순환 참조 발생 시 lib.rs 재내보내기로 해결.
```

### S0-06: 기존 모듈 인터페이스 정리 + `commands/analyze/` 리팩토링

**v2 추가** (C5 해소): `commands/analyze.rs` flat file을 `commands/analyze/` 디렉토리로 리팩토링.
S3+S4 병렬 작업의 필수 전제조건.

**목적**: 신규 `graph/`, `analyzers/fingerprint.rs` 등이 기존 모듈과 충돌하지 않도록 인터페이스 명세

#### 기존 모듈과의 관계

| 기존 모듈 | 신규 모듈 | 관계 | 주의사항 |
|-----------|----------|------|----------|
| `analyzers/treesitter.rs` | `analyzers/fingerprint.rs` | S1에서 파서 재사용 | `treesitter`의 언어 감지 + AST 파싱 호출 |
| `mapping/` (lib.rs export) | `knowledge_graph/builder.rs` | S4에서 매핑 데이터 소비 | 매핑 타입을 GidoEdge로 변환 필요 |
| `code_quality/` (lib.rs export) | `knowledge_graph/normalize.rs` | S2에서 품질 데이터 참조 | 복잡도 기준 공유 |
| `gido_paths.rs` | 전체 | 경로 접근 공유 | `gido_paths::gido_dir()` 사용 |
| `sponte/` (18개 모듈) | `commands/analyze/` | S6-light에서 오케스트레이션 패턴 재사용 | `parallel`, `queue`, `mem` 패턴 참조 |
| `llm/` | `llm/prompt_builder.rs` | S2에서 확장 | 기존 LLM 클라이언트 **구조체** 재사용 (트레이트 아님) |
| `commands/analyze.rs` | S1, S3, S6 | 각 스프린트에서 수정 | 병합 충돌 주의 |

#### Sponte 재사용 대상 (S6-light)

> **정정** (Ratio REJECTED 반영): 기존 매핑이 잘못됨.
> `dispatch.rs`는 프롬프트 빌더, `metric.rs`는 설정 로더.

```
sponte/orchestrator.rs  → S6-light 직접 확장 (30KB 오케스트레이터)
sponte/parallel.rs      → 병렬 실행 패턴 재사용 (21KB)
sponte/queue.rs         → WorkerTask/Queue 구조체 재사용
sponte/mem.rs           → 디스크 기반 상태 관리 패턴 참조
```

#### treesitter.rs 인터페이스 (S1에서 호출)

```rust
// 기존 analyzers/treesitter.rs에서 S1이 사용할 인터페이스:
// - AnalyzerRegistry::get_analyzer(&self, path: &Path) -> Option<&Arc<dyn LanguageAnalyzer>>
//   (주의: 언어 문자열이 아닌 Path 기반. 경로에서 확장자로 언어 감지)
// - LanguageAnalyzer 트레이트 (analyzers/traits.rs:217):
//     fn extensions(&self) -> &[&str]
//     fn language_name(&self) -> &str
//     fn analyze_file(&self, path: &Path, content: &str) -> Result<FileAnalysis, AnalyzerError>
//     fn accuracy(&self) -> f64
// - FileAnalysis { functions: Vec<FunctionInfo>, structs: Vec<StructInfo>, imports: Vec<ImportInfo> }
//
// ⚠ S1에서는 get_analyzer(path)로 언어 감지 후, analyze_file() 호출.
// ⚠ Rust 파일은 기존 rust_analyzer.rs(syn 기반)도 LanguageAnalyzer trait 구현 필요 (S1 v2 추가).
//
// S1 FingerprintExtractor는 위 트레이트를 통해 AST 데이터를 가져옴.
// 독립 함수(extract_functions 등)는 존재하지 않으므로
// 반드시 LanguageAnalyzer 트레이트 경유.
```

#### LlmClient 인터페이스 (S2, S6에서 호출)

```rust
// 기존 llm/mod.rs의 LlmClient은 **구조체(struct)**이지 트레이트가 아님.
// pub struct LlmClient { ... }
// pub fn send_message(&self, prompt: &str) -> Result<String, LlmError>
//
// 따라서 Box<dyn LlmClient> 사용 불가.
// S2, S6에서는 Arc<LlmClient> 또는 직접 소유로 사용.
// mock이 필요한 경우 테스트 전용 래퍼 사용.
```

### S0-07: 스펙 문서 작성

**파일**: `docs/plans/knowledge-graph-adoption.md` (신규)

전체 로드맵, 타입 시스템, UA 참조 매핑, 마일스톤 정의.

## 검증 기준

- [ ] `GIDO/src/knowledge_graph/` 모듈이 `cargo build --lib` 성공 (모듈명 `graph/` 아님)
- [ ] serde deserialize/serialize round-trip 테스트 통과
- [ ] 기존 `mapping/`, `code_quality/`, `analyzers/graph.rs`와 타입/명명 충돌 없음
- [ ] `Complexity`, `Direction` enum이 모든 참조 위치에서 컴파일
- [ ] 기존 모듈 인터페이스(S0-06)가 실제 함수 시그니처와 일치
- [ ] `LanguageAnalyzer` 트레이트 경로가 S1에서 올바르게 resolve됨
- [ ] `LlmClient` 구조체 직접 사용이 S2에서 컴파일됨 (dyn 트레이트 아님)
- [ ] **Tier**: `use crate::planning::types::Tier` 재사용으로 컴파일
- [ ] **GraphSpecStatus**: 독립 정의가 `knowledge_graph/types.rs`에 추가됨 (기존 모듈 충돌 없음)
- [ ] **`commands/analyze/` 리팩토링**: flat file → directory, `cargo test` 전체 통과
- [ ] `cargo test --lib knowledge_graph` 전체 통과

## 의존성

- **선행**: 없음
- **후속**: Sprint 1 (Fingerprint 구현), Sprint 4 (그래프 빌더)
- **참고**: 모듈명은 `knowledge_graph/` 사용 (`graph/`는 기존 `analyzers/graph.rs`와 충돌)
