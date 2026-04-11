# GIDO / MemPalace / memvid 메모리 구조 비교

## 목적

이 문서는 GIDO의 현재 메모리 구조를 `mempalace` 및 `memvid`와 비교하여,
- 기억하는 형태
- 사용하는 방식
- 장단점
- 개선 방향

을 한눈에 파악하고, 향후 GIDO 메모리 아키텍처 개선점 도출의 근거로 사용하기 위해 작성되었다.

---

## 1. 한눈 비교

| 항목 | MemPalace | memvid | 현재 GIDO |
|---|---|---|---|
| 기본 철학 | 기억궁전 기반 구조화 메모리 | 단일 파일 기반 장기 기억 엔진 | MUSE/Sponte 중심의 자기개선 메모리 |
| 핵심 저장 형태 | ChromaDB 문서 + SQLite KG | append-only frame + index | memvid + JSONL + Markdown 혼합 |
| 주 저장 단위 | drawer(원문), closet(요약), wing/room 메타데이터 | frame(uri/title/tags/payload) | MUSE scope frame, Sponte 섹션 frame |
| 검색 방식 | semantic search + wing/room filter + KG query | URI / full-text / vector / timeline | scope 조회 + full-text + 일부 파일 직접 조회 |
| 인간 가독성 | 높음 | 중간 | 높음 |
| 운영 단순성 | 중간 | 높음 | 낮음(JSONL 3개 + 개별 JSON + Markdown 병행) |
| 구조적 의미망 | 강함(KG 포함) | 약함 | 약함 |
| 이력/시간축 | 일부 가능 | 강함(timeline/WAL) | 부분적 |
| 현재 성숙도 | 메모리 운영모델 강함 | 저장 엔진 강함 | 도메인 적합하지만 일관성 부족 |

---

## 2. 기억하는 형태 비교

| 항목 | MemPalace | memvid | 현재 GIDO |
|---|---|---|---|
| 기억 분류 | wing / room / hall / tunnel / closet / drawer | URI + tags + frame | MUSE / Sponte / Context / Feedback / Corrections / Instinct / ErrorDB / Mapping |
| 원문 기억 | drawer | payload | observation/pattern/feedback 등의 frame |
| 요약 기억 | closet / layer summary | 별도 상위 모델 필요 | 일부 패턴/제안/belief 요약 |
| 사실 기억 | SQLite triple KG | 직접 제공 없음 | belief, pattern 수준만 존재 |
| 시간 기억 | 일부 | timeline index | 일부만 활용 |
| 정책/선호 기억 | 가능 | 상위 설계 필요 | 아직 명확히 분리 안 됨 |

### MemPalace
- 기억궁전 메타포 기반 구조화 메모리
- 실제 저장은 ChromaDB 문서 + metadata 중심
- 구조화 사실은 SQLite knowledge graph로 별도 관리

### memvid
- `.mv2`/`.muse`/`.sponte` 같은 단일 파일 컨테이너
- append-only frame + WAL + 검색 인덱스 구조
- URI, title, tags, payload 기반 저장
- **실제 API는 문서화된 것보다 훨씬 풍부** (10+ 메서드 그룹, 아래 "memvid-core 전체 API" 참조)

### 현재 GIDO
- MUSE: memvid 기반 `MuseStore` (68개 .rs 파일, 15,288줄)
- Sponte: memvid 기반 `SponteStore` (26개 .rs 파일, 6,014줄)
- Context/Corrections/InstinctStore/ErrorDB/Pattern JSONL: 아직 비-memvid (5개 시스템)
- 사람 친화용 Markdown 문서도 병행 유지 (`sync.rs` → MEMORY.md / HEARTBEAT.md)
- TOML 기반 매핑 시스템이 MUSE와 완전 단절 (`mapping/types.rs`)
- REST API 19+ 엔드포인트가 메모리 노출 (`handlers/muse.rs`, 1,066줄)
- CLI 명령 13개가 메모리와 연동 (`gido muse`, `gido markdown`)

---

## 3. 사용 방법 비교

| 항목 | MemPalace | memvid | 현재 GIDO |
|---|---|---|---|
| 생성/초기화 | `init`, `mine` | `create`, `open`, `open_read_only` | `MuseStore::open_or_create`, `SponteStore::open_or_create` |
| 저장 | drawer 추가, diary write, KG add | `put_bytes`, `put_bytes_with_options`, `commit`, `commit_with_options`, `begin_batch`/`end_batch` | MUSE put/commit, Sponte save (7섹션 일괄 덮어쓰기) |
| 조회 | search, taxonomy, graph, KG query | `search`, `timeline`, `frame_by_id`, `frame_by_uri`, `frame_canonical_payload`, `frame_text_by_id`, `frame_embedding`, `frame_context` | scope 조회, full-text 검색, markdown export, REST API 19+ 엔드포인트 |
| 리콜 방식 | wake-up layers | 검색/타임라인 | 현재는 검색 중심 |
| 에이전트 연동 | MCP 풍부 | 엔진 레벨 | GIDO 내부 루프와 밀결합 |

---

## 4. 장점 비교

| 시스템 | 장점 |
|---|---|
| MemPalace | 기억 구조화가 좋음, 요약 레이어 있음, KG 있음, agent diary/workflow 친화적 |
| memvid | 단일 파일이라 이식/백업 쉬움, WAL/timeline 내구성 좋음, 검색 방식 다양함 |
| 현재 GIDO | MUSE와 Sponte 역할 분리가 명확함, 도메인 적합성이 높음, 사람 친화적 Markdown 뷰 유지 |

---

## 5. 한계 비교

| 시스템 | 한계 |
|---|---|
| MemPalace | 개념은 풍부하지만 실제 구현은 metadata 의존이 큼, typed relation이 충분히 정교하지 않음, **한국어 검색 취약** (ChromaDB 공백 기반 토크나이저) |
| memvid | 저장 엔진은 강하지만 구조적 의미망/KG는 약함, 상위 기억 모델이 필요함, **한국어 검색 취약** (Tantivy 기본 토크나이저 = 공백 분리) |
| 현재 GIDO | 저장소 일관성 부족, Context/Corrections는 아직 파일 기반, memvid timeline 장점을 충분히 활용 못함, **KoreanTokenizer/DualPipeline은 이미 부분 구현** |

---

## 6. 현재 GIDO 내부 저장소 비교

| 저장소 | 현재 형태 | 파일/모듈 근거 | 상태 | 비고 |
|---|---|---|---|---|
| MuseStore | memvid (`knowledge.muse`) | `memvid_store.rs`, `gido_paths.rs:452` | memvid 전환됨 | 13개 호출 지점이 독립 `open_or_create()` — 싱글톤 미적용 |
| SponteStore | memvid (`beliefs.sponte`) | `sponte/memvid_beliefs.rs`, `gido_paths.rs:457` | memvid 전환됨 | 7개 호출 지점 — 트랙별 별도 파일 |
| ContextStore | JSONL (`context.jsonl`) | `context/store.rs:12` | 레거시 | tokio runtime 중첩 이슈로 비동기 전환 필요 |
| FeedbackStore | memvid (MuseStore 위) | `feedback.rs:74` | memvid 전환됨 | `load_for_suggestion()`은 여전히 풀스캔 (suggestion_id 인덱스 없음) |
| Corrections | JSONL (`corrections.jsonl`) | `feedback.rs:259` | 레거시 | `CorrectionRecord::save()` 호출자 0개 (dead code) |
| InstinctStore | 개별 JSON 파일 | `muse/instincts/personal/{id}.json` | 파일 기반 | memvid 외부, `Instinct::save()`로 직접写入 |
| ErrorDB | JSONL (`errordb.jsonl`) | `errordb/store.rs:37` | 레거시 | ErrorEntry + ErrorSolution 별도 파일 |
| Pattern JSONL | JSONL (`patterns.jsonl`) | `storage.rs:76` | 레거시 | `run_analyze`가 AnalyzerResult를 JSONL로 저장 |
| InstinctStore (파일) | 개별 JSON | `muse/instincts/personal/{id}.json` | 파일 기반 | memvid 외부 |
| MappingFile | TOML (`.gido/mappings/`) | `mapping/types.rs`, `mapping/io.rs` | 별도 시스템 | MUSE와 완전 단절, REST API만 존재 |
| Session Memory | memvid KV | `memory.rs:35`, `memory_provider.rs:108` | memvid | `gido://muse/session/{key}`, 임의 key-value, 소스 ID 없음 |

---

## 6.5 memvid-core 전체 API (문서 초안 누락)

초안은 "put, commit, search, timeline"만 언급했으나, 실제 memvid-core 2.0.139는 **10+ 메서드 그룹**을 제공:

| 메서드 그룹 | 대표 메서드 | GIDO 사용 여부 | 아키텍처 관련성 |
|------------|-----------|---------------|--------------|
| **Lifecycle** | `create`, `open`, `open_read_only` | 사용 | 기본 |
| **Mutation** | `put_bytes`, `put_bytes_with_options`, `update_frame`, `delete_frame`, `commit`, `commit_with_options`, `begin_batch`/`end_batch`, `vacuum` | `put`, `commit`만 사용 | **update_frame** (Sponte snapshot), **delete_frame** (KG 정리), **vacuum** (압축) 미사용 |
| **Read/Query** | `frame_by_id`, `frame_by_uri`, `frame_canonical_payload`, `frame_text_by_id`, `frame_embedding`, `frame_context`, `find_frame_by_hash` | `frame_by_id`, `frame_canonical_payload`만 | **frame_embedding** (벡터 검색), **frame_context** (컨텍스트) 미사용 |
| **Search** | `search(SearchRequest) -> SearchResponse` | 사용 | 기본 |
| **Timeline** | `timeline(TimelineQuery) -> Vec<TimelineEntry>` | 사용 (ScopeIndex 구축) | 기본 |
| **Ask/RAG** | `ask(AskRequest, embedder) -> AskResponse` | **미사용** | P2 layered recall에 직접 활용 가능 |
| **Sketch** | `find_sketch_candidates`, `build_all_sketches` | **미사용** | 근사 검색, 대규모 데이터셋에서 유용 |
| **Logic Mesh** | `add_mesh_node`, `add_mesh_edge`, `follow`, `find_entity`, `frame_entities`, `entities_by_kind` | **미사용** (feature flag 꺼짐) | **P4 KG를 새로 만들 필요 없이 이것만 활성화하면 됨** |
| **Triplet** | 자동 SPO 추출 (ingestion 시) | **미사용** | P4와 직접 연관 |
| **Replay** | `start_session`, `end_session`, `create_checkpoint`, `record_put_action` | **미사용** (feature flag 꺼짐) | P3 Sponte event log에 활용 가능 |
| **Doctor** | `verify`, `doctor`, `doctor_plan`, `doctor_apply` | **미사용** | **.muse/.sponte 손상 시 복구 메커니즘 없음** |
| **Enrichment** | `start_enrichment_worker`, `start_enrichment_worker_with_embeddings` | **미사용** | P2 raw→distilled 변환 자동화 가능 |

**핵심 발견**: GIDO는 memvid-core 기능의 **약 20%만 사용** 중. 특히:
- **Logic Mesh** (그래프 순회)가 이미 내장되어 있어 P4 "KG 새로 만들기"가 **불필요**할 수 있음
- **Ask/RAG**가 이미 내장되어 있어 P2 "layered recall" 구현이 단순해질 수 있음
- **Doctor** (손상 복구)가 이미 내장되어 있으나 GIDO가 한 번도 호출하지 않음
- **Replay** (시간여행)가 Sponte event log의 기반이 될 수 있음

### memvid-core 의존성 무게

약 50개 직접 의존성. GIDO가 활성화한 feature: `lex` (Tantivy FTS), `temporal_track`.
비활성화 but 관련 기능: `logic_mesh` (KG), `replay` (이벤트 로그), `vec` (벡터 검색), `encryption` (암호화).

| Feature | 의존성 | GIDO 활성화? | 관련 개선안 |
|---------|--------|-------------|------------|
| `lex` | tantivy 0.25 | **YES** | 기본 FTS |
| `temporal_track` | (내부) | **YES** | 타임라인 |
| `logic_mesh` | ort, ndarray | NO | P4 KG |
| `replay` | (내부) | NO | P3 이벤트 로그 |
| `vec` | ort, hnsw | NO | P2 벡터 recall |
| `encryption` | argon2, aes-gcm | NO | 보안 |
| `simd` | (내부) | **YES** | 성능 |

---

## 6.6 Sponte 내부 데이터 모델 (문서 초안 누락)

SponteStore는 7개 고정 belief 섹션을 **snapshot 방식**으로 관리:

| 섹션 | URI | 내용 |
|------|-----|------|
| confirmed_facts | `gido://sponte/confirmed/latest` | 검증된 사실 |
| active_hypotheses | `gido://sponte/active/latest` | 활성 가설 |
| rejected_hypotheses | `gido://sponte/rejected/latest` | 기각된 가설 |
| bad_patterns | `gido://sponte/bad/latest` | 실패 패턴 |
| useful_patterns | `gido://sponte/useful/latest` | 유용 패턴 |
| open_questions | `gido://sponte/question/latest` | 미해결 질문 |
| strategy_skills | `gido://sponte/strategy/latest` | 전략/스킬 |

**특징**: `std::sync::Mutex` (sync, tokio 아님). `save()`는 7개 섹션을 **전부 교체** (incremental 아님). `update_frame` 기존 URI 덮어쓰기 + `put_bytes_with_options` 신규 삽입.

**문제**: "latest"만 유지 → 과거 belief 이력 추적 불가. P3 "event log 병행" 개선안의 직접적 대상.

---

## 6.7 동시성 모델 비교 (문서 초안 누락)

| 시스템 | 잠금 방식 | 동시 읽기 | 동시 쓰기 | 비고 |
|--------|----------|----------|----------|------|
| MuseStore | `tokio::sync::Mutex<Memvid>` + `tokio::sync::RwLock<ScopeIndex>` | 순차 (Mutex) | 순차 | 동시 홀드 없음: inner → drop → scope_index |
| SponteStore | `std::sync::Mutex<Memvid>` | 순차 | 순차 | sync 래퍼, 7섹션 전체 잠금 |
| Shared singleton | `tokio::sync::OnceCell<Arc<MuseStore>>` | 병렬 (Arc clone) | 순차 | 초기화만 OnceCell, 이후 Arc |
| sync_bridge | `Runtime::new().block_on()` | N/A | N/A | tokio context 내 panic (관례 방어만) |

**데드락 방지**: `put_and_commit`은 inner lock → drop → scope_index write. `get_by_scope`는 scope_index read → drop → inner lock. 두 lock을 동시에 홀드하지 않음.

---

## 6.8 에러 복구 (문서 초안 누락)

| 항목 | 상태 |
|------|------|
| memvid-core `verify()` / `doctor()` / `doctor_apply()` | **존재하지만 GIDO에서 호출 안 함** |
| memvid-core `find_last_valid_footer()` | **존재하지만 GIDO에서 호출 안 함** |
| memvid-core `vacuum()` | SponteStore `compact()`에서만 사용 |
| GIDO `resilience.rs` | `ResilienceStrategy` (retry/backoff/rollback) 정의됨. **거의 사용 안 됨** (errordb만) |
| .muse 손상 시 복구 | **불가** — GIDO에 복구 코드 없음 |
| .sponte 손상 시 복구 | **불가** — GIDO에 복구 코드 없음 |

**권장**: P0 수준에서 `.muse`/`.sponte` 헬스체크 추가. `gido muse status`에서 `Memvid::verify()` 호출.

---

## 6.9 REST API 메모리 엔드포인트 (문서 초안 누락)

`handlers/muse.rs` (1,066줄)에 19+ 엔드포인트 존재:

| 엔드포인트 | 상태 | 비고 |
|-----------|------|------|
| `GET /muse/observations` | 작동 | |
| `GET /muse/observations/stats` | 작동 | |
| `GET /muse/status` | 작동 | |
| `GET /muse/patterns` | 작동 | |
| `GET /muse/patterns/:id` | **TODO (404)** | 개별 패턴 조회 미구현 |
| `GET /muse/instincts` | 작동 | |
| `GET /muse/instincts/:id` | **TODO (404)** | 개별 본능 조회 미구현 |
| `POST /muse/instincts/import` | 작동 | |
| `GET /muse/suggestions` | 작동 | |
| `POST /muse/suggestions/:id/accept` | **TODO stub** | **피드백 파이프라인 HTTP 단에서 끊김** |
| `POST /muse/suggestions/:id/reject` | **TODO stub** | **피드백 파이프라인 HTTP 단에서 끊김** |
| `GET /muse/rules` | 작동 (빈 배열) | |
| `POST /muse/rules` | **NOT_IMPLEMENTED** | |
| `GET /muse/errors` | 작동 | |
| `GET /muse/errors/:id/hook` | 작동 | |
| `GET /muse/memory` | 작동 | MemorySnapshot |
| `GET /muse/search` | 작동 | 교차 scope 검색 |
| `GET /muse/context/search` | 작동 | |
| `GET /muse/domains` | **하드코딩 stub** | |

**핵심**: `accept_suggestion`/`reject_suggestion`이 TODO stub → 웹에서 피드백을 줘도 CorrectionRecord가 생성되지 않음. P1 "Corrections memvid 통합"보다 **먼저** 이 stub을 구현해야 의미가 있음.

---

## 6.10 LearningPipeline 이벤트 라우팅 (문서 초안 누락)

`pipeline.rs` (406줄)는 Sponte↔MUSE 통합 접점:

**입력 이벤트 (4종):**
- `ExperimentCompleted(ExperimentOutcome)` — Sponte 실험 완료
- `ErrorObserved(ErrorObservation)` — 런타임 에러
- `PatternDetected(PatternInfo)` — 분석기
- `BeliefUpdated(BeliefInfo)` — belief 엔진

**출력 액션 (6종):**
- `StoreInstinct(Instinct)` — InstinctStore에 저장
- `ProposeEvolution(EvolutionProposal)` — 스킬 제안
- `IndexExperiment(ExperimentSummary)` — 세션 인덱서
- `RegisterSkill(RegisteredSkill)` — **자동 스킬 등록** (신뢰도 >= 0.8 + 본능 수 >= 3)
- `StoreError(error_type, resolution)` — ErrorDB
- `Info(String)` — 사용자 메시지

**자동 승격 임계값**: 도메인에 instinct 3개 이상 + 평균 신뢰도 0.8 이상 → 자동 스킬 등록.
이 임계값은 P2 "raw/distilled/policy 분리"에서 "distilled → policy" 승격 기준의 근거가 됨.

---

## 7. 분석 요약

### MemPalace가 잘하는 것
- 기억을 단순 저장이 아니라 구조화된 공간으로 조직함
- wake-up context를 위한 레이어 개념이 있음
- KG를 통해 사실형 기억과 문서형 기억을 분리함

### memvid가 잘하는 것
- 저장 엔진 자체가 단순하고 강함
- 단일 파일로 관리되어 배포/백업/이식이 쉬움
- 검색, 타임라인, URI 접근이 모두 가능함

### GIDO가 현재 잘하는 것
- MUSE와 Sponte를 역할별로 잘 나눔
- 실제 제품 맥락에 맞는 도메인 메모리 구조를 갖고 있음
- 사람이 읽을 수 있는 Markdown 뷰를 유지함

### GIDO 데이터 파이프라인 (핵심 흐름)

```
Observer.observe_event()          ← 이벤트 수집 (observer.rs:35)
    ↓
ContextCollectorService.collect() ← 6종 컬렉터 (context/collectors.rs)
    ↓
ContextStore.add()                ← context.jsonl에 저장 (context/store.rs)
    ↓
run_suggest()                     ← ContextItem → Observation 변환 (suggest.rs:528)
    ↓                              ← Observation + Instinct → Pattern 분석 (suggest.rs:119)
AnalysisEngine + SuggestionGenerator ← Pattern → Suggestion 생성 (engine.rs:76)
    ↓
FeedbackStore.record()            ← 사용자 Accept/Reject (feedback.rs:102)
    ↓
CorrectionRecord (dead code)      ← 제안에 대한 수정 (feedback.rs:266)
```

**CompositeProvider** (`memory_provider.rs:252-319`): MUSE와 Sponte의 유일한 연결점.
저장은 양쪽에 동시写入, 회상은 MUSE 먼저 후 Sponte. 단, key-value 브릿지이지 관계 브릿지가 아님.

### 한국어 검색 공통 취약점

MemPalace(ChromaDB)과 memvid(Tantivy) 모두 **공백 기반 토크나이저**를 기본으로 사용한다.
한국어는 조사/어미가 붙어 단어가 변형되므로("서울에서"/"서울로"/"서울에서는" → 모두 "서울") 공백 분리만으로는 검색 재현율이 크게 저하된다.

**GIDO에 이미 존재하는 해결책:**
- `GIDO/src/muse/search/korean_tokenizer.rs` — kiwi-rs 기반 형태소 분석 (조사/어미/접미사 필터링)
- `GIDO/src/muse/search/dual_pipeline.rs` — 원문+형태소 이중 저장 DualPipeline
- 초성 변환 기능 (초성 검색: "ㄷㅇㅌ" → "대리점")

**적용 현황:** KoreanTokenizer/DualPipeline은 QMD 대상으로 설계되었으나, memvid의 Tantivy FTS에는 아직 통합되지 않았다.

### GIDO의 현재 아쉬운 점
- 저장소가 완전히 통일되지 않음 (JSONL 3종, 개별 JSON, TOML 매핑, Markdown 병행 — 비-memvid 시스템 5개)
- memvid를 도입했지만 timeline/event 장점을 아직 충분히 활용하지 못함
- structured relation/KG 계층이 없음
- wake-up context를 위한 layered recall이 약함
- KoreanTokenizer가 존재하지만 memvid FTS 파이프라인에 통합되지 않음
- TOML 매핑 시스템이 MUSE와 단절 — spec↔code 연결이 MUSE 밖에 있음
- InstinctStore가 memvid 외부 (개별 JSON 파일) — KG 연결 불가

### 관계(Relationship) 저장 현황

GIDO는 "문장/섹션" 저장은 잘 하지만 **관계 저장이 약함**. 현재 관계 체인:

```
ContextItem → Observation → Pattern → Suggestion → Feedback → Correction
     │            │            │           │            │          │
     ▽            ▽            ▽           ▽            △          ▽
  ID 보존     ID 보존     ID 버려짐   ID 버려짐    FK 1개     FK 2개
```

**유일한 외래키**: `Feedback.suggestion_id` — 나머지는 전부 ID 참조 없음.
**가장 강한 프로비넌스**: `EvolutionProposal.instincts: Vec<String>` (instinct ID 보존).

#### 현재 불가능한 질의 (8개)

1. "이 패턴이 어떤 스펙에 영향을 주는가?" — 패턴에 스펙 참조 없음
2. "이 수정은 어떤 피드백에서 왔는가?" — CorrectionRecord에 feedback_id 없음
3. "이 요구사항을 구현한 코드는?" — TOML 매핑은 있으나 MUSE와 단절
4. "이 본능은 어떤 관측에서 도출됐는가?" — observation→instinct chain이 끊김
5. "이 belief와 관련된 패턴은?" — Sponte와 MUSE가 다른 저장소, 교차 참조 없음
6. "이 제안의 전체 계보(lineage)?" — suggestion→pattern→observation 조인 불가
7. "이 규칙에 대해 어떤 수정이 적용됐나?" — rule_id는 있으나 역방향 인덱스 없음
8. "어떤 도메인에서 제안 거절이 가장 많은가?" — suggestion↔feedback 조인 필요

#### 교차 질의의 현재 구현 방식

모든 교차 질의가 `load_all()` → 메모리 필터 풀스캔으로 동작:
- `FeedbackStore.load_for_suggestion()` (feedback.rs:113): 전체 로드 후 suggestion_id 필터
- `SponteMemoryProvider.recall()` (memory_provider.rs:188): 전체 섹션 순회 + substring 매칭
- `SyncEngine.jsonl_to_markdown()` (sync.rs:43): 전체 로드 후 event_type 필터
- `collect_error_learnings()` (context/collectors.rs:579): 전체 로드 후 "ErrorResolved" 필터

#### 엔티티 생성 시 소스 ID 보존 현황

| 생성 지점 | 엔티티 | 소스 ID 보존? | 비고 |
|-----------|--------|-------------|------|
| `suggest.rs:528` | Observation | **YES** | `ctx.id` → `obs_{:04x}`, `source: "context"` |
| `suggest.rs:119` | Pattern | **NO** | observation+instinct 입력이 분석 후 버려짐 |
| `engine.rs:76` | Suggestion | **NO** | Pattern ID가 URI에만 `pattern/{i}`로 들어감 (재생성 시 변경) |
| `evolve.rs:135` | Proposal | **YES** | `instincts: Vec<String>` 보존 |
| `feedback.rs:102` | Feedback | **YES** | `suggestion_id` FK |
| `feedback.rs:266` | Correction | **YES** | `suggestion_id` + `rule_id` FK |
| `pipeline.rs:223` | Instinct | **YES** | `instinct.id = info.pattern_id` |

#### URI 취약성

Pattern/Suggestion이 정수 인덱스 기반 URI(`gido://muse/pattern/{i}`)로 저장.
데이터 재생성 시 URI가 변경되어, 이 URI를 참조하는 KG triple이 깨짐.
안정적인 entity ID를 URI에 사용해야 함 (`pattern.id` 필드 존재).

#### KG Triple 생성 파이프라인 (미설계)

현재 설계는 `Triple(subject, predicate, object)` 저장소만 있고,
**누가, 언제, 어떤 triple을 만드는지**가 설계에 없음.
KG가 의미 있으려면 엔티티 생성 시점에 triple 생성 hook이 필요:

```
엔티티 생성 (put_and_commit)
    ↓
관계 추출 (어떤 소스에서 왔는가?)
    ↓
kg.add(Triple::new(source_uri, "derived_from", entity_uri))
```

**최소 필요 triple 관계 7종:**

| 관계 | 의미 | 생성 시점 |
|------|------|----------|
| observation `derived_from` context | 관측의 원천 컨텍스트 | suggest.rs:528 |
| pattern `derived_from` observation | 패턴을 도출한 관측들 | suggest.rs:119 |
| pattern `derived_from` instinct | 패턴에 기여한 본능들 | suggest.rs:119 |
| suggestion `derived_from` pattern | 제안의 근거 패턴 | engine.rs:76 |
| feedback `responds_to` suggestion | 제안에 대한 사용자 응답 | feedback.rs:102 |
| correction `triggered_by` feedback | 피드백으로 인한 수정 | feedback.rs:266 |
| proposal `aggregates` instinct | 제안에 포함된 본능들 | evolve.rs:135 |

---

## 8. 개선점 도출

| 우선순위 | 개선점 | 가져올 아이디어 | 기대 효과 |
|---|---|---|---|
| P1 | ContextStore를 memvid로 통합 | memvid | 저장소 일관성 확보 (※ tokio runtime 중첩 이슈 — 비동기 전환 필요) |
| P1 | Corrections도 memvid로 통합 | memvid | 분석/검색/집계 통합 (JSONL append-only → put_and_commit 매핑 간단) |
| P2 | MUSE에 layered recall 추가 | MemPalace wake-up layers + **memvid Ask/RAG** | wake-up context 품질 향상 (※ memvid-core에 이미 `ask()` RAG 내장, 활용 검토 필요) |
| P2 | raw / distilled / policy 메모리 분리 | MemPalace drawer/closet | retrieval 정확도 향상, 토큰 예산 관리 |
| P2 | MemorySnapshot 문자 수 하드캡 + 자동 압축 | Hermes Agent | 200k char cap, progressive disclosure |
| P3 | Sponte를 snapshot + event log 병행 구조로 확장 | memvid timeline + **Replay feature** | belief 진화 추적 가능 (※ memvid-core에 이미 `start_session`/`create_checkpoint` 내장, feature만 활성화하면 됨) |
| P3 | memvid FTS에 KoreanTokenizer 통합 | GIDO KoreanTokenizer + DualPipeline | 한국어 형태소 기반 검색 정확도 향상 ("서울에서"/"서울로" 동일 검색) |
| P3 | 초성 검색 지원 (초성→단어 매핑) | GIDO Chosung 변환 | "ㄷㅇㅌ" → "대리점" 검색 가능 |
| P4 | **memvid-core Logic Mesh 활성화** (신규 구축 불필요) | memvid `logic_mesh` feature | `add_mesh_node`, `add_mesh_edge`, `follow`, `find_entity` 이미 내장. Cargo.toml에 `logic_mesh` feature 추가 + triplet 추출 활성화만으로 KG 사용 가능. 기존 설계의 `KnowledgeGraph` struct 200줄 코드 불필요 |
| P4 | URI/scope taxonomy 표준화 | 둘 다 | 검색/시각화/집계 쉬워짐 (※ 정수 인덱스 URI → 안정적 entity ID로 전환 필요) |

---

## 9. 권장 방향

| 항목 | 권장안 |
|---|---|
| 저장 엔진 | **memvid 유지** (기능의 20%만 사용 중, Logic Mesh/Ask/Replay/Doctor 미활용) |
| 기억 운영모델 | **MemPalace식 계층화/요약/관계 모델 + Hermes식 용량 관리 도입** |
| GIDO 방향 | **memvid 엔진 + Logic Mesh 활성화 + layered recall + Doctor 헬스체크** |
| 즉시 해야 할 일 | Context/Corrections memvid 통합 + InstinctStore/ErrorDB/Pattern JSONL 통합 검토 + **accept/reject stub 구현** (피드백 파이프라인 HTTP 단 끊김) |
| 중기 해야 할 일 | memvid `logic_mesh` feature 활성화, `ask()` RAG로 layered recall, Replay로 Sponte event log, raw/distilled/policy 분리, MemorySnapshot 하드캡 |
| 장기 방향 | MUSE/Sponte/Spec/Mapping을 Logic Mesh로 연결, Doctor 기반 자동 헬스체크 |

---

## 10. 결론

GIDO는 현재 **좋은 저장 엔진(memvid)을 도입했지만, 기억 운영모델은 아직 완전히 성숙하지 않은 상태**로 볼 수 있다.
MuseStore/SponteStore/FeedbackStore의 memvid 전환은 완료되었으나, ContextStore/Corrections는 JSONL 잔존 상태다.

가장 적절한 방향은 다음 조합이다.

- **memvid = 저장/검색 엔진**
- **MemPalace식 레이어/KG = 회상/구조화 전략**
- **Hermes식 용량 관리 = MemorySnapshot 하드캡 + progressive disclosure**

즉, GIDO는 memvid를 버리기보다 그 위에 더 강한 기억 운영모델을 얹는 방향으로 진화하는 것이 적절하다.

---

## 참고 근거

### GIDO 코드 근거
- `GIDO/src/muse/memvid_store.rs` — MuseStore (CRUD, get_by_scope, search)
- `GIDO/src/muse/shared_store.rs` — OnceCell 싱글톤
- `GIDO/src/muse/scope_index.rs` — ScopeIndex (HashMap 기반 인메모리)
- `GIDO/src/muse/scopes.rs` — ScopeRegistry (URI 상수 12종)
- `GIDO/src/muse/feedback.rs` — FeedbackStore + CorrectionRecord
- `GIDO/src/muse/context/store.rs` — ContextStore (JSONL, ContextSearch trait)
- `GIDO/src/muse/context/collectors.rs` — 6종 컬렉터, error learnings 풀스캔
- `GIDO/src/muse/evolve.rs` — EvolutionProposal, InstinctClusterer
- `GIDO/src/muse/generators/engine.rs` — SuggestionGenerator
- `GIDO/src/muse/memory.rs` — Session memory (key-value)
- `GIDO/src/muse/memory_provider.rs` — CompositeProvider, sync_bridge
- `GIDO/src/muse/sync.rs` — Markdown export, event_type 필터
- `GIDO/src/muse/pipeline.rs` — Instinct 생성 파이프라인
- `GIDO/src/muse/errordb/store.rs` — ErrorDB (JSONL)
- `GIDO/src/muse/storage.rs` — JsonlStorage (범용)
- `GIDO/src/commands/muse/suggest.rs` — run_suggest (observation+instinct→pattern)
- `GIDO/src/sponte/memvid_beliefs.rs` — SponteStore (snapshot 기반)
- `GIDO/src/gido_paths.rs:452,457` — memvid 파일 경로

### 외부 저장소 조사 대상
- `https://github.com/klic-awesome-code/mempalace`
- `https://github.com/memvid/memvid`
- `https://github.com/NousResearch/hermes-agent` (8-provider 분리, frozen snapshot, 문자 수 하드캡)

### 한국어 검색 설계 근거
- `docs/plans/2026-02-08-qmd-korean-search-improvement.md` — KoreanTokenizer 설계 (kiwi-rs, 초성 변환, DualPipeline)
- `docs/plans/2026-02-08-muse-phase7-qmd.md` — QMD Docker 통합, HybridSearch, RRF Fusion
- `GIDO/src/muse/search/korean_tokenizer.rs` — 구현된 한국어 토크나이저
- `GIDO/src/muse/search/dual_pipeline.rs` — 구현된 이중 파이프라인
