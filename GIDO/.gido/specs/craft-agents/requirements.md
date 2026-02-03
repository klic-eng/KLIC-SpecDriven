# Craft Agents OSS - GIDO Requirements Specification

**Version**: 0.3.1
**Date**: 2026-02-03
**Status**: REVERSE-ENGINEERED (역공학 추출)

---

## Executive Summary

Craft Agents는 Claude Agent SDK 기반의 AI 에이전트 데스크톱 애플리케이션입니다.
이 문서는 기존 코드베이스에서 역공학으로 추출한 GIDO 스펙입니다.

### 총 요구사항 현황

| 패키지 | 요구사항 수 | MVP | Core | Product |
|--------|------------|-----|------|---------|
| @craft-agent/core | 34 | 26 | 7 | 1 |
| @craft-agent/shared/agent | 30+ | 8 | 18 | 4 |
| @craft-agent/shared/auth | 19 | 5 | 9 | 5 |
| @craft-agent/shared/mcp | 14 | 7 | 7 | 0 |
| @craft-agent/ui | 61 | 15 | 35 | 11 |
| @craft-agent/electron | 61 | 35 | 18 | 8 |
| **Total** | **219+** | **96** | **94** | **29** |

---

## 1. Core Package (@craft-agent/core)

### 1.1 Type Definitions: Workspace (G-COR-TYP-WS)

#### G-COR-TYP-WS-001 [MVP] [MUST]
Workspace 타입은 고유 식별자와 메타데이터를 포함해야 한다.
- `id: string` - 고유 워크스페이스 ID
- `name: string` - 사용자 정의 이름
- `rootPath: string` - 워크스페이스 폴더 절대 경로
- `createdAt: number` - 생성 타임스탬프
- `mcpUrl?: string` - MCP 서버 URL (선택)

#### G-COR-TYP-WS-002 [MVP] [MUST]
McpAuthType은 MCP 서버 인증 방식을 정의한다.
- `'workspace_oauth'` | `'workspace_bearer'` | `'public'`

#### G-COR-TYP-WS-003 [MVP] [MUST]
AuthType은 API 설정 인증 방식을 정의한다.
- `'api_key'` | `'oauth_token'`

### 1.2 Type Definitions: Session (G-COR-TYP-SES)

#### G-COR-TYP-SES-001 [MVP] [MUST]
Session은 대화 범위를 나타내는 기본 격리 단위이다.
- `id: string` - 고유 세션 ID
- `sdkSessionId?: string` - SDK 세션 ID (첫 메시지 후 캡처)
- `workspaceId: string` - 소속 워크스페이스
- `status?: SessionStatus` - 워크플로우 상태

#### G-COR-TYP-SES-002 [MVP] [MUST]
SessionStatus는 워크플로우 상태를 추적한다.
- `'todo'` | `'in_progress'` | `'needs_review'` | `'done'` | `'cancelled'`

### 1.3 Type Definitions: Message (G-COR-TYP-MSG)

#### G-COR-TYP-MSG-001 [MVP] [MUST]
MessageRole은 메시지 분류를 정의한다.
- `'user'` | `'assistant'` | `'tool'` | `'error'` | `'status'` | `'info'` | `'warning'` | `'plan'` | `'auth-request'`

#### G-COR-TYP-MSG-002 [MVP] [MUST]
ToolStatus는 도구 실행 라이프사이클을 추적한다.
- `'pending'` | `'executing'` | `'completed'` | `'error'` | `'backgrounded'`

### 1.4 Type Definitions: Events (G-COR-TYP-EVT)

#### G-COR-TYP-EVT-001 [MVP] [MUST]
AgentEvent는 에이전트 실행 중 발생하는 모든 이벤트의 union 타입이다.
- Status: `status`, `info`, `error`
- Streaming: `text_delta`, `text_complete`
- Tools: `tool_start`, `tool_result`
- Permissions: `permission_request`, `typed_error`
- Completion: `complete`

### 1.5 Utilities (G-COR-UTL)

#### G-COR-UTL-PATH-001 [MVP] [MUST]
`normalizePath()` - 크로스 플랫폼 경로 정규화 (백슬래시 → 슬래시)

#### G-COR-UTL-PATH-002 [MVP] [MUST]
`pathStartsWith()` - 경로 포함 여부 확인

#### G-COR-UTL-MSG-001 [MVP] [MUST]
`generateMessageId()` - 고유 메시지 ID 생성 (`msg-{timestamp}-{random}`)

---

## 2. Agent Module (@craft-agent/shared/agent)

### 2.1 CraftAgent Class (G-AGENT)

#### G-AGENT-001 [MVP] [MUST]
에이전트는 workspace와 session 설정으로 초기화해야 한다.
- `workspace: Workspace` - MCP 서버 설정
- `model: string` - LLM 모델 (기본: Claude 3.5 Sonnet)
- `thinkingLevel: ThinkingLevel` - 확장 사고 설정

#### G-AGENT-002 [MVP] [MUST]
`chat()` 메서드는 스트리밍 응답을 위한 async generator 인터페이스를 제공해야 한다.
```typescript
async *chat(userMessage: string, attachments?: FileAttachment[]): AsyncGenerator<AgentEvent>
```

### 2.2 Permission Modes (G-MODE)

#### G-MODE-001 [MVP] [MUST]
세 가지 권한 모드를 구현해야 한다.
- `'safe'` - 읽기 전용, 쓰기 차단
- `'ask'` - 위험한 작업에 프롬프트 (기본값)
- `'allow-all'` - 모든 작업 자동 승인

#### G-MODE-002 [Core] [MUST]
세션별로 권한 모드 상태를 추적해야 한다.

#### G-MODE-003 [Core] [MUST]
Safe 모드에서 기본 쓰기 도구를 무조건 차단해야 한다.
- `Write`, `Edit`, `MultiEdit`, `NotebookEdit`

#### G-MODE-004 [Core] [MUST]
Safe 모드에서 bash 명령을 허용 패턴과 대조 검증해야 한다.

### 2.3 Session-Scoped Tools (G-TOOL)

#### G-TOOL-001 [Core] [MUST]
세션별 콜백 레지스트리가 있는 도구를 제공해야 한다.
- `SubmitPlan` - 실행 계획 제출
- `config_validate` - 설정 파일 검증
- `source_oauth_trigger` - OAuth 플로우 시작

#### G-TOOL-002 [Core] [MUST]
계획 제출을 위한 구조화된 인터페이스를 제공해야 한다.
- `id`, `title`, `steps[]`, `state`, `refinementRound`

### 2.4 Events (G-EVENT)

#### G-EVENT-001 [MVP] [MUST]
실행 중 구조화된 AgentEvent 타입을 발생시켜야 한다.
- 상태, 스트리밍, 도구, 권한, 완료 이벤트

#### G-EVENT-003 [Core] [MUST]
도구 호출과 비동기 작업 간 이벤트를 상관 관계로 연결해야 한다.
- `turnId`, `toolUseId`, `parentToolUseId`

---

## 3. Auth Module (@craft-agent/shared/auth)

### 3.1 OAuth Flows (G-AUTH)

#### G-AUTH-001 [MVP] [MUST]
Claude OAuth에 PKCE (RFC 7636) 코드 교환을 지원해야 한다.
- 256비트 랜덤 code verifier (base64url)
- SHA256(verifier) code challenge
- 16바이트 state 파라미터 (CSRF 보호)

#### G-AUTH-002 [Core] [MUST]
로컬 HTTP 서버를 사용 가능한 포트에 바인딩해야 한다.
- 포트 범위: 6477-6577
- TOCTOU 경쟁 조건 제거

#### G-AUTH-003 [Core] [MUST]
Google OAuth 멀티서비스를 지원해야 한다.
- gmail, calendar, drive, docs, sheets

#### G-AUTH-004 [Core] [MUST]
Slack OAuth 사용자 인증을 지원해야 한다.
- `user_scope` 기반 (bot scope 아님)

#### G-AUTH-005 [Core] [MUST]
Microsoft OAuth PKCE 플로우를 지원해야 한다.
- outlook, onedrive, teams, sharepoint

### 3.2 Token Management (G-AUTH-TOKEN)

#### G-AUTH-007 [MVP] [MUST]
토큰 리프레시에 뮤텍스를 구현하여 동시 리프레시를 방지해야 한다.

#### G-AUTH-008 [MVP] [MUST]
5분 버퍼로 토큰 만료를 확인해야 한다.

### 3.3 Credential Storage (G-AUTH-CRED)

#### G-AUTH-009 [MVP] [MUST]
AES-256-GCM 암호화 파일에 토큰을 저장해야 한다.
- 위치: `~/.craft-agent/credentials.enc`
- 키 파생: PBKDF2-SHA256, 100,000 반복
- 하드웨어 UUID 기반 암호화 키

#### G-AUTH-013 [Core] [MUST]
싱글톤 자격증명 관리자를 제공해야 한다.
- `getCredentialManager()` 경유

---

## 4. MCP Module (@craft-agent/shared/mcp)

### 4.1 MCP Client (G-MCP)

#### G-MCP-001 [MVP] [MUST]
HTTP 전송을 지원해야 한다.
- StreamableHTTPClientTransport 사용
- 인증용 커스텀 헤더 지원

#### G-MCP-002 [MVP] [MUST]
Stdio 전송을 지원해야 한다.
- StdioClientTransport로 로컬 프로세스 생성
- 민감한 환경 변수 필터링 (BLOCKED_ENV_VARS)

### 4.2 Tool Validation (G-MCP-VAL)

#### G-MCP-VAL-002 [Core] [MUST]
Anthropic 속성명 검증을 수행해야 한다.
- 패턴: `^[a-zA-Z0-9_.-]{1,64}$`
- 중첩 스키마 재귀 순회

### 4.3 Security (G-MCP-SEC)

#### G-MCP-SEC-001 [MVP] [MUST]
stdio MCP 프로세스 생성 시 민감한 환경 변수를 전달하지 않아야 한다.
- ANTHROPIC_API_KEY, AWS_*, GITHUB_TOKEN, OPENAI_API_KEY 등

---

## 5. UI Package (@craft-agent/ui)

### 5.1 SessionViewer (G-UI-SESSION)

#### G-UI-001 [MVP] [MUST]
세션 메시지를 사용하여 세션 기록을 렌더링해야 한다.

#### G-UI-002 [MVP] [MUST]
플랫폼별 동작을 위한 PlatformActions prop을 받아야 한다.
- `onOpenFile`, `onOpenUrl`, `onOpenMarkdownPreview`

### 5.2 TurnCard (G-UI-TURN)

#### G-UI-010 [MVP] [MUST]
턴 단계에 대한 상태 머신을 구현해야 한다.
- pending → tool_active → awaiting → streaming → complete

#### G-UI-011 [Core] [MUST]
활동(도구, 사고, 중간 텍스트)을 시간순으로 렌더링해야 한다.

#### G-UI-015 [Core] [MUST]
왼쪽 테두리로 부모-자식 관계를 표시해야 한다.
- parentToolUseId 체인에서 깊이 계산

### 5.3 Markdown Rendering (G-UI-MD)

#### G-UI-030 [MVP] [MUST]
세 가지 렌더링 모드를 지원해야 한다.
- `'terminal'`, `'minimal'`, `'full'`

#### G-UI-031 [Core] [MUST]
Shiki를 사용한 구문 하이라이팅을 지원해야 한다.
- LRU 캐시 (최대 200 항목)

#### G-UI-034 [Core] [MUST]
```json 코드 블록을 대화형 트리 뷰어로 렌더링해야 한다.

#### G-UI-035 [Core] [MUST]
```diff 코드 블록을 @pierre/diffs로 렌더링해야 한다.

### 5.4 Turn Utils (G-UI-UTIL)

#### G-UI-040 [MVP] [MUST]
메시지를 턴으로 그룹화해야 한다.
- 사용자 메시지는 별도 턴
- tool + intermediate + assistant 메시지는 단일 턴

#### G-UI-044 [MVP] [MUST]
턴 단계 파생 상태 머신을 구현해야 한다.

---

## 6. Electron App (@craft-agent/electron)

### 6.1 Main Process (G-MAIN)

#### G-MAIN-LIFECYCLE-001 [MVP] [MUST]
앱 시작 시 다음 순서로 초기화해야 한다:
1. 딥링크 프로토콜 핸들러 등록 (craftagents://)
2. 번들 에셋 및 문서 로드
3. 기본 권한 설정 확인
4. 도구 아이콘 시딩
5. Sentry 초기화
6. 윈도우/세션 매니저 생성
7. IPC 핸들러 등록
8. 자동 업데이트 확인

#### G-MAIN-WINDOW-001 [MVP] [MUST]
다중 독립 윈도우를 지원해야 한다 (워크스페이스당 하나).

#### G-MAIN-DEEPLINK-001 [Core] [MUST]
craftagents:// 딥링크를 처리해야 한다.
- `craftagents://settings`, `craftagents://workspace/{id}/...`

### 6.2 IPC Communication (G-IPC)

#### G-IPC-ARCH-001 [MVP] [MUST]
타입화된 페이로드로 명명된 IPC 채널을 통해 요청을 라우팅해야 한다.
- 세션 관리 (20+ 채널)
- 워크스페이스 관리 (15+ 채널)
- 파일 작업 (12+ 채널)
- 설정 (30+ 채널)

#### G-IPC-SECURITY-001 [MVP] [MUST]
렌더러의 신뢰할 수 없는 입력을 검증해야 한다.
- 파일 경로 검증 (경로 순회 방지)
- 민감한 파일 접근 차단 (.ssh, .aws/credentials, .env)

### 6.3 Auto-Update (G-UPDATE)

#### G-UPDATE-CHECK-001 [Product] [MUST]
업데이트 서버에서 최신 버전을 쿼리해야 한다.
- 백그라운드에서 자동 다운로드
- UPDATE_AVAILABLE 채널로 상태 브로드캐스트

#### G-UPDATE-INSTALL-001 [Product] [MUST]
설치 및 재시작을 처리해야 한다.
- macOS: zip 추출, 앱 번들 교체
- Windows: NSIS 설치 프로그램 실행
- Linux: AppImage 파일 교체

### 6.4 Permission System (G-PERM)

#### G-PERM-MODES-001 [Core] [MUST]
세 가지 권한 모드를 구현해야 한다.
- **Explore**: 읽기 전용 bash 자동 승인
- **Ask to Edit**: 모든 작업에 프롬프트
- **Auto**: 모든 작업 자동 승인

#### G-PERM-PATTERNS-001 [Core] [MUST]
허용 패턴과 대조하여 명령을 검증해야 한다.
- Bash 패턴: `^ls\b`, `^git\s+...(status|log|diff)`
- MCP 패턴: search, list, get, read

### 6.5 Security (G-SEC)

#### G-SEC-PATH-001 [MVP] [MUST]
경로 순회를 방지해야 한다.
- 경로 정규화, ~ 확장, 심볼릭 링크 해결
- 허용된 디렉토리 내 검증 (home, /tmp)

#### G-SEC-SECRETS-001 [MVP] [MUST]
시크릿 관리를 안전하게 해야 한다.
- 소스 코드에 시크릿 하드코딩 금지
- 빌드 시간 환경 변수 사용
- 차단된 파일: ~/.ssh/*, .env, credentials.json

---

## Tier Classification Summary

### Phase 1: MVP (96 요구사항)

```
1.1 Core Types (26) ─────────────────────────┐
    ├─ Workspace, Session, Message 타입      │
    ├─ AgentEvent union                      │
    └─ 경로 유틸리티                          │
                                             │
1.2 Agent Basics (8) ────────────────────────┤
    ├─ CraftAgent 초기화/채팅                 │
    ├─ 3가지 권한 모드                        │
    └─ 기본 이벤트 핸들링                     │
                                             ├─► Phase 1
1.3 Auth Core (5) ───────────────────────────┤    (MVP)
    ├─ Claude OAuth PKCE                     │
    ├─ 토큰 리프레시 뮤텍스                   │
    └─ AES-256-GCM 암호화 저장               │
                                             │
1.4 MCP Client (7) ──────────────────────────┤
    ├─ HTTP/Stdio 전송                       │
    └─ 환경 변수 필터링                       │
                                             │
1.5 UI Basics (15) ──────────────────────────┤
    ├─ SessionViewer, TurnCard 기본          │
    ├─ 메시지 그룹화                          │
    └─ 기본 Markdown                         │
                                             │
1.6 Electron Core (35) ──────────────────────┘
    ├─ 앱 라이프사이클
    ├─ IPC 채널 아키텍처
    ├─ 세션 관리
    └─ 보안 검증
```

### Phase 2: Core (94 요구사항)

```
2.1 Agent Advanced (18) ─────────────────────┐
    ├─ 세션 스코프 도구                       │
    ├─ 권한 패턴 매칭                         │
    ├─ 이벤트 상관관계                        │
    └─ MCP 서버 설정                         │
                                             │
2.2 Auth Integration (9) ────────────────────┤
    ├─ Google/Slack/Microsoft OAuth          │
    ├─ 커스텀 MCP OAuth                      │
    └─ 레거시 토큰 마이그레이션               │
                                             ├─► Phase 2
2.3 MCP Validation (7) ──────────────────────┤    (Core)
    ├─ 도구 검증                              │
    ├─ 스키마 순회                            │
    └─ 에러 카테고리화                        │
                                             │
2.4 UI Advanced (35) ────────────────────────┤
    ├─ 활동 트리 뷰                           │
    ├─ 응답 버퍼링                            │
    ├─ JSON/Diff/Mermaid 블록                │
    └─ 코드 하이라이팅 캐시                   │
                                             │
2.5 Electron Features (18) ──────────────────┘
    ├─ 딥링크 라우팅
    ├─ 네비게이션 시스템
    ├─ 테마 시스템
    ├─ 권한 UI
    └─ Sentry 통합
```

### Phase 3: Product (29 요구사항)

```
3.1 Agent Product (4) ───────────────────────┐
    ├─ 백그라운드 태스크                      │
    ├─ Thinking 레벨                         │
    └─ 설정 워처                              │
                                             │
3.2 Auth Product (5) ────────────────────────┤
    ├─ 워크스페이스 스코프 자격증명           │
    ├─ 소스 스코프 자격증명                   │
    └─ 하드웨어 UUID 암호화 (v2)             │
                                             ├─► Phase 3
3.3 UI Product (11) ─────────────────────────┤    (Product)
    ├─ Todo 리스트 시각화                     │
    ├─ 활동 그룹                              │
    └─ 접이식 헤딩                            │
                                             │
3.4 Electron Product (8) ────────────────────┘
    ├─ 자동 업데이트
    ├─ 멀티 인스턴스 개발
    └─ 플랫폼 패키징
```

---

## Implementation Plan

### 구현 순서

```
Phase 1 (MVP)          Phase 2 (Core)         Phase 3 (Product)
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
1.1 Core Types    ───► 2.1 Agent Adv    ───► 3.1 Agent Prod
     │                      │                     │
1.2 Agent Basics  ───► 2.2 Auth Integ   ───► 3.2 Auth Prod
     │                      │                     │
1.3 Auth Core     ───► 2.3 MCP Valid    ───► 3.3 UI Prod
     │                      │                     │
1.4 MCP Client    ───► 2.4 UI Advanced  ───► 3.4 Electron Prod
     │                      │
1.5 UI Basics     ───► 2.5 Electron Feat
     │
1.6 Electron Core
```

### 의존성 매트릭스

| 컴포넌트 | 의존 대상 |
|----------|-----------|
| Agent | Core (types), MCP (client) |
| Auth | Core (types), Credentials |
| MCP | Core (types) |
| UI | Core (types), Mermaid |
| Electron | Shared (all), Core, UI |

---

## Compliance Checklist

### GIDO Development Rules

- [ ] K-TDD-001: 프로덕션 코드 전 실패하는 테스트 작성
- [ ] K-TDD-002: 테스트 없이 머지 금지
- [ ] K-SPEC-001: requirements.md에 없는 기능 구현 금지
- [ ] K-SPEC-002: EARS + RFC 2119 표기법 사용
- [ ] K-SEC-001: 시크릿 하드코딩 금지
- [ ] K-SEC-002: OWASP Top 10 취약점 방지
- [ ] K-QUAL-001: 순환 복잡도 10 이하
- [ ] K-QUAL-002: DRY 원칙 준수

### Korean AI Basic Law

- [ ] KLAW_009: 책임 소재 명확화
- [ ] KLAW_015: 데이터 안전 관리
- [ ] KLAW_017: 안전성 확보
- [ ] KLAW_024-030: 개인정보/기밀정보 입력 금지

---

## References

| 패키지 | 경로 |
|--------|------|
| Core | `craft-agents-oss/packages/core` |
| Shared | `craft-agents-oss/packages/shared` |
| UI | `craft-agents-oss/packages/ui` |
| Mermaid | `craft-agents-oss/packages/mermaid` |
| Electron | `craft-agents-oss/apps/electron` |
| Viewer | `craft-agents-oss/apps/viewer` |

---

**Document Version**: 1.0
**Generated by**: /gido:plan (역공학)
**Status**: DRAFT (검토 대기)
