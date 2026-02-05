---
id: craft-agents-oss-v2-acceptance
title: "Craft Agents OSS 인수 조건"
version: "2.0.0"
type: acceptance
status: draft
created: "2026-02-03"
updated: "2026-02-03"
spec_id: craft-agents-oss-v2
depends: [craft-agents-oss-v2]
---

# Craft Agents OSS 인수 조건 (Acceptance Criteria)

> Given-When-Then 형식의 인수 조건 명세

---

## AC-001: 세션 생성

**요구사항 ID**: G-SFR-SM-001

### 시나리오 1: 정상적인 세션 생성

```gherkin
Given 사용자가 워크스페이스 "My Workspace"에 있고
  And Anthropic API 키가 설정되어 있을 때
When 사용자가 "New Chat" 버튼을 클릭하면
Then 새 세션이 생성되어야 하고
  And 세션에 고유 UUID가 할당되어야 하고
  And 세션이 ~/.craft-agent/workspaces/{id}/sessions/에 저장되어야 하고
  And 채팅 입력창이 활성화되어야 한다
```

### 시나리오 2: API 키 미설정 시

```gherkin
Given 사용자가 워크스페이스에 있고
  And Anthropic API 키가 설정되어 있지 않을 때
When 사용자가 새 채팅을 시작하려고 하면
Then 설정 안내 메시지가 표시되어야 하고
  And API 키 설정 페이지로 이동할 수 있어야 한다
```

---

## AC-002: 메시지 스트리밍

**요구사항 ID**: G-SFR-AG-002

### 시나리오 1: 정상적인 응답 스트리밍

```gherkin
Given 세션이 활성화되어 있고
  And CraftAgent가 초기화되어 있을 때
When 사용자가 "Hello, Claude!"를 전송하면
Then 응답이 실시간으로 스트리밍되어야 하고
  And 타이핑 인디케이터가 표시되어야 하고
  And 완료 후 전체 응답이 표시되어야 한다
```

### 시나리오 2: 응답 중단

```gherkin
Given 에이전트가 응답을 스트리밍 중일 때
When 사용자가 Stop 버튼을 클릭하면
Then 응답 스트리밍이 즉시 중단되어야 하고
  And 중단 시점까지의 응답이 저장되어야 한다
```

---

## AC-003: 권한 모드 전환

**요구사항 ID**: G-SFR-AG-004

### 시나리오 1: Safe 모드 (Explore)

```gherkin
Given 권한 모드가 "safe"로 설정되어 있을 때
When 에이전트가 파일 쓰기를 시도하면
Then 작업이 차단되어야 하고
  And "읽기 전용 모드입니다" 메시지가 표시되어야 한다
```

### 시나리오 2: Ask 모드

```gherkin
Given 권한 모드가 "ask"로 설정되어 있을 때
When 에이전트가 파일 쓰기를 시도하면
Then 승인 다이얼로그가 표시되어야 하고
  And 사용자가 "Allow"를 선택하면 작업이 실행되어야 하고
  And 사용자가 "Deny"를 선택하면 작업이 취소되어야 한다
```

### 시나리오 3: SHIFT+TAB으로 모드 전환

```gherkin
Given 채팅 입력창이 포커스되어 있을 때
When 사용자가 SHIFT+TAB을 누르면
Then 권한 모드가 순환되어야 한다 (safe → ask → allow-all → safe)
  And 현재 모드가 UI에 표시되어야 한다
```

---

## AC-004: MCP 소스 연결

**요구사항 ID**: G-SFR-SRC-001

### 시나리오 1: MCP 서버 연결 성공

```gherkin
Given 워크스페이스에 Linear MCP 설정이 있고
  And Linear 자격증명이 저장되어 있을 때
When 워크스페이스가 활성화되면
Then Linear MCP 서버에 연결되어야 하고
  And 소스 상태가 "connected"로 표시되어야 하고
  And Linear 도구가 에이전트에서 사용 가능해야 한다
```

### 시나리오 2: 인증 필요 상태

```gherkin
Given 워크스페이스에 Slack 소스가 설정되어 있고
  And OAuth 토큰이 만료되었을 때
When 워크스페이스가 활성화되면
Then 소스 상태가 "auth_required"로 표시되어야 하고
  And 재인증 버튼이 표시되어야 한다
```

---

## AC-005: OAuth 토큰 자동 갱신

**요구사항 ID**: G-SFR-AUTH-003

### 시나리오 1: 토큰 만료 전 자동 갱신

```gherkin
Given Google OAuth 토큰의 만료 시간이 3분 남았을 때
When Google API 요청이 발생하면
Then 토큰이 자동으로 갱신되어야 하고
  And 새 토큰이 암호화되어 저장되어야 하고
  And API 요청이 새 토큰으로 실행되어야 한다
```

### 시나리오 2: 갱신 실패 처리

```gherkin
Given OAuth 토큰이 만료되었고
  And 리프레시 토큰도 유효하지 않을 때
When 토큰 갱신을 시도하면
Then 소스가 "auth_required" 상태로 변경되어야 하고
  And 사용자에게 재인증 안내가 표시되어야 한다
```

---

## AC-006: 자격증명 암호화

**요구사항 ID**: G-SFR-CRED-001, G-SER-001

### 시나리오 1: 자격증명 저장

```gherkin
Given 사용자가 API 키를 입력했을 때
When 자격증명을 저장하면
Then AES-256-GCM으로 암호화되어야 하고
  And ~/.craft-agent/credentials.enc에 저장되어야 하고
  And 평문이 디스크에 저장되지 않아야 한다
```

### 시나리오 2: 자격증명 조회

```gherkin
Given 암호화된 자격증명이 저장되어 있을 때
When 앱이 자격증명을 로드하면
Then 복호화된 원본 값이 반환되어야 하고
  And 메모리에서만 평문이 사용되어야 한다
```

---

## AC-007: 딥 링크 처리

**요구사항 ID**: G-SFR-DL-001, G-SFR-DL-002

### 시나리오 1: 특정 채팅으로 이동

```gherkin
Given Craft Agents가 실행 중이고
  And 세션 "abc123"이 존재할 때
When "craftagents://allChats/chat/abc123" URL을 열면
Then 세션 "abc123"이 로드되어야 하고
  And 채팅 뷰가 해당 세션을 표시해야 한다
```

### 시나리오 2: 앱이 실행 중이 아닐 때

```gherkin
Given Craft Agents가 실행 중이 아닐 때
When "craftagents://allChats" URL을 열면
Then Craft Agents가 시작되어야 하고
  And 전체 채팅 목록 뷰가 표시되어야 한다
```

---

## AC-008: 환경변수 필터링

**요구사항 ID**: G-SER-002

### 시나리오 1: 민감한 환경변수 차단

```gherkin
Given ANTHROPIC_API_KEY="sk-secret"가 환경에 설정되어 있고
  And 로컬 MCP 서버를 spawn해야 할 때
When MCP 서버 프로세스가 시작되면
Then 서브프로세스 환경에 ANTHROPIC_API_KEY가 없어야 하고
  And GITHUB_TOKEN, AWS_SECRET_ACCESS_KEY 등도 필터링되어야 한다
```

### 시나리오 2: 명시적 환경변수 전달

```gherkin
Given 소스 설정에 env: { CUSTOM_VAR: "value" }가 있을 때
When MCP 서버 프로세스가 시작되면
Then CUSTOM_VAR="value"가 서브프로세스에 전달되어야 한다
```

---

## AC-009: 세션 제목 자동 생성

**요구사항 ID**: G-SFR-SM-006

### 시나리오 1: 첫 메시지 기반 제목 생성

```gherkin
Given 새 세션이 생성되었고
  And 제목이 "New Chat"일 때
When 첫 메시지 "React 컴포넌트에서 성능 최적화 방법을 알려줘"를 전송하면
Then AI가 대화 내용을 분석하고
  And 제목이 "React 성능 최적화" 같은 요약으로 변경되어야 한다
```

---

## AC-010: 대용량 응답 요약

**요구사항 ID**: G-SFR-SRC-006

### 시나리오 1: 60KB 초과 응답 처리

```gherkin
Given 에이전트가 파일 목록 도구를 호출하고
  And 결과가 100KB일 때
When 응답을 에이전트에 전달하면
Then Claude Haiku가 응답을 요약해야 하고
  And 원본 의도(_intent 필드)가 반영된 요약이 생성되어야 하고
  And 요약된 응답이 에이전트에 전달되어야 한다
```

---

## AC-011: 스킬 @ 멘션

**요구사항 ID**: G-SFR-SKL-002

### 시나리오 1: 스킬 컨텍스트 주입

```gherkin
Given 워크스페이스에 "code-review" 스킬이 정의되어 있고
  And 스킬 내용이 "코드 리뷰 가이드라인..."일 때
When 사용자가 "@code-review 이 PR을 검토해줘"를 전송하면
Then "code-review" 스킬 컨텍스트가 대화에 주입되어야 하고
  And 에이전트가 가이드라인을 따라 응답해야 한다
```

---

## AC-012: 파일 첨부

**요구사항 ID**: G-SFR-ATT-001

### 시나리오 1: 이미지 드래그앤드롭

```gherkin
Given 채팅 입력창이 활성화되어 있을 때
When 사용자가 PNG 파일을 드래그앤드롭하면
Then 이미지 미리보기가 표시되어야 하고
  And 첨부 파일이 세션 폴더에 저장되어야 하고
  And 메시지 전송 시 에이전트가 이미지를 분석할 수 있어야 한다
```
