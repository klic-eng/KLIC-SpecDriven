---
name: gido:assistant
description: GIDO 어시스턴트 - 자연어 명령 처리
cli_command: gido assistant
category: chatbot
arguments:
  - name: message
    description: 자연어 명령 메시지
    required: true
examples:
  - command: gido assistant "스펙 생성해줘"
    description: 스펙 생성 요청
  - command: gido assistant "코드 분석해줘"
    description: 코드 분석 요청
related:
  - gido:spec
  - gido:analyze:gap
  - gido:tdd
workflows:
  - name: "Assistant Workflow"
    steps:
      - gido:assistant
      - intent_classification
      - skill_execution
      - response_generation
---

# /gido:assistant - GIDO 어시스턴트

## 개요 (Overview)

GIDO 플랫폼의 모든 기능을 자연어로 제어할 수 있는 AI 어시스턴트입니다.

## 사용 방법

### CLI

```bash
gido assistant "<메시지>"
```

### API

```bash
curl -X POST http://localhost:5555/api/assistant/chat \
  -H "Content-Type: application/json" \
  -d '{"message": "스펙 생성해줘", "session_id": "user123"}'
```

## 지원하는 의도 (Intents)

### 스펙 관련

| 의도 | 예시 명령 | 실행 스킬 |
|------|-----------|-----------|
| 스펙 생성 | "스펙 생성해줘", "새로운 요구사항 작성" | `gido:spec` |
| 스펙 검증 | "스펙 검증해줘", "EARS 형식 확인" | `gido:check:spec` |
| 갭 분석 | "스펙과 코드 갭 분석" | `gido:analyze:gap` |

### 코드 관련

| 의도 | 예시 명령 | 실행 스킬 |
|------|-----------|-----------|
| 코드 생성 | "코드 생성해줘", "구현해줘" | `gido:code:create` |
| 코드 리뷰 | "코드 리뷰해줘" | `gido:code:review` |
| 코드 수정 | "버그 수정해줘" | `gido:code:fix` |
| TDD | "TDD로 개발해줘" | `gido:tdd` |

### 분석 관련

| 의도 | 예시 명령 | 실행 스킬 |
|------|-----------|-----------|
| 감성 분석 | "감성 분석 실행" | `gido:muse:analyze` |
| 추천 | "다음 단계 추천" | `gido:muse:suggest` |

## 대화 세션

### 세션 생성

```json
POST /api/assistant/session
{
  "spec_id": "user-auth"
}
```

### 메시지 전송

```json
POST /api/assistant/chat
{
  "message": "사용자 인증 스펙 작성해줘",
  "session_id": "session-uuid"
}
```

### 응답 형식

```json
{
  "intent": "create_spec",
  "response": "스펙을 생성하겠습니다. 프로젝트 이름을 입력해주세요.",
  "suggestions": ["user-auth", "payment-gateway"]
}
```

## GIDO 헌법 준수

- **K-THINK-001**: AI 사고 과정은 영어로 수행
- **K-SPEC-002**: EARS + RFC 2119 형식 사용

## 관련 명령

| 명령 | 설명 |
|------|------|
| `/gido:spec` | 스펙 작성 |
| `/gido:tdd` | TDD 구현 |
| `/gido:muse` | MUSE 시스템 |
