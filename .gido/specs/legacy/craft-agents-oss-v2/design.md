---
id: craft-agents-oss-v2-design
title: "Craft Agents OSS 아키텍처 설계"
version: "2.0.0"
type: design
status: draft
created: "2026-02-03"
updated: "2026-02-03"
spec_id: craft-agents-oss-v2
depends: [craft-agents-oss-v2]
---

# Craft Agents OSS 아키텍처 설계

## 1. 시스템 개요

### 1.1 아키텍처 다이어그램 (Mermaid)

```mermaid
graph TB
    subgraph Desktop["Craft Agents Desktop"]
        subgraph Main["Electron Main Process"]
            SM[Session Manager]
            WM[Window Manager]
            IPC[IPC Handler]
            DL[Deep Link Handler]
            CA[CraftAgent<br/>Claude Agent SDK]
        end

        PL[Preload - Context Bridge]

        subgraph Renderer["Renderer Process - React"]
            CV[Chat View]
            SL[Session List]
            SP[Sources Panel]
            SV[Settings View]
        end
    end

    subgraph External["External Services"]
        ANT[Anthropic API]
        MCP[MCP Servers]
        REST[REST APIs<br/>OAuth]
        LOCAL[Local Files]
    end

    SM --> CA
    WM --> CA
    IPC --> CA
    DL --> CA

    Main <--> PL
    PL <--> Renderer

    CA --> ANT
    CA --> MCP
    CA --> REST
    CA --> LOCAL
```

### 1.2 시퀀스 다이어그램 - 메시지 전송

```mermaid
sequenceDiagram
    participant U as User
    participant R as Renderer
    participant M as Main Process
    participant CA as CraftAgent
    participant API as Anthropic API

    U->>R: 메시지 입력
    R->>M: IPC: sendMessage
    M->>CA: agent.send(message)
    CA->>API: POST /messages (stream)

    loop Streaming
        API-->>CA: content_delta
        CA-->>M: AgentEvent
        M-->>R: IPC event
        R-->>U: UI 업데이트
    end

    API-->>CA: message_end
    CA-->>M: 완료
    M->>M: 세션 저장 (JSONL)
```

### 1.3 상태 다이어그램 - 권한 모드

```mermaid
stateDiagram-v2
    [*] --> Ask: 기본값
    Ask --> Safe: SHIFT+TAB
    Safe --> AllowAll: SHIFT+TAB
    AllowAll --> Ask: SHIFT+TAB

    state Ask {
        [*] --> WaitApproval
        WaitApproval --> Approved: Allow
        WaitApproval --> Denied: Deny
    }

    state Safe {
        [*] --> ReadOnly
        ReadOnly --> Blocked: Write 시도
    }
```

### 1.4 ERD - 데이터 모델

```mermaid
erDiagram
    WORKSPACE ||--o{ SESSION : contains
    WORKSPACE ||--o{ SOURCE : has
    WORKSPACE ||--o{ SKILL : has
    SESSION ||--o{ MESSAGE : contains
    SESSION ||--o{ ATTACHMENT : has
    MESSAGE ||--o{ TOOL_CALL : has
    SOURCE ||--o| CREDENTIAL : requires

    WORKSPACE {
        uuid id PK
        string name
        json config
        timestamp created_at
    }

    SESSION {
        uuid id PK
        uuid workspace_id FK
        string title
        enum status
        timestamp created_at
    }

    MESSAGE {
        uuid id PK
        uuid session_id FK
        enum role
        text content
        timestamp timestamp
    }

    SOURCE {
        string slug PK
        uuid workspace_id FK
        enum type
        json config
    }
```

### 1.5 클래스 다이어그램 - 핵심 엔티티

```mermaid
classDiagram
    class Session {
        +string id
        +string workspaceId
        +string title
        +SessionStatus status
        +Message[] messages
        +sendMessage(content)
        +abort()
    }

    class CraftAgent {
        +PermissionMode mode
        +send(message) AsyncGenerator
        +setPermissionMode(mode)
        +registerTool(tool)
    }

    class Source {
        +string slug
        +string name
        +SourceType type
        +connect()
        +disconnect()
    }

    class Workspace {
        +string id
        +string name
        +Session[] sessions
        +Source[] sources
    }

    Workspace "1" --> "*" Session
    Workspace "1" --> "*" Source
    Session "1" --> "*" Message
    Session "1" --> "1" CraftAgent
```

### 1.6 패키지 구조

```
craft-agents/
├── apps/
│   ├── electron/                 # Desktop App
│   │   └── src/
│   │       ├── main/            # Main Process
│   │       │   ├── index.ts     # Entry Point
│   │       │   ├── sessions.ts  # Session Manager (154KB)
│   │       │   ├── ipc.ts       # IPC Handlers (100KB)
│   │       │   ├── window-manager.ts
│   │       │   ├── deep-link.ts
│   │       │   ├── auto-update.ts
│   │       │   ├── menu.ts
│   │       │   └── search.ts
│   │       ├── preload/         # Context Bridge
│   │       └── renderer/        # React UI (Vite)
│   └── viewer/                   # Viewer App
│
└── packages/
    ├── core/                     # Shared Types
    │   └── src/types/
    │
    ├── shared/                   # Business Logic
    │   └── src/
    │       ├── agent/           # CraftAgent, Permissions
    │       ├── auth/            # OAuth Flows
    │       ├── config/          # Configuration
    │       ├── credentials/     # AES-256-GCM Storage
    │       ├── sessions/        # Session Persistence
    │       ├── sources/         # MCP/API Connectors
    │       ├── skills/          # Skill Management
    │       ├── statuses/        # Status Workflow
    │       └── utils/           # Utilities
    │
    ├── ui/                       # UI Components
    │   └── src/components/
    │       ├── chat/            # Chat Components
    │       ├── markdown/        # Markdown Renderer
    │       └── terminal/        # Terminal Output
    │
    └── mermaid/                  # Mermaid Diagrams
```

---

## 2. 핵심 컴포넌트

### 2.1 Session Manager

**책임**: 세션 생명주기 관리

```typescript
// 주요 인터페이스
interface SessionManager {
  // CRUD
  create(workspaceId: string): Promise<Session>
  load(sessionId: string): Promise<Session>
  save(session: Session): Promise<void>
  delete(sessionId: string): Promise<void>

  // Query
  list(workspaceId: string): Promise<SessionMetadata[]>
  search(query: string): Promise<Session[]>

  // Agent
  sendMessage(sessionId: string, message: string): AsyncGenerator<AgentEvent>
  abort(sessionId: string): Promise<void>
}
```

**데이터 흐름**:
```
User Input → Session → CraftAgent → Anthropic API
                ↓
         JSONL Storage
```

### 2.2 CraftAgent

**책임**: Claude Agent SDK 래퍼

```typescript
interface CraftAgent {
  // Messaging
  send(message: string): AsyncGenerator<AgentEvent>

  // Permissions
  setPermissionMode(mode: PermissionMode): void

  // Tools
  registerTool(tool: Tool): void
  unregisterTool(name: string): void

  // Events
  on(event: 'message' | 'tool_call' | 'error', handler: Function): void
}
```

**권한 모드**:
| 모드 | 동작 |
|------|------|
| `safe` | 읽기 전용, 모든 쓰기 차단 |
| `ask` | 사용자 승인 후 실행 (기본값) |
| `allow-all` | 모든 작업 자동 승인 |

### 2.3 Source Manager

**책임**: 외부 데이터 소스 관리

```typescript
interface SourceManager {
  // Loading
  loadAll(workspaceId: string): Promise<LoadedSource[]>

  // Servers
  buildMcpServer(source: LoadedSource): Promise<McpServer>
  buildApiServer(source: LoadedSource): Promise<ApiServer>

  // Credentials
  getToken(source: LoadedSource): Promise<string>
  refresh(source: LoadedSource): Promise<string>
}
```

**소스 타입**:
```
┌─────────────────────────────────────────────────────┐
│                     Sources                          │
├───────────────┬───────────────┬────────────────────┤
│  MCP Servers  │   REST APIs   │   Local Files      │
├───────────────┼───────────────┼────────────────────┤
│ - Craft       │ - Google      │ - Filesystem       │
│ - Linear      │ - Slack       │ - Obsidian         │
│ - GitHub      │ - Microsoft   │ - Git Repos        │
│ - Notion      │               │                    │
│ - Custom      │               │                    │
└───────────────┴───────────────┴────────────────────┘
```

### 2.4 Credential Manager

**책임**: 안전한 자격증명 저장

```
┌─────────────────────────────────────┐
│          Credential Store           │
├─────────────────────────────────────┤
│  ~/.craft-agent/credentials.enc     │
│  (AES-256-GCM Encrypted)           │
├─────────────────────────────────────┤
│  {                                  │
│    "sources": {                     │
│      "google": { token, expiry },   │
│      "slack": { token, expiry },    │
│      "custom-mcp": { apiKey }       │
│    }                                │
│  }                                  │
└─────────────────────────────────────┘
```

---

## 3. 데이터 모델

### 3.1 Session

```typescript
interface Session {
  id: string
  workspaceId: string
  title: string
  status: SessionStatus
  createdAt: Date
  updatedAt: Date
  messages: Message[]
  metadata: SessionMetadata
}

interface SessionMetadata {
  flags: string[]
  labels: string[]
  archived: boolean
  todoState?: TodoState
}
```

### 3.2 Message

```typescript
interface Message {
  id: string
  role: 'user' | 'assistant' | 'system'
  content: string
  timestamp: Date
  attachments?: FileAttachment[]
  toolCalls?: ToolCall[]
}

interface ToolCall {
  id: string
  name: string
  input: unknown
  output: unknown
  duration: number
}
```

### 3.3 Source

```typescript
interface LoadedSource {
  config: SourceConfig
  type: 'mcp' | 'api' | 'local'
  status: 'connected' | 'disconnected' | 'auth_required'
}

interface SourceConfig {
  slug: string
  name: string
  provider: string
  credentials?: CredentialConfig
}
```

### 3.4 Workspace

```typescript
interface Workspace {
  id: string
  name: string
  createdAt: Date
  config: WorkspaceConfig
}

interface WorkspaceConfig {
  theme?: ThemeConfig
  defaultModel?: string
  permissionMode?: PermissionMode
}
```

---

## 4. 통신 프로토콜

### 4.1 IPC 채널

```typescript
const IPC_CHANNELS = {
  // Session
  SESSION_CREATE: 'session:create',
  SESSION_LOAD: 'session:load',
  SESSION_SEND_MESSAGE: 'session:sendMessage',
  SESSION_ABORT: 'session:abort',

  // Sources
  SOURCE_CONNECT: 'source:connect',
  SOURCE_DISCONNECT: 'source:disconnect',

  // Config
  CONFIG_GET: 'config:get',
  CONFIG_SET: 'config:set',
}
```

### 4.2 Agent Events

```typescript
type AgentEvent =
  | { type: 'message_start' }
  | { type: 'content_delta', delta: string }
  | { type: 'tool_call_start', tool: string, input: unknown }
  | { type: 'tool_call_end', output: unknown }
  | { type: 'message_end' }
  | { type: 'error', error: Error }
```

---

## 5. 보안 아키텍처

### 5.1 프로세스 격리

```
┌─────────────────────────────────────────────────────┐
│                   Main Process                       │
│  ┌─────────────────────────────────────────────┐   │
│  │  Full Node.js API Access                     │   │
│  │  - File System                               │   │
│  │  - Network                                   │   │
│  │  - Child Processes                           │   │
│  └─────────────────────────────────────────────┘   │
├─────────────────────────────────────────────────────┤
│                  Context Bridge                      │
│  (Exposed APIs Only)                                │
├─────────────────────────────────────────────────────┤
│                 Renderer Process                     │
│  ┌─────────────────────────────────────────────┐   │
│  │  Sandboxed                                   │   │
│  │  - No direct Node.js access                  │   │
│  │  - IPC communication only                    │   │
│  └─────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────┘
```

### 5.2 환경변수 필터링

```typescript
const BLOCKED_ENV_VARS = [
  'ANTHROPIC_API_KEY',
  'CLAUDE_CODE_OAUTH_TOKEN',
  'AWS_ACCESS_KEY_ID',
  'AWS_SECRET_ACCESS_KEY',
  'AWS_SESSION_TOKEN',
  'GITHUB_TOKEN',
  'GH_TOKEN',
  'OPENAI_API_KEY',
  'GOOGLE_API_KEY',
  'STRIPE_SECRET_KEY',
  'NPM_TOKEN',
]
```

---

## 6. 기술 스택

| 레이어 | 기술 |
|--------|------|
| Runtime | Bun |
| Desktop | Electron |
| UI Framework | React 18 |
| Styling | Tailwind CSS v4 + shadcn/ui |
| Build (Main) | esbuild |
| Build (Renderer) | Vite |
| AI SDK | @anthropic-ai/claude-agent-sdk |
| Encryption | AES-256-GCM (Node.js crypto) |
