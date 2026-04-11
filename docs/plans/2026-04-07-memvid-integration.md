# memvid-core Integration Plan

## Context

GIDO의 메모리 시스템이 산재되어 있음: MUSE 7개 JSONL 파일, Sponte 1개 Markdown 파일, 웹 핸들러가 JSONL을 직접 읽어서 전체 스캔 발생. memvid-core를 도입하여 단일 파일로 통합.

**목표:** MUSE → `.muse` 파일, Sponte → `.sponte` 파일. 인간 편집 Markdown(SOUL.md 등)은 유지.

## API 검증 결과 (Context7 기반)

memvid-core 실제 API 확인 후 계획 수정:

| 항목 | 초기 가정 | 실제 API | 수정 |
|------|-----------|----------|------|
| 타입 필터 | `get_by_tag("type", "observation")` | 없음. `scope`(URI 접두어)로 필터 | `scope: "gido://muse/observation/"` |
| 카운트 | `count_by_tag` | 없음. `stats().frame_count`는 전체만 | `search(scope)` 결과 `.len()` |
| 전체 레코드 읽기 | snippet만 | `search`는 `hit.text`(snippet), `timeline`은 `entry.preview` | frame_id → full bytes API 추가 확인 필요 |
| Sponte 저장 | 전체 덮어쓰기 | **WAL이 update/delete 지원** (CLI 확인). Rust API 노출 여부 확인 필요 | Rust API 확인 후 단순 모델 채택 |
| 읽기 전용 모드 | 미고려 | `Memvid::open_read(path)` 존재 | 웹 핸들러 읽기 전용 인스턴스 사용 |
| Compaction | 직접 구현 | `Memvid::doctor(path, DoctorOptions)` + `--vacuum` | doctor API 활용 |
| 내부 가변성 | 미명확 | `put_bytes`가 `&mut self` 필요 | `Mutex<Memvid>` |
| URI scheme | `mv2://` | 임의 문자열 가능 | `gido://` 사용 |

## Phase 1: 기반 구축

### 1.1 Cargo.toml 의존성 추가

```toml
memvid-core = { version = "2.0", features = ["lex", "temporal_track"] }
```

- `lex`: Tantivy FTS (전체 텍스트 검색)
- `temporal_track`: 시간순 조회, TimelineQuery 지원
- `vec` 미포함 (ONNX 무거움, 불필요)

### 1.2 gido_paths.rs 경로 추가

```rust
pub fn muse_memvid() -> PathBuf { muse_dir().join("knowledge.muse") }
pub fn sponte_memvid(track: &str) -> PathBuf { gido_dir().join("sponte").join(track).join("beliefs.sponte") }
```

### 1.3 새 파일 생성

| 파일 | 책임 | 예상 라인 |
|------|------|-----------|
| `GIDO/src/muse/memvid_store.rs` | MUSE용 memvid 래퍼 (async) | ~150 |
| `GIDO/src/sponte/memvid_beliefs.rs` | Sponte용 memvid 래퍼 (sync) | ~180 |
| `GIDO/src/muse/migrate.rs` | JSONL → .muse 마이그레이션 | ~100 |
| `GIDO/src/sponte/migrate.rs` | mem.md → .sponte 마이그레이션 | ~60 |
| `GIDO/src/commands/muse/migrate.rs` | `gido muse migrate` CLI 명령 | ~60 |

### 1.4 URI 설계

memvid의 `uri`는 임의 문자열. `scope` 필터가 접두어 매칭하므로 계층적 URI로 타입 필터 대체:

```
gido://muse/observation/{id}       → scope "gido://muse/observation/" 로 필터
gido://muse/pattern/{id}           → scope "gido://muse/pattern/"
gido://muse/instinct/{id}          → scope "gido://muse/instinct/"
gido://muse/suggestion/{id}        → scope "gido://muse/suggestion/"
gido://muse/context/{id}           → scope "gido://muse/context/"
gido://muse/feedback/{id}          → scope "gido://muse/feedback/"
gido://muse/correction/{id}        → scope "gido://muse/correction/"

gido://sponte/confirmed/{round}   → scope "gido://sponte/confirmed/"
gido://sponte/hypothesis/{round}  → scope "gido://sponte/hypothesis/"
gido://sponte/rejected/{round}    → scope "gido://sponte/rejected/"
gido://sponte/pattern/{round}     → scope "gido://sponte/pattern/"
gido://sponte/question/{round}    → scope "gido://sponte/question/"
gido://sponte/strategy/{round}    → scope "gido://sponte/strategy/"
```

### 1.5 MuseStore API

```rust
pub struct MuseStore {
    inner: tokio::sync::Mutex<Memvid>,  // put이 &mut self 필요
}

impl MuseStore {
    pub fn new(path: PathBuf) -> Result<Self, String>;

    /// 레코드 추가
    pub async fn put(&self, uri: &str, title: &str, content: &[u8], tags: Vec<(&str, &str)>) -> Result<u64, String>;

    /// 커밋 (put 후 반드시 호출)
    pub async fn commit(&self) -> Result<(), String>;

    /// 타입별 전체 조회 (scope 필터)
    pub async fn get_by_scope(&self, scope: &str) -> Result<Vec<MemvidEntry>, String>;

    /// 타입별 카운트 (scope 필터 + len)
    pub async fn count_by_scope(&self, scope: &str) -> Result<usize, String>;

    /// 전체 텍스트 검색 (FTS). snippet_chars는 SearchRequest 필수 필드.
    pub async fn search(&self, query: &str, top_k: usize, scope: Option<&str>, snippet_chars: usize) -> Result<Vec<MemvidEntry>, String>;

    /// 타임라인 조회 (최근 N개). 내부에서 NonZeroU64::new(limit) 변환.
    pub async fn recent(&self, limit: u64) -> Result<Vec<TimelineEntry>, String>;

    /// JSONL 가져오기 (마이그레이션용)
    pub async fn import_jsonl(&self, jsonl_content: &str, scope_prefix: &str) -> Result<usize, String>;

    /// JSONL 내보내기 (상호운용용)
    pub async fn export_jsonl(&self, scope: &str) -> Result<String, String>;

    /// 전체 프레임 바이트 조회 (웹 핸들러용)
    /// memvid lib.rs 테스트에서 확인: mem.toc.frames.get(id) → mem.frame_content(&frame)
    pub async fn get_frame(&self, frame_id: u64) -> Result<Vec<u8>, String>;

    /// URI로 스트리밍 읽기 (대용량 프레임용)
    /// mem.blob_reader_by_uri(uri) 사용
    pub async fn blob_reader(&self, uri: &str) -> Result<Vec<u8>, String>;
}

pub struct MemvidEntry {
    pub frame_id: u64,
    pub uri: String,
    pub title: Option<String>,
    pub text: String,        // search snippet
    pub score: Option<f64>,
    pub range: (usize, usize), // snippet의 원본 바이트 오프셋 (하이라이팅용)
}
```

**핵심:** `get_by_tag` 대신 `get_by_scope` 사용. scope로 URI 접두어 필터링.

**전체 프레임 조회:** `get_frame(frame_id)` — `mem.toc.frames.get(id)`로 Frame 메타데이터를 가져오고, `mem.frame_content(&frame)`으로 전체 디코딩된 바이트를 읽는다. 스트리밍이 필요한 경우 `mem.blob_reader_by_uri(uri)` 사용.

**참고:** `frame_content`/`blob_reader_by_uri`는 Context7 문서 미포함이나 GitHub `lib.rs` 테스트 코드에서 확인. Phase 1 시작 전 `cargo doc`으로 crates.io 배포판 API 확인 권장.

### 1.6 SponteStore API (분기 A 확정)

**확인 완료:** `memvid-core 2.0.139` Rust API에 `update_frame()` (mutation.rs:3150)과 `delete_frame()` (mutation.rs:3230) 존재.
CLI `memvid update`/`memvid delete`의 기반이 되는 Rust API.

```rust
pub struct SponteStore {
    inner: Mutex<Memvid>,
    path: PathBuf,
}

impl SponteStore {
    pub fn new(path: PathBuf) -> Result<Self, String>;

    /// 모든 belief 로드 → Memory 구조체 재구성
    pub fn load(&self) -> Result<Memory, String>;

    /// 전체 Memory 저장 (기존 belief 프레임은 update_frame, 신규는 put_bytes)
    pub fn save(&self, memory: &Memory) -> Result<(), String>;

    /// Compaction (Memvid::doctor --vacuum 또는 vacuum() 활용)
    pub fn compact(&self) -> Result<(), String>;

    /// Markdown export (mem.md용, 읽기 전용)
    pub fn export_markdown(&self) -> Result<String, String>;

    /// 기존 mem.md에서 가져오기 (마이그레이션용)
    pub fn import_markdown(&self, md_content: &str) -> Result<usize, String>;

    /// belief 검색
    pub fn search(&self, query: &str, top_k: usize) -> Result<Vec<MemvidEntry>, String>;
}
```

**핵심:** `save()`가 현재 `Memory::save()`와 동일한 인터페이스.
`update_frame()`으로 기존 belief 업데이트, `put_bytes()`로 신규 belief 추가.
`delete_frame()`으로 제거된 belief 삭제.

### 1.7 내부 가변성 처리

memvid의 `put_bytes`/`commit`이 `&mut self` 필요. async 환경에서는:

```rust
// MUSE (async) - tokio::sync::Mutex
pub struct MuseStore {
    inner: tokio::sync::Mutex<Memvid>,
}

// Sponte (sync) - std::sync::Mutex
pub struct SponteStore {
    inner: std::sync::Mutex<Memvid>,
}
```

## Phase 2: 소비자 업데이트

### 2.1 Web 핸들러 (가장 큰 변화)

`GIDO/src/commands/web/handlers/muse.rs` — 14개 핸들러가 JSONL 직접 읽기 → MuseStore 사용

| 핸들러 | 현재 | 변경 |
|--------|------|------|
| `get_observations` | `fs::read_to_string("observations.jsonl")` | `store.get_by_scope("gido://muse/observation/")` |
| `get_patterns` | `fs::read_to_string("patterns.jsonl")` | `store.get_by_scope("gido://muse/pattern/")` |
| `get_instincts` | `fs::read_to_string("instincts.jsonl")` | `store.get_by_scope("gido://muse/instinct/")` |
| `get_suggestions` | `fs::read_to_string("suggestions.jsonl")` | `store.get_by_scope("gido://muse/suggestion/")` |
| `get_muse_status` | 4개 JSONL 카운트 | `store.count_by_scope(...)` × 4 |
| `search_memory` | **스텁 (빈값)** | `store.search(query, top_k, None)` → **동작** |
| `get_memory_summary` | context.jsonl + 파일 카운트 | `store.count_by_scope(...)` × 여러 타입 |
| `get_markdown` / `update_markdown` | SOUL/MEMORY/HEARTBEAT.md | **변경 없음** (인간 편집 파일) |

**접근:** `MuseApiState { store: Arc<MuseStore> }`를 Axum Extension으로 등록

### 2.2 MUSE 내부 모듈

| 파일 | 변경 |
|------|------|
| `muse/memory.rs` | `JsonlStorage` → `MuseStore` |
| `muse/memory_provider.rs` | `MuseMemoryProvider`/`SponteMemoryProvider` 생성자 업데이트 |
| `muse/feedback.rs` | `JsonlStorage` → `MuseStore` |
| `muse/sync.rs` | `JsonlStorage` → `MuseStore` |
| `muse/instincts.rs` | `load_jsonl_file()` → `MuseStore::get_by_scope()` (personal/*.json 유지) |

### 2.3 Sponte 내부 모듈

| 파일 | 변경 |
|------|------|
| `sponte/orchestrator.rs` | `Memory::load()`/`save()` → `SponteStore::load()`/`apply_update()` |
| `sponte/parallel.rs` | 동일 |
| `sponte/scaffold.rs` | 초기 memvid 생성 + Markdown export |

### 2.4 CLI 명령

| 파일 | 변경 |
|------|------|
| `commands/muse/suggest.rs` | `JsonlStorage::load_all()` → `MuseStore::get_by_scope()` |
| `commands/muse/status.rs` | 파일 존재 확인 → memvid 존재 + `stats().frame_count` |
| `commands/muse/feedback.rs` | 동일 패턴 |

## Phase 3: 정리

- `JsonlStorage` deprecated 또는 삭제
- JSONL 전용 `gido_paths` 함수 정리
- 이중 경로(fallback) 코드 제거
- `gido muse export` 명령 추가 (memvid → JSONL 상호운용)

## 마이그레이션 명령 (`gido muse migrate`)

1. `.muse` 파일 이미 존재하면 경고 후 종료 (멱등)
2. 7개 JSONL 각각 읽기 → memvid에 import (scope별)
   - `observations.jsonl` → `gido://muse/observation/{i}`
   - `patterns.jsonl` → `gido://muse/pattern/{i}`
   - 등등
3. 원본을 `{name}.jsonl.bak`으로 백업
4. Sponte: `mem.md` 파싱 → `.sponte`에 import (section별 scope) → `mem.md.bak` 백업
5. memvid에서 Markdown export → `mem.md` 재생성 (읽기 전용)

**롤백:** `.muse`/`.sponte` 삭제, `.bak` 파일 원복

## 해결된 사항

### 1. frame_id → 전체 바이트 조회 API (해결됨)

memvid `lib.rs` 테스트 코드에서 확인된 Rust API:

```rust
// 방법 1: frame_id → Frame 메타데이터 → 전체 바이트
let frame = mem.toc.frames.get(hit.frame_id as usize).cloned().expect("frame");
let canonical = mem.frame_content(&frame).expect("content");
let bytes = canonical.as_bytes();

// 방법 2: URI로 스트리밍 읽기
let mut reader = mem.blob_reader_by_uri("gido://muse/observation/0").expect("blob reader");
reader.read_to_end(&mut buffered).expect("read payload");
```

`MuseStore`에 `get_frame(frame_id)`과 `blob_reader(uri)` 메서드 추가 완료 (1.5절).
`&self` 필요 없이 `&mem`으로 호출 가능 — Mutex 래핑 후 `lock().await`로 접근.

### 2. Rust 최소 버전 (해결됨)

memvid-core 1.85.0+ 필요 → GIDO 현재 Rust 1.92.0. 충족.

### 3. Rust API update/delete (해결됨 — 분기 A 확정)

`cargo doc` + 소스 코드 grep 결과:
```
memvid-core-2.0.139/src/memvid/mutation.rs:3150: pub fn update_frame(
memvid-core-2.0.139/src/memvid/mutation.rs:3230: pub fn delete_frame(&mut self, frame_id: FrameId) -> Result<u64>
```

**분기 A 확정.** SponteStore는 간소화 모델 채택 (1.6절 업데이트 완료).

### 4. `Memvid::open_read()` 활용 (Phase 2)

웹 핸들러는 `Memvid::open_read(path)`로 읽기 전용 인스턴스 사용 가능.
`Arc<MuseStore>` 대신 `Arc<ReadOnlyMemvid>`로 경량화 검토.

### 5. Compaction API (Phase 3)

`Memvid::doctor(path, DoctorOptions)` + `--vacuum` 플래그로 compaction 가능.
SponteStore의 `compact()`는 doctor API 활용.

## 테스트

### 단위 테스트
- `MuseStore`: put+commit+get_by_scope round-trip, search, count_by_scope, get_frame, import_jsonl
- `SponteStore`: save+load round-trip, update_frame 기반 업데이트, delete_frame, export_markdown, compact

### 통합 테스트
- `MuseMemoryProvider` + `MuseStore`: store/recall/search
- `SponteMemoryProvider` + `SponteStore`: store/recall/search
- 웹 핸들러: memvid 백엔드에서 올바른 데이터 반환

### 마이그레이션 테스트
- 샘플 JSONL → 마이그레이션 → scope 필터로 전체 레코드 확인
- 백업 파일 존재 확인
- 핸들러 응답 동일성 확인

## 위험 완화

| 위험 | 대응 |
|------|------|
| memvid sync ↔ GIDO async | `tokio::sync::Mutex` / `std::sync::Mutex` 브릿지 |
| 웹 핸들러 14개 대량 변경 | `MuseApiState` Extension으로 표준화 |
| 마이그레이션 중 데이터 손실 | `.bak` 백업 + 멱등 설계 |
| Sponte append-only 모델 | **해결됨**: `update_frame()`/`delete_frame()` Rust API 확인. 분기 A 확정 |
| frame_id → 전체 바이트 API 없음 | **해결됨**: `frame_content(&frame)` + `blob_reader_by_uri(uri)` 확인 |
| `InstinctStore` 개별 JSON 파일 | `personal/*.json`은 MVP에서 변경 없음 |

## 핵심 파일 목록

- `GIDO/src/muse/storage.rs` — 교체 대상 (JsonlStorage)
- `GIDO/src/commands/web/handlers/muse.rs` — 최대 변화 (14 핸들러)
- `GIDO/src/muse/memory_provider.rs` — MUSE+Sponte 브릿지
- `GIDO/src/sponte/mem.rs` — Sponte Memory 구조체 (유지, persistence 교체)
- `GIDO/src/gido_paths.rs` — 경로 관리자
