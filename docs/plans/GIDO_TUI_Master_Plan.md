# GIDO TUI & Web Observability Master Plan

> **GIDO Monitor: 실시간 프로젝트 관제탑 (TUI + Web)**
> 버전: 1.3.0 | 작성일: 2026-02-08 | 수정: 2026-02-08

## 1. 개요

**GIDO Monitor**는 GIDO CLI의 "실행 상태"와 "프로젝트 무결성"을 실시간으로 가시화하는 핵심 관제/디버깅 도구입니다. 복잡한 에이전트의 생각을 보여주는 것보다, **현재 개발 진행 상황(Spec vs Code)**과 **시스템 건전성(Health)**을 직관적으로 확인하는 데 집중합니다.

### 1.1 핵심 목표
1.  **Spec-Code 동기화 가시화**: 정의된 스펙(EARS)이 얼마나 코드로 구현되었는지(`Implemented`), 테스트는 통과했는지(`Verified`) 실시간 추적.
2.  **작업 흐름 모니터링**: 현재 수행 중인 작업(빌드, 테스트, 분석, 코드생성)의 상태와 리소스 점유율 확인.
3.  **이중 인터페이스**:
    *   **TUI (GIDO Console)**: 개발 중 터미널에서 즉시 확인하는 가벼운 대시보드.
    *   **Web (GIDO Board)**: 팀 전체가 프로젝트 현황을 공유하는 상세 대시보드.

---

## 2. 아키텍처

```mermaid
graph TD
    subgraph "Core System"
        SpecEngine[Spec Engine]
        CodeAnalyzer[Code Analyzer]
        TestRunner[Test Runner]
        
        SystemBus{System Event Bus}
        
        SpecEngine -->|Spec Change| SystemBus
        CodeAnalyzer -->|Sync Status| SystemBus
        TestRunner -->|Test Result| SystemBus
    end

    subgraph "Data Layer"
        StateDB["Project State (Arc<RwLock>)"]
        ActivityLog["activity.jsonl"]
        
        SystemBus -->|Update| StateDB
        SystemBus -->|Append| ActivityLog
    end

    subgraph "Monitor Layer"
        TUI["GIDO TUI (Ratatui)"]
        WebServer["Axum Web Server"]
        WebUI["React Dashboard"]
        
        StateDB -->|Poll/Watch| TUI
        StateDB -->|Read| WebServer
        WebServer -->|SSE| WebUI
    end
```

---

## 3. 기능 명세

### 3.1 GIDO TUI (Terminal UI)

명령어: `gido monitor` (alias: `gido tui`)

**메인 레이아웃 (Dashboard View):**
```
+---------------------------------------------------------------+
|  GIDO Project: KLIC-SpecDriven   [Branch: main]     Runs: 45m |
+-----------------------+---------------------------------------+
| [1] Implementation    |  [2] Active Tasks (TASKS.md)          |
|                       |                                       |
| Spec Completion: 65%  | > [In Prog] Auth: JWT Token Issue     |
| [######----]          |   - Ref: G-SFR-AUTH-001               |
|                       |   - File: src/auth/jwt.rs             |
| Code Sync: 92%        |                                       |
| [#########-]          | > [Waiting] User: Profile API         |
|                       |   - Blocked by: Auth                  |
+-----------------------+---------------------------------------+
| [3] System Health     |  [4] Recent Activities                |
|                       |                                       |
| Build: PASS (2m ago)  | 21:42:10 [Spec] Created 'User Profile'|
| Tests: 124/125 PASS   | 21:42:05 [Code] Formatting fixed      |
| Lints: 0 Errors       | 21:41:50 [Test] auth::tests failed    |
| Panic: None           | 21:40:00 [Sys]  GIDO Server Started   |
+-----------------------+---------------------------------------+
| <TAB>: View Switch   <SPACE>: Pause Log   <q>: Quit           |
+---------------------------------------------------------------+
```

**상세 뷰 (Detail Views):**
1.  **Spec View (`1`)**:
    *   스펙 파일 목록과 각 스펙의 구현 상태(`Draft` -> `Implemented` -> `Verified`).
    *   `gido spec validate` 실시간 결과 표시.
2.  **Task View (`2`)**:
    *   `TASKS.md` 파싱 결과 (간트 차트 형태).
    *   현재 작업 중인 태스크 하이라이트.
3.  **Health View (`3`)**:
    *   `cargo check`, `cargo test` 결과 실시간 반영.
    *   실패한 테스트 케이스 목록 및 에러 로그.

### 3.2 Web Dashboard (Live Mode)

기존 정적 웹 대시보드에 **실시간 관제 기능** 추가.

*   **Live Status Bar**: 상단에 현재 프로젝트 상태(안정/불안정, 작업중) 표시.
*   **Activity Stream**: 우측 사이드바에 시스템 로그 실시간 스트리밍.
*   **Visual Dependency Graph**: 스펙-코드-테스트 간의 연결 관계를 실시간으로 시각화 (코드 수정 시 관련 노드 점멸).

### 3.3 Enhanced Task Tree (GANTT & DAG)

`simple-claude-board`의 단순한 2단계(Phase -> Task) 구조를 넘어, 복잡한 프로젝트를 표현할 수 있는 **무한 계층 및 의존성 그래프**를 지원합니다.

*   **Multi-Level Nesting**:
    *   `Phase` -> `Epic` -> `Story` -> `Task` -> `Subtask` 등 자유로운 계층 구조 지원.
    *   `TASKS.md`의 들여쓰기(Indentation) 또는 ID 체계(`P1-T1-S1`)를 파싱하여 트리 구성.
*   **Smart DAG Visualization**:
    *   `blocked_by` 필드를 분석하여 단순 리스트가 아닌 **선후 관계가 명시된 그래프**로 표현.
    *   TUI에서 `Wait` 상태인 태스크(선행 작업 미완료)는 회색(Dim) 처리하여 시각적 구분.
*   **Auto-Sync with Spec**:
    *   EARS 스펙(`G-SFR-001`)을 태스크의 상위 노드로 자동 매핑.
    *   스펙 구현 시 하위 태스크들의 진행률을 집계하여 스펙 달성률(`65%`) 자동 계산.

### 3.4 Multi-Language Code Analysis (Tree-sitter)

사용자의 지적대로 언어마다 문법 구조가 다르므로, **Tree-sitter**를 활용한 다중 언어 파서를 적용하여 프로젝트 내 모든 코드를 분석합니다.

*   **Unified AST Interface**:
    *   Rust (`impl`), Python (`class`), TypeScript (`interface`) 등 언어별 구현체를 공통된 `CodeEntity` 구조체로 변환.
    *   TUI에서는 언어와 무관하게 "구현됨(Implemented)" 상태를 통일된 뷰로 제공.
*   **Language Support**:
    *   **Backend**: Rust (`.rs`), Go (`.go`), Java (`.java`)
    *   **Frontend**: TypeScript (`.ts`, `.tsx`), JavaScript (`.js`)
    *   **Script**: Python (`.py`), Shell (`.sh`)
*   **Sync Logic**:
    *   스펙의 `Component: Auth`가 정의되면, 각 언어 파서가 해당 컴포넌트의 존재 여부를 패턴 매칭으로 확인.
    *   (예: Rust는 `mod auth`, Class는 `class Auth`)

---

## 4. 데이터 소스 및 연동

### 4.1 상태 추적 대상
TUI가 모니터링해야 할 핵심 데이터 소스:

1.  **File System Events (`notify`)**:
    *   `src/**/*.rs` 등 소스 변경 -> **Code Analysis (Tree-sitter)** 트리거.
    *   `.gido/specs/*.md` 변경 -> **Spec Validation** 상태 갱신.
    *   `TASKS.md` 변경 -> **Task List** 갱신.
2.  **Command Outputs (`std::process`)**:
    *   `cargo build/test` (Rust), `npm run build` (TS) 등 언어별 빌드 명령 실행 및 결과 캡처.
3.  **Internal State (`GidoState`)**:
    *   GIDO CLI가 메모리에 들고 있는 현재 컨텍스트 정보.

### 4.2 로그 포맷 (`activity.jsonl`)
```json
{"ts": "2026-02-08T21:42:00Z", "level": "INFO", "category": "Spec", "msg": "Parsed 15 specs", "data": {"valid": 15, "invalid": 0}}
{"ts": "2026-02-08T21:42:05Z", "level": "WARN", "category": "Test", "msg": "Test failed: auth::tests::login", "data": {"file": "src/auth.rs", "line": 45}}
```

---

## 5. 구현 로드맵

### Phase 1: TUI 기본기 (Foundation) - 1주차
*   [ ] `ratatui` 레이아웃 엔진 적용 (Dashboard, List, Gauge 위젯).
*   [ ] `App` 상태 관리 (Spec 진행률, 최근 로그 리스트).
*   [ ] `activity.jsonl` 파일 테일링(Tailing) 구현.

### Phase 2: Spec & Task 연동 (Workflow) - 2주차
*   [ ] `.gido/specs/` 폴더 파싱하여 스펙 목록 및 상태 표시.
*   [ ] `TASKS.md` 파서 연동하여 작업 목록 시각화.
*   [ ] 파일 변경 감지(`notify`) 후 UI 자동 갱신.

### Phase 2.5: Enhanced Task Engine - 2.5주차
*   [ ] `nom` 기반의 고도화된 `TASKS.md` 파서 (Nested Task 지원).
*   [ ] DAG 알고리즘(Topological Sort) 구현하여 태스크 순서 최적화.
*   [ ] Spec <-> Task 자동 매핑 로직 구현.

### Phase 3: Polyglot Analysis (Integration) - 3주차
*   [ ] `tree-sitter` 기반의 다중 언어 파서 모듈 통합.
*   [ ] 언어별 빌드/테스트 러너 (`cargo`, `npm`, `pytest` 등) 추상화.
*   [ ] 웹 대시보드용 SSE 서버 연동.

---

## 6. 기술 스택

*   **UI**: `ratatui` (Rust TUI Standard) + `tui-tree-widget`
*   **Parser**: `nom` (Task), `tree-sitter` (Code)
*   **Graph**: `petgraph` (DAG analysis)
*   **Async**: `tokio` (Event Loop)
*   **File Watch**: `notify` (Real-time update)
*   **Web Stream**: `axum` + `SSE`
