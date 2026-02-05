---
spec_id: "craft-agents-oss-v2"
version: "2.0.0"
status: draft
tier: core
created: "2026-02-03"
updated: "2026-02-03"
author: "AI Analysis (Claude)"
description: "Craft Agents OSS - AI 기반 EARS + RFC 2119 스펙"
standards:
  - "EARS (Easy Approach to Requirements Syntax)"
  - "RFC 2119 (MUST/SHALL/SHOULD/MAY)"
analysis_method: "AI semantic analysis"
confidence: 0.85
---

# Craft Agents OSS Requirements Specification v2

> AI가 코드베이스를 분석하여 작성한 EARS + RFC 2119 형식 요구사항 명세서

## 1. 개요

### 1.1 시스템 설명

Craft Agents는 Claude Agent SDK를 기반으로 한 Electron 데스크톱 애플리케이션으로, 다중 세션 관리, MCP 서버 통합, REST API 연동을 제공하는 AI 에이전트 인터페이스입니다.

### 1.2 표준 준수

| 표준 | 설명 | 적용 범위 |
|------|------|----------|
| EARS | Easy Approach to Requirements Syntax | 모든 요구사항 형식 |
| RFC 2119 | MUST/SHALL/SHOULD/MAY 키워드 | 의무/권장 수준 명시 |

### 1.3 RFC 2119 키워드 정의

| 키워드 | 의미 |
|--------|------|
| **MUST**, **SHALL** | 절대적 필수 요구사항 |
| **MUST NOT**, **SHALL NOT** | 절대적 금지 사항 |
| **SHOULD** | 권장 사항 (특별한 사유 없이 준수) |
| **SHOULD NOT** | 비권장 사항 |
| **MAY** | 선택적 기능 |

---

## 2. 기능 요구사항 (Functional Requirements)

### 2.1 세션 관리 (Session Management)

#### G-SFR-SM-001 [MVP] 세션 생성
WHEN 사용자가 새 채팅을 요청하면,
THE SYSTEM **SHALL** 고유 ID를 가진 새 세션을 생성하고 워크스페이스에 저장해야 한다.

**근거**: `sessions.ts:createStoredSession`

#### G-SFR-SM-002 [MVP] 세션 목록 조회
THE SYSTEM **SHALL** 워크스페이스별로 모든 세션 목록을 조회할 수 있어야 한다.

**근거**: `sessions.ts:listStoredSessions`

#### G-SFR-SM-003 [MVP] 세션 로드
WHEN 사용자가 기존 세션을 선택하면,
THE SYSTEM **SHALL** JSONL 형식으로 저장된 전체 대화 기록을 로드해야 한다.

**근거**: `sessions.ts:loadStoredSession`

#### G-SFR-SM-004 [Core] 세션 메타데이터 업데이트
THE SYSTEM **SHALL** 세션의 제목, 상태, 플래그, 라벨을 업데이트할 수 있어야 한다.

**근거**: `sessions.ts:updateSessionMetadata`

#### G-SFR-SM-005 [Core] 세션 삭제
WHEN 사용자가 세션 삭제를 요청하면,
THE SYSTEM **SHALL** 세션 데이터와 첨부 파일을 모두 삭제해야 한다.

**근거**: `sessions.ts:deleteStoredSession`

#### G-SFR-SM-006 [Core] 세션 제목 자동 생성
WHEN 새 세션의 첫 메시지가 전송되면,
THE SYSTEM **SHOULD** AI를 사용하여 대화 내용 기반 제목을 자동 생성해야 한다.

**근거**: `utils:generateSessionTitle`

#### G-SFR-SM-007 [Product] 세션 압축 (Compaction)
WHEN 세션 컨텍스트가 한계에 도달하면,
THE SYSTEM **SHALL** 이전 대화를 요약하여 컨텍스트를 압축해야 한다.

**근거**: `sessions.ts:markStoredCompactionComplete`

---

### 2.2 에이전트 통합 (Agent Integration)

#### G-SFR-AG-001 [MVP] CraftAgent 초기화
THE SYSTEM **SHALL** Claude Agent SDK를 사용하여 CraftAgent 인스턴스를 생성해야 한다.

**근거**: `@craft-agent/shared/agent:CraftAgent`

#### G-SFR-AG-002 [MVP] 메시지 스트리밍
WHEN 에이전트가 응답을 생성하면,
THE SYSTEM **SHALL** 실시간 스트리밍으로 응답을 표시해야 한다.

**근거**: `AgentEvent` 타입 처리

#### G-SFR-AG-003 [MVP] 도구 실행 시각화
WHEN 에이전트가 도구를 호출하면,
THE SYSTEM **SHALL** 도구 이름, 입력, 출력을 시각적으로 표시해야 한다.

**근거**: `ToolDisplayMeta`

#### G-SFR-AG-004 [Core] 권한 모드 전환
THE SYSTEM **SHALL** 다음 세 가지 권한 모드를 지원해야 한다:
- `safe` (Explore): 읽기 전용
- `ask` (Ask to Edit): 승인 후 실행 (기본값)
- `allow-all` (Auto): 자동 승인

**근거**: `@craft-agent/shared/agent:setPermissionMode, PermissionMode`

#### G-SFR-AG-005 [Core] 사고 수준 설정
THE SYSTEM **SHOULD** 에이전트의 사고(thinking) 수준을 설정할 수 있어야 한다.

**근거**: `ThinkingLevel, DEFAULT_THINKING_LEVEL`

#### G-SFR-AG-006 [Product] 백그라운드 작업
THE SYSTEM **MAY** 장시간 실행되는 작업을 백그라운드에서 실행하고 진행 상황을 추적할 수 있어야 한다.

---

### 2.3 소스 관리 (Sources Management)

#### G-SFR-SRC-001 [MVP] MCP 서버 연결
THE SYSTEM **SHALL** MCP (Model Context Protocol) 서버에 연결할 수 있어야 한다.

**근거**: `@craft-agent/shared/sources:McpServerConfig`

#### G-SFR-SRC-002 [MVP] 소스 로드
WHEN 워크스페이스가 활성화되면,
THE SYSTEM **SHALL** 해당 워크스페이스의 모든 소스를 로드해야 한다.

**근거**: `loadWorkspaceSources, loadAllSources`

#### G-SFR-SRC-003 [Core] REST API 연동
THE SYSTEM **SHALL** OAuth 기반 REST API (Google, Slack, Microsoft)를 지원해야 한다.

**근거**: `isApiOAuthProvider`

#### G-SFR-SRC-004 [Core] 로컬 MCP 서버
THE SYSTEM **SHALL** stdio 기반 로컬 MCP 서버를 서브프로세스로 실행할 수 있어야 한다.

#### G-SFR-SRC-005 [Core] 소스 인증 상태 관리
WHEN 소스의 토큰이 만료되면,
THE SYSTEM **SHALL** 해당 소스를 재인증 필요 상태로 표시해야 한다.

**근거**: `credManager.markSourceNeedsReauth`

#### G-SFR-SRC-006 [Product] 대용량 응답 처리
WHEN 도구 응답이 60KB를 초과하면,
THE SYSTEM **SHOULD** Claude Haiku를 사용하여 의도 인식 요약을 수행해야 한다.

**근거**: README.md "Large Response Handling"

---

### 2.4 인증 (Authentication)

#### G-SFR-AUTH-001 [MVP] API 키 인증
THE SYSTEM **SHALL** Anthropic API 키를 사용한 인증을 지원해야 한다.

#### G-SFR-AUTH-002 [MVP] Claude Max 구독 인증
THE SYSTEM **SHALL** Claude Max 구독을 통한 인증을 지원해야 한다.

#### G-SFR-AUTH-003 [Core] OAuth 토큰 갱신
WHEN OAuth 토큰이 만료 5분 전이거나 이미 만료되었으면,
THE SYSTEM **SHALL** 자동으로 토큰을 갱신해야 한다.

**근거**: `sessions.ts:109-117` - 토큰 갱신 로직

#### G-SFR-AUTH-004 [Core] Google OAuth
THE SYSTEM **SHALL** Google OAuth (Gmail, Calendar, Drive)를 지원해야 한다.

#### G-SFR-AUTH-005 [Core] Slack OAuth
THE SYSTEM **SHALL** Slack OAuth를 지원해야 한다.

#### G-SFR-AUTH-006 [Core] Microsoft OAuth
THE SYSTEM **SHALL** Microsoft OAuth를 지원해야 한다.

---

### 2.5 자격증명 관리 (Credentials Management)

#### G-SFR-CRED-001 [MVP] 암호화 저장
THE SYSTEM **SHALL** 모든 자격증명을 AES-256-GCM으로 암호화하여 저장해야 한다.

**근거**: README.md "AES-256-GCM encrypted file storage"

#### G-SFR-CRED-002 [MVP] 자격증명 조회
THE SYSTEM **SHALL** 소스별 자격증명을 안전하게 조회할 수 있어야 한다.

**근거**: `getCredentialManager`

#### G-SFR-CRED-003 [Core] API 자격증명 분리
THE SYSTEM **SHALL** OAuth 토큰과 API 키를 별도로 관리해야 한다.

**근거**: `credManager.getToken, credManager.getApiCredential`

---

### 2.6 워크스페이스 (Workspaces)

#### G-SFR-WS-001 [MVP] 워크스페이스 생성
THE SYSTEM **SHALL** 여러 워크스페이스를 생성하고 관리할 수 있어야 한다.

**근거**: `getWorkspaces, getWorkspaceByNameOrId`

#### G-SFR-WS-002 [MVP] 워크스페이스 설정 로드
THE SYSTEM **SHALL** 워크스페이스별 설정(소스, 스킬, 테마)을 로드해야 한다.

**근거**: `loadWorkspaceConfig`

#### G-SFR-WS-003 [Core] 워크스페이스별 테마
THE SYSTEM **SHOULD** 워크스페이스별로 테마를 오버라이드할 수 있어야 한다.

---

### 2.7 스킬 (Skills)

#### G-SFR-SKL-001 [Core] 스킬 로드
THE SYSTEM **SHALL** 워크스페이스별 커스텀 스킬을 로드할 수 있어야 한다.

**근거**: `loadWorkspaceSkills, LoadedSkill`

#### G-SFR-SKL-002 [Core] @ 멘션 스킬
WHEN 사용자가 `@skill_name`으로 스킬을 멘션하면,
THE SYSTEM **SHALL** 해당 스킬 컨텍스트를 대화에 주입해야 한다.

#### G-SFR-SKL-003 [Product] Claude Code 스킬 임포트
THE SYSTEM **MAY** Claude Code에서 스킬을 임포트할 수 있어야 한다.

---

### 2.8 딥 링크 (Deep Linking)

#### G-SFR-DL-001 [Core] URL 스킴 처리
THE SYSTEM **SHALL** `craftagents://` URL 스킴을 처리해야 한다.

**근거**: `deep-link.ts`

#### G-SFR-DL-002 [Core] 네비게이션 지원
THE SYSTEM **SHALL** 다음 딥링크 경로를 지원해야 한다:
- `craftagents://allChats` - 전체 채팅
- `craftagents://allChats/chat/{sessionId}` - 특정 채팅
- `craftagents://settings` - 설정
- `craftagents://sources/source/{slug}` - 소스 정보
- `craftagents://action/new-chat` - 새 채팅 생성

---

### 2.9 창 관리 (Window Management)

#### G-SFR-WIN-001 [MVP] 메인 윈도우 생성
THE SYSTEM **SHALL** Electron 메인 윈도우를 생성하고 관리해야 한다.

**근거**: `window-manager.ts`

#### G-SFR-WIN-002 [Core] 창 상태 저장
THE SYSTEM **SHOULD** 창 위치와 크기를 저장하고 복원해야 한다.

**근거**: `window-state.ts`

#### G-SFR-WIN-003 [Core] 애플리케이션 메뉴
THE SYSTEM **SHALL** 플랫폼별 애플리케이션 메뉴를 제공해야 한다.

**근거**: `menu.ts`

---

### 2.10 자동 업데이트 (Auto Update)

#### G-SFR-UPD-001 [Core] 업데이트 확인
THE SYSTEM **SHOULD** 주기적으로 새 버전을 확인해야 한다.

**근거**: `auto-update.ts`

#### G-SFR-UPD-002 [Core] 업데이트 알림
WHEN 새 버전이 발견되면,
THE SYSTEM **SHALL** 사용자에게 알림을 표시해야 한다.

---

### 2.11 알림 (Notifications)

#### G-SFR-NTF-001 [Core] 시스템 알림
THE SYSTEM **SHOULD** 중요 이벤트에 대해 시스템 알림을 표시해야 한다.

**근거**: `notifications.ts`

---

### 2.12 검색 (Search)

#### G-SFR-SRH-001 [Core] 세션 검색
THE SYSTEM **SHALL** 세션 내용을 검색할 수 있어야 한다.

**근거**: `search.ts`

---

### 2.13 라벨 (Labels)

#### G-SFR-LBL-001 [Core] 자동 라벨링
WHEN 세션이 완료되면,
THE SYSTEM **SHOULD** 내용 기반 자동 라벨을 평가해야 한다.

**근거**: `evaluateAutoLabels, listLabels, extractLabelId`

---

### 2.14 첨부 파일 (Attachments)

#### G-SFR-ATT-001 [Core] 파일 첨부
THE SYSTEM **SHALL** 이미지, PDF, Office 문서를 첨부할 수 있어야 한다.

**근거**: `FileAttachment, StoredAttachment`

#### G-SFR-ATT-002 [Core] 자동 변환
WHEN 문서가 첨부되면,
THE SYSTEM **SHOULD** 에이전트가 처리할 수 있는 형식으로 자동 변환해야 한다.

---

## 3. 보안 요구사항 (Security Requirements)

### G-SER-001 [MVP] 자격증명 암호화
THE SYSTEM **MUST** 모든 자격증명을 AES-256-GCM으로 암호화해야 한다.

### G-SER-002 [MVP] 환경변수 필터링
WHEN 로컬 MCP 서버를 spawn하면,
THE SYSTEM **MUST** 민감한 환경변수를 필터링해야 한다:
- `ANTHROPIC_API_KEY`, `CLAUDE_CODE_OAUTH_TOKEN`
- `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, `AWS_SESSION_TOKEN`
- `GITHUB_TOKEN`, `GH_TOKEN`, `OPENAI_API_KEY`
- `GOOGLE_API_KEY`, `STRIPE_SECRET_KEY`, `NPM_TOKEN`

**근거**: README.md "Local MCP Server Isolation"

### G-SER-003 [Core] Preload 스크립트 격리
THE SYSTEM **SHALL** Context Bridge를 통해 렌더러 프로세스를 격리해야 한다.

---

## 4. 성능 요구사항 (Performance Requirements)

### G-PER-001 [Core] 스트리밍 응답
THE SYSTEM **SHOULD** 에이전트 응답을 100ms 이내에 스트리밍 시작해야 한다.

### G-PER-002 [Core] 대용량 응답 요약
WHEN 응답이 60KB를 초과하면,
THE SYSTEM **SHALL** 5초 이내에 요약을 완료해야 한다.

### G-PER-003 [Product] 성능 추적
THE SYSTEM **MAY** `perf.span`을 사용하여 주요 작업의 성능을 추적해야 한다.

**근거**: `perf.span('sources.buildServers', ...)`

---

## 5. 데이터 요구사항 (Data Requirements)

### G-DAR-001 [MVP] 세션 저장 형식
THE SYSTEM **SHALL** 세션 데이터를 JSONL 형식으로 저장해야 한다.

**근거**: `StoredSession, StoredMessage`

### G-DAR-002 [MVP] 설정 저장 경로
THE SYSTEM **SHALL** 모든 설정을 `~/.craft-agent/` 경로에 저장해야 한다.

### G-DAR-003 [Core] 워크스페이스 구조
THE SYSTEM **SHALL** 다음 워크스페이스 구조를 유지해야 한다:
```
~/.craft-agent/workspaces/{id}/
├── config.json
├── theme.json
├── sessions/
├── sources/
├── skills/
└── statuses/
```

---

## 6. 인터페이스 요구사항 (Interface Requirements)

### G-IFR-001 [MVP] IPC 채널
THE SYSTEM **SHALL** Electron IPC를 통해 메인/렌더러 프로세스 간 통신해야 한다.

**근거**: `IPC_CHANNELS`

### G-IFR-002 [Core] Claude Agent SDK 통합
THE SYSTEM **SHALL** `@anthropic-ai/claude-agent-sdk`를 통해 에이전트와 통신해야 한다.

**근거**: `createSdkMcpServer`

---

## 7. 헌법 준수 요구사항 (Constitution Compliance)

### G-COR-CONST-001 [MVP] TDD 준수
THE SYSTEM **SHALL** K-TDD-001, K-TDD-002 규칙을 준수해야 한다.

### G-COR-CONST-002 [MVP] 스펙 준수
THE SYSTEM **SHALL** K-SPEC-001, K-SPEC-002 규칙을 준수해야 한다.

### G-COR-CONST-003 [MVP] 보안 준수
THE SYSTEM **SHALL** K-SEC-001, K-SEC-002, K-SEC-003 규칙을 준수해야 한다.

---

## 부록 A: 용어 정의

| 용어 | 정의 |
|------|------|
| MCP | Model Context Protocol - 에이전트 도구 통신 프로토콜 |
| Source | 외부 데이터 소스 (MCP 서버, REST API, 로컬 파일) |
| Skill | 워크스페이스별 커스텀 에이전트 지시사항 |
| Session | 사용자-에이전트 간 대화 단위 |
| Workspace | 세션, 소스, 스킬을 그룹화하는 작업 공간 |

---

## 부록 B: 소스 파일 매핑

| 도메인 | 주요 파일 |
|--------|----------|
| Session Management | `apps/electron/src/main/sessions.ts` |
| Agent Integration | `packages/shared/src/agent/` |
| Sources | `packages/shared/src/sources/` |
| Credentials | `packages/shared/src/credentials/` |
| Configuration | `packages/shared/src/config/` |
| Deep Linking | `apps/electron/src/main/deep-link.ts` |
| Window Management | `apps/electron/src/main/window-manager.ts` |
| UI Components | `packages/ui/src/components/` |
