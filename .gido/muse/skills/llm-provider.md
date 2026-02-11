# SKILL: LLM Provider Abstraction

## Domain
GIDO LLM Integration - Multiple AI Provider Support

## When to Use
Adding new LLM providers (OpenAI, Anthropic, Gemini, Zhipu, etc.)

## Pattern

### 1. Provider Trait

```rust
#[async_trait]
pub trait LlmProvider: Send + Sync {
    async fn chat(&self, messages: &[Message]) -> Result<String, LlmError>;
    async fn stream_chat(&self, messages: &[Message]) -> Pin<Box<dyn Stream<Item = String> + Send>>;
    fn supports_streaming(&self) -> bool;
}
```

### 2. Provider Implementation

```rust
pub struct OpenAiProvider {
    client: AsyncOpenAI<OpenAI>,
    model: String,
}

#[async_trait]
impl LlmProvider for OpenAiProvider {
    async fn chat(&self, messages: &[Message]) -> Result<String, LlmError> {
        let chat = ChatCompletion::new(&self.model, messages.clone());
        // Implementation
    }
}
```

### 3. Context Builder

```rust
pub struct LlmContextBuilder {
    messages: Vec<Message>,
    tools: Vec<Tool>,
    temperature: f32,
}
```

## Files Using This Pattern
- `src/llm/openai.rs` (6 occurrences)
- `src/llm/anthropic.rs` (5 occurrences)
- `src/llm/gemini.rs` (8 occurrences)
- `src/llm/zhipu.rs` (8 occurrences)
- `src/llm/custom.rs` (6 occurrences)

## Confidence
90% (33 occurrences across 5 provider implementations)

## Validation
- Consistent async_trait usage
- Streaming support via Pin<Box<dyn Stream>>
- Error handling with LlmError
