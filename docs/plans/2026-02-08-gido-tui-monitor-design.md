# GIDO TUI & Web Observability - Refined Design

> **GIDO Monitor: 실시간 프로젝트 관제탑 (TUI + Web)**
> 버전: 2.0.0 | 작성일: 2026-02-08 | 원본: GIDO_TUI_Master_Plan.md

## 1. 개요

**GIDO Monitor**는 GIDO CLI의 실행 상태와 프로젝트 무결성을 실시간으로 가시화하는 관제 도구입니다. **Spec-Code-Test 동기화 현황**과 **시스템 건전성(Health)**을 직관적으로 확인하는 데 집중합니다.

### 1.1 핵심 목표

1. **Spec-Code-Test 3축 추적**: 스펙 정의율, 코드 구현율, 테스트 검증율을 실시간 추적
2. **작업 흐름 모니터링**: 빌드/테스트/분석 상태와 태스크 진행 현황 확인
3. **이중 인터페이스**: TUI(개발 중 즉시 확인) + Web(팀 공유 대시보드)

### 1.2 원본 플랜 대비 주요 변경사항

| 항목 | 원본 | 변경 | 이유 |
|------|------|------|------|
| 이벤트 저장 | `activity.jsonl` 신규 | MUSE `observations.jsonl` 재사용 | 기존 `JsonlStorage<T>` 인프라 활용, 중복 방지 |
| 이벤트 버스 | `SystemBus` 신규 | `tokio::sync::watch` 채널 | 단일 프로세스에서 과도한 추상화 불필요 |
| Task 파서 | `nom` | 정규식 기반 | 마크다운 체크리스트에 nom은 오버엔지니어링 |
| Code Analysis | Tree-sitter 신규 통합 | 기존 모듈 연결만 | `analyzers/treesitter.rs` 이미 존재 |
| Dependency Graph | 실시간 노드 점멸 | 후순위 (v2) | 핵심 가치 대비 구현 비용 과다 |
| Implementation 패널 | Spec + Code 2축 | Spec + Code + Test 3축 | 테스트 검증율도 핵심 지표 |
| 네비게이션 | 숫자키 + TAB | 하이브리드 (숫자키 + j/k + TAB) | 개발자 친화적 vim 스타일 추가 |

---

## 2. 아키텍처

### 2.1 프로세스 모델: 단일 프로세스

`gido monitor` 실행 시 하나의 tokio 런타임에서 3개 태스크가 동시 실행됩니다.

```mermaid
graph TD
    subgraph "Single Process (gido monitor)"
        subgraph "Event Collector Task"
            FileWatcher["File Watcher (notify)"]
            MuseTail["MUSE observations.jsonl Tailing"]
            CmdRunner["Build/Test Runner"]
        end

        subgraph "Shared State"
            PS["ProjectState (Arc<RwLock>)"]
            WatchCh["tokio::watch Channel"]
        end

        subgraph "Render Tasks"
            TUI["TUI Render Loop (ratatui)"]
            Axum["Axum Web Server"]
            SSE["SSE Stream"]
        end

        FileWatcher -->|Write| PS
        MuseTail -->|Write| PS
        CmdRunner -->|Write| PS
        PS -->|Notify| WatchCh
        WatchCh -->|Read| TUI
        WatchCh -->|Read| SSE
        Axum -->|REST| PS
        Axum -->|Stream| SSE
    end
```

### 2.2 데이터 흐름

1. **이벤트 수집기**가 파일 변경/빌드 결과/MUSE 관측을 감지
2. `ProjectState`에 기록 (단일 Writer)
3. `tokio::watch` 채널로 변경 알림 전파
4. **TUI**와 **SSE 스트림**이 각각 독립적으로 읽어서 표시 (다수 Reader)

### 2.3 MUSE 통합

별도의 `activity.jsonl`을 만들지 않습니다. MUSE의 기존 인프라를 확장합니다:

- **저장소**: `JsonlStorage<Observation>` (`.gido/muse/observations.jsonl`)
- **이벤트 타입 확장**: 기존 MUSE 카테고리에 `Build`, `Test`, `FileChange` 추가
- **테일링**: 이벤트 수집기가 `observations.jsonl`을 실시간 테일링하여 Activity Log 패널에 표시

---

## 3. TUI 설계

### 3.1 명령어

```bash
gido monitor           # TUI 대시보드 시작 (기본)
gido monitor --no-web  # TUI만 실행 (웹서버 비활성)
gido tui               # alias
```

### 3.2 메인 레이아웃 (Dashboard View)

```
+---------------------------------------------------------------+
|  GIDO Monitor: KLIC-SpecDriven  [main]  ⏱ 45m  🔵 Stable     |  ← Header
+-----------------------+---------------------------------------+
| [1] Implementation    |  [2] Tasks                            |
|                       |                                       |
| Spec: 65% [######--] |  ▶ [WIP] JWT Token Issue               |
| Code: 92% [########] |    ↳ G-SFR-AUTH-001 · auth/jwt.rs     |
| Test: 80% [######--] |  ○ [WAIT] Profile API                  |
|                       |    ↳ Blocked by: Auth                 |
| ─── By Tier ───────  |  ✓ [DONE] User Registration            |
| MVP:  12/15 (80%)    |                                       |
| Core:  5/10 (50%)    |                                       |
+-----------------------+---------------------------------------+
| [3] Health            |  [4] Activity Log                     |
|                       |                                       |
| Build: ✓ PASS (2m)   | 21:42 [Spec] Created 'User Profile'   |
| Tests: 124/125       | 21:42 [Code] fmt fixed                |
| Clippy: 0 warn       | 21:41 [Test] auth::tests FAIL         |
| Panics: None         | 21:40 [Sys]  Monitor started          |
+-----------------------+---------------------------------------+
| 1-4:패널  j/k:스크롤  TAB:순환  d:상세뷰  q:종료            |
+---------------------------------------------------------------+
```

### 3.3 패널 상세

**[1] Implementation 패널:**
- Spec 완료율: `.gido/specs/` 파싱 → Draft/Implemented/Verified 비율
- Code 동기화율: `gido analyze gap` 결과 → Spec 대비 코드 구현 비율
- Test 통과율: `cargo test` 결과 → 전체 대비 통과 비율
- Tier별 분류: MVP/Core/Product/RFP 각각의 달성률

**[2] Tasks 패널:**
- TASKS.md 파싱 결과를 계층적으로 표시
- 상태 아이콘: `▶` WIP, `○` WAIT (blocked), `✓` DONE
- Spec 참조: `spec_ref` 필드로 EARS 스펙 ID 연결
- 블로킹 관계: `blocked_by` 태스크 표시

**[3] Health 패널:**
- 빌드 상태: `cargo check` / `cargo build` 결과
- 테스트 결과: 통과/실패/전체 수
- Lint: `cargo clippy` 경고 수
- Panic: 최근 panic 발생 여부

**[4] Activity Log 패널:**
- MUSE `observations.jsonl` 실시간 테일링
- 카테고리별 색상 구분 (Spec=cyan, Code=green, Test=yellow, Sys=white)
- SPACE로 일시정지/재개

### 3.4 상세 뷰 (d 키)

포커스된 패널을 전체 화면으로 확대합니다:
- `d` 키: 현재 포커스 패널 → 전체화면
- `ESC`: 대시보드 복귀

### 3.5 키보드 네비게이션 (하이브리드)

| 키 | 동작 |
|----|------|
| `1`-`4` | 해당 패널에 포커스 |
| `j` / `k` | 포커스 패널 내 리스트 스크롤 (아래/위) |
| `TAB` | 다음 패널로 순환 |
| `d` | 상세 뷰 (전체화면) |
| `ESC` | 상세 뷰 → 대시보드 복귀 |
| `SPACE` | Activity Log 일시정지/재개 |
| `r` | 수동 새로고침 (강제 재분석) |
| `q` | 종료 |

---

## 4. Enhanced Task Tree

### 4.1 TASKS.md 형식

```markdown
# Phase 1: Auth (P1)
  - [ ] JWT 구현 (P1-T1)
    - [ ] 토큰 생성 (P1-T1-S1)
    - [x] 토큰 검증 (P1-T1-S2)
    spec_ref: G-SFR-AUTH-001
  - [ ] OAuth 연동 (P1-T2)
    blocked_by: P1-T1
```

### 4.2 파서 전략

정규식 기반 마크다운 파서 (nom 미사용):
- `#` 레벨로 Phase 구분
- 들여쓰기 깊이로 계층 결정
- `- [ ]` / `- [x]` 체크박스로 상태 파싱
- `(P1-T1-S1)` 패턴으로 ID 추출
- `spec_ref:`, `blocked_by:` 메타데이터 파싱

### 4.3 데이터 모델

```rust
struct TaskNode {
    id: String,                    // "P1-T1-S1"
    title: String,
    status: TaskStatus,            // Pending | InProgress | Done
    depth: usize,                  // 들여쓰기 레벨
    spec_ref: Option<String>,      // "G-SFR-AUTH-001"
    blocked_by: Vec<String>,       // ["P1-T1"]
    children: Vec<TaskNode>,
}

enum TaskStatus {
    Pending,      // - [ ] (선행 조건 충족)
    InProgress,   // - [>] 또는 수동 마킹
    Blocked,      // - [ ] + blocked_by 미완료
    Done,         // - [x]
}
```

### 4.4 DAG 분석 (petgraph)

- `blocked_by` 관계를 방향 그래프로 모델링
- 토폴로지 정렬 → "다음에 실행 가능한 태스크" 자동 하이라이트
- 순환 의존성 감지 시 경고 표시
- TUI에서 Blocked 태스크는 Dim 스타일로 표시

### 4.5 Spec ↔ Task 자동 매핑

- `spec_ref: G-SFR-AUTH-001`이 있는 태스크들을 집계
- 해당 스펙의 달성률 = (Done 태스크 수 / 전체 태스크 수) × 100%
- Implementation 패널의 Spec 완료율에 자동 반영

---

## 5. Web Dashboard Live Mode

### 5.1 SSE 엔드포인트

```
GET /api/events/stream
Content-Type: text/event-stream
```

`ProjectState` 변경 시 tokio `watch` 채널 → SSE 이벤트로 변환:

```
event: state_update
data: {"spec_completion": 65, "code_sync": 92, "test_pass": 80, "build": "pass"}

event: activity
data: {"ts": "...", "category": "Test", "msg": "auth::tests FAIL"}
```

### 5.2 React 클라이언트

- `EventSource` 네이티브 API로 SSE 수신
- 기존 React Query 폴링과 병행 (SSE 실패 시 폴백)
- Live Status Bar: 상단에 안정/불안정 상태 + 연결 상태 표시
- Activity Stream: 사이드바에 실시간 로그 스트리밍

### 5.3 후순위 (v2)

- Visual Dependency Graph (D3/Cytoscape 실시간 노드 점멸)
- WebSocket 양방향 통신 (현재는 SSE 단방향으로 충분)

---

## 6. 데이터 소스 연동

### 6.1 이벤트 수집기 (Event Collector)

| 소스 | 트리거 | 갱신 대상 |
|------|--------|-----------|
| `notify` (`.gido/specs/*.md`) | 스펙 파일 변경 | Spec 진행률 재계산 |
| `notify` (`src/**`) | 소스 변경 | Code 동기화율 재계산 |
| `notify` (`TASKS.md`) | 태스크 변경 | Task 목록 갱신 |
| `std::process` (`cargo check`) | 주기적 (30초) | Build 상태 |
| `std::process` (`cargo test`) | 수동 (`r` 키) | Test 결과 |
| MUSE `observations.jsonl` | 테일링 | Activity Log |

### 6.2 ProjectState 구조

```rust
struct ProjectState {
    // Implementation
    spec_completion: f64,      // 스펙 완료율 (%)
    code_sync: f64,            // 코드 동기화율 (%)
    test_pass_rate: f64,       // 테스트 통과율 (%)
    tier_stats: HashMap<Tier, TierStat>,

    // Tasks
    tasks: Vec<TaskNode>,
    task_dag: petgraph::Graph<String, ()>,

    // Health
    build_status: BuildStatus,
    test_results: TestResults,
    clippy_warnings: usize,
    last_panic: Option<String>,

    // Activity
    recent_activities: VecDeque<Activity>,  // 최근 100개 유지

    // Meta
    project_name: String,
    branch: String,
    uptime: Duration,
    overall_status: ProjectStatus,  // Stable | Unstable | Building
}
```

---

## 7. 기술 스택

| 영역 | 기술 | 상태 |
|------|------|------|
| TUI Framework | `ratatui` 0.29 + `crossterm` | **신규 추가** |
| Tree Widget | `tui-tree-widget` | **신규 추가** |
| DAG | `petgraph` | **신규 추가** |
| Task Parser | 정규식 + `String` 처리 | **신규 (nom 대체)** |
| Async | `tokio` (full) | 기존 |
| File Watch | `notify` 6.1 | 기존 |
| Web Stream | `axum::response::Sse` | 기존 Axum 확장 |
| Code Analysis | `tree-sitter` + `syn` | 기존 연결만 |
| 이벤트 저장 | MUSE `JsonlStorage<T>` | 기존 확장 |

**신규 Cargo 의존성 (4개):**
```toml
ratatui = "0.29"
crossterm = "0.28"
petgraph = "0.6"
tui-tree-widget = "0.22"
```

---

## 8. 구현 로드맵

### Phase 1: TUI Foundation (기반)
- [ ] `ratatui` + `crossterm` 의존성 추가
- [ ] `ProjectState` 구조체 정의 + `Arc<RwLock>` 래핑
- [ ] 4패널 레이아웃 렌더링 (더미 데이터)
- [ ] 키보드 입력 처리 (숫자키, j/k, TAB, d, ESC, q)
- [ ] `gido monitor` CLI 명령어 등록 (clap)
- [ ] TUI 렌더 루프 (16fps 틱)

### Phase 2: 데이터 연결
- [ ] MUSE `observations.jsonl` 테일링 → Activity Log 패널
- [ ] `.gido/specs/` 파싱 → Spec 진행률 (기존 `spec validate` 재사용)
- [ ] `cargo check/test` 결과 캡처 → Health 패널
- [ ] `notify` 파일 감시 → 변경 시 `ProjectState` 자동 갱신
- [ ] `tokio::sync::watch` 채널로 변경 알림

### Phase 3: Task Engine
- [ ] TASKS.md 정규식 파서 (계층 + `blocked_by` + `spec_ref`)
- [ ] `TaskNode` 트리 구축
- [ ] `petgraph` DAG + 토폴로지 정렬
- [ ] Spec ↔ Task 자동 매핑 → 스펙 달성률 계산
- [ ] Task 패널 상세뷰 (`tui-tree-widget`)

### Phase 4: Web Live Mode
- [ ] Axum SSE 엔드포인트 (`/api/events/stream`)
- [ ] `tokio::watch` → SSE 스트림 변환
- [ ] React `EventSource` 클라이언트
- [ ] Live Status Bar 컴포넌트
- [ ] Activity Stream 사이드바

### Phase 5: 통합 & 폴리싱
- [ ] 기존 Tree-sitter 분석기 → `ProjectState` Code Sync 연결
- [ ] `gido analyze gap` 결과 → Implementation 패널 자동 반영
- [ ] Tier별 (MVP/Core/Product/RFP) 달성률 계산
- [ ] 에러 처리 + graceful degradation
- [ ] 상세뷰(d키) 전체화면 모드 완성

---

## 9. 위험 요소 & 완화 전략

### 9.1 TUI + Axum 터미널 충돌
- **위험**: ratatui raw mode가 터미널을 점유하면 Axum 로그가 화면을 깨뜨림
- **완화**: Axum 로그를 `web.log` 파일로 리다이렉트, TUI에서만 stdout 사용

### 9.2 ProjectState 잠금 경합
- **위험**: `RwLock` 동시 접근 시 성능 저하
- **완화**: 쓰기는 이벤트 수집기 1개만, 읽기는 TUI/Web 독립 → `RwLock`이 이상적 (다수 읽기, 소수 쓰기)

### 9.3 TASKS.md 비표준 형식
- **위험**: 사용자마다 작성 형식이 다를 수 있음
- **완화**: 최소 형식 규약 정의 + 파싱 실패 시 graceful fallback (단순 텍스트 표시)

### 9.4 빌드 명령 실행 비용
- **위험**: `cargo test`가 무겁고 느림, 주기적 실행 시 시스템 부하
- **완화**: `cargo test`는 수동(`r` 키)으로만, `cargo check`는 30초 주기로 제한

---

## 10. 원본 플랜과의 대조표

| 섹션 | 원본 (v1.3.0) | 정제 (v2.0.0) | 판정 |
|------|---------------|---------------|------|
| 아키텍처 | SystemBus + activity.jsonl | watch 채널 + MUSE 재사용 | 단순화 |
| TUI Layout | 2축 (Spec/Code) | 3축 (Spec/Code/Test) | 확장 |
| 네비게이션 | 숫자 + TAB | 하이브리드 (숫자 + vim + TAB) | 개선 |
| Task 파서 | nom | 정규식 | 단순화 |
| DAG | petgraph | petgraph | 유지 |
| Code Analysis | Tree-sitter 신규 | 기존 모듈 연결 | 기존 활용 |
| Web Live | SSE + Dep Graph | SSE만 (Graph 후순위) | 스코프 축소 |
| 로드맵 | 3주 (3 Phase) | 5 Phase (시간 제거) | 현실적 |
