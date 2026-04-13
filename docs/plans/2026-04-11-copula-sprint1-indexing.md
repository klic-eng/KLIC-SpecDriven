# Copula Sprint 1: Indexing Pipeline

> **목표**: GIDO의 6곳 지식 원천 → Copula 그래프 노드/엣지 자동 변환,
> SHA256 fingerprint 기반 증분 업데이트

**기간**: 1.5주 | **의존성**: S0 | **설계 참조**: [copula-design.md §2.4, §3, §5](./2026-04-11-gido-copula-design.md)

---

## 산출물

### 1. 인덱서 모듈 구조

```
GIDO/src/muse/copula/
├── (S0 파일들)
├── indexer.rs          # 인덱싱 오케스트레이터
├── indexers/
│   ├── mod.rs
│   ├── spec_indexer.rs      # .gido/specs/ → spec 노드
│   ├── mapping_indexer.rs   # .gido/mappings/ → implements 엣지
│   ├── muse_indexer.rs      # .gido/muse/ → pattern 노드
│   ├── sponte_indexer.rs    # .gido/sponte/ → experiment 노드
│   ├── config_indexer.rs    # .gido/config/ → rule 노드
│   ├── docs_indexer.rs      # docs/plans/ → decision 노드
│   └── data_indexer.rs      # .gido/data/ → metric 노드
├── fingerprint.rs      # SHA256 기반 증분 캐시
└── manifest.rs         # manifest.json 관리
```

### 2. 인덱싱 오케스트레이터 (`indexer.rs`)

```rust
pub struct CopulaIndexer {
    store: CopulaStore,
    manifest: Manifest,  // SHA256 캐시
}

pub struct IndexResult {
    pub nodes_added: usize,
    pub nodes_updated: usize,
    pub nodes_removed: usize,
    pub edges_added: usize,
    pub edges_updated: usize,
    pub duration_ms: u64,
}

impl CopulaIndexer {
    pub fn new() -> Result<Self, String>;

    /// 전체 인덱싱
    pub async fn index_full(&self) -> Result<IndexResult, String>;

    /// 증분 업데이트 (변경분만)
    pub async fn index_update(&self) -> Result<IndexResult, String>;

    /// 특정 소스만 인덱싱
    pub async fn index_source(&self, source: IndexSource) -> Result<IndexResult, String>;

    /// 인덱싱 대상 소스 목록
    pub fn sources(&self) -> Vec<IndexSource>;
}

#[derive(Debug, Clone)]
pub enum IndexSource {
    Specs,
    Mappings,
    Muse,
    Sponte,
    Config,
    Docs,
    Data,
}
```

### 3. Spec 인덱서 (`indexers/spec_indexer.rs`)

**입력**: `.gido/specs/*/requirements.md`
**출력**: `CopulaNode` (type=Spec) per requirement ID

```rust
pub struct SpecIndexer;

impl SpecIndexer {
    /// requirements.md → Vec<CopulaNode>
    ///
    /// 파싱 규칙:
    /// - EARS 패턴 감지: "WHEN ... SHALL", "IF ... MUST"
    /// - ID 추출: G-SFR-*, G-PER-*, G-SER-* 등
    /// - Tier 추출: 🟢 MVP, 🔵 Core, 🟡 Product, 🔵 RFP
    /// - Confidence = EXTRACTED (스펙에 명시)
    pub async fn index(&self, base_dir: &Path) -> Result<Vec<CopulaNode>, String>;
}
```

**노드 생성 예시**:
```
.gido/specs/user-auth/requirements.md
  → "🟢 [G-SFR-AUTH-001] MVP\nWHEN 사용자가..."
    → CopulaNode {
        id: "gido://copula/spec/G-SFR-AUTH-001",
        label: "JWT 토큰 발급",
        node_type: Spec,
        confidence: Extracted,
        confidence_score: 1.0,
        source: ".gido/specs/user-auth/requirements.md",
        tier: Some("mvp"),
        summary: "WHEN 사용자가 유효한 자격증명을 제출하면 JWT 발급",
        ..
      }
```

**스펙 간 엣지**:
- 같은 파일 내 requirement 간: `depends_on` (INFERRED)
- 다른 스펙 참조 (`G-SFR-*` 언급): `depends_on` (EXTRACTED)

### 4. Mapping 인덱서 (`indexers/mapping_indexer.rs`)

**입력**: `.gido/mappings/requirements.toml`
**출력**: `CopulaEdge` (type=Implements)

```toml
# requirements.toml 예시
[G-SFR-AUTH-001]
files = [
  { path = "src/auth.rs::login", confidence = "EXTRACTED", score = 1.0 },
  { path = "src/token.rs::validate", confidence = "INFERRED", score = 0.7 },
]
```

→ 엣지: `gido://copula/code/src/auth.rs::login` --implements--> `gido://copula/spec/G-SFR-AUTH-001`

매핑이 없는 스펙은 `gaps` 목록에 추가 (S3에서 활용).

### 5. Muse 인덱서 (`indexers/muse_indexer.rs`)

**입력**: `knowledge.muse` (MuseStore) scopes: MUSE_PATTERN, MUSE_INSTINCT
**출력**: `CopulaNode` (type=Pattern)

```rust
impl MuseIndexer {
    /// MuseStore에서 pattern/instinct scope 읽기 → CopulaNode 변환
    pub async fn index(&self, store: &MuseStore) -> Result<Vec<CopulaNode>, String>;
}
```

### 6. Sponte 인덱서 (`indexers/sponte_indexer.rs`)

**입력**: `.gido/sponte/*/memory.md` + `experiments.jsonl`
**출력**: `CopulaNode` (type=Experiment) + `CopulaEdge` (validated_by/invalidated_by)

```
Sponte Keep  → experiment 노드 + validated_by 엣지 (EXTRACTED)
Sponte Discard → experiment 노드 + invalidated_by 엣지 (EXTRACTED)
Sponte Crash → experiment 노드 (AMBIGUOUS)
```

### 7. Config 인덱서 (`indexers/config_indexer.rs`)

**입력**: `.gido/config/constitution.toml`
**출력**: `CopulaNode` (type=Rule) per K-* rule

```
K-TDD-001 → CopulaNode { label: "프로덕션 코드 전 테스트 먼저 작성", ... }
```

### 8. Docs 인덱서 (`indexers/docs_indexer.rs`)

**입력**: `docs/plans/*.md`
**출력**: `CopulaNode` (type=Decision)

- 제목 → label
- 파일 경로 → source
- 첫 문단 → summary
- Confidence = INFERRED (문서에서 추론)

### 9. Data 인덱서 (`indexers/data_indexer.rs`)

**입력**: `.gido/data/trends/*.json`
**출력**: `CopulaNode` (type=Metric)

- TRUST 점수, 커버리지, 갭 매칭율 등

### 10. Fingerprint (`fingerprint.rs`)

KG 로드맵 S1에서 흡수:

```rust
pub struct Fingerprint {
    /// 파일 경로 → SHA256 해시
    cache: HashMap<String, String>,
}

impl Fingerprint {
    pub fn new() -> Self;

    /// 파일의 SHA256 계산
    pub fn hash_file(path: &Path) -> Result<String, String>;

    /// 변경된 파일 목록 반환
    pub fn detect_changes(&self, files: &[PathBuf]) -> Vec<PathBuf>;

    /// 캐시 업데이트
    pub fn update(&mut self, path: &Path, hash: &str);
}
```

### 11. Manifest (`manifest.rs`)

```json
{
  "version": "1.0.0",
  "last_full_index": "2026-04-11T14:30:00Z",
  "fingerprints": {
    ".gido/specs/user-auth/requirements.md": "sha256:abc123...",
    ".gido/config/constitution.toml": "sha256:def456..."
  },
  "stats": {
    "nodes": 42,
    "edges": 18,
    "sources_indexed": 6
  }
}
```

저장 위치: `.gido/copula/manifest.json` (경로는 `gido_paths` 해석 따름)

---

## CLI 명령어

```bash
# 전체 인덱싱
gido copula index

# 증분 업데이트
gido copula index --update

# 특정 소스만
gido copula index --source specs
gido copula index --source muse

# 전체 재인덱싱
gido copula index --full
```

CLI 구현 위치: `GIDO/src/commands/copula.rs`

---

## 의사결정 포인트: KgStore 흡수

S0에서 "S1에서 CopulaStore가 KgStore 기능을 흡수할지 결정"으로 연기된 사항.

**흡수 조건** (둘 다 충족 시 흡수):
1. `KgStore`의 기존 사용처(모니터링 대시보드, 그래프 시각화)가 `CopulaStore`로 마이그레이션 가능
2. `CopulaStore`가 `KgStore`의 쿼리 API(인접 노드 탐색, 경로 검색)를 모두 지원

**흡수 시 변경사항**:
- `muse/kg.rs` → `muse/copula/store.rs`로 병합
- `KgStore` 타입 → `CopulaStore`로 alias 후 deprecated
- 기존 `gido://kg/` scope 데이터 → `gido://copula/`로 마이그레이션

**흡수 보류 시**: `KgStore`와 `CopulaStore` 병행 유지, 중복 코드 최소화.

---

## 수용 기준

- [ ] `copula index` 실행 시 6개 소스에서 노드/엣지 생성
- [ ] 빈 프로젝트에서 실행 → 에러 없이 0 노드 반환
- [ ] 스펙 1개 있는 프로젝트 → spec 노드 + 스펙 내 엣지 생성
- [ ] 매핑 있는 프로젝트 → implements 엣지 (EXTRACTED)
- [ ] 매핑 없는 스펙 → gaps 목록에 포함
- [ ] `--update` 시 변경된 파일만 재인덱싱
- [ ] manifest.json 생성/업데이트
- [ ] 기존 노드 업데이트 시 tombstone + 재생성 (append-only)
- [ ] `cargo test` 전체 통과
- [ ] `cargo clippy -- -D warnings` 통과

---

## `.gido/copula/` 디렉토리 구조

```
.gido/copula/                # 경로는 gido_paths 해석 따름
├── manifest.json      # SHA256 캐시 + 인덱싱 통계
├── graph.json         # 전체 그래프 스냅샷 (export용)
└── snapshots/         # 시간별 스냅샷 (S4 diff용)
```

**주의**: 노드/엣지 데이터는 `.gido/copula/` 파일이 아니라
`knowledge.muse` (memvid)의 `gido://copula/` scope에 저장된다.
`.gido/copula/`는 manifest와 export 결과물만 보관.
