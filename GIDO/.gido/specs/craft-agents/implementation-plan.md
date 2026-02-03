# Craft Agents OSS - Implementation Plan

**Version**: 1.0
**Date**: 2026-02-03
**Tier**: MVP → Core → Product

---

## Overview

이 문서는 Craft Agents OSS의 티어별 구현 계획입니다.
역공학으로 추출한 219+ 요구사항을 3개 Phase로 분류하여 구현 순서를 정의합니다.

---

## Phase 1: MVP (96 요구사항)

### 1.1 데이터 모델 정의 [MUST]

| ID | 태스크 | 우선순위 | 의존성 | 파일 |
|----|--------|----------|--------|------|
| 1.1.1 | Workspace 타입 정의 | MUST | - | core/src/types/workspace.ts |
| 1.1.2 | Session 타입 정의 | MUST | 1.1.1 | core/src/types/session.ts |
| 1.1.3 | Message 타입 정의 | MUST | 1.1.2 | core/src/types/message.ts |
| 1.1.4 | AgentEvent union 정의 | MUST | 1.1.3 | core/src/types/message.ts |
| 1.1.5 | 경로 유틸리티 | MUST | - | core/src/utils/paths.ts |
| 1.1.6 | 메시지 ID 생성 | MUST | - | core/src/types/message.ts |

### 1.2 에이전트 기본 기능 [MUST]

| ID | 태스크 | 우선순위 | 의존성 | 파일 |
|----|--------|----------|--------|------|
| 1.2.1 | CraftAgent 클래스 초기화 | MUST | 1.1.* | shared/src/agent/craft-agent.ts |
| 1.2.2 | chat() async generator | MUST | 1.2.1 | shared/src/agent/craft-agent.ts |
| 1.2.3 | 권한 모드 enum | MUST | - | shared/src/agent/mode-manager.ts |
| 1.2.4 | ModeManager 싱글톤 | MUST | 1.2.3 | shared/src/agent/mode-manager.ts |
| 1.2.5 | 기본 이벤트 발생 | MUST | 1.1.4 | shared/src/agent/craft-agent.ts |

### 1.3 인증 코어 [MUST]

| ID | 태스크 | 우선순위 | 의존성 | 파일 |
|----|--------|----------|--------|------|
| 1.3.1 | PKCE 유틸리티 | MUST | - | shared/src/auth/pkce.ts |
| 1.3.2 | Claude OAuth 플로우 | MUST | 1.3.1 | shared/src/auth/claude-oauth.ts |
| 1.3.3 | 토큰 리프레시 뮤텍스 | MUST | 1.3.2 | shared/src/auth/state.ts |
| 1.3.4 | AES-256-GCM 암호화 | MUST | - | shared/src/credentials/backends/secure-storage.ts |
| 1.3.5 | CredentialManager 싱글톤 | MUST | 1.3.4 | shared/src/credentials/manager.ts |

### 1.4 MCP 클라이언트 [MUST]

| ID | 태스크 | 우선순위 | 의존성 | 파일 |
|----|--------|----------|--------|------|
| 1.4.1 | HTTP 전송 지원 | MUST | - | shared/src/mcp/client.ts |
| 1.4.2 | Stdio 전송 지원 | MUST | - | shared/src/mcp/client.ts |
| 1.4.3 | 환경 변수 필터링 | MUST | 1.4.2 | shared/src/mcp/client.ts |
| 1.4.4 | 헬스체크 connect() | MUST | 1.4.1, 1.4.2 | shared/src/mcp/client.ts |

### 1.5 UI 기본 [MUST]

| ID | 태스크 | 우선순위 | 의존성 | 파일 |
|----|--------|----------|--------|------|
| 1.5.1 | SessionViewer 컴포넌트 | MUST | 1.1.* | ui/src/chat/SessionViewer.tsx |
| 1.5.2 | TurnCard 상태 머신 | MUST | 1.5.1 | ui/src/chat/TurnCard.tsx |
| 1.5.3 | 메시지 그룹화 로직 | MUST | 1.1.3 | ui/src/chat/turn-utils.ts |
| 1.5.4 | 기본 Markdown 렌더링 | MUST | - | ui/src/markdown/Markdown.tsx |
| 1.5.5 | CodeBlock 컴포넌트 | MUST | 1.5.4 | ui/src/markdown/CodeBlock.tsx |

### 1.6 Electron 코어 [MUST]

| ID | 태스크 | 우선순위 | 의존성 | 파일 |
|----|--------|----------|--------|------|
| 1.6.1 | 앱 라이프사이클 | MUST | - | electron/src/main/index.ts |
| 1.6.2 | 윈도우 매니저 | MUST | 1.6.1 | electron/src/main/window-manager.ts |
| 1.6.3 | IPC 채널 등록 | MUST | 1.6.2 | electron/src/main/ipc.ts |
| 1.6.4 | 세션 매니저 | MUST | 1.2.* | electron/src/main/sessions.ts |
| 1.6.5 | 경로 검증 보안 | MUST | - | electron/src/main/ipc.ts |
| 1.6.6 | preload 스크립트 | MUST | 1.6.3 | electron/src/preload/index.ts |
| 1.6.7 | React 앱 초기화 | MUST | 1.5.* | electron/src/renderer/index.tsx |

---

## Phase 2: Core (94 요구사항)

### 2.1 에이전트 고급 기능 [SHOULD]

| ID | 태스크 | 우선순위 | 의존성 | 파일 |
|----|--------|----------|--------|------|
| 2.1.1 | 세션 스코프 도구 | SHOULD | 1.2.* | shared/src/agent/session-scoped-tools.ts |
| 2.1.2 | 계획 제출 인터페이스 | SHOULD | 2.1.1 | shared/src/agent/session-scoped-tools.ts |
| 2.1.3 | 인증 플로우 통합 | SHOULD | 1.3.* | shared/src/agent/session-scoped-tools.ts |
| 2.1.4 | 권한 패턴 매칭 | SHOULD | 1.2.3 | shared/src/agent/permissions-config.ts |
| 2.1.5 | Bash 명령 필터링 | SHOULD | 2.1.4 | shared/src/agent/mode-manager.ts |
| 2.1.6 | MCP 도구 패턴 매칭 | SHOULD | 2.1.4 | shared/src/agent/mode-manager.ts |
| 2.1.7 | 이벤트 상관관계 (turnId) | SHOULD | 1.1.4 | shared/src/agent/craft-agent.ts |
| 2.1.8 | 세션 리줌 지원 | SHOULD | 1.2.2 | shared/src/agent/craft-agent.ts |

### 2.2 인증 통합 [SHOULD]

| ID | 태스크 | 우선순위 | 의존성 | 파일 |
|----|--------|----------|--------|------|
| 2.2.1 | 콜백 서버 (포트 바인딩) | SHOULD | - | shared/src/auth/callback-server.ts |
| 2.2.2 | Google OAuth | SHOULD | 2.2.1 | shared/src/auth/google-oauth.ts |
| 2.2.3 | Slack OAuth | SHOULD | 2.2.1 | shared/src/auth/slack-oauth.ts |
| 2.2.4 | Microsoft OAuth | SHOULD | 2.2.1 | shared/src/auth/microsoft-oauth.ts |
| 2.2.5 | 커스텀 MCP OAuth | SHOULD | 2.2.1 | shared/src/auth/oauth.ts |
| 2.2.6 | 레거시 토큰 마이그레이션 | SHOULD | 1.3.3 | shared/src/auth/state.ts |

### 2.3 MCP 검증 [SHOULD]

| ID | 태스크 | 우선순위 | 의존성 | 파일 |
|----|--------|----------|--------|------|
| 2.3.1 | 도구 발견 | SHOULD | 1.4.* | shared/src/mcp/client.ts |
| 2.3.2 | Anthropic 속성명 검증 | SHOULD | 2.3.1 | shared/src/mcp/validation.ts |
| 2.3.3 | 스키마 재귀 순회 | SHOULD | 2.3.2 | shared/src/mcp/validation.ts |
| 2.3.4 | HTTP 검증 플로우 | SHOULD | 2.3.1 | shared/src/mcp/validation.ts |
| 2.3.5 | Stdio 검증 플로우 | SHOULD | 2.3.1 | shared/src/mcp/validation.ts |
| 2.3.6 | 에러 카테고리화 | SHOULD | 2.3.4, 2.3.5 | shared/src/mcp/validation.ts |

### 2.4 UI 고급 기능 [SHOULD]

| ID | 태스크 | 우선순위 | 의존성 | 파일 |
|----|--------|----------|--------|------|
| 2.4.1 | 활동 상세 표시 | SHOULD | 1.5.2 | ui/src/chat/TurnCard.tsx |
| 2.4.2 | 활동 트리 뷰 | SHOULD | 2.4.1 | ui/src/chat/TurnCard.tsx |
| 2.4.3 | 응답 버퍼링 알고리즘 | SHOULD | 1.5.2 | ui/src/chat/ResponseCard.tsx |
| 2.4.4 | 스트리밍 스로틀 | SHOULD | 2.4.3 | ui/src/chat/ResponseCard.tsx |
| 2.4.5 | JSON 블록 렌더링 | SHOULD | 1.5.4 | ui/src/markdown/MarkdownJsonBlock.tsx |
| 2.4.6 | Diff 블록 렌더링 | SHOULD | 1.5.4 | ui/src/markdown/MarkdownDiffBlock.tsx |
| 2.4.7 | Mermaid 다이어그램 | SHOULD | 1.5.4 | ui/src/markdown/MarkdownMermaidBlock.tsx |
| 2.4.8 | Shiki 캐시 (LRU) | SHOULD | 1.5.5 | ui/src/markdown/CodeBlock.tsx |
| 2.4.9 | 파일 경로 클릭 | SHOULD | 1.5.4 | ui/src/markdown/Markdown.tsx |

### 2.5 Electron 기능 [SHOULD]

| ID | 태스크 | 우선순위 | 의존성 | 파일 |
|----|--------|----------|--------|------|
| 2.5.1 | 딥링크 라우팅 | SHOULD | 1.6.1 | electron/src/main/index.ts |
| 2.5.2 | 타입 안전 네비게이션 | SHOULD | 1.6.7 | electron/src/renderer/lib/navigation.ts |
| 2.5.3 | 테마 시스템 | SHOULD | 1.6.7 | electron/src/renderer/lib/theme.ts |
| 2.5.4 | 권한 요청 UI | SHOULD | 2.1.4 | electron/src/renderer/components/PermissionRequest.tsx |
| 2.5.5 | Sentry 초기화 | SHOULD | 1.6.1 | electron/src/main/sentry.ts |
| 2.5.6 | 에러 캡처 | SHOULD | 2.5.5 | electron/src/main/sentry.ts |

---

## Phase 3: Product (29 요구사항)

### 3.1 에이전트 제품 기능 [MAY]

| ID | 태스크 | 우선순위 | 의존성 | 파일 |
|----|--------|----------|--------|------|
| 3.1.1 | 백그라운드 태스크 이벤트 | MAY | 2.1.7 | shared/src/agent/craft-agent.ts |
| 3.1.2 | Thinking 레벨 설정 | MAY | 1.2.1 | shared/src/agent/craft-agent.ts |
| 3.1.3 | 설정 워처 (핫 리로드) | MAY | 1.6.4 | shared/src/config/watcher.ts |

### 3.2 인증 제품 기능 [MAY]

| ID | 태스크 | 우선순위 | 의존성 | 파일 |
|----|--------|----------|--------|------|
| 3.2.1 | 워크스페이스 스코프 자격증명 | MAY | 1.3.5 | shared/src/credentials/manager.ts |
| 3.2.2 | 소스 스코프 자격증명 | MAY | 3.2.1 | shared/src/credentials/manager.ts |
| 3.2.3 | 하드웨어 UUID 암호화 (v2) | MAY | 1.3.4 | shared/src/credentials/backends/secure-storage.ts |
| 3.2.4 | 레거시 v1 자동 마이그레이션 | MAY | 3.2.3 | shared/src/credentials/backends/secure-storage.ts |

### 3.3 UI 제품 기능 [MAY]

| ID | 태스크 | 우선순위 | 의존성 | 파일 |
|----|--------|----------|--------|------|
| 3.3.1 | Todo 리스트 시각화 | MAY | 1.5.2 | ui/src/chat/TodoList.tsx |
| 3.3.2 | 활동 그룹 (Task 서브에이전트) | MAY | 2.4.2 | ui/src/chat/ActivityGroup.tsx |
| 3.3.3 | 접이식 헤딩 | MAY | 1.5.4 | ui/src/markdown/CollapsibleMarkdown.tsx |

### 3.4 Electron 제품 기능 [MAY]

| ID | 태스크 | 우선순위 | 의존성 | 파일 |
|----|--------|----------|--------|------|
| 3.4.1 | 자동 업데이트 감지 | MAY | 1.6.1 | electron/src/main/auto-update.ts |
| 3.4.2 | 업데이트 다운로드 | MAY | 3.4.1 | electron/src/main/auto-update.ts |
| 3.4.3 | 업데이트 설치 및 재시작 | MAY | 3.4.2 | electron/src/main/auto-update.ts |
| 3.4.4 | 멀티 인스턴스 개발 지원 | MAY | 1.6.1 | electron/src/main/index.ts |
| 3.4.5 | 플랫폼별 패키징 (DMG/NSIS/AppImage) | MAY | - | electron-builder.yml |

---

## Risk Assessment

### 기술적 리스크

| 리스크 | 영향도 | 발생 확률 | 완화 전략 |
|--------|--------|-----------|-----------|
| SDK 호환성 변경 | 높음 | 중간 | SDK 버전 고정, 래퍼 레이어 |
| 암호화 키 손실 | 높음 | 낮음 | 복구 메커니즘, 문서화 |
| MCP 서버 장애 | 중간 | 중간 | 타임아웃, 재시도 로직 |
| 크로스 플랫폼 호환성 | 중간 | 높음 | 플랫폼별 테스트, CI/CD |

### 보안 리스크

| 리스크 | 영향도 | 발생 확률 | 완화 전략 |
|--------|--------|-----------|-----------|
| 경로 순회 공격 | 높음 | 중간 | 경로 검증, 화이트리스트 |
| 자격증명 유출 | 높음 | 낮음 | AES-256-GCM, 환경 변수 |
| XSS (마크다운) | 중간 | 낮음 | 입력 검증, CSP |

---

## Test Strategy

### 단위 테스트

```
packages/core/src/**/*.test.ts
packages/shared/src/**/*.test.ts
packages/ui/src/**/*.test.ts
```

### 통합 테스트

```
apps/electron/src/__tests__/
- IPC 채널 테스트
- 세션 매니저 테스트
- 윈도우 매니저 테스트
```

### E2E 테스트

```
- 앱 시작 및 종료
- 세션 생성 및 채팅
- 파일 첨부 및 도구 실행
- OAuth 플로우
```

---

## Next Steps

1. **스펙 검토**: 팀과 함께 requirements.md 검토
2. **우선순위 조정**: 비즈니스 요구사항에 따라 Phase 조정
3. **TDD 시작**: `/gido:amen`으로 MVP 구현 시작
4. **CI/CD 구성**: 테스트 자동화 파이프라인 구축

---

## Commands

```bash
# MVP 구현 시작
/gido:amen craft-agents --tier mvp

# Core 구현
/gido:amen craft-agents --tier core

# 진행 상황 확인
/gido:progress craft-agents

# 스펙 검증
/gido:validate craft-agents
```

---

**Document Version**: 1.0
**Created by**: /gido:plan (역공학)
**Status**: READY FOR REVIEW
