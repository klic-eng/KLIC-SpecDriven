---
id: craft-agents-oss-v2-tasks
title: "Craft Agents OSS 구현 태스크"
version: "2.0.0"
type: tasks
status: draft
created: "2026-02-03"
updated: "2026-02-03"
spec_id: craft-agents-oss-v2
depends: [craft-agents-oss-v2, craft-agents-oss-v2-design]
---

# Craft Agents OSS 구현 태스크

> TDD (Test-Driven Development) 원칙에 따라 작성된 구현 태스크

---

## 1. MVP 티어 태스크

### TASK-MVP-001: Session CRUD

**요구사항**: G-SFR-SM-001, G-SFR-SM-002, G-SFR-SM-003, G-SFR-SM-005

**TDD 단계**:

```gherkin
# RED: 실패하는 테스트 작성
Scenario: 새 세션 생성
  Given 워크스페이스 "workspace-1"이 존재하고
  When 새 세션을 생성하면
  Then 고유 ID를 가진 세션이 생성되어야 한다
  And 세션이 JSONL 파일로 저장되어야 한다

Scenario: 세션 목록 조회
  Given 워크스페이스에 3개의 세션이 존재하고
  When 세션 목록을 조회하면
  Then 3개의 세션 메타데이터가 반환되어야 한다

Scenario: 세션 로드
  Given 세션 "session-1"이 저장되어 있고
  When 세션을 로드하면
  Then 전체 대화 기록이 반환되어야 한다
```

**구현 파일**:
- `packages/shared/src/sessions/storage.ts`
- `packages/shared/src/sessions/types.ts`

---

### TASK-MVP-002: CraftAgent 초기화

**요구사항**: G-SFR-AG-001

**TDD 단계**:

```gherkin
Scenario: CraftAgent 인스턴스 생성
  Given 유효한 API 키가 설정되어 있고
  When CraftAgent를 생성하면
  Then Claude Agent SDK와 연결되어야 한다

Scenario: 메시지 전송
  Given CraftAgent가 초기화되어 있고
  When 메시지를 전송하면
  Then AgentEvent 스트림이 반환되어야 한다
```

**구현 파일**:
- `packages/shared/src/agent/craft-agent.ts`

---

### TASK-MVP-003: 자격증명 암호화

**요구사항**: G-SFR-CRED-001, G-SER-001

**TDD 단계**:

```gherkin
Scenario: 자격증명 암호화 저장
  Given API 키 "sk-test-key"가 있고
  When 자격증명을 저장하면
  Then AES-256-GCM으로 암호화되어야 한다
  And credentials.enc 파일에 저장되어야 한다

Scenario: 자격증명 복호화 조회
  Given 암호화된 자격증명이 저장되어 있고
  When 자격증명을 조회하면
  Then 원본 값이 반환되어야 한다
```

**구현 파일**:
- `packages/shared/src/credentials/manager.ts`
- `packages/shared/src/credentials/crypto.ts`

---

### TASK-MVP-004: IPC 통신

**요구사항**: G-IFR-001

**TDD 단계**:

```gherkin
Scenario: 세션 생성 IPC
  Given Renderer 프로세스에서
  When SESSION_CREATE 채널로 요청하면
  Then Main 프로세스에서 세션이 생성되어야 한다
  And 결과가 Renderer로 전달되어야 한다
```

**구현 파일**:
- `apps/electron/src/main/ipc.ts`
- `apps/electron/src/preload/index.ts`

---

### TASK-MVP-005: 환경변수 필터링

**요구사항**: G-SER-002

**TDD 단계**:

```gherkin
Scenario: MCP 서버 spawn 시 환경변수 필터링
  Given ANTHROPIC_API_KEY가 환경에 설정되어 있고
  When 로컬 MCP 서버를 spawn하면
  Then 서브프로세스에 ANTHROPIC_API_KEY가 전달되지 않아야 한다
```

**구현 파일**:
- `packages/shared/src/sources/mcp-spawner.ts`

---

## 2. Core 티어 태스크

### TASK-CORE-001: 세션 메타데이터 관리

**요구사항**: G-SFR-SM-004, G-SFR-SM-006

**TDD 단계**:

```gherkin
Scenario: 세션 제목 업데이트
  Given 세션 "session-1"이 존재하고
  When 제목을 "새 프로젝트"로 변경하면
  Then 메타데이터가 업데이트되어야 한다

Scenario: 자동 제목 생성
  Given 새 세션에 첫 메시지가 전송되었고
  When 자동 제목 생성이 트리거되면
  Then AI가 대화 기반 제목을 생성해야 한다
```

---

### TASK-CORE-002: 권한 모드 시스템

**요구사항**: G-SFR-AG-004

**TDD 단계**:

```gherkin
Scenario: Safe 모드에서 쓰기 차단
  Given 권한 모드가 "safe"이고
  When 에이전트가 파일 쓰기를 시도하면
  Then 작업이 차단되어야 한다

Scenario: Ask 모드에서 승인 요청
  Given 권한 모드가 "ask"이고
  When 에이전트가 파일 쓰기를 시도하면
  Then 사용자에게 승인 요청이 표시되어야 한다

Scenario: Allow-All 모드에서 자동 승인
  Given 권한 모드가 "allow-all"이고
  When 에이전트가 파일 쓰기를 시도하면
  Then 자동으로 승인되어야 한다
```

---

### TASK-CORE-003: MCP 서버 연결

**요구사항**: G-SFR-SRC-001, G-SFR-SRC-002

**TDD 단계**:

```gherkin
Scenario: MCP 서버 연결
  Given MCP 서버 설정이 있고
  When 서버에 연결하면
  Then MCP 프로토콜로 통신할 수 있어야 한다

Scenario: 워크스페이스 소스 로드
  Given 워크스페이스에 3개의 소스가 설정되어 있고
  When 워크스페이스가 활성화되면
  Then 3개의 소스가 모두 로드되어야 한다
```

---

### TASK-CORE-004: OAuth 토큰 관리

**요구사항**: G-SFR-AUTH-003, G-SFR-AUTH-004, G-SFR-AUTH-005, G-SFR-AUTH-006

**TDD 단계**:

```gherkin
Scenario: 토큰 자동 갱신
  Given Google OAuth 토큰이 만료 4분 전이고
  When API 요청이 발생하면
  Then 토큰이 자동으로 갱신되어야 한다

Scenario: 만료된 토큰 처리
  Given OAuth 토큰이 만료되었고
  When API 요청이 발생하면
  Then 토큰 갱신을 시도해야 한다
  And 갱신 실패 시 재인증 필요 상태로 표시해야 한다
```

---

### TASK-CORE-005: 딥 링크 처리

**요구사항**: G-SFR-DL-001, G-SFR-DL-002

**TDD 단계**:

```gherkin
Scenario: 채팅 딥링크
  Given 앱이 실행 중이고
  When "craftagents://allChats/chat/session-1" URL을 열면
  Then session-1 채팅으로 이동해야 한다

Scenario: 새 채팅 딥링크
  Given 앱이 실행 중이고
  When "craftagents://action/new-chat" URL을 열면
  Then 새 채팅이 생성되어야 한다
```

---

### TASK-CORE-006: 스킬 시스템

**요구사항**: G-SFR-SKL-001, G-SFR-SKL-002

**TDD 단계**:

```gherkin
Scenario: 워크스페이스 스킬 로드
  Given 워크스페이스에 2개의 스킬이 정의되어 있고
  When 스킬을 로드하면
  Then 2개의 LoadedSkill이 반환되어야 한다

Scenario: @ 멘션으로 스킬 주입
  Given "code-review" 스킬이 로드되어 있고
  When 사용자가 "@code-review" 멘션과 함께 메시지를 보내면
  Then 스킬 컨텍스트가 대화에 주입되어야 한다
```

---

### TASK-CORE-007: 창 상태 관리

**요구사항**: G-SFR-WIN-001, G-SFR-WIN-002

**TDD 단계**:

```gherkin
Scenario: 창 위치 저장
  Given 메인 윈도우가 (100, 200) 위치에 있고
  When 앱을 종료하면
  Then 창 위치가 저장되어야 한다

Scenario: 창 위치 복원
  Given 이전 창 위치가 저장되어 있고
  When 앱을 시작하면
  Then 저장된 위치에 창이 표시되어야 한다
```

---

### TASK-CORE-008: 라벨 시스템

**요구사항**: G-SFR-LBL-001

**TDD 단계**:

```gherkin
Scenario: 자동 라벨 평가
  Given 세션에 코드 리뷰 대화가 있고
  When 세션이 완료되면
  Then "code-review" 라벨이 자동 적용되어야 한다
```

---

### TASK-CORE-009: 파일 첨부

**요구사항**: G-SFR-ATT-001, G-SFR-ATT-002

**TDD 단계**:

```gherkin
Scenario: 이미지 첨부
  Given 사용자가 PNG 파일을 드래그앤드롭하면
  When 메시지에 첨부하면
  Then 이미지가 세션에 저장되어야 한다

Scenario: PDF 자동 변환
  Given 사용자가 PDF를 첨부하면
  When 에이전트에 전달할 때
  Then 텍스트로 변환되어야 한다
```

---

## 3. Product 티어 태스크

### TASK-PROD-001: 세션 압축

**요구사항**: G-SFR-SM-007

**TDD 단계**:

```gherkin
Scenario: 컨텍스트 한계 도달 시 압축
  Given 세션 컨텍스트가 한계에 도달하고
  When 새 메시지를 전송하면
  Then 이전 대화가 요약되어야 한다
  And 요약이 새 컨텍스트로 사용되어야 한다
```

---

### TASK-PROD-002: 대용량 응답 요약

**요구사항**: G-SFR-SRC-006

**TDD 단계**:

```gherkin
Scenario: 60KB 초과 응답 요약
  Given 도구 응답이 100KB이고
  When 에이전트에 전달할 때
  Then Claude Haiku로 요약되어야 한다
  And 원본 의도가 보존되어야 한다
```

---

### TASK-PROD-003: 성능 추적

**요구사항**: G-PER-003

**TDD 단계**:

```gherkin
Scenario: 작업 성능 측정
  Given 소스 빌드 작업이 시작되고
  When 작업이 완료되면
  Then 소요 시간이 기록되어야 한다
```

---

## 4. 체크리스트

### MVP 완료 기준

- [ ] TASK-MVP-001: Session CRUD
- [ ] TASK-MVP-002: CraftAgent 초기화
- [ ] TASK-MVP-003: 자격증명 암호화
- [ ] TASK-MVP-004: IPC 통신
- [ ] TASK-MVP-005: 환경변수 필터링

### Core 완료 기준

- [ ] TASK-CORE-001: 세션 메타데이터 관리
- [ ] TASK-CORE-002: 권한 모드 시스템
- [ ] TASK-CORE-003: MCP 서버 연결
- [ ] TASK-CORE-004: OAuth 토큰 관리
- [ ] TASK-CORE-005: 딥 링크 처리
- [ ] TASK-CORE-006: 스킬 시스템
- [ ] TASK-CORE-007: 창 상태 관리
- [ ] TASK-CORE-008: 라벨 시스템
- [ ] TASK-CORE-009: 파일 첨부

### Product 완료 기준

- [ ] TASK-PROD-001: 세션 압축
- [ ] TASK-PROD-002: 대용량 응답 요약
- [ ] TASK-PROD-003: 성능 추적
