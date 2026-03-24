# WORKS AI (agent-harness) Code Review Report

> **날짜**: 2026-03-24
> **대상**: `/mnt/d/DEV/KLIC-Works/agent-harness/`
> **모드**: READ-ONLY (수정 없음, 리포트만)
> **리뷰어**: Sponte 3에이전트 병렬 (security-reviewer + code-reviewer + Explore)
> **참고**: 하드코딩된 API 키/시크릿은 의도된 설계 — 리뷰 제외

## 요약

| 심각도 | 건수 |
|--------|------|
| CRITICAL | 3 |
| HIGH | 10 |
| MEDIUM | 13 |
| LOW | 5 |
| **합계** | **31** |

**판정: WARNING** — CRITICAL은 테스트 부재에 집중. 보안은 이미 양호하게 방어됨.

| 차원 | 점수 | 비고 |
|------|------|------|
| 보안 | 7/10 | DOMPurify 적용, Path Traversal 방어, 서버 측 권한 검증. SSRF/권한캐시 MEDIUM만 |
| 테스트 | 3/10 | 서비스 계층 80% 커버. AI 엔진 0%, 프론트엔드 0%, chat.rs 0% |
| 성능 | 6/10 | 토큰 추정 부정확, clone() 과다, SSE 비효율 |
| 아키텍처 | 6/10 | 계층화 양호. 거대 파일 5개, API 중복, create_client 중복 |
| 코드 품질 | 5/10 | unwrap() 남용 7건, 날짜 로직 중복, shell date 사용 |
| **종합** | **5.4/10** | |

---

## 1. 보안 (Security)

### MEDIUM-01: 권한 캐시 클라이언트 사이드 변조 가능

**파일**: `src/permission.rs:97-104`
**카테고리**: Insecure Trust Boundary (CWE-602)

```rust
pub fn save(&self, profile_name: &str) -> Result<(), config::ConfigError> {
    let perms_dir = dir.join("permissions");
    fs::write(perms_dir.join(format!("{profile_name}.json")), body)?;
    // 파일 권한 설정 없음 (auth.rs는 0o600 설정하는데 여기는 누락)
}
```

`~/.config/works/permissions/{profile}.json` 수동 편집으로 `is_admin: true` 가능.

**완화 요소**: GUI(Tauri)는 `tools/mod.rs:187`에서 매번 서버 API로 실시간 권한 검증. CLI 경로만 캐시 의존.
**제안**: `save()`에 0o600 파일 권한 추가. 캐시 TTL(1시간) 도입. 장기적으로 HMAC 서명.

---

### MEDIUM-02: 아바타 URL SSRF — 도메인 매칭 우회 가능

**파일**: `src-tauri/src/commands/auth.rs:230-249`
**카테고리**: SSRF (CWE-918)

```rust
let is_internal = url.contains("klic.co.kr") || url.contains("klic.kr") || !url.starts_with("http");
let mut req = reqwest::Client::new().get(&url);
if is_internal {
    req = req.header("Authorization", format!("Bearer {}", c.token()));
}
```

`evil-klic.co.kr`이나 `klic.co.kr.evil.com`이 `contains()`를 통과 → Bearer 토큰 유출.

**완화 요소**: avatar URL은 서버 API 응답에서 제공 (공격자가 서버를 침해해야 함). 데스크톱 앱이라 SSRF 영향 범위 좁음.
**제안**: URL 파싱 기반 도메인 검증:
```rust
let parsed = url::Url::parse(&url).ok();
let is_internal = parsed.map_or(false, |u| {
    u.host_str().map_or(false, |h| h.ends_with(".klic.co.kr") || h == "klic.co.kr")
});
```

---

### LOW-01: XSS (dangerouslySetInnerHTML) — 이미 DOMPurify 방어

**파일**: `src-ui/src/App.jsx:155, 187`

```jsx
dangerouslySetInnerHTML={{ __html: DOMPurify.sanitize(content) }}
```

15행에서 `import DOMPurify from 'dompurify'` 확인. 모든 사용처에서 `sanitize()` 적용.
**잔여 위험**: DOMPurify 0-day, 피싱 링크(`<a href>` 허용). 현재 안전.

---

### LOW-02: Path Traversal (read_file) — 이미 canonicalize + 화이트리스트 방어

**파일**: `src-tauri/src/commands/files.rs:61-78`

```rust
let canonical = file_path.canonicalize()?;
let allowed = vec![std::env::temp_dir(), dirs::home_dir(), dirs::document_dir(), dirs::download_dir()];
if !allowed.iter().any(|d| canonical.starts_with(d)) {
    return Err("접근이 허용되지 않는 경로입니다".to_string());
}
```

**잔여 위험**: `home_dir()` 포함으로 `~/.ssh/` 접근 가능. 민감 디렉토리 블랙리스트 추가 고려.

---

### LOW-03: 경영지원 도구 권한 — 서버 측 검증 이미 존재

**파일**: `src-tauri/src/tools/mod.rs:187-219`

`check_tool_permission()`이 management 도구 실행 전 `/auth/user` API로 실시간 권한 검증. 개인 조회(`my_dining` 등)는 검사 건너뜀 (합리적).

---

### LOW-04: 디버그 빌드 세션 토큰 — 현재 직접 출력 없음

**파일**: `src-tauri/src/ai/monica.rs:11-16`

`debug_log!` 매크로는 `#[cfg(debug_assertions)]` 가드. 토큰이 직접 출력되는 코드 미발견.
**제안**: `MonicaSession`의 `Debug` derive를 커스텀 구현하여 token 필드 마스킹 (예방적).

---

## 2. 테스트 커버리지 (Testing)

### CRITICAL-01: AI 엔진 테스트 완전 부재

**파일**: `src-tauri/src/ai/` 전체

| 모듈 | 줄 수 | 커버리지 |
|------|-------|---------|
| monica.rs | 583 | **0%** |
| openai.rs | 568 | **0%** |
| claude.rs | 522 | **0%** |
| chat.rs | 350 | **0%** |
| context.rs | 부분 인라인 | ~30% |

SSE 스트리밍, 도구 호출 반복 루프(MAX_TOOL_ITERATIONS=5), 모드별 프롬프트 라우팅 — 모두 미검증.

**영향**: 핵심 비즈니스 로직(AI 대화)의 회귀 버그 감지 불가
**wiremock 한계**: SSE 청크 응답 모킹 불가 → 별도 테스트 하네스 필요
**제안**: tokio-test + 커스텀 SSE 목 서버 구축. chat.rs 모드별 시나리오 테스트.

---

### CRITICAL-02: 프론트엔드 테스트 완전 부재

**파일**: `src-ui/` 전체

vitest/jest 미설정. React Testing Library 미설치. E2E 프레임워크 없음.
`ChatWindow.jsx`의 로직(토큰 추정, 날짜 포맷, 파일 타입 감지, 입력 히스토리) 미검증.

**제안**: Vitest + React Testing Library 도입. `formatMessageTime`, `estimateTokens`, `detectFileType` 유닛 테스트.

---

### CRITICAL-03: useChat Hook 경쟁 조건

**파일**: `src-ui/src/hooks/useChat.js:8-40`

```javascript
const gen = ++generationRef.current;
const isStale = () => generationRef.current !== gen;
```

**재현 시나리오**:
1. 메시지 A 전송 (gen=1) → 네트워크 지연
2. 즉시 `resetChat()` 호출 → `generationRef.current++` (gen=2)
3. A 응답 도착 → `isStale()` 감지 → 콜백 무시
4. 하지만 `setIsStreaming(false)`도 호출 안 됨 → **UI가 영원히 로딩 상태**

**제안**: resetChat에서 진행 중 스트림 명시적 정리. AbortController 패턴 도입.

---

### 테스트 커버리지 현황

| 모듈 | 테스트 | 상태 |
|------|--------|------|
| CLI 파싱 | test_cli.rs | ✅ |
| 권한/가드레일/안전 | test_permission/guardrail/safety.rs | ✅ |
| 포매터/설정 | test_formatter/config.rs | ✅ |
| 결재 서비스 | test_approval*.rs | ✅ |
| 캘린더/할일/사용자/알림/계약 | test_*_service.rs | ✅ |
| 인증/HTTP | test_casdoor/transport.rs | ✅ |
| **Monica/OpenAI/Claude 엔진** | — | **❌ 0%** |
| **chat.rs (대화 루프)** | — | **❌ 0%** |
| **프론트엔드 전체** | — | **❌ 0%** |

---

## 3. 아키텍처 (Architecture)

### HIGH-01: approval.rs 거대 파일 — 2,044줄

**파일**: `src/services/approval.rs`

단일 파일에 매핑(800줄) + 디스패처 + 비즈니스 로직 + 유틸리티 혼재.

**제안**: 3파일 분할:
```
services/approval/
  mod.rs        — handle_approval_command (디스패처)
  mapping.rs    — map_approval_command (800줄 매핑)
  handlers.rs   — approve/reject/stale/stats 비즈니스 로직
```

---

### HIGH-02: cli.rs 거대 파일 — 1,696줄

**파일**: `src/cli.rs`

15개 도메인 커맨드 enum 단일 파일. `ApprovalCommands` enum만 147개 변형(222~647줄).

**제안**: `cli/mod.rs` + 도메인별 모듈:
```
cli/
  mod.rs          — Cli struct, Commands enum
  approval.rs     — ApprovalCommands (147 변형)
  todo.rs         — TodoCommands
  ...
```

---

### HIGH-03: ChatWindow.jsx 거대 컴포넌트 — 1,105줄

**파일**: `src-ui/src/components/ChatWindow.jsx`

데이터 상수(100줄) + 유틸리티 + 4개 서브컴포넌트 + 메인 컴포넌트가 한 파일.

**제안**: 5파일 분할:
```
components/chat/
  ChatWindow.jsx       — 메인 (470줄)
  StarterPrompts.jsx   — 스타터 UI (250줄)
  ContextIndicator.jsx — 토큰 사용량 (120줄)
  TypingIndicator.jsx
  promptData.js        — PROMPT_LIBRARY, WORKS_STARTERS
```

---

### HIGH-04: map_approval_command 보일러플레이트 — 800줄 반복

**파일**: `src/services/approval.rs:76-887`

60+ match arm이 동일 구조 반복.

**제안**: 헬퍼 함수로 ~500줄 축소:
```rust
fn simple_get(path: &str) -> Option<ApiCommands> {
    Some(ApiCommands::Get(ApiRequestArgs {
        path: path.to_string(), query: Vec::new(),
        headers: Vec::new(), body: None, method: None, read_only: false,
    }))
}
// 사용: ApprovalCommands::List => Ok(simple_get("/approval/undecided")),
```

---

### HIGH-05: create_client 4곳 중복

**파일**: `src/services/approval.rs:928`, `todo.rs:279`, `calendar.rs:216`, `contract.rs:115`

모든 구현이 동일:
```rust
fn create_client(cli: &Cli) -> Result<TransportClient> {
    let config = Config::load()?;
    let resolved = config.resolve_auth(cli.token.as_deref(), cli.profile.as_deref())?;
    let token = resolved.token.ok_or_else(|| anyhow!("No API token"))?;
    TransportClient::new(&resolved.base_url, &token).map_err(|e| anyhow!(e.to_string()))
}
```

**제안**: `Cli` impl 메서드로 통합 → `cli.create_client()`.

---

### HIGH-06: CLI vs Tauri API 로직 중복

CLI `services/approval.rs`의 `list_pending_approvals()`와 Tauri `tools/approval.rs`의 `execute_list()`가 동일 API를 별도 구현. 12개 도메인 모두 동일 패턴.

**제안**: `services/` 순수 API 함수를 Tauri tools에서 직접 호출.

---

## 4. 에러 처리 (Error Handling)

### HIGH-07: unwrap() panic 위험 — 7건

| 파일 | 라인 | 코드 | 위험 |
|------|------|------|------|
| `services/calendar.rs` | 86-106 | `NaiveDate::from_ymd_opt(y, m, 1).unwrap()` | `--month 0/13` → panic |
| `services/todo.rs` | 274 | `map_todo_command(command)?.unwrap()` | 새 커맨드 추가 시 panic |
| `services/approval.rs` | 1852 | `.unwrap()` | 동일 패턴 |
| `tools/approval.rs` | 145 | `org_id.unwrap()` | None → panic |
| `services/user.rs` | 362 | `sem.acquire().await.unwrap()` | Semaphore closed → panic |
| `services/todo.rs` | 911 | 동일 | 동일 |
| `services/calendar.rs` | 325 | 동일 | 동일 |

**제안**: calendar.rs는 입력 검증 추가 + `ok_or_else`. 나머지는 `expect("reason")` 또는 `ok_or_else`.

---

### HIGH-08: shell `date` 커맨드 사용 — 크로스 플랫폼 실패

**파일**: `src/services/approval.rs:963-968`, `src/guardrail.rs:183`

```rust
std::process::Command::new("date").arg("+%Y-%m-%d").output()
```

`chrono` 크레이트가 이미 의존성에 있음. Windows에서 `date` 형식 다름.

**제안**:
```rust
fn days_elapsed_from(created_at: &str) -> Option<i64> {
    let created = NaiveDate::parse_from_str(&created_at[..10], "%Y-%m-%d").ok()?;
    Some((chrono::Local::now().date_naive() - created).num_days())
}
```

---

### HIGH-09: TransportError → anyhow 변환 시 정보 손실

**파일**: `src/services/approval.rs:934-935`

```rust
TransportClient::new(&resolved.base_url, &token)
    .map_err(|err| anyhow::anyhow!(err.to_string()))  // 구조 정보 소실
```

`TransportError`는 `thiserror::Error` 구현. `.to_string()` 대신 `?` 연산자로 자동 변환 가능.

---

### HIGH-10: SettingsModal API 키 보안

**파일**: `src-ui/src/components/SettingsModal.jsx:108-127`

```javascript
if (apiKey.trim()) {
    await onSaveApiKey(provider, apiKey.trim());  // 평문 IPC 전송
    setKeyStatus(prev => ({ ...prev, [provider]: true }));
}
setApiKey('');  // 메모리에 잔존 가능 (GC 지연)
```

DevTools에서 React state 접근 가능. IPC 평문 전송.
**제안**: 최소한 state 초기화 즉시 수행. 장기적으로 암호화 저장.

---

## 5. 성능 (Performance)

### MEDIUM-03: 토큰 추정 극도로 부정확

**파일**: `src-tauri/src/ai/context.rs:3-5`

```rust
pub fn estimate_tokens(text: &str) -> usize {
    text.len() / 3
}
```

한국어: 실제 1-1.5자/토큰 → `len/3`은 약 2배 과다추정. 영문: 4-5자/토큰 → 과소평가.
**제안**: `tiktoken-rs` 도입.

---

### MEDIUM-04: SSE 스트리밍 메모리 비효율

**파일**: `src-tauri/src/ai/monica.rs:230-300`, `openai.rs:190-250`

매 청크마다 `String::from_utf8_lossy()` → String 할당, `chunk_text.clone()`, tool_calls Vec clone.

**제안**: `BytesMut` 버퍼, `String::with_capacity()` 사전 할당.

---

### MEDIUM-05: Tool Accumulator React 리렌더 오버헤드

**파일**: `src-ui/src/hooks/useChat.js:42-73`

tool 호출 10개 이상 시 매 이벤트마다 `[...toolCalls]` 전체 복사 → ToolCallCard 모두 리렌더.

**제안**: 불변 데이터 구조 또는 개별 tool 상태 관리.

---

### MEDIUM-06: 감사 로그 크기 제한 없음

**파일**: `src/guardrail.rs:141-153`

`~/.works/audit.log` 무제한 append. 로테이션 없음.

**제안**: 최대 10MB + 5 로테이션.

---

### MEDIUM-07: 날짜 범위 로직 중복

**파일**: `src/services/calendar.rs:82-108`

`this_month()`와 `next_month()` 월 경계 계산 동일.

**제안**: `fn month_range(y: i32, m: u32) -> Result<(NaiveDate, NaiveDate)>` 추출.

---

### MEDIUM-08: 파일 타입 감지 Rust/JS 중복

**파일**: `src-tauri/src/commands/files.rs:97-107` + `src-ui/src/components/ChatWindow.jsx:616-627`

독립 관리 → 드리프트 위험.

**제안**: Rust 측을 source of truth로. Tauri command로 JS에서 호출.

---

### MEDIUM-09: reqwest "blocking" feature 불필요

**파일**: `Cargo.toml:21`

`blocking` 미사용. `oauth2`의 `reqwest-blocking`이 별도 선언.

**제안**: `blocking` 제거 후 빌드 테스트. 바이너리 크기 감소.

---

### MEDIUM-10: body_json mutation 타입 미검증

**파일**: `src/services/approval.rs:1778-1823`

```rust
let mut body_json: serde_json::Value = serde_json::from_str(body_str)?;
body_json["approvalLine"] = ...;  // Object 아니면 무시됨
```

**제안**: `if !body_json.is_object() { bail!("body는 JSON 객체여야 합니다") }`.

---

### MEDIUM-11: contextWindow 하드코딩

**파일**: `src-tauri/src/ai/monica.rs:81`

모델별 컨텍스트 윈도우 기본값 200,000 고정.

**제안**: 모델별 매핑 테이블.

---

### MEDIUM-12: system prompt format!() 비효율

**파일**: `src-tauri/src/commands/chat.rs:85-120`

매 대화마다 ~2000자 시스템 프롬프트를 `format!()` 재생성. 도메인 매핑 상수화 가능.

---

### MEDIUM-13: 렌더 스코프 상수 재생성

**파일**: `src-ui/src/components/ChatWindow.jsx:195`

`PERSON_PROMPTS` 객체가 `StarterPrompts` 내부에서 매 렌더마다 재생성.

**제안**: 모듈 스코프로 이동.

---

## 6. 경미한 이슈 (Low)

### LOW-05: approval.rs "stanby" 오타 가능성

**파일**: `src/services/approval.rs:136, 485`

```rust
path: "/approval/stanby".to_string(),   // standby?
```

백엔드 API 경로가 `stanby`이면 정상. 아니면 404.

---

## 7. 아키텍처 강점

- **Workspace 구조**: CLI crate를 Tauri가 `agent-harness = { path = ".." }`로 재사용
- **TransportClient**: `Arc<str>` zero-copy, Bearer 자동 주입, 헤더 화이트리스트, bytes→JSON 직접 파싱
- **계층 분리**: `services/`(순수 async) / `cli.rs`(선언적) / `main.rs`(얇은 디스패치)
- **안전 모듈**: `safety.rs`(프로토콜 수준) + `guardrail.rs`(비즈니스 규칙) 계층적 분리
- **보안**: DOMPurify, Path Traversal 방어, 서버 측 권한 검증 — 기본기 양호
- **15개 테스트**: 서비스 계층 핵심 기능 wiremock 커버

---

## 8. 파일별 상세

### safety.rs — CLI 입력 안전 검사
HTTP 메서드별 사용자 확인 정책. `SafetyPolicy::enforce()` — POST/PUT/DELETE는 `-y` 또는 대화형 모드 필요.

### guardrail.rs — AI/결재 가드레일
자기결재 방지, 결재선 우회 방지, 금액 기반 경고. 감사 로그 기록.

### pathing.rs — API URL 정규화
`/api/v1/` 접두사 정규화. 상대경로 → 절대경로 변환.

### feed.rs — 알림 폴링
60초 간격 `tokio::time::interval`. spawn 격리로 panic 안전. 오류 무시(silent skip).

### engine.rs — AiEngine trait
`send_message`, `model_name`, `max_context_tokens`. `as_any()` downcast. 깔끔한 추상화.

### types.rs — AI 메시지 타입
`Message`, `ToolCall`, `StreamChunk`, `AiResponse`. Serde derive. Role이 String (enum 가능).

### ModelSelector.jsx — 모델 선택
마운트 1회만 모델 목록 로드. 런타임 변경 미반영 (폴링 없음).

### SettingsModal.jsx — 설정
API 키 입력 → IPC 저장. 평문 state. 키 저장 후 `setApiKey('')`.

---

## 9. 권장 액션 플랜

### Phase 1 — 안정성 (즉시, 1-2일)
1. `calendar.rs` unwrap → 입력 검증 + `ok_or_else` (사용자 입력 panic 방지)
2. `approval.rs` `days_elapsed_from` → `chrono` 교체 (크로스 플랫폼)
3. `guardrail.rs` shell `date` → `chrono::Local::now()` 교체
4. `todo.rs:274`, `approval.rs:1852` unwrap → `ok_or_else`

### Phase 2 — 테스트 (2-3주)
1. AI 엔진 테스트 하네스 구축 (SSE 목 서버)
2. chat.rs 모드별 시나리오 테스트
3. Vitest + React Testing Library 프론트엔드 테스트 도입
4. useChat 경쟁 조건 수정 + 테스트

### Phase 3 — 리팩토링 (2-3주)
1. `approval.rs` 3파일 분할
2. `cli.rs` 도메인별 분할
3. `ChatWindow.jsx` 5파일 분할
4. `create_client` 공통화
5. `map_approval_command` 헬퍼 추출 (~500줄 축소)

### Phase 4 — 성능 (1주)
1. `estimate_tokens()` → tiktoken 도입
2. SSE String 버퍼링 최적화
3. `reqwest` blocking feature 제거
