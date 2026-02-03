# Web LLM Execution Design

## Overview

GIDO CLI의 마크다운 기반 명령어를 웹에서 LLM과 함께 실행할 수 있는 시스템 설계.

## Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                      Frontend (React)                        │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │ Command     │  │ Spec        │  │ LLM Response        │ │
│  │ Selector    │  │ Context     │  │ Viewer (Streaming)  │ │
│  └──────┬──────┘  └──────┬──────┘  └──────────▲──────────┘ │
│         │                │                     │            │
│         └────────────────┼─────────────────────┘            │
│                          │ SSE                              │
└──────────────────────────┼──────────────────────────────────┘
                           │
┌──────────────────────────┼──────────────────────────────────┐
│                      Backend (Axum)                          │
│                          │                                   │
│  ┌───────────────────────▼───────────────────────────────┐  │
│  │              POST /api/llm/execute                     │  │
│  │  ┌─────────────┐  ┌─────────────┐  ┌───────────────┐  │  │
│  │  │ Command     │  │ Context     │  │ LLM           │  │  │
│  │  │ Loader      │  │ Builder     │  │ Executor      │  │  │
│  │  └──────┬──────┘  └──────┬──────┘  └───────┬───────┘  │  │
│  │         │                │                 │          │  │
│  │         └────────────────┼─────────────────┘          │  │
│  │                          ▼                            │  │
│  │              ┌───────────────────────┐                │  │
│  │              │   Multi-LLM Client    │                │  │
│  │              │ (GLM/Anthropic/OpenAI │                │  │
│  │              │  /Gemini/Custom)      │                │  │
│  │              └───────────────────────┘                │  │
│  └───────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────┘
```

## Components

### 1. LLM Executor Engine

핵심 실행 엔진으로 명령어 로딩, 컨텍스트 빌드, LLM 호출을 담당.

```rust
// src/llm/executor.rs
pub struct LlmExecutor {
    client: LlmClient,
    command_loader: CommandLoader,
    context_builder: ContextBuilder,
}

impl LlmExecutor {
    pub async fn execute(&self, req: ExecuteRequest) -> impl Stream<Item = SseEvent> {
        // 1. 명령어 마크다운 로드
        // 2. 스펙 컨텍스트 빌드
        // 3. 프롬프트 조합
        // 4. LLM 호출 및 스트리밍
    }
}
```

### 2. Command Loader

`.gido/modules/main/gido/commands/` 디렉토리에서 마크다운 명령어를 런타임에 동적 로딩.

**지원 명령어 (17개):**
- amen, auto, brainstorm, debug, fix
- implement, index, init, plan, progress
- reverse, review, spec, start, tdd, verify

```rust
// src/llm/command_loader.rs
pub struct CommandLoader {
    base_path: PathBuf,
}

impl CommandLoader {
    pub fn load(&self, command: &str) -> Result<CommandDefinition> {
        let path = self.base_path.join(format!("{}.md", command));
        let content = std::fs::read_to_string(&path)?;
        CommandDefinition::parse(&content)
    }

    pub fn list_commands(&self) -> Vec<String> {
        // .md 파일 목록 반환
    }
}
```

### 3. Context Builder

스펙 ID 기반으로 관련 파일들을 자동으로 컨텍스트에 포함.

```rust
// src/llm/context_builder.rs
pub struct ContextBuilder {
    specs_dir: PathBuf,
}

impl ContextBuilder {
    pub fn build(&self, spec_id: &str) -> Result<SpecContext> {
        let spec_dir = self.specs_dir.join(spec_id);

        SpecContext {
            requirements: self.load_if_exists(&spec_dir, "requirements.md"),
            design: self.load_if_exists(&spec_dir, "design.md"),
            tasks: self.load_if_exists(&spec_dir, "tasks.md"),
            acceptance: self.load_if_exists(&spec_dir, "acceptance.md"),
        }
    }
}
```

## SSE Event Types

```typescript
// 이벤트 타입 정의
type SseEvent =
  | { event: "status"; data: "loading_command" | "building_context" | "calling_llm" }
  | { event: "chunk"; data: string }           // LLM 응답 청크
  | { event: "file"; data: FileEvent }         // 파일 생성 이벤트
  | { event: "error"; data: string }           // 오류 메시지
  | { event: "done"; data: "success" | "error" }

interface FileEvent {
  action: "create" | "update";
  path: string;
  content: string;
}
```

## API Specification

### POST /api/llm/execute

LLM 명령어 실행 및 SSE 스트리밍.

**Request:**
```json
{
  "command": "plan",
  "spec_id": "web-dashboard",
  "input": "추가 사용자 입력 (선택)",
  "provider": "auto"
}
```

**Response:** `Content-Type: text/event-stream`

```
event: status
data: loading_command

event: status
data: building_context

event: status
data: calling_llm

event: chunk
data: ## 구현 계획

event: chunk
data: \n\n### 1단계: 데이터 모델 설계

event: file
data: {"action":"create","path":".gido/specs/web-dashboard/tasks.md","content":"..."}

event: done
data: success
```

### GET /api/llm/commands

사용 가능한 명령어 목록 조회.

**Response:**
```json
{
  "commands": [
    { "name": "plan", "description": "스펙 기반 구현 계획 수립" },
    { "name": "implement", "description": "계획에 따른 구현 실행" },
    ...
  ]
}
```

## Frontend Integration

### useLlmExecutor Hook

```typescript
// web/src/hooks/useLlmExecutor.ts
interface LlmState {
  status: "idle" | "loading" | "streaming" | "done" | "error";
  chunks: string[];
  files: FileEvent[];
  error: string | null;
}

export function useLlmExecutor() {
  const [state, setState] = useState<LlmState>({
    status: "idle",
    chunks: [],
    files: [],
    error: null,
  });

  const execute = useCallback((command: string, specId: string, input?: string) => {
    setState({ status: "loading", chunks: [], files: [], error: null });

    const params = new URLSearchParams({ command, spec_id: specId });
    if (input) params.append("input", input);

    const eventSource = new EventSource(`/api/llm/execute?${params}`);

    eventSource.addEventListener("status", (e) => {
      setState(prev => ({ ...prev, status: "streaming" }));
    });

    eventSource.addEventListener("chunk", (e) => {
      setState(prev => ({ ...prev, chunks: [...prev.chunks, e.data] }));
    });

    eventSource.addEventListener("file", (e) => {
      const file = JSON.parse(e.data);
      setState(prev => ({ ...prev, files: [...prev.files, file] }));
    });

    eventSource.addEventListener("error", (e) => {
      setState(prev => ({ ...prev, status: "error", error: e.data }));
      eventSource.close();
    });

    eventSource.addEventListener("done", () => {
      setState(prev => ({ ...prev, status: "done" }));
      eventSource.close();
    });

    return () => eventSource.close();
  }, []);

  return {
    ...state,
    execute,
    fullResponse: state.chunks.join(""),
  };
}
```

## Implementation Files

### Backend (Rust)

| File | Description |
|------|-------------|
| `src/llm/executor.rs` | LLM 실행 엔진 |
| `src/llm/command_loader.rs` | 명령어 마크다운 로더 |
| `src/llm/context_builder.rs` | 스펙 컨텍스트 빌더 |
| `src/commands/web/handlers/llm.rs` | SSE 핸들러 |
| `src/commands/web/handlers/mod.rs` | 🔄 llm 모듈 추가 |
| `src/commands/web/mod.rs` | 🔄 라우트 추가 |

### Frontend (TypeScript)

| File | Description |
|------|-------------|
| `web/src/api/llm.ts` | SSE 클라이언트 API |
| `web/src/hooks/useLlm.ts` | SSE 스트리밍 훅 |
| `web/src/types/llm.ts` | LLM 타입 정의 |
| `web/src/pages/LlmConsole.tsx` | LLM 콘솔 페이지 |
| `web/src/components/llm/CommandSelector.tsx` | 명령어 선택 컴포넌트 |
| `web/src/components/llm/SpecContextPanel.tsx` | 스펙 컨텍스트 표시 |
| `web/src/components/llm/StreamingResponse.tsx` | 실시간 응답 뷰어 |
| `web/src/components/llm/FilePreview.tsx` | 생성 파일 미리보기 |
| `web/src/App.tsx` | 🔄 라우트 추가 |
| `web/src/components/layout/Sidebar.tsx` | 🔄 메뉴 추가 |

## Existing Frontend Patterns (기존 패턴 준수)

기존 GIDO 웹 프론트엔드의 패턴을 따릅니다.

### 디렉토리 구조

```
web/src/
├── api/          # API 호출 함수 (fetch)
│   ├── amen.ts   # 기존
│   └── llm.ts    # ✨ NEW
├── hooks/        # React Query 훅
│   ├── useAmen.ts
│   └── useLlm.ts # ✨ NEW
├── types/        # TypeScript 타입
│   ├── amen.ts
│   └── llm.ts    # ✨ NEW
├── pages/        # 페이지 컴포넌트
│   ├── Amen.tsx
│   └── LlmConsole.tsx  # ✨ NEW
├── components/
│   ├── amen/     # 기존
│   └── llm/      # ✨ NEW
└── App.tsx       # 라우팅
```

### 기존 패턴 예시 (useAmen.ts)

```typescript
// 기존 패턴: React Query + fetch API
import { useQuery } from '@tanstack/react-query';
import { fetchAmen } from '../api/amen';

export function useAmen() {
  return useQuery({
    queryKey: ['amen'],
    queryFn: fetchAmen,
  });
}
```

### SSE 패턴 (신규)

SSE는 React Query와 다른 패턴이 필요합니다.

```typescript
// api/llm.ts - SSE 클라이언트
export function executeLlmCommand(
  command: string,
  specId: string,
  callbacks: {
    onStatus: (status: string) => void;
    onChunk: (chunk: string) => void;
    onFile: (file: FileEvent) => void;
    onError: (error: string) => void;
    onDone: () => void;
  }
): () => void {
  const params = new URLSearchParams({ command, spec_id: specId });
  const eventSource = new EventSource(`/api/llm/execute?${params}`);

  eventSource.addEventListener('status', (e) => callbacks.onStatus(e.data));
  eventSource.addEventListener('chunk', (e) => callbacks.onChunk(e.data));
  eventSource.addEventListener('file', (e) => callbacks.onFile(JSON.parse(e.data)));
  eventSource.addEventListener('error', (e) => callbacks.onError(e.data));
  eventSource.addEventListener('done', () => {
    callbacks.onDone();
    eventSource.close();
  });

  // cleanup 함수 반환
  return () => eventSource.close();
}
```

## Frontend Page: LlmConsole

### 레이아웃

```
┌─────────────────────────────────────────────────────────────┐
│  🤖 LLM Console                              [Provider: GLM]│
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────────────────────────────┐   │
│  │ 명령어 선택  │  │              응답 영역               │   │
│  │             │  │                                     │   │
│  │ ○ plan     │  │  ## 구현 계획                        │   │
│  │ ● implement│  │                                     │   │
│  │ ○ review   │  │  ### 1단계: 데이터 모델 설계         │   │
│  │ ○ tdd      │  │  ...                                │   │
│  │ ○ verify   │  │  ▌ (스트리밍 커서)                   │   │
│  │ ...        │  │                                     │   │
│  ├─────────────┤  ├─────────────────────────────────────┤   │
│  │ 스펙 선택   │  │           생성된 파일                │   │
│  │             │  │                                     │   │
│  │ [web-dash▼]│  │  📄 tasks.md (created)              │   │
│  │             │  │  📄 design.md (updated)            │   │
│  ├─────────────┤  │                                     │   │
│  │ 추가 입력   │  │  [파일 내용 미리보기]                │   │
│  │ [________] │  │                                     │   │
│  │             │  │                                     │   │
│  │ [🚀 실행]  │  │                                     │   │
│  └─────────────┘  └─────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────┘
```

### 컴포넌트 구조

```typescript
// pages/LlmConsole.tsx
export function LlmConsole() {
  const { data: specs } = useSpecs();
  const { data: commands } = useLlmCommands();
  const llm = useLlm();

  const [selectedCommand, setSelectedCommand] = useState('plan');
  const [selectedSpec, setSelectedSpec] = useState('');
  const [input, setInput] = useState('');

  const handleExecute = () => {
    llm.execute(selectedCommand, selectedSpec, input);
  };

  return (
    <div className="h-full grid grid-cols-[300px_1fr] gap-4 p-4">
      {/* 왼쪽 패널 */}
      <div className="space-y-4">
        <CommandSelector
          commands={commands}
          value={selectedCommand}
          onChange={setSelectedCommand}
        />
        <SpecSelector
          specs={specs}
          value={selectedSpec}
          onChange={setSelectedSpec}
        />
        <textarea
          value={input}
          onChange={(e) => setInput(e.target.value)}
          placeholder="추가 입력 (선택)"
        />
        <button
          onClick={handleExecute}
          disabled={llm.status === 'streaming'}
        >
          {llm.status === 'streaming' ? '실행 중...' : '🚀 실행'}
        </button>
      </div>

      {/* 오른쪽 패널 */}
      <div className="grid grid-rows-[1fr_auto] gap-4">
        <StreamingResponse
          content={llm.response}
          status={llm.status}
        />
        <FilePreview files={llm.files} />
      </div>
    </div>
  );
}
```

## Route & Menu Integration

### App.tsx 수정

```typescript
// 기존 import
import { LlmConsole } from './pages/LlmConsole';

// Routes 내부
<Route path="/llm" element={<LlmConsole />} />
```

### Sidebar.tsx 메뉴 추가

```typescript
const menuItems = [
  { path: '/', icon: '📊', label: 'Dashboard' },
  { path: '/specs', icon: '📋', label: 'Specs' },
  // ...기존 메뉴
  { path: '/llm', icon: '🤖', label: 'LLM Console' },  // ✨ NEW
  { path: '/amen', icon: '⚡', label: 'Amen' },
  { path: '/autofix', icon: '🔧', label: 'AutoFix' },
];
```

## Amen 연동 (선택적)

기존 Amen 페이지에서 LLM을 사용한 실제 코드 생성 옵션 추가.

```typescript
// pages/Amen.tsx 수정
const [useLlm, setUseLlm] = useState(false);

// 실행 시
if (useLlm) {
  // LLM을 통한 실제 코드 생성
  llm.execute('implement', specId);
} else {
  // 기존 시뮬레이션 모드
  executeAmen({ spec_id: specId, mode: 'full' });
}
```

## Multi-LLM Provider Support

환경변수 기반 자동 선택:

| Provider | Environment Variable | Default Model |
|----------|---------------------|---------------|
| GLM | `GLM_API_KEY` | glm-4-flash |
| Anthropic | `ANTHROPIC_API_KEY` | claude-sonnet-4-20250514 |
| OpenAI | `OPENAI_API_KEY` | gpt-4o |
| Gemini | `GEMINI_API_KEY` | gemini-2.0-flash |
| Custom | `CUSTOM_LLM_API_KEY` | local-model |

우선순위: GLM > Anthropic > OpenAI > Gemini > Custom

## Security Considerations

1. **API Key 보호**: 서버 사이드에서만 API 키 사용
2. **입력 검증**: command, spec_id 화이트리스트 검증
3. **Rate Limiting**: 사용자별 요청 제한
4. **파일 경로 검증**: 스펙 디렉토리 외부 접근 차단

## Future Enhancements

1. **스트리밍 지원**: LLM API 네이티브 스트리밍 (현재는 blocking)
2. **대화 히스토리**: 멀티턴 대화 지원
3. **캐싱**: 동일 요청 결과 캐싱
4. **WebSocket**: SSE 대신 양방향 통신 (중단 지원)
