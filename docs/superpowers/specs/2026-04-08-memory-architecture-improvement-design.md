# GIDO 메모리 아키텍처 개선 설계

**작성일:** 2026-04-08
**상태:** Design
**우선순위:** P1~P4 (6 Sprint)
**기준선:** 1185 tests passing, 0 failed, 2 ignored

---

## 배경

`docs/plans/2026-04-08-memory-comparison-gido-mempalace-memvid.md`에서 도출한 개선점을 실행 계획으로 구체화.
저장 엔진은 memvid 유지, 그 위에 MemPalace식 계층화/KG + Hermes식 용량 관리 + 한국어 FTS 통합.

---

## Sprint 구조

```
S1: Corrections → memvid
S2: ContextStore → memvid (async 전환)
S3: Layered Recall + MemorySnapshot 하드캡
S4: 한국어 FTS (Tantivy 커스텀 토크나이저)
S5: Lightweight KG (인메모리 인덱스)
S6: URI Taxonomy 표준화 + 마이그레이션
```

의존:
```
S1 ─→ S2 ─→ S3 ─→ S4
                      │
         S5 ──────────┤  (S2 완료 후 착수 가능)
         S6 ──────────┘  (S2 완료 후 착수 가능)
```

---

## Sprint 1: Corrections → memvid 통합

### 목표
`corrections.jsonl` append-only → MuseStore `put_and_commit` 전환

### 현재 상태
- `CorrectionRecord::save()` → `corrections.jsonl`에 append (`feedback.rs:266`)
- 조회/검색 기능 없음 (raw JSONL만 존재)

### 변경

**CorrectionStore 신규 구조체:**
```rust
// src/muse/correction_store.rs (신규)
pub struct CorrectionStore {
    muse: Arc<MuseStore>,
}

impl CorrectionStore {
    pub fn new(muse: Arc<MuseStore>) -> Self { Self { muse } }

    pub async fn save(&self, record: &CorrectionRecord) -> Result<(), String> {
        let uri = format!("gido://muse/correction/{}", record.id);
        let payload = serde_json::to_vec(record).map_err(|e| e.to_string())?;
        let tags = vec![
            ("type", "correction"),
            ("rule_id", &record.rule_id),
            ("outcome", &format!("{:?}", record.outcome)),
        ];
        self.muse.put_and_commit(&uri, &record.id, &payload, tags).await
    }

    pub async fn load_all(&self) -> Result<Vec<CorrectionRecord>, String> {
        let values = self.muse.get_json_by_scope("gido://muse/correction/").await?;
        // deserialize...
    }

    pub async fn search(&self, query: &str, limit: usize) -> Result<Vec<CorrectionRecord>, String> {
        let entries = self.muse.search(query, limit, Some("gido://muse/correction/"), 200).await?;
        // deserialize from text...
    }
}
```

**MuseStore 주입 방식:** `CorrectionStore::new(Arc<MuseStore>)` 생성자 주입.
웹 서버(`mod.rs`)에서 이미 `Arc<MuseStore>`를 `Extension`으로 보유하므로, 핸들러에서 `CorrectionStore::new(store.clone())`로 생성.

**CorrectionRecord 수정:**
- `save()` standalone 메서드 → `CorrectionStore::save()`로 이관
- 기존 `save()`는 deprecated 처리 (JSONL fallback)

**마이그레이션:**
- `migrate.rs`에 `migrate_corrections_jsonl_to_memvid()` 추가
- `corrections.jsonl` → `MuseStore` scope `gido://muse/correction/` 일괄 적재

**웹 핸들러:** `get_corrections()` 신규 추가 (기존에 없음)

### Gate
- `cargo test` 통과 (1185+)
- `corrections.jsonl` 없이 CorrectionStore 동작 확인

---

## Sprint 2: ContextStore → memvid 통합

### 목표
`context.jsonl` → MuseStore 전환. tokio runtime 중첩 이슈 해결.

### 현재 상태
- `ContextStore` (`context/store.rs`): `Arc<RwLock<Vec<ContextItem>>>` + JSONL
- 동기 API (`new()`, `store()`, `search()`)
- 호출부: 웹 핸들러(async), observer(동기 트레이트)

### 해결책: async 전환 + trait 분리

**핵심 원칙:** 이미 tokio runtime 안에서는 `Runtime::new().block_on()`이 panic.
따라서 동기 트레이트 구현체와 async 컨텍스트를 분리.

```rust
// context/store.rs — async 전환
pub struct ContextStore {
    muse: Arc<MuseStore>,
}

impl ContextStore {
    pub async fn open(muse: Arc<MuseStore>) -> Self {
        Self { muse }
    }

    pub async fn store(&self, item: ContextItem) -> Result<(), String> {
        let uri = format!("gido://muse/context/{}", item.id);
        let payload = serde_json::to_vec(&item).map_err(|e| e.to_string())?;
        self.muse.put_and_commit(&uri, &item.id, &payload, vec![
            ("type", "context"),
            ("layer", &item.layer.to_string()),
        ]).await
    }

    pub async fn search(&self, query: &str, limit: usize) -> Result<Vec<ContextItem>, String> {
        let entries = self.muse.search(query, limit, Some("gido://muse/context/"), 200).await?;
        // ...
    }
}
```

**동기 트레이트(MemoryProvider) 호출부:**
- `MemoryProvider` 트레이트 구현체에서는 이미 `sync_bridge` 패턴 사용 중
- `Runtime::new().block_on()` → 이 동기 메서드는 tokio runtime **외부**에서만 호출됨 (CLI 컨텍스트)
- 웹 핸들러에서는 이미 async이므로 직접 `ContextStore` async 메서드 호출

**마이그레이션:** `migrate.rs`에 `migrate_context_jsonl_to_memvid()` 추가

### Gate
- `cargo test` 통과 (1185+)
- `context.jsonl` 없이 ContextStore 동작 확인
- 웹 핸들러 + CLI 양쪽에서 context 조회 가능

---

## Sprint 3: Layered Recall + MemorySnapshot 하드캡

### 목표
MUSE에 3계층 recall 도입 + Hermes식 용량 관리

### 계층 구조

| 계층 | 태그 | 내용 | 용도 |
|------|------|------|------|
| raw | `layer:raw` | 원문 전체 | 디버깅, 상세 조회 |
| distilled | `layer:distilled` | 핵심 요약 | 일반 검색, wake-up |
| policy | `layer:policy` | 규칙/선호 | 자동 적용 |

### 저장 방식 — 태그 기반 (URI 계층 아님)

memvid는 URI prefix로 scope 필터링하므로, URI에 계층을 넣으면 scope 조회가 깨짐.
대신 **태그**로 계층을 구분:

```
URI:   gido://muse/pattern/{id}     (동일)
Tag:   layer=raw                    (또는 distilled, policy)
```

조회 시:
```rust
// 전체 패턴 조회
store.get_json_by_scope("gido://muse/pattern/").await?

// 특정 계층만 — payload 필터링
entries.into_iter().filter(|e| e.tags.contains("layer:distilled"))
```

### MemorySnapshot 하드캡

```rust
pub struct MemorySnapshot {
    pub items: Vec<MemoryItem>,
}

impl MemorySnapshot {
    const MAX_CHARS: usize = 200_000;

    pub fn build(store: &MuseStore, context: &str) -> Result<Self, String> {
        // 1. context 관련 항목 우선 수집 (distilled 계층)
        // 2. char 수 카운트
        // 3. MAX_CHARS 초과 시 progressive disclosure:
        //    - policy만 먼저
        //    - distilled 추가
        //    - raw는 요청 시에만
        Ok(Self { items })
    }
}
```

### Gate
- `cargo test` 통과 (1185+)
- 계층별 조회 동작 확인
- MemorySnapshot 200k 초과 시 자동 압축 확인

---

## Sprint 4: 한국어 FTS — Tantivy 커스텀 토크나이저

### 목표
memvid Tantivy 인덱스에 한국어 형태소 분석기 통합

### 핵심: Tantivy tokenizer register 방식

이중 저장(DualPipeline)은 불필요. Tantivy는 커스텀 토크나이저를 인덱스에 등록하면
인덱싱 시 자동 토크나이즈, 검색 시에도 같은 토크나이저로 쿼리를 처리.

```rust
// memvid-core 수정 또는 GIDO 래퍼에서:

use tantivy::tokenizer::*;

/// 한국어 형태소 기반 Tantivy 토크나이저
pub struct KoreanTokenizer {
    kiwi: kiwi_rs::Kiwi,
}

impl Tokenizer for KoreanTokenizer {
    type TokenStream<'a> = KoreanTokenStream<'a>;

    fn token_stream<'a>(&'a mut self, text: &'a str) -> Self::TokenStream<'a> {
        let tokens = self.kiwi.tokenize(text)
            .unwrap_or_default()
            .into_iter()
            .filter(|t| {
                // 조사(J), 어미(E), 접미사(X) 제외
                !matches!(t.tag.as_str(), t if t.starts_with('J') || t.starts_with('E') || t.starts_with('X'))
            })
            .map(|t| t.form)
            .collect::<Vec<_>>();

        KoreanTokenStream { tokens, index: 0, text }
    }
}
```

**인덱스 등록:**
```rust
let korean_tokenizer = TextAnalyzer::builder(KoreanTokenizer { kiwi })
    .filter(LowerCaser)
    .build();
index.tokenizers().register("korean", korean_tokenizer);
```

**스키마 필드:**
```rust
let text_field_indexing = TextFieldIndexing::default()
    .set_tokenizer("korean")  // 한국어 토크나이저 사용
    .set_index_option(IndexRecordOption::WithFreqsAndPositions);
```

### 구현 위치

memvid-core는 외부 크레이트이므로 직접 수정이 어려울 수 있음. 두 가지 경로:

**경로 A (권장): memvid-core에 PR 또는 fork**
- `Memvid::create()` 시 토크나이저를 인자로 받도록 수정
- 또는 builder 패턴: `Memvid::builder().tokenizer("korean", korean).create()`

**경로 B: GIDO에서 post-process**
- `MuseStore::search()`에서 쿼리를 `kiwi.tokenize_for_fts()`로 전처리 후 Tantivy 검색
- 장점: memvid-core 수정 불필요
- 단점: Tantivy 인덱싱은 여전히 공백 분리 (recall 개선만, indexing은 동일)

**S4는 경로 B(쿼리 전처리)로 시작. recall 측정 후 20%+ 개선 시 경로 A(memvid-core fork)로 전환.**

### 초성 검색

초성 인덱스는 별도 field로 추가:
```rust
schema.add_text_field("chosung", TEXT); // 초성만 저장
// put 시: chosung = to_chosung(original_text)
// 검색 시: 초성 패턴 감지 → chosung field에서 검색
```

### Fallback
```rust
impl MuseStore {
    pub async fn search_korean_aware(&self, query: &str, limit: usize, scope: Option<&str>, max_chars: usize) -> Result<Vec<MemvidEntry>, String> {
        // 1. 한국어 감지
        let has_korean = query.chars().any(|c| ('가'..'힣').contains(&c));

        if has_korean {
            // 2. 형태소 전처리 (경로 B)
            let tokenized = KoreanTokenizer::tokenize_for_fts(query);
            match self.search(&tokenized, limit, scope, max_chars).await {
                Ok(results) if !results.is_empty() => return Ok(results),
                _ => {} // fallback
            }
        }

        // 3. 기본 검색 (fallback)
        self.search(query, limit, scope, max_chars).await
    }
}
```

### Gate
- `cargo test` 통과 (1185+)
- "서울에서 회의" / "서울로 회의" 동일 결과 반환 확인
- "ㄷㅇㅌ" → "대리점" 검색 동작 확인
- 영문 검색 회귀 없음

---

## Sprint 5: Lightweight KG

### 목표
spec↔code↔belief 간 관계형 연결

### 저장: memvid + 인메모리 인덱스

memvid에 triple을 저장하되, 순회 쿼리는 인메모리 인덱스로 처리:

```rust
pub struct KnowledgeGraph {
    triples: Vec<Triple>,                          // 전체 triple 캐시
    by_subject: HashMap<String, Vec<usize>>,       // subject → triple 인덱스
    by_object: HashMap<String, Vec<usize>>,        // object → triple 인덱스
    muse: Arc<MuseStore>,
}

pub struct Triple {
    pub subject: String,   // "gido://spec/user-auth"
    pub predicate: String, // "mapped_to"
    pub object: String,    // "gido://code/auth.rs"
}
```

### 로드/저장

```rust
impl KnowledgeGraph {
    /// 시작 시 memvid에서 전체 triple 로드 + 인메모리 인덱스 구축
    pub async fn load(muse: Arc<MuseStore>) -> Result<Self, String> {
        let triples: Vec<Triple> = muse.get_json_by_scope("gido://kg/")
            .await?
            .into_iter()
            .filter_map(|v| serde_json::from_value(v).ok())
            .collect();

        let mut by_subject = HashMap::new();
        let mut by_object = HashMap::new();
        for (i, t) in triples.iter().enumerate() {
            by_subject.entry(t.subject.clone()).or_insert_with(Vec::new).push(i);
            by_object.entry(t.object.clone()).or_insert_with(Vec::new).push(i);
        }

        Ok(Self { triples, by_subject, by_object, muse })
    }

    /// triple 추가 (memvid + 인메모리 동기화)
    pub async fn add(&mut self, triple: Triple) -> Result<(), String> {
        let uri = format!("gido://kg/{}-{}-{}", triple.subject, triple.predicate, triple.object);
        let payload = serde_json::to_vec(&triple).map_err(|e| e.to_string())?;
        self.muse.put_and_commit(&uri, &format!("{}:{}", triple.predicate, triple.subject), &payload, vec![
            ("type", "triple"),
            ("predicate", &triple.predicate),
        ]).await?;

        let idx = self.triples.len();
        self.by_subject.entry(triple.subject.clone()).or_default().push(idx);
        self.by_object.entry(triple.object.clone()).or_default().push(idx);
        self.triples.push(triple);
        Ok(())
    }

    /// "이 spec과 연결된 코드는?"
    pub fn query(&self, subject: &str, predicate: Option<&str>) -> Vec<&Triple> {
        self.by_subject.get(subject)
            .map(|indices| {
                indices.iter()
                    .filter_map(|&i| {
                        let t = &self.triples[i];
                        if predicate.map_or(true, |p| t.predicate == p) {
                            Some(t)
                        } else {
                            None
                        }
                    })
                    .collect()
            })
            .unwrap_or_default()
    }
}
```

### 쿼리 패턴

| 질문 | 메서드 | 예시 |
|------|--------|------|
| 이 spec과 연결된 코드 | `query("gido://spec/user-auth", Some("mapped_to"))` | → code 목록 |
| 이 코드를 구현한 spec | `query_by_object(...)` | → spec 목록 |
| 이 belief를 지지하는 패턴 | `query("gido://sponte/belief/42", Some("supported_by"))` | → 패턴 목록 |

### Gate
- `cargo test` 통과 (1185+)
- triple CRUD 동작
- 인메모리 인덱스 정합성 (load → add → query 일관성)

---

## Sprint 6: URI Taxonomy 표준화 + 마이그레이션

### 목표
URI 체계 정리로 검색/시각화/집계 일관성 확보

### URI 스키마

```
gido://{domain}/{type}/{id}
```

| 도메인 | type | 예시 |
|--------|------|------|
| muse | observation | `gido://muse/observation/{id}` |
| muse | pattern | `gido://muse/pattern/{id}` |
| muse | instinct | `gido://muse/instinct/{id}` |
| muse | suggestion | `gido://muse/suggestion/{id}` |
| muse | correction | `gido://muse/correction/{id}` |
| muse | context | `gido://muse/context/{id}` |
| muse | feedback | `gido://muse/feedback/{id}` |
| muse | error | `gido://muse/error/{id}` |
| sponte | belief | `gido://sponte/belief/{id}` |
| sponte | hypothesis | `gido://sponte/hypothesis/{id}` |
| kg | triple | `gido://kg/{subject}-{pred}-{obj}` |

### Scope Registry

```rust
// gido_paths.rs에 추가
pub struct ScopeRegistry;

impl ScopeRegistry {
    pub const MUSE_OBSERVATION: &str = "gido://muse/observation/";
    pub const MUSE_PATTERN: &str = "gido://muse/pattern/";
    pub const MUSE_INSTINCT: &str = "gido://muse/instinct/";
    pub const MUSE_SUGGESTION: &str = "gido://muse/suggestion/";
    pub const MUSE_CORRECTION: &str = "gido://muse/correction/";
    pub const MUSE_CONTEXT: &str = "gido://muse/context/";
    pub const MUSE_FEEDBACK: &str = "gido://muse/feedback/";
    pub const MUSE_ERROR: &str = "gido://muse/error/";
    pub const SPONTE_BELIEF: &str = "gido://sponte/belief/";
    pub const SPONTE_HYPOTHESIS: &str = "gido://sponte/hypothesis/";
    pub const KG: &str = "gido://kg/";

    /// 모든 MUSE scope 반환
    pub fn all_muse() -> Vec<&'static str> { ... }
    /// 모든 Sponte scope 반환
    pub fn all_sponte() -> Vec<&'static str> { ... }
}
```

### 마이그레이션

기존 URI가 이미 `gido://muse/{type}/` 형식이므로, **대부분 변경 불필요**.
변경이 필요한 경우:
- 누락된 scope (correction, error) → Sprint 1에서 이미 처리
- 비표준 URI → 마이그레이션 스크립트로 재매핑

```rust
// migrate.rs
pub fn migrate_uri_taxonomy(store: &MuseStore) -> Result<MigrationReport, String> {
    // 1. 전체 frame 스캔
    // 2. 비표준 URI 탐지
    // 3. 표준 URI로 재작성
    // 4. 결과 리포트
}
```

### Gate
- `cargo test` 통과 (1185+)
- ScopeRegistry 기반으로 모든 하드코딩 scope 문자열 대체
- 기존 데이터와 호환성 유지

---

## 위험 및 대응

| 위험 | 확률 | 대응 |
|------|------|------|
| memvid-core 수정 불가 (S4 경로 A) | 중간 | 경로 B(쿼리 전처리)로 시작, 효과 측정 후 PR |
| ContextStore async 전환 영향 범위 큼 | 중간 | sync_bridge fallback 유지, 점진적 전환 |
| KG 인메모리 로드 시간 (대량 triple) | 낮음 | lazy load + pagination |
| kiwi-rs 빌드 환경 (C++ 의존) | 낮음 | 이미 GIDO에 사용 중, kiwi_available 체크 |
| URI 재매핑 시 기존 데이터 손실 | 낮음 | 백업 후 마이그레이션, dry-run 모드 |

---

## 참고

### 근거 문서
- `docs/plans/2026-04-08-memory-comparison-gido-mempalace-memvid.md` — 비교 분석
- `docs/plans/2026-02-08-qmd-korean-search-improvement.md` — 한국어 검색 설계
- `docs/plans/2026-02-08-muse-phase7-qmd.md` — QMD Docker 통합

### 코드 근거
- `GIDO/src/muse/memvid_store.rs` — MuseStore
- `GIDO/src/muse/context/store.rs` — ContextStore (JSONL)
- `GIDO/src/muse/feedback.rs` — CorrectionRecord (JSONL)
- `GIDO/src/sponte/memvid_beliefs.rs` — SponteStore
- `GIDO/src/muse/search/korean_tokenizer.rs` — KoreanTokenizer
- `GIDO/src/muse/search/dual_pipeline.rs` — DualPipeline
