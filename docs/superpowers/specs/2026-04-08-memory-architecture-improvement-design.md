# GIDO 메모리 아키텍처 개선 설계

**작성일:** 2026-04-08
**상태:** Design (Round 10 — 10-pass 병렬 논리 검토 + Context7 정합성 반영)
**기준선:** 1185 tests passing, 0 failed, 2 ignored

---

## 배경

`docs/plans/2026-04-08-memory-comparison-gido-mempalace-memvid.md`에서 도출한 개선점을 실행 계획으로 구체화.
Round 1에서 Ratio/Contra/Radix/Summa 4에이전트 검토로 3 CRITICAL, 4 HIGH 발견 → 구조 재설계.

### Round 1 검토에서 밝혀진 핵심 문제

| 문제 | 발견자 | 영향 |
|------|--------|------|
| `MemvidEntry`에 `tags` 필드 없음 → 레이어 필터링 불가 | Ratio C1 | Layered Recall 불가 |
| `get_by_scope()`가 O(n) 풀스캔 → 20개 Store 인스턴스(MuseStore 13 + SponteStore 7)가 동일 파일 오픈 | Radix + Contra AP10/AP12 | 성능 병목 (※ 실제 코드는 이미 ScopeIndex로 O(k) 해결, S0 범위 축소) |
| `KoreanTokenizer`가 stub (`kiwi_available = false`) | Ratio M2 + Contra AP3 | 한국어 FTS gate 불가 |
| `search()`가 snippet 반환 → JSON deserialize 불가 | Ratio H3 | 모든 검색-후-역직렬화 패턴 파괴 |
| `sync_bridge`가 `Runtime::new()` 매 호출 | Ratio C3 + Contra AP4 | tokio context 내 panic |
| KG URI에 `://` 포함 → memvid URI 파싱 파괴 | Ratio H4 + Contra AP6 | S5 실행 불가 |
| SponteStore URI가 `gido://sponte/`인데 설계는 `gido://sponte/belief/` 가정 | Ratio C2 + Contra AP5 | 조용한 데이터 마이그레이션 위험 |
| `CorrectionRecord::save()`에 실제 호출자 없음 | Contra AP7 | S1이 불필요한 작업 |

---

## Sprint 구조 (Round 2 개정)

```
S0: Shared MuseStore + ScopeIndex + ScopeRegistry  (NEW — 선행 조건)
S1: ContextStore + Corrections → memvid            (S1+S2 통합)
S2: Lightweight KG                                 (구 S5, 승격)
S3: URI Taxonomy + Sponte 정합성                   (구 S6 축소)

연기됨:
  Layered Recall  — MemvidEntry tags 필드 필요 (memvid-core 변경 선행)
  한국어 FTS      — kiwi-rs 실제 통합 필요 (stub 상태로는 gate 불가)
```

의존:
```
S0 ─→ S1 ─→ S2  (S2는 S0 완료 후 S1과 병렬 가능 — Round 5 검증)
  ├──→ S2        (S2는 MuseStore + ScopeRegistry만 사용, ContextStore 불필요)
  └────→ S3      (S3는 최종 consistency sweep이므로 S1/S2 touched file 범위가 확정된 뒤 착수)
```

---

## Sprint 0: Shared MuseStore + ScopeIndex + ScopeRegistry

### 목표
모든 후속 Sprint의 선행 조건. 현재 20개 `open_or_create()` 호출 지점 중
`knowledge.muse`를 여는 **MuseStore 13개 경로만** 하나의 싱글톤으로 통합한다.
(`SponteStore` 7개는 트랙별 별도 파일이므로 대상 제외)

### 현재 상태 (Round 5 검증 기반)

> **중요**: Round 5 병렬 코드 검증 결과, S0의 일부 문제가 이미 해결되어 있음.
> 아래는 실제 코드 기반으로 보정된 범위.

**20개 독립 Store 인스턴스 (검증 완료):**
동일 `knowledge.muse` 파일을 MuseStore 13곳 + SponteStore 7곳에서 각각 `open_or_create()`.
파일 잠금 경합, 메모리 낭비, 일관성 위험.
※ 설계 문서 초안의 "14개"는 과소평가 — 실제 20개.

**get_by_scope() — 이미 O(k)로 해결됨 (검증 완료):**
`memvid_store.rs:178` — 실제 코드는 이미 ScopeIndex로 O(k) 조회를 구현.
초안의 "122-149줄 O(n)"은 `put_and_commit()`의 줄번호로 잘못 기재.
→ **S0에서 get_by_scope 재구현은 불필요. ScopeIndex 구축/유지보수만 담당.**

**sync_bridge Runtime::new() (검증 완료):**
`memory_provider.rs:92-98` — 매 호출마다 새 tokio Runtime 생성.
이미 tokio context 내에서 호출 시 panic. (현행은 관례에 의존하여 sync context에서만 호출)

### 변경

**1. MuseStore 싱글톤 (knowledge.muse 전용):**

> **중요:** 이 싱글톤은 `knowledge.muse` (MUSE 도메인)에만 해당.
> `SponteStore`는 트랙별 별도 파일(`.gido/sponte/{track}/beliefs.sponte`)을 사용하므로
> **이 싱글톤에 포함되지 않음**. SponteStore는 기존 방식 유지.

> **Round 5 수정:** 실제 코드는 `std::sync::Mutex<Option>`이 아닌
> `tokio::sync::OnceCell`을 사용 (shared_store.rs:17). `OnceCell::get_or_try_init`은
> 실패 시 재시도 가능하며 부분 상태 위험이 없음. 아래는 실제 구현 기반.

```rust
// muse/shared_store.rs (수정 필요 포인트 반영)
use tokio::sync::OnceCell;

/// knowledge.muse 전용 싱글톤. SponteStore는 별도 파일 사용.
/// OnceCell 사용 — 초기화 실패 시 get_or_try_init 재시도 가능 (Contra R2-2 반영)
static SHARED_MUSE: OnceCell<Arc<MuseStore>> = OnceCell::new();

/// 중요: tokio::sync::OnceCell::get_or_try_init 는 async API다.
/// 따라서 최종 API는 아래 둘 중 하나로 정해야 한다.
/// 1) async fn shared_muse_store() -> Result<Arc<MuseStore>, String>
/// 2) std::sync::OnceLock + 명시적 sync 초기화 경로
///
/// Round 10 결정: S0 문서의 책임은 "OnceCell 재시도 가능성"까지다.
/// 구체 API shape(async vs sync)는 구현 단계에서 확정하되,
/// sync 함수처럼 get_or_try_init 를 직접 호출하는 예시는 금지한다.
```

**테스트 격리:** `MuseStore::create(temp_path)`는 테스트에서 그대로 사용.
프로덕션 경로(MuseStore 13개 + SponteStore 7개 `open_or_create`) 중
MuseStore 13개만 `shared_muse_store()`로 교체.

**2. ScopeIndex (인메모리) — 이미 구현됨 (검증 완료):**

> **Round 5 수정:** 실제 코드(`scope_index.rs`)에 이미 ScopeIndex가 구현되어 있음.
> `get_by_scope()`는 O(k)로 동작 (memvid_store.rs:178).
> S0에서는 기존 구현 유지보수 + `shared_muse_store()` 싱글톤 전환만 담당.

```rust
// scope_index.rs (기존 구현, 변경 없음)
pub struct ScopeIndex {
    by_scope: HashMap<String, Vec<u64>>,
}
// build_from_memvid, add_frame, frame_ids_for_scope 모두 구현 완료
```

```rust
// memvid_store.rs (기존 구현, 변경 없음)
pub struct MuseStore {
    inner: tokio::sync::Mutex<Memvid>,
    path: PathBuf,
    scope_index: tokio::sync::RwLock<ScopeIndex>,
}
```

> **잠금 순서 주의 (Round 5 검증):** 실제 `get_by_scope()`는 scope_index.read() 먼저 →
> drop → inner.lock() 순서 (동시 홀드 없음). `put_and_commit`은 inner 먼저 → drop →
> scope_index.write() 나중. 두 메서드 모두 두 lock을 동시에 홀드하지 않으므로
> 데드락 위험 없음.

**3. sync_bridge 수정:**

> **Round 10 수정:** 기존 코드의 "프로덕션에서는 tokio runtime이 있으므로 block_on이 정상 동작"이라는
> 설명은 과장이다. nested `Runtime::new().block_on(...)`는 entered runtime context에서 안전하다고
> 볼 수 없다. Context7 기준으로 `Handle::try_current()`는 현재 runtime 진입 여부 확인에 적합하며,
> `get_or_try_init`처럼 async API를 sync로 가장하는 방식은 피해야 한다.

```rust
// memory_provider.rs — 수정 방향 (안전성 강화)
fn sync_bridge<F, T>(future: F) -> T
where
    F: std::future::Future<Output = T>,
{
    // entered runtime context 방어
    assert!(
        tokio::runtime::Handle::try_current().is_err(),
        "sync_bridge must not be called from within an entered tokio runtime context. \
         Call the async path directly instead."
    );
    let rt = tokio::runtime::Runtime::new().expect("Failed to create runtime");
    rt.block_on(future)
}
```

**문서 규칙:** 이 assert는 "bridge가 일반적으로 안전함"을 증명하지 않는다.
단지 잘못된 호출 지점을 조기에 실패시키는 fail-fast guard다.

**4. put_and_commit ScopeIndex 갱신 — 기존 구현 유지:**

> **Round 5 수정:** 실제 코드(memvid_store.rs:132-149)에 이미 구현됨.
> inner → drop → scope_index.write() 순서로 동시 홀드 없이 동작.

```rust
// memvid_store.rs (기존 구현, 변경 없음)
pub async fn put_and_commit(&self, uri: &str, title: &str, data: &[u8], tags: Vec<(&str, &str)>) -> Result<u64, String> {
    let mut mem = self.inner.lock().await;
    let frame_id = mem.put(uri, title, data, tags).map_err(|e| e.to_string())?;
    mem.commit().map_err(|e| e.to_string())?;
    drop(mem);  // inner 해제 후 scope_index 갱신

    let mut index = self.scope_index.write().await;
    index.add_frame(uri, frame_id);
    Ok(frame_id)
}
```

**4. ScopeRegistry (URI 상수):**
```rust
// muse/scopes.rs (신규 — gido_paths.rs가 아님)
pub struct ScopeRegistry;

impl ScopeRegistry {
    // get_by_scope용 (trailing slash 포함)
    pub const MUSE_OBSERVATION: &str = "gido://muse/observation/";
    pub const MUSE_PATTERN: &str = "gido://muse/pattern/";
    pub const MUSE_INSTINCT: &str = "gido://muse/instinct/";
    pub const MUSE_SUGGESTION: &str = "gido://muse/suggestion/";
    pub const MUSE_CORRECTION: &str = "gido://muse/correction/";
    pub const MUSE_CONTEXT: &str = "gido://muse/context/";
    pub const MUSE_FEEDBACK: &str = "gido://muse/feedback/";
    pub const MUSE_ERROR: &str = "gido://muse/error/";
    pub const MUSE_PROPOSAL: &str = "gido://muse/proposal/";
    pub const MUSE_SESSION: &str = "gido://muse/session/";
    pub const SPONTE_SCOPE: &str = "gido://sponte/";
    pub const KG: &str = "gido://kg/";

    /// import_jsonl용 (trailing slash 없음) — 이중 슬래시 방지 (Ratio R3-H1)
    pub fn base(scope: &str) -> &str {
        scope.trim_end_matches('/')
    }

    /// MUSE 도메인 전체 scope 목록 (trailing slash)
    pub fn all_muse() -> Vec<&'static str> { /* ... */ }
    /// 전체 scope 목록 (MUSE + Sponte + KG)
    pub fn all_scopes() -> Vec<&'static str> { /* ... */ }
}
```

**주의:** SponteStore URI는 `gido://sponte/`를 canonical namespace로 사용한다.
이번 결정에서는 기존 persisted data 호환을 요구하지 않으므로 legacy alias는 유지하지 않는다.

**5. search → get_frame 패턴 문서화:**

> **Round 5 수정:** 실제 코드는 `search_full`을 구현하지 않음.
> 기존 `search()`가 `inner.lock()`을 단일 홀드로 전체 검색 수행.
> `search_full`이 필요한 경우(S1 ContextStore) 아래 패턴으로 신규 구현.

```rust
/// 검색 후 전체 payload 반환 (S1 ContextStore에서 필요)
/// 기존 search()는 snippet만 반환 → 전체 JSON이 필요한 경우 사용
pub async fn search_full(&self, query: &str, limit: usize, scope: Option<&str>) -> Result<Vec<serde_json::Value>, String> {
    let entries = self.search(query, limit, scope, 200).await?;
    let frame_ids: Vec<u64> = entries.iter().map(|e| e.frame_id).collect();

    // 단일 lock으로 모든 frame 읽기 (검색 결과는 보통 <50개)
    let mem = self.inner.lock().await;
    let mut results = Vec::new();
    for fid in frame_ids {
        if let Ok(payload) = mem.frame_canonical_payload(fid) {
            if let Ok(val) = serde_json::from_slice(&payload) {
                results.push(val);
            }
        }
    }
    Ok(results)
}
```

### Gate
- `cargo test` 통과 (1185+)
- MuseStore 13개 `open_or_create()` → 1개 shared acquisition path 전환 완료 (SponteStore 7개는 제외)
- `get_by_scope()` 기존 O(k) 동작 유지 (이미 ScopeIndex 구현됨)
- `sync_bridge`가 tokio context 내 호출 시 assert로 명확한 에러 메시지
- **S0가 직접 수정한 파일 기준** 하드코딩 scope 문자열 0개
- ScopeIndex frame_ids_for_scope가 수동 timeline 스캔과 일치 (정합성 검증)
- **롤백 절차 테스트**: shared acquisition 초기화 실패 시 기존 open_or_create 경로로 복구 가능

---

## Sprint 1: ContextStore + Corrections → memvid

### 목표
`context.jsonl` + `corrections.jsonl` → MuseStore 통합.
ContextStore async 전환 + CorrectionStore 신규 생성.

### ContextStore 변경

**문제 1:** `ContextSearch` trait이 sync. trait 구현체가 1개뿐이므로 제거 후 직접 메서드로 대체.

**문제 2:** `ContextCollectorService`(`context/service.rs`)가 ContextStore의 주요 소비자.
7개 sync 메서드 호출: `get_by_layer()`, `get()`, `add()`, `count()`, `storage_path()`, `clear()`, `search_context()`.
S1에서 이 서비스의 async 전환도 포함해야 함.

**문제 3:** 기존 `ContextStore::search()`(`store.rs:197-268`)는 70줄의 커스텀 스코어링
(layer weight, confidence filter, relevance score, token budgeting)을 구현.
memvid FTS로 전환 시 이 로직이 손실됨.

**해결:** 2단계 접근.
- `store()`/`add()`/`get()`/`count()`: memvid 직접 사용 (단순 교체)
- `search()`: memvid FTS 결과를 가져온 후 Rust에서 후처리 스코어링 적용

```rust
// context/store.rs — 재설계
pub struct ContextStore {
    muse: Arc<MuseStore>,  // shared singleton 사용
}

impl ContextStore {
    pub async fn open() -> Result<Self, String> {
        // 주의: S0에서 shared_muse_store 의 최종 shape는 아직 미정이다.
        // 여기서는 "공유 MuseStore를 비동기적으로 획득한다"는 의도만 표현한다.
        let muse = acquire_shared_muse_store().await?;
        Self::migrate_legacy(&muse).await?;
        Ok(Self { muse })
    }

    pub async fn store(&self, item: &ContextItem) -> Result<(), String> {
        let uri = format!("gido://muse/context/{}", item.id);
        let payload = serde_json::to_vec(item).map_err(|e| e.to_string())?;
        self.muse.put_and_commit(&uri, &item.id, &payload, vec![
            ("type", "context"),
            ("layer", &item.layer.to_string()),
        ]).await
    }

    /// 검색 — memvid FTS + Rust 후처리 스코어링
    pub async fn search(&self, query: &ContextQuery) -> Result<ContextResult, String> {
        // 1. memvid FTS로 후보 검색
        let candidates = self.muse.search_full(
            &query.text, query.limit, Some(ScopeRegistry::MUSE_CONTEXT)
        ).await?;

        // 2. Rust에서 기존 스코어링 로직 적용
        let items: Vec<ContextItem> = candidates.into_iter()
            .filter_map(|v| serde_json::from_value(v).ok())
            .collect();

        // layer weight, confidence filter, relevance scoring 적용
        let scored = self.apply_scoring(items, query);
        Ok(scored)
    }

    /// 기존 store.rs:197-268의 스코어링 로직 이관
    /// 4단계: layer weight → confidence filter → relevance score → token budgeting
    fn apply_scoring(&self, items: Vec<ContextItem>, query: &ContextQuery) -> ContextResult {
        let mut scored: Vec<(ContextItem, f64)> = items.into_iter().map(|item| {
            // 1. layer weight: 1.0 + (6.0 - item.layer.priority()) * 0.1
            let layer_weight = 1.0 + (6.0 - item.layer.priority() as f64) * 0.1;
            // 2. confidence filter: min_confidence 이하 제외
            let confidence = item.confidence;
            // 3. relevance: 텍스트 매칭 점수
            let relevance = item.relevance_score(&query.text);
            let total = layer_weight * confidence * relevance;
            (item, total)
        }).filter(|(_, score)| *score >= query.min_confidence)
        .collect();

        scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

        // 4. token budgeting: max_tokens 초과 시 잘라냄
        let mut total_tokens = 0usize;
        let results: Vec<ContextItem> = scored.into_iter()
            .take_while(|(item, _)| {
                let tokens = item.content.len() / 4; // 대략적 토큰 추정
                total_tokens += tokens;
                total_tokens <= query.max_tokens
            })
            .map(|(item, _)| item)
            .collect();

        ContextResult { items: results, total_found: results.len() }
    }

    async fn migrate_legacy(muse: &MuseStore) -> Result<(), String> {
        let jsonl_path = crate::gido_paths::muse_dir().join("context.jsonl");
        if !jsonl_path.exists() { return Ok(()); }
        // JSONL → memvid 일괄 적재, 완료 후 .jsonl.bak rename
        Ok(())
    }
}
```

**ContextCollectorService 전환:**
```rust
// context/service.rs — async 전환
pub struct ContextCollectorService {
    store: Arc<ContextStore>,  // 기존과 동일
}

// 7개 메서드 모두 async로 전환:
// get_by_layer() → async fn get_by_layer()
// get() → async fn get()
// add() → async fn add()
// count() → async fn count()
// storage_path() → 그대로 sync (PathBuf만 반환)
// clear() → async fn clear()
// search_context() → async fn search_context()
```

**하위 소비자 범위 (Round 10 보강):**
S1은 `ContextCollectorService` 내부 전환만으로 끝나지 않는다.
다음 소비자도 함께 점검해야 한다.
- `commands/muse/status.rs` — 현재 `context.jsonl` 존재 여부를 직접 확인
- `commands/muse/suggest.rs` — ContextCollectorService sync 호출 경로 보유
- `commands/web/handlers/muse.rs` — context scope 집계/검색 API (`get_memory_summary`, `search_memory`, `search_context`) 보유
- 기타 `context.jsonl` 파일 존재를 UX 상태 판별에 쓰는 CLI 경로

즉 S1 완료 기준은 "서비스 async 전환"이 아니라
**"ContextStore/CollectorService/CLI/Web consumer까지 memvid 기준으로 일관 전환"** 이다.

**프론트엔드 영향 범위:** `GIDO/web/src/api/muse.ts` 및 관련 페이지는 직접 마이그레이션 대상은 아니지만,
백엔드 응답 shape/의미가 유지되는지 회귀 검증 대상에 포함한다.

### CorrectionStore 변경

`CorrectionRecord::save()`에 실제 호출자는 없으나 (Contra AP7), 
correction 데이터 모델은 테스트되어 있고 향후 웹 핸들러에서 필요하므로 **함께 구현**:

```rust
// muse/correction_store.rs (신규)
pub struct CorrectionStore {
    muse: Arc<MuseStore>,
}

impl CorrectionStore {
    pub fn new(muse: Arc<MuseStore>) -> Self { Self { muse } }

    pub async fn save(&self, record: &CorrectionRecord) -> Result<(), String> {
        let uri = format!("gido://muse/correction/{}", record.id);
        let payload = serde_json::to_vec(record).map_err(|e| e.to_string())?;
        self.muse.put_and_commit(&uri, &record.id, &payload, vec![
            ("type", "correction"),
            ("outcome", &format!("{:?}", record.outcome)),
        ]).await
    }

    pub async fn load_all(&self) -> Result<Vec<CorrectionRecord>, String> {
        let values = self.muse.get_json_by_scope(ScopeRegistry::MUSE_CORRECTION).await?;
        Ok(values.into_iter()
            .filter_map(|v| serde_json::from_value(v).ok())
            .collect())
    }
}
```

**기존 `CorrectionRecord::save()` standalone 메서드:**
- `#[deprecated]` annotation 추가
- 호출자가 0개이므로 영향 없음

### 마이그레이션
- `migrate.rs`에 `migrate_context_jsonl()` 추가
- `migrate.rs`에 `migrate_corrections_jsonl()` 추가

### Gate
- `cargo test` 통과 (1185+)
- `context.jsonl` / `corrections.jsonl` 없이 ContextStore/CorrectionStore 동작
- 웹 핸들러에서 context 검색 결과 정상 반환
- 기존 JSONL → memvid 마이그레이션 정상 동작
- ContextCollectorService 호출자 7개 전부 async 전환 완료 (Contra R4-M2)
- `feedback.rs` CorrectionStore 경로도 memvid 사용 (ContextCollectorService 외 별도 소비자)
- `commands/muse/status.rs` 가 더 이상 `context.jsonl` 파일 존재를 완료 기준으로 사용하지 않음
- `commands/muse/suggest.rs` 포함 주요 CLI 소비자가 async/memvid 경로로 정렬됨
- `commands/web/handlers/muse.rs` 의 `get_memory_summary` / `search_memory` / `search_context` 가 S1 이후에도 일관된 결과를 반환함
- `GIDO/web/src/api/muse.ts` 및 관련 화면이 API 의미 변화 없이 동작함
- **롤백 절차 테스트**: 마이그레이션 실패 시 .jsonl.bak에서 복원 후 동일 결과

---

## Sprint 2: Lightweight KG

### 목표
spec↔code↔belief 간 관계형 연결

### 저장: memvid + 인메모리 인덱스

**URI: UUID 기반 (임베디드 scheme 금지):**
```rust
pub struct Triple {
    pub id: String,         // UUID
    pub subject: String,    // "gido://spec/user-auth"
    pub predicate: String,  // "mapped_to"
    pub object: String,     // "gido://code/auth.rs"
}

impl Triple {
    pub fn new(subject: impl Into<String>, predicate: impl Into<String>, object: impl Into<String>) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            subject: subject.into(),
            predicate: predicate.into(),
            object: object.into(),
        }
    }
}
```

**저장:** URI는 `gido://kg/{uuid}` 형식. subject/predicate/object는 payload에만 저장.
```rust
// gido://kg/550e8400-e29b-41d4-a716-446655440000
// payload: { "id": "...", "subject": "gido://spec/user-auth", "predicate": "mapped_to", "object": "gido://code/auth.rs" }
```

**Round 10 보강 — KG payload URI taxonomy:**
S2는 저장 scope(`gido://kg/`)와 별도로 payload node URI vocabulary도 명시해야 한다.
최소 집합:
- `gido://spec/{spec_id}`
- `gido://code/{path}`
- `gido://sponte/{section}/{key}` (canonical Sponte namespace)

**canonicalization 규칙:**
- `spec_id`는 기존 스펙 식별자 그대로 사용 (kebab-case 가정)
- `code/{path}`의 `{path}`는 **repo-relative path**만 허용
- path separator는 항상 `/` 사용
- 선행 `/` 금지, absolute path 금지
- `.` / `..` 정규화 후 저장
- 대소문자는 실제 저장소 경로 기준으로 유지 (임의 lower-case 금지)

이 vocabulary는 현재 `ScopeRegistry` 범위 밖이므로,
S3에서 **storage scope 상수**와 **KG payload node URI 상수/builder**를 분리해 다룬다.
즉 `ScopeRegistry`는 storage-scope 전용이고, KG entity URI는 별도 builder 책임이다.

**KnowledgeGraph:**
```rust
pub struct KnowledgeGraph {
    triples: Vec<Triple>,
    by_subject: HashMap<String, Vec<usize>>,
    by_object: HashMap<String, Vec<usize>>,
    by_predicate: HashMap<String, Vec<usize>>,
    muse: Arc<MuseStore>,
}

impl KnowledgeGraph {
    /// 시작 시 memvid에서 전체 triple 로드 + 인메모리 인덱스 구축
    pub async fn load(muse: Arc<MuseStore>) -> Result<Self, String> {
        let values = muse.get_json_by_scope(ScopeRegistry::KG).await?;
        let triples: Vec<Triple> = values.into_iter()
            .filter_map(|v| serde_json::from_value(v).ok())
            .collect();

        let mut kg = Self {
            triples,
            by_subject: HashMap::new(),
            by_object: HashMap::new(),
            by_predicate: HashMap::new(),
            muse,
        };
        kg.rebuild_index();
        Ok(kg)
    }

    fn rebuild_index(&mut self) {
        self.by_subject.clear();
        self.by_object.clear();
        self.by_predicate.clear();
        for (i, t) in self.triples.iter().enumerate() {
            self.by_subject.entry(t.subject.clone()).or_default().push(i);
            self.by_object.entry(t.object.clone()).or_default().push(i);
            self.by_predicate.entry(t.predicate.clone()).or_default().push(i);
        }
    }

    /// triple 추가 (중복 체크 포함)
    pub async fn add(&mut self, triple: Triple) -> Result<(), String> {
        // 중복 체크
        let is_dup = self.triples.iter().any(|t|
            t.subject == triple.subject && t.predicate == triple.predicate && t.object == triple.object
        );
        if is_dup { return Ok(()); }

        let uri = format!("gido://kg/{}", triple.id);
        let payload = serde_json::to_vec(&triple).map_err(|e| e.to_string())?;
        self.muse.put_and_commit(&uri, &format!("{}:{}", triple.predicate, triple.subject), &payload, vec![
            ("type", "triple"),
            ("predicate", &triple.predicate),
        ]).await?;

        let idx = self.triples.len();
        self.by_subject.entry(triple.subject.clone()).or_default().push(idx);
        self.by_object.entry(triple.object.clone()).or_default().push(idx);
        self.by_predicate.entry(triple.predicate.clone()).or_default().push(idx);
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
                        if predicate.map_or(true, |p| t.predicate == p) { Some(t) } else { None }
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    /// "이 코드를 구현한 spec은?"
    pub fn query_by_object(&self, object: &str, predicate: Option<&str>) -> Vec<&Triple> {
        self.by_object.get(object)
            .map(|indices| { /* 동일 로직 */ })
            .unwrap_or_default()
    }
}
```

### Gate
- `cargo test` 통과 (1185+)
- triple Create/Read 동작 (add, query, query_by_object)
- 중복 add 시 무시 (에러 아님)
- load → add → query 정합성
- 인메모리 인덱스가 memvid 데이터와 일치
- 마이그레이션 게이트: N/A (기존 KG 데이터 없음)
- **의존성**: S0 완료 후 S1과 병렬 착수 가능 (S1 ContextStore 불필요)

**Round 10 보정:**
현재 문서 단계에서 S2의 기본 보장은 `Create + Read` 까지다.
`delete` 는 다음 중 하나가 명시될 때만 같은 Sprint에 포함한다.
1. `MuseStore` 레벨 delete-by-uri/delete-by-frame 지원,
2. `ScopeIndex` remove/rebuild 전략,
3. tombstone 정책과 query 일관성 규칙.

즉 **"triple CRUD"를 S2의 기본 전제로 두지 않는다.**

---

## Sprint 3: URI Taxonomy + Sponte 정합성

### 목표
모든 새 코드가 ScopeRegistry 상수를 사용하도록 정리.

### SponteStore URI 정책

**결정: `gido://sponte/`를 canonical namespace로 사용.**
이유: 기존 persisted data 호환을 더 이상 요구하지 않으며, `muse`/`sponte`/`kg` 축이 사람에게 더 읽기 쉽다.

ScopeRegistry:
```rust
pub const SPONTE_SCOPE: &str = "gido://sponte/";
```

### 하드코딩 scope 문자열 정리

S0에서 ScopeRegistry를 생성했으므로, S3에서는 기존 코드의 하드코딩 문자열을 상수로 교체:

```rust
// Before
store.get_json_by_scope("gido://muse/observation/").await?

// After
store.get_json_by_scope(ScopeRegistry::MUSE_OBSERVATION).await?
```

### Gate
- `cargo test` 통과 (1185+)
- **신규/수정 코드 기준** 하드코딩 scope 문자열 0개
- 기존 파일은 명시 예외 또는 중앙 builder 전환 계획을 동반
- SponteStore URI는 `gido://sponte/` canonical namespace 사용

**Round 10 보정:**
저장소 전체 기준 "하드코딩 0개"는 현재 코드 현실과 맞지 않는다.
특히 `sponte/memvid_beliefs.rs` 는 section URI 문자열을 보유하므로,
S3 gate는 **전체 저장소 정화**가 아니라 **이번 Sprint에서 touched file/new code 기준 정화**로 정의한다.

---

## 연기된 Sprint

### Layered Recall (구 S3)

**차단 원인:**
1. `MemvidEntry`에 `tags` 필드가 없어 태그 기반 필터링 불가
2. memvid-core에서 tag 데이터를 frame metadata에 저장하지만, 읽기 API가 없음
3. raw→distilled→policy 승격 메커니즘이 설계에 없음

**선행 조건:**
- memvid-core에 tag 읽기 API 추가 또는 ScopeIndex에 tag 지원 추가
- 승격 메커니즘 설계 (언제 raw를 distilled로 만드는가?)

### 한국어 FTS (구 S4)

**차단 원인:**
1. `KoreanTokenizer`가 stub — `kiwi_available`이 항상 `false`
2. `tokenize_for_fts()`가 공백 분리 fallback만 수행
3. 경로 B(쿼리 전처리)만으로는 의미 있는 개선 불가 — 인덱싱도 형태소 기반이어야 함

**선행 조건:**
- kiwi-rs를 Cargo.toml에 추가하고 실제 통합
- 또는 Tantivy 커스텀 토크나이저를 memvid-core에 등록 (경로 A)
- DualPipeline(dual_pipeline.rs)의 운명 결정: 통합 또는 deprecated

---

## 위험 및 대응

| 위험 | 확률 | 대응 |
|------|------|------|
| ScopeIndex 구축 비용 (시작 시) | 낮음 | 이미 구현된 인메모리 인덱스를 유지. 필요 시 재구축 전략 추가 |
| MuseStore 싱글톤 락 경합 | 중간 | OnceCell/OnceLock 초기화 후 Arc clone 중심 |
| ContextSearch trait 제거 영향 | 낮음 | trait 구현체 1개 (검증 완료) → 직접 메서드로 |
| ContextStore 마이그레이션 중 데이터 손실 | 낮음 | .jsonl.bak 보관. dry-run은 구현 시 별도 명세 필요 |
| KG 인메모리 로드 시간 (대량 triple) | 낮음 | 초기 버전은 eager load 허용, 규모 증가 시 lazy load/pagination 재평가 |
| SponteStore URI 변경 시 기존 데이터 손실 | 낮음 | 기존 persisted data 호환을 요구하지 않음. 새 canonical namespace 사용 |
| sync_bridge tokio context 내 호출 | 중간 | assert로 명확한 에러 메시지 |
| put_and_commit 중 scope_index 갱신 전 동시성 윈도우 | 낮음 | in-flight concurrent reader가 최신 frame을 잠시 놓칠 수 있음. post-await read-your-write 문제로 해석하지 않음 |

---

## 검토 이력

### Round 1 (2026-04-08)
- **Ratio**: 11개 발견 (C1~C3, H1~H4, M1~M4)
- **Contra**: 13개 공격 포인트 (AP1~AP13)
- **Radix**: 4개 구조적 문제 + 재설계 제안 (S0 추가, S2 분할, S3/S4 연기)
- **Summa**: 응답 없음

### Round 2 (2026-04-08)
- **Ratio**: 3 CRITICAL 해결 확인 + 6개 신규 발견 (H1~H4-NEW, M1~M2-NEW)
- **Radix**: ACCEPT (8/8 제안 반영 확인) + 3개 잔여 이슈
- **Contra**: Round 1 분석 지연 전달 (Round 2 응답 대기)
- **Summa**: 3회 연속 응답 없음

### Round 2 반영 사항
1. **ContextCollectorService 마이그레이션** — S1 범위에 7개 async 전환 추가 (Ratio H1-NEW)
2. **sync_bridge runtime flavor 분기** — multi_thread vs current_thread 처리 (Ratio H2-NEW)
3. **CorrectionStore dead code 제거** — `.pipe(Ok)` → 표준 Rust (Ratio H3-NEW, Radix 공통)
4. **싱글톤 범위 명확화** — knowledge.muse 전용, SponteStore 별도 (Ratio H4-NEW)
5. **put_and_commit ScopeIndex 갱신** — 인덱스 일관성 보장 (Ratio M1-NEW)
6. **ContextStore search 스코어링 보존** — memvid FTS + Rust 후처리 (Ratio M2-NEW)
7. **ScopeIndex 빌드 순환 참조 방지** — raw Memvid API 직접 사용 (Radix)
8. **테스트 격리 전략** — 프로덕션만 싱글톤, 테스트는 직접 생성 (Radix)

### Round 2 Contra 경유 (Radix 종합)
9. **데드락 방지 잠금 순서** — 항상 inner 먼저, scope_index 나중 (Contra R2-5, HIGH)
10. **OnceLock → Mutex<Option>** — 초기화 실패 시 재시도 가능 (Contra R2-2)
11. **ScopeRegistry 누락 scope** — MUSE_PROPOSAL, MUSE_SESSION 추가 (Contra R2-6)
12. **sync_bridge 단순화** — async context에서 호출 시 panic, else create runtime (Contra R2-1)
13. **GeneratorEngine 14번째 사이트** — fallback 로직 보존하며 싱글톤 전환 (Contra R2-11)

### Round 3 (2026-04-08)
- **Ratio**: PASS (CRITICAL 0, HIGH 1, MEDIUM 2, LOW 2)
- **Contra**: NEAR-CONVERGED (CRITICAL 0, HIGH 2, MEDIUM 1)
- **Radix**: CONFIRM (변경 제안 없음)
- **Summa**: 4회 연속 응답 없음 → Astra로 교체 (Round 4)

### Round 3 반영 사항
14. **search_full 개별 lock 패턴** — inner lock 장시간 유지 방지 (Contra R3-H1)
15. **apply_scoring 실제 구현** — todo!() 제거, 70줄 스코어링 로직 이관 (Contra R3-H2)
16. **ScopeRegistry trailing-slash 호환성** — base() 함수로 import_jsonl 이중 슬래시 방지 (Ratio R3-H1)
17. **ContextSearch trait dead code** — 사용자 0명, S1에서 low-effort cleanup (Contra R3-M1)

### Round 4 (2026-04-08)
- **Ratio**: PASS (CRITICAL 0, HIGH 0, MEDIUM 0, LOW 0)
- **Contra**: CONVERGED (CRITICAL 0, HIGH 0, MEDIUM 2, LOW 2)
- **Radix**: CONFIRM (변경 제안 없음)
- **Astra**: CONCERN (HIGH 2, MEDIUM 2, LOW 1) — 지연 전달 (shutdown 시 응답)

### Round 4 반영 사항
18. **ContextCollectorService 호출자 async 전환** — S1 Gate에 명시적 항목 추가 (Contra R4-M2)
19. **Triple delete API 제안** — 당시에는 S2 Gate 후보로 검토되었으나, Round 10에서 기본 범위에서 제외 (Contra R4-L2)

### Round 5 (2026-04-08) — 병렬 코드 정합성 검증
- **Architecture**: 잠금 순서 문서-코드 불일치 발견 (동시 홀드 없어 안전), 스테일 리드 윈도우 확인
- **Code Feasibility**: 5 CONFIRMED / 2 DENIED / 1 PARTIAL
- **Async/Sync**: sync_bridge 관례 방어 취약 → assert 추가, thread::scope 대안 !Send 문제
- **Sprint Gates**: S2 인위적 의존성, 롤백 게이트 누락, ScopeIndex 정합성 검증 누락

### Round 5 반영 사항
20. **14→20개 호출 지점 정정** — MuseStore 13 + SponteStore 7 = 20 (초안 과소평가)
21. **get_by_scope O(n) 주장 철회** — 실제 코드 이미 ScopeIndex O(k) (memvid_store.rs:178)
22. **OnceCell 반영** — 설계 Mutex<Option> → 실제 OnceCell (shared_store.rs:17)
23. **sync_bridge 단순화** — thread::scope 3분기 → assert + 단순 Runtime::new()
24. **S2 의존성 축소** — S1→S2 → S0→S2 (S1과 병렬 가능)
25. **롤백 게이트 추가** — S0/S1 Gate에 롤백 절차 테스트 항목
26. **잠금 순서 문서 수정** — "inner 먼저" → 실제 코드는 동시 홀드 없음
27. **feedback.rs 누락 보완** — S1 Gate에 CorrectionStore 별도 소비자 명시

### Round 10 (2026-04-08) — 10-pass 병렬 논리 검토 + Context7 정합성
- **API Shape**: `tokio::sync::OnceCell::get_or_try_init` 는 async API이므로 sync 예시 코드 부정확
- **Runtime Semantics**: `sync_bridge`는 entered runtime context에서 일반 안전 패턴으로 간주 불가
- **Downstream Scope**: S1은 ContextCollectorService만이 아니라 status/suggest/CLI 소비자까지 포함해야 함
- **Sprint Gates**: S2의 기본 보장은 Create/Read, S3는 touched-file 기준 hardcoding 제거로 보정

### Round 10 반영 사항
28. **shared_muse_store 예시 철회/수정** — OnceCell 재시도 성질만 유지, sync API 예시 제거
29. **sync_bridge 표현 강화** — fail-fast guard 의미 명시, 일반 안전성 주장 제거
30. **S1 소비자 범위 명시** — `commands/muse/status.rs`, `commands/muse/suggest.rs` 포함
31. **S1 Gate 보강** — context.jsonl 존재 기반 UX 판단 제거를 완료 조건으로 추가
32. **S2 Gate 보정** — 기본 전제를 CRUD→Create/Read로 축소
33. **S3 Gate 보정** — 저장소 전체 기준이 아닌 신규/수정 코드 기준 hardcoding 제거
34. **KG payload URI taxonomy 명시** — storage scope와 payload node URI vocabulary 분리

### Astra Round 4 포워드-룩킹 제안 (구현 시 참고, blocking 아님)
34. **ScopeIndex 일관성** — 외부 프로세스가 .muse 파일 수정 시 ScopeIndex 부실화 위험. 재구축 메커니즘 필요 (Astra HIGH)
35. **마이그레이션 dry-run 구체화** — dry-run 모드가 언급만 되고 명세 없음. 실제 구현 시 구체화 필요 (Astra HIGH)
36. **확장성 한계** — 100k frame 이상 시 ScopeIndex 메모리/빌드 시간 병목 예상. lazy load + pagination 검토 (Astra MEDIUM)
37. **IndexStrategy 추상화** — ScopeIndex를 trait으로 추상화하면 향후 대체 인덱싱 전략 교체 가능. 하지만 YAGNI — 필요 시점에 도입 (Astra MEDIUM, 연기)
38. **10X: Delta Log 기반 ScopeIndex** — WAL 기반 warm-start로 초기 구축 비용 최소화. memvid-core WAL 활용 (Astra 10X 제안)

---

## 참고

### 근거 문서
- `docs/plans/2026-04-08-memory-comparison-gido-mempalace-memvid.md`
- `docs/plans/2026-02-08-qmd-korean-search-improvement.md`
- `docs/plans/2026-02-08-muse-phase7-qmd.md`

### 코드 근거
- `GIDO/src/muse/memvid_store.rs` — MuseStore (get_by_scope는 실제 ScopeIndex 기반 O(k))
- `GIDO/src/muse/context/store.rs` — ContextStore (JSONL, ContextSearch trait)
- `GIDO/src/muse/feedback.rs` — CorrectionRecord (JSONL save)
- `GIDO/src/muse/memory_provider.rs` — sync_bridge (Runtime::new() 문제)
- `GIDO/src/sponte/memvid_beliefs.rs` — SponteStore (gido://sponte/ URI)
- `GIDO/src/muse/search/korean_tokenizer.rs` — KoreanTokenizer (stub)
- `GIDO/src/muse/search/dual_pipeline.rs` — DualPipeline (orphan 위험)
