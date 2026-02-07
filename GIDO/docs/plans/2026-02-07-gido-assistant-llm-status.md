# GIDO Assistant LLM 상태 표시 구현 계획

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** GIDO Assistant 헤더에 온라인/오프라인 상태 배지를 표시하고, 클릭하여 모드를 전환할 수 있게 한다.

**Architecture:** 백엔드는 범용 LLM 제공자 상태 체크 API를 추가하고, 프론트엔드는 상태 배지 컴포넌트와 토글 기능을 구현한다.

**Tech Stack:** Rust (Axum), React (TypeScript), Tailwind CSS

---

## Task 1: 백엔드 - LLM 상태 구조체 정의

**Files:**
- Modify: `src/commands/web/handlers/assistant.rs`
- Test: `tests/commands/web_assistant_test.rs` (new)

**Step 1: 테스트 작성**

```rust
// tests/commands/web_assistant_test.rs
#[tokio::test]
async fn test_llm_status_when_no_provider() {
    // 환경 변수 제거
    std::env::remove_var("LLM_PROVIDER");
    std::env::remove_var("ZHIPU_API_KEY");

    let app = test_app().await;

    let response = app
        .oneshot(Request::builder()
            .uri("/api/assistant/status")
            .body(Body::empty())
            .unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = hyper::body::to_bytes(response.into_body()).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();

    assert_eq!(json["online"], false);
    assert!(json["provider"].is_null() || json["provider"].as_str().map(|s| s.is_empty()).unwrap_or(true));
}

#[tokio::test]
async fn test_llm_status_when_zhipu_configured() {
    std::env::set_var("LLM_PROVIDER", "zhipu");
    std::env::set_var("ZHIPU_API_KEY", "test-key-12345");

    let app = test_app().await;

    let response = app
        .oneshot(Request::builder()
            .uri("/api/assistant/status")
            .body(Body::empty())
            .unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = hyper::body::to_bytes(response.into_body()).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();

    assert_eq!(json["online"], true);
    assert_eq!(json["provider"], "zhipu");
    assert_eq!(json["model"], "glm-4.7");

    // 정리
    std::env::remove_var("LLM_PROVIDER");
    std::env::remove_var("ZHIPU_API_KEY");
}
```

**Step 2: 테스트 실행 (실패 확인)**

```bash
cd /mnt/d/DEV/KLIC-SpecDriven/GIDO
cargo test test_llm_status -- --nocapture
```

Expected: FAIL - "type `LlmStatus` not found" or "function not found"

**Step 3: 구현**

`src/commands/web/handlers/assistant.rs`에 추가:

```rust
/// LLM 상태 응답
#[derive(Debug, Serialize)]
pub struct LlmStatus {
    pub online: bool,
    pub provider: Option<String>,
    pub model: Option<String>,
}

/// LLM 상태 확인
fn check_llm_status() -> LlmStatus {
    let provider = std::env::var("LLM_PROVIDER").ok();

    match provider.as_deref() {
        Some("zhipu") => {
            let has_key = std::env::var("ZHIPU_API_KEY")
                .ok()
                .filter(|k| !k.is_empty())
                .is_some();
            LlmStatus {
                online: has_key,
                provider: Some("zhipu".to_string()),
                model: has_key.then(|| "glm-4.7".to_string()),
            }
        }
        Some("openai") => {
            let has_key = std::env::var("OPENAI_API_KEY")
                .ok()
                .filter(|k| !k.is_empty())
                .is_some();
            LlmStatus {
                online: has_key,
                provider: Some("openai".to_string()),
                model: has_key.then(|| "gpt-4".to_string()),
            }
        }
        Some("anthropic") => {
            let has_key = std::env::var("ANTHROPIC_API_KEY")
                .ok()
                .filter(|k| !k.is_empty())
                .is_some();
            LlmStatus {
                online: has_key,
                provider: Some("anthropic".to_string()),
                model: has_key.then(||("claude-3-5-sonnet".to_string())),
            }
        }
        Some("gemini") => {
            let has_key = std::env::var("GEMINI_API_KEY")
                .ok()
                .filter(|k| !k.is_empty())
                .is_some();
            LlmStatus {
                online: has_key,
                provider: Some("gemini".to_string()),
                model: has_key.then(||("gemini-2.0-flash".to_string())),
            }
        }
        _ => LlmStatus {
            online: false,
            provider: None,
            model: None,
        }
    }
}
```

**Step 4: 테스트 실행**

```bash
cargo test test_llm_status -- --nocapture
```

Expected: PASS

**Step 5: 커밋**

```bash
git add src/commands/web/handlers/assistant.rs tests/commands/web_assistant_test.rs
git commit -m "feat(assistant): add LlmStatus struct and check_llm_status function"
```

---

## Task 2: 백엔드 - 상태 API 핸들러 추가

**Files:**
- Modify: `src/commands/web/handlers/assistant.rs`
- Modify: `src/commands/web/mod.rs` (route 등록)
- Test: `tests/commands/web_assistant_test.rs`

**Step 1: 테스트 작성**

```rust
// tests/commands/web_assistant_test.rs에 추가
#[tokio::test]
async fn test_assistant_status_endpoint_returns_200() {
    let app = test_app().await;

    let response = app
        .oneshot(Request::builder()
            .uri("/api/assistant/status")
            .method(Method::GET)
            .body(Body::empty())
            .unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers().get("content-type").unwrap(),
        "application/json"
    );
}

#[tokio::test]
async fn test_assistant_status_returns_correct_json_structure() {
    std::env::set_var("LLM_PROVIDER", "zhipu");
    std::env::set_var("ZHIPU_API_KEY", "test-key");

    let app = test_app().await;

    let response = app
        .oneshot(Request::builder()
            .uri("/api/assistant/status")
            .body(Body::empty())
            .unwrap())
        .await
        .unwrap();

    let body = hyper::body::to_bytes(response.into_body()).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();

    // 필드 존재 확인
    assert!(json.get("online").is_some());
    assert!(json.get("provider").is_some());
    assert!(json.get("model").is_some());

    std::env::remove_var("LLM_PROVIDER");
    std::env::remove_var("ZHIPU_API_KEY");
}
```

**Step 2: 테스트 실행 (실패 확인)**

```bash
cargo test test_assistant_status_endpoint -- --nocapture
```

Expected: FAIL - "route not found" or 404

**Step 3: 핸들러 구현**

`src/commands/web/handlers/assistant.rs`에 추가:

```rust
/// GET /api/assistant/status - LLM 연결 상태 확인
pub async fn assistant_status_handler() -> impl IntoResponse {
    let status = check_llm_status();
    Json(status)
}
```

**Step 4: 라우트 등록**

`src/commands/web/mod.rs`의 라우트에 추가:

```rust
use crate::commands::web::handlers::assistant::{
    assistant_chat_handler,
    assistant_session_handler,
    assistant_history_handler,
    assistant_delete_session_handler,
    assistant_clear_handler,
    assistant_status_handler,  // 추가
};

// 라우트 설정에 추가
pub fn create_router() -> Router {
    Router::new()
        // ... 기존 라우트
        .route("/api/assistant/status", get(assistant_status_handler))  // 추가
        // ...
}
```

**Step 5: 테스트 실행**

```bash
cargo test test_assistant_status -- --nocapture
```

Expected: PASS

**Step 6: 커밋**

```bash
git add src/commands/web/handlers/assistant.rs src/commands/web/mod.rs tests/commands/web_assistant_test.rs
git commit -m "feat(web): add /api/assistant/status endpoint"
```

---

## Task 3: 백엔드 - HADA Think 오프라인 안내 개선

**Files:**
- Modify: `src/assistant/tools.rs`
- Test: `tests/assistant/tools_test.rs`

**Step 1: 테스트 작성**

```rust
// tests/assistant/tools_test.rs (new file)
use gido::assistant::{ToolExecutor, Intent, ConversationContext};
use std::sync::{Arc, Mutex};

#[test]
fn test_hada_think_returns_guide_when_offline() {
    // 환경 변수 제거 (오프라인 상태)
    std::env::remove_var("LLM_PROVIDER");
    std::env::remove_var("ZHIPU_API_KEY");

    let executor = ToolExecutor::new();
    let mut context = ConversationContext::new("test-session", "test-spec");
    context.set_current_message("HADA Think 실행");

    let result = executor.execute(&Intent::HadaThink, "test-spec", &context);

    match result {
        crate::assistant::ToolResult::Success { tool, output, .. } => {
            assert_eq!(tool, "hada_think");
            assert!(output.contains("온라인 모드 필요"));
            assert!(output.contains("LLM_PROVIDER"));
        }
        _ => panic!("Expected Success result"),
    }
}
```

**Step 2: 테스트 실행 (실패 확인)**

```bash
cargo test test_hada_think_returns_guide_when_offline -- --nocapture
```

Expected: FAIL - output contains online mode message (현재는 오프라인 모드로 실행됨)

**Step 3: 구현**

`src/assistant/tools.rs`의 `hada_think()` 함수 수정:

```rust
fn hada_think(&self, spec_id: &str, user_message: &str) -> ToolResult {
    // LLM 온라인 상태 확인
    let provider = std::env::var("LLM_PROVIDER").ok();
    let is_online = match provider.as_deref() {
        Some("zhipu") => std::env::var("ZHIPU_API_KEY")
            .ok()
            .filter(|k| !k.is_empty())
            .is_some(),
        Some("openai") => std::env::var("OPENAI_API_KEY")
            .ok()
            .filter(|k| !k.is_empty())
            .is_some(),
        Some("anthropic") => std::env::var("ANTHROPIC_API_KEY")
            .ok()
            .filter(|k| !k.is_empty())
            .is_some(),
        Some("gemini") => std::env::var("GEMINI_API_KEY")
            .ok()
            .filter(|k| !k.is_empty())
            .is_some(),
        _ => false,
    };

    if !is_online {
        let provider_hint = provider.as_deref()
            .map(|p| format!("(현재 설정: {})", p))
            .unwrap_or_else(|| "(.env에서 LLM_PROVIDER 설정)".to_string());

        return ToolResult::Success {
            tool: "hada_think".to_string(),
            output: format!(r#"## ⚠️ HADA Think 온라인 모드 필요

HADA Think는 LLM 연결이 필요합니다.

### 🔄 온라인 전환 방법
1. `.env` 파일에서 LLM 제공자를 설정하세요:
   ```
   LLM_PROVIDER=zhipu|openai|anthropic|gemini
   {{PROVIDER}}_API_KEY=your_key_here
   ```
2. 헤더의 상태 배지를 클릭하여 새로고침하세요

{}

### 📋 오프라인 모드에서 가능한 기능
- 스펙 요약
- 스펙 검증
- Gap 분석
- 준수 검사
- 수정 요청 생성

온라인 전환 후 다시 시도해주세요."#, provider_hint),
            data: None,
        };
    }

    // 온라인 모드: 기존 HADA Think 로직 실행
    // ... (기존 코드 유지)
}
```

**Step 4: 테스트 실행**

```bash
cargo test test_hada_think_returns_guide_when_offline -- --nocapture
```

Expected: PASS

**Step 5: 커밋**

```bash
git add src/assistant/tools.rs tests/assistant/tools_test.rs
git commit -m "feat(assistant): add online mode check for HADA Think"
```

---

## Task 4: 프론트엔드 - 상태 배지 컴포넌트 생성

**Files:**
- Create: `web/src/components/assistant/LlmStatusBadge.tsx`
- Create: `web/src/components/assistant/LlmStatusBadge.test.tsx`

**Step 1: 테스트 작성**

```tsx
// web/src/components/assistant/LlmStatusBadge.test.tsx
import { render, screen, fireEvent } from '@testing-library/react';
import { LlmStatusBadge } from './LlmStatusBadge';

describe('LlmStatusBadge', () => {
  it('오프라인 상태를 올바르게 표시한다', () => {
    render(<LlmStatusBadge online={false} onClick={vi.fn()} />);
    expect(screen.getByText('오프라인')).toBeInTheDocument();
  });

  it('온라인 상태를 올바르게 표시한다', () => {
    render(<LlmStatusBadge online={true} provider="zhipu" model="glm-4.7" onClick={vi.fn()} />);
    expect(screen.getByText('zhipu 온라인')).toBeInTheDocument();
  });

  it('클릭 시 onClick 핸들러를 호출한다', () => {
    const handleClick = vi.fn();
    render(<LlmStatusBadge online={false} onClick={handleClick} />);

    const badge = screen.getByRole('button');
    fireEvent.click(badge);

    expect(handleClick).toHaveBeenCalledTimes(1);
  });
});
```

**Step 2: 테스트 실행 (실패 확인)**

```bash
cd /mnt/d/DEV/KLIC-SpecDriven/GIDO/web
npm test -- LlmStatusBadge.test.tsx
```

Expected: FAIL - "module not found" or component not exists

**Step 3: 컴포넌트 구현**

```tsx
// web/src/components/assistant/LlmStatusBadge.tsx
interface LlmStatusBadgeProps {
  online: boolean;
  provider?: string;
  model?: string;
  onClick: () => void;
}

export function LlmStatusBadge({ online, provider, model, onClick }: LlmStatusBadgeProps) {
  const getStatusConfig = () => {
    if (!online || !provider) {
      return {
        text: '오프라인',
        bgColor: 'bg-gray-100 dark:bg-gray-700',
        textColor: 'text-gray-600 dark:text-gray-400',
        dotColor: 'bg-gray-400',
      };
    }

    const providerColors: Record<string, { bg: string; text: string }> = {
      zhipu: { bg: 'bg-blue-100 dark:bg-blue-900/30', text: 'text-blue-700 dark:text-blue-400' },
      openai: { bg: 'bg-green-100 dark:bg-green-900/30', text: 'text-green-700 dark:text-green-400' },
      anthropic: { bg: 'bg-purple-100 dark:bg-purple-900/30', text: 'text-purple-700 dark:text-purple-400' },
      gemini: { bg: 'bg-red-100 dark:bg-red-900/30', text: 'text-red-700 dark:text-red-400' },
    };

    const colors = providerColors[provider] || providerColors.zhipu;

    return {
      text: `${provider} 온라인`,
      bgColor: colors.bg,
      textColor: colors.text,
      dotColor: 'bg-green-500 animate-pulse',
    };
  };

  const config = getStatusConfig();

  return (
    <button
      onClick={onClick}
      className={`flex items-center gap-1.5 px-2.5 py-1 rounded-full text-xs font-medium transition-all ${config.bgColor} ${config.textColor} hover:opacity-80`}
      title={online ? `${provider} ${model} 연결됨 (클릭하여 새로고침)` : "로컬 모드 (클릭하여 새로고침)"}
    >
      <span className={`w-2 h-2 rounded-full ${config.dotColor}`} />
      {config.text}
    </button>
  );
}
```

**Step 4: 테스트 실행**

```bash
npm test -- LlmStatusBadge.test.tsx
```

Expected: PASS

**Step 5: 커밋**

```bash
git add web/src/components/assistant/LlmStatusBadge.tsx web/src/components/assistant/LlmStatusBadge.test.tsx
git commit -m "feat(web): add LlmStatusBadge component"
```

---

## Task 5: 프론트엔드 - 상태 조회 훅 추가

**Files:**
- Modify: `web/src/hooks/useAssistant.ts`
- Create: `web/src/hooks/useLlmStatus.ts`

**Step 1: 테스트 작성**

```ts
// web/src/hooks/useLlmStatus.test.ts (new)
import { renderHook, waitFor } from '@testing-library/react';
import { useLlmStatus } from './useLlmStatus';
import { describe, it, expect, vi, beforeEach } from 'vitest';

describe('useLlmStatus', () => {
  beforeEach(() => {
    global.fetch = vi.fn();
  });

  it('초기에는 오프라인 상태이다', () => {
    vi.mocked(fetch).mockResolvedValueOnce({
      ok: true,
      json: async () => ({ online: false, provider: null, model: null }),
    } as Response);

    const { result } = renderHook(() => useLlmStatus());

    expect(result.current.online).toBe(false);
  });

  it('온라인 상태를 올바르게 가져온다', async () => {
    vi.mocked(fetch).mockResolvedValueOnce({
      ok: true,
      json: async () => ({ online: true, provider: 'zhipu', model: 'glm-4.7' }),
    } as Response);

    const { result } = renderHook(() => useLlmStatus());

    await waitFor(() => {
      expect(result.current.online).toBe(true);
      expect(result.current.provider).toBe('zhipu');
      expect(result.current.model).toBe('glm-4.7');
    });
  });
});
```

**Step 2: 테스트 실행 (실패 확인)**

```bash
cd /mnt/d/DEV/KLIC-SpecDriven/GIDO/web
npm test -- useLlmStatus.test.ts
```

Expected: FAIL - "module not found"

**Step 3: 훅 구현**

```ts
// web/src/hooks/useLlmStatus.ts
import { useState, useEffect } from 'react';

interface LlmStatus {
  online: boolean;
  provider: string | null;
  model: string | null;
}

export function useLlmStatus() {
  const [status, setStatus] = useState<LlmStatus>({
    online: false,
    provider: null,
    model: null,
  });

  const refetch = async () => {
    try {
      const response = await fetch('/api/assistant/status');
      if (response.ok) {
        const data = await response.json();
        setStatus(data);
      }
    } catch (error) {
      console.error('Failed to fetch LLM status:', error);
    }
  };

  useEffect(() => {
    refetch();
  }, []);

  return { ...status, refetch };
}
```

**Step 4: 테스트 실행**

```bash
npm test -- useLlmStatus.test.ts
```

Expected: PASS

**Step 5: 커밋**

```bash
git add web/src/hooks/useLlmStatus.ts web/src/hooks/useLlmStatus.test.ts
git commit -m "feat(web): add useLlmStatus hook"
```

---

## Task 6: 프론트엔드 - GidoAssistant 페이지 통합

**Files:**
- Modify: `web/src/pages/GidoAssistant.tsx`

**Step 1: 통합 구현**

`web/src/pages/GidoAssistant.tsx` 수정:

```tsx
import { useState, useRef, useEffect } from 'react';
import { Bot, Send, Trash2 } from 'lucide-react';
import { ChatMessage } from '../components/assistant/ChatMessage';
import { QuickActions } from '../components/assistant/QuickActions';
import { SpecSelector } from '../components/llm/SpecSelector';
import { ThemeToggle } from '../components/common/ThemeToggle';
import { LlmStatusBadge } from '../components/assistant/LlmStatusBadge';
import { useLlmSpecs } from '../hooks/useLlm';
import { useAssistant } from '../hooks/useAssistant';
import { useLlmStatus } from '../hooks/useLlmStatus';

export function GidoAssistant() {
  const [selectedSpec, setSelectedSpec] = useState('');
  const [input, setInput] = useState('');
  const messagesEndRef = useRef<HTMLDivElement>(null);

  const { data: specsData, isLoading: specsLoading } = useLlmSpecs();
  const assistant = useAssistant(selectedSpec);
  const llmStatus = useLlmStatus();

  // 메시지 스크롤
  useEffect(() => {
    messagesEndRef.current?.scrollIntoView({ behavior: 'smooth' });
  }, [assistant.messages]);

  const handleSend = () => {
    if (!input.trim() || !selectedSpec || assistant.isLoading) return;
    assistant.send(input);
    setInput('');
  };

  const handleKeyDown = (e: React.KeyboardEvent) => {
    if (e.key === 'Enter' && !e.shiftKey) {
      e.preventDefault();
      handleSend();
    }
  };

  const handleQuickAction = (action: string) => {
    if (!selectedSpec) return;

    const prompts: Record<string, string> = {
      understand: '이 스펙에 대해 설명해줘',
      validate: '이 스펙에 문제가 있는지 검증해줘',
      gap: '구현 진행 상황을 알려줘',
      compliance: 'AI 기본법 준수 검사해줘',
      hada_think: 'HADA Think 워크플로우로 분석해줘',
      review: '리뷰 상태를 확인해줘',
    };

    if (prompts[action]) {
      assistant.send(prompts[action]);
    }
  };

  return (
    <div className="h-full flex flex-col">
      {/* 헤더 */}
      <div className="flex items-center justify-between px-6 py-4 border-b border-gray-200 dark:border-gray-700 bg-white dark:bg-gray-800">
        <div className="flex items-center gap-3">
          <div className="w-10 h-10 rounded-full bg-gradient-to-br from-blue-500 to-purple-600 flex items-center justify-center">
            <Bot className="w-6 h-6 text-white" />
          </div>
          <div>
            <div className="flex items-center gap-2">
              <h1 className="text-xl font-bold text-gray-900 dark:text-white">
                GIDO Assistant
              </h1>
              {/* LLM 상태 배지 */}
              <LlmStatusBadge
                online={llmStatus.online}
                provider={llmStatus.provider ?? undefined}
                model={llmStatus.model ?? undefined}
                onClick={() => llmStatus.refetch()}
              />
            </div>
            <p className="text-sm text-gray-500 dark:text-gray-400">
              {llmStatus.online && llmStatus.provider
                ? `${llmStatus.provider} ${llmStatus.model} 연결됨`
                : '로컬 모드 - HADA Think는 온라인 전환 필요'}
            </p>
          </div>
        </div>

        <div className="flex items-center gap-4">
          {/* 스펙 선택 */}
          <div className="w-64">
            {specsLoading ? (
              <div className="animate-pulse h-10 bg-gray-200 dark:bg-gray-700 rounded-lg" />
            ) : (
              <SpecSelector
                specs={specsData?.specs || []}
                value={selectedSpec}
                onChange={setSelectedSpec}
                disabled={assistant.isLoading}
              />
            )}
          </div>
          <ThemeToggle />
        </div>
      </div>

      {/* 퀵 액션 */}
      {selectedSpec && (
        <QuickActions
          onAction={handleQuickAction}
          disabled={assistant.isLoading}
        />
      )}

      {/* 대화 영역 */}
      <div className="flex-1 overflow-y-auto p-4 space-y-4 bg-gray-50 dark:bg-gray-900">
        {!selectedSpec ? (
          <div className="flex flex-col items-center justify-center h-full text-gray-400 gap-4">
            <Bot className="w-16 h-16 opacity-50" />
            <p className="text-lg">스펙을 선택해주세요</p>
          </div>
        ) : assistant.messages.length === 0 ? (
          <div className="flex flex-col items-center justify-center h-full text-gray-400 gap-6">
            <div className="w-20 h-20 rounded-full bg-gradient-to-br from-blue-500/20 to-purple-600/20 flex items-center justify-center">
              <Bot className="w-10 h-10 text-blue-500" />
            </div>
            <div className="text-center">
              <p className="text-lg font-medium text-gray-600 dark:text-gray-300">
                {selectedSpec} 스펙에 대해 물어보세요
              </p>
              <p className="text-sm mt-2">
                상단의 퀵 액션 버튼을 사용하거나 직접 질문해보세요
              </p>
            </div>
          </div>
        ) : (
          <>
            {assistant.messages.map((msg, idx) => (
              <ChatMessage
                key={idx}
                role={msg.role}
                content={msg.content}
                timestamp={msg.timestamp}
              />
            ))}
            {assistant.isLoading && (
              <ChatMessage
                role="assistant"
                content=""
                isLoading
              />
            )}
            <div ref={messagesEndRef} />
          </>
        )}
      </div>

      {/* 입력 영역 */}
      <div className="p-4 border-t border-gray-200 dark:border-gray-700 bg-white dark:bg-gray-800">
        <div className="flex gap-3">
          <button
            onClick={() => assistant.clear()}
            disabled={assistant.messages.length === 0 || assistant.isLoading}
            className="p-3 rounded-lg bg-gray-100 dark:bg-gray-700 hover:bg-gray-200 dark:hover:bg-gray-600 text-gray-600 dark:text-gray-300 disabled:opacity-50 transition-colors"
            title="대화 초기화"
          >
            <Trash2 className="w-5 h-5" />
          </button>
          <div className="flex-1 relative">
            <textarea
              value={input}
              onChange={(e) => setInput(e.target.value)}
              onKeyDown={handleKeyDown}
              placeholder={selectedSpec ? "메시지를 입력하세요..." : "먼저 스펙을 선택해주세요"}
              disabled={!selectedSpec || assistant.isLoading}
              rows={1}
              className="w-full px-4 py-3 pr-12 rounded-lg border border-gray-300 dark:border-gray-600 bg-white dark:bg-gray-700 text-gray-900 dark:text-white placeholder-gray-400 resize-none focus:ring-2 focus:ring-blue-500 focus:border-transparent disabled:opacity-50"
              style={{ minHeight: '48px', maxHeight: '120px' }}
            />
            <button
              onClick={handleSend}
              disabled={!input.trim() || !selectedSpec || assistant.isLoading}
              className="absolute right-2 top-1/2 -translate-y-1/2 p-2 rounded-lg bg-blue-500 hover:bg-blue-600 disabled:bg-gray-400 text-white transition-colors disabled:cursor-not-allowed"
            >
              <Send className="w-5 h-5" />
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
```

**Step 2: 커밋**

```bash
git add web/src/pages/GidoAssistant.tsx
git commit -m "feat(web): integrate LlmStatusBadge into GidoAssistant page"
```

---

## Task 7: 프론트엔드 - 빌드 및 백엔드 임베딩

**Files:**
- `web/` (프론트엔드 빌드)

**Step 1: 프론트엔드 빌드**

```bash
cd /mnt/d/DEV/KLIC-SpecDriven/GIDO/web
npm run build
```

Expected: `dist/` 디렉토리 생성

**Step 2: 백엔드 재빌드**

```bash
cd /mnt/d/DEV/KLIC-SpecDriven/GIDO
cargo build --release
```

**Step 3: 서버 실행 확인**

```bash
./target/release/gido tools web start
```

**Step 4: 커밋**

```bash
git add web/dist
git commit -m "chore(web): build production bundle with LlmStatusBadge"
```

---

## Task 8: 전체 테스트 및 검증

**Files:**
- 전체 시스템

**Step 1: 백엔드 테스트 전체 실행**

```bash
cd /mnt/d/DEV/KLIC-SpecDriven/GIDO
cargo test
```

Expected: All tests pass

**Step 2: 프론트엔드 테스트 전체 실행**

```bash
cd /mnt/d/DEV/KLIC-SpecDriven/GIDO/web
npm test
```

Expected: All tests pass

**Step 3: 수동 테스트 체크리스트**

- [ ] 서버 시작 후 http://localhost:5177 접속
- [ ] GIDO Assistant 페이지 진입
- [ ] 헤더에 상태 배지 표시 확인
- [ ] `.env`에 `LLM_PROVIDER=zhipu`, `ZHIPU_API_KEY=xxx` 설정 시 온라인 표시
- [ ] 상태 배지 클릭 시 새로고침
- [ ] 오프라인 상태에서 HADA Think 실행 시 안내 메시지
- [ ] 온라인 상태에서 HADA Think 정상 실행

**Step 4: 최종 커밋**

```bash
git add .
git commit -m "feat(assistant): complete LLM status display feature

- Add /api/assistant/status endpoint
- Add LlmStatusBadge component
- Integrate status badge into GidoAssistant page
- Add online mode check for HADA Think
- Support multiple LLM providers (zhipu, openai, anthropic, gemini)"
```

---

## 완료 확인

- [x] 백엔드 API: `/api/assistant/status` 엔드포인트
- [x] 프론트엔드: `LlmStatusBadge` 컴포넌트
- [x] 프론트엔드: `useLlmStatus` 훅
- [x] 통합: `GidoAssistant` 페이지에 상태 배지 표시
- [x] HADA Think: 오프라인 시 안내 메시지
- [x] 범용 LLM 제공자 지향
