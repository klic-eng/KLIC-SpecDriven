---
# Context Engineering

# 기본 식별 정보
id: context-engineering
title: "Context Engineering 시스템"
version: "1.0.0"

# 스펙 메타데이터
type: requirements
status: draft
priority: high

# 날짜 정보
created: 2026-02-15
updated: 2026-02-15

# 의존성
depends: []

# 영향 분석용 관련 파일
related_files:
  - "src/commands/context/mod.rs"
  - "src/context/engine.rs"
  - "web/src/pages/ContextEngineering/index.tsx"

# 자동 분류 (--auto-classify 미사용)
auto_classification:
  enabled: false

# 플랫폼 설정
platforms:
  claude: { enabled: true, model: sonnet }
  gemini: { enabled: true, model: auto }
  codex: { enabled: true, model: codex }

# AI 어시스턴트 지시사항
instructions:
  language: ko
  style: concise
  format: ears
  tdd: true

# 컨텍스트 파일 (AI 에이전트용)
context_files:
  required:
    - path: "./CLAUDE.md"
      when: "always"
      purpose: "프로젝트 구조, 빌드 명령어, 코딩 규칙"
    - path: "./AGENTS.md"
      when: "if_exists"
      purpose: "에이전트별 역할과 협업 규칙"
  recommended:
    - path: "./.gido/specs/context-engineering/requirements.md"
      when: "before_implementation"
      purpose: "요구사항 확인"

# AI 에이전트 지시사항
ai_instructions: |
  1. 코드 작성 전: CLAUDE.md를 읽고 프로젝트 규칙 숙지
  2. 협업 시: AGENTS.md를 읽고 역할 분담 확인
  3. 구현 시: requirements.md의 해당 요구사항 ID 확인
  4. TDD 준수: 테스트 먼저 작성 후 구현

tags: [gido, spec-driven, context-engineering, ai, llm]
refs: []

---

# Context Engineering 시스템 요구사항

> 스펙: context-engineering
> 버전: 1.0.0
> 작성일: 2026-02-15
> 상태: 초안

## Context

### Current State

- **기존 코드**: 없음 (신규 기능)
- **인프라**: GIDO CLI 내에 통합 예정, 웹 대시보드는 React 기반
- **문제점**: AI 에이전트가 작업 시 필요한 컨텍스트를 수동으로 선택해야 함, 토큰 예산 관리 어려움, 팀 간 컨텍스트 공유 미흡

### Dependencies

| Dependency | Version | Purpose |
|------------|---------|---------|
| tiktoken | latest | 토큰 카운팅 |
| tree-sitter | 0.20+ | AST 파싱 (Rust, TS, Python) |
| sqlite | 3.x | 컨텍스트 저장소 |

### Related Files

| File Path | Relationship | Notes |
|-----------|--------------|-------|
| `GIDO/src/commands/context/mod.rs` | created | CLI 진입점 |
| `GIDO/src/context/engine.rs` | created | 핵심 엔진 |
| `GIDO/web/src/pages/ContextEngineering/index.tsx` | created | 웹 UI |

---

## 개요 (Overview)

### 목적 (Purpose)

AI 에이전트가 효과적으로 작업할 수 있도록 최적의 컨텍스트를 자동으로 수집, 필터링, 조합하여 제공하는 시스템. 팀 대화에서 논의된 "컨텍스트 엔지니어링을 어떻게 최선으로 구현할지"에 대한 고민을 해결.

### 범위 (Scope)

- **포함 (In Scope)**:
  - 컨텍스트 자동 수집 및 필터링
  - 관련성 점수 계산
  - 토큰 예산 관리
  - 팀 협업 기반 정보 공유
  - 피드백 루프를 통한 품질 개선

- **제외 (Out of Scope)**:
  - LLM 모델 자체 튜닝
  - 실시간 스트리밍 컨텍스트

### 이해관계자 (Stakeholders)

| 역할 | 이름 | 책임 |
|------|------|------|
| Product Owner | 키바 | 방향성 결정 |
| Tech Lead | 박기범 | 아키텍처 승인 |
| Developer | Claudroid | 구현 |
| Expert Reviewer | 고수님들 | 피드백 및 수정 |

---

## 0. 헌법 준수 (G-COR-CONST)

### 0.1 GIDO 개발 규칙

🟢 **[G-COR-CONST-001]** MVP
WHEN 개발자가 새로운 기능을 구현하면
THE SYSTEM SHALL 프로덕션 코드 작성 전 실패하는 테스트를 먼저 작성해야 한다 (MUST)
- K-TDD-001 준수

🟢 **[G-COR-CONST-002]** MVP
WHEN 코드가 머지 요청되면
THE SYSTEM SHALL 해당 기능에 대한 테스트 존재 여부를 검증해야 한다 (MUST)
- K-TDD-002 준수

🟢 **[G-COR-CONST-003]** MVP
WHEN 기능을 구현하면
THE SYSTEM SHALL 이 requirements.md에 명시된 요구사항만 구현해야 한다 (MUST)
- K-SPEC-001 준수

### 0.2 한국 AI 기본법

🟢 **[G-COR-CONST-004]** MVP
WHEN AI 기능이 사용자 데이터를 처리하면
THE SYSTEM SHALL 고영향 AI 여부를 평가하고 해당 시 사용자에게 고지해야 한다 (MUST)
- K-LAW_001, K-LAW_002 준수

---

## 1. 기능 요구사항 (Functional Requirements)

### 1.1 컨텍스트 자동 수집 (Context Collection)

🟢 **[G-SFR-CTX-001]** MVP: 파일 시스템 스캔
WHEN 사용자가 작업 디렉토리를 지정하면
THE SYSTEM SHALL 관련 파일들을 자동으로 스캔하여 컨텍스트 후보로 수집해야 한다 (MUST)
- **수용 기준**:
  - [ ] .gitignore 규칙 준수
  - [ ] 바이너리 파일 제외
  - [ ] 순환 참조 방지

🟢 **[G-SFR-CTX-002]** MVP: 메타데이터 추출
WHEN 파일이 스캔되면
THE SYSTEM SHALL 파일 타입, 크기, 수정일, 의존성 정보를 추출해야 한다 (MUST)
- **수용 기준**:
  - [ ] Rust, TypeScript, Python 지원
  - [ ] AST 기반 심볼 추출
  - [ ] import/export 관계 분석

🔵 **[G-SFR-CTX-003]** Core: Git 히스토리 분석
WHEN 컨텍스트 수집이 요청되면
THE SYSTEM SHALL 최근 커밋 히스토리에서 변경된 파일들의 가중치를 높여야 한다 (SHOULD)
- **수용 기준**:
  - [ ] 최근 10개 커밋 분석
  - [ ] 수정 빈도 기반 가중치
  - [ ] 작성자 정보 포함

### 1.2 관련성 점수 계산 (Relevance Scoring)

🟢 **[G-SFR-REL-001]** MVP: 키워드 매칭
WHEN 사용자 쿼리가 입력되면
THE SYSTEM SHALL 파일 내용과 쿼리 키워드 간의 관련성 점수를 계산해야 한다 (MUST)
- **수용 기준**:
  - [ ] TF-IDF 기반 점수
  - [ ] 한국어 형태소 분석 지원
  - [ ] 코드 심볼명 가중치

🔵 **[G-SFR-REL-002]** Core: 시맨틱 유사도
WHEN 시맨틱 검색이 활성화되면
THE SYSTEM SHALL 임베딩 기반 유사도를 계산하여 관련성을 판단해야 한다 (SHOULD)
- **수용 기준**:
  - [ ] 임베딩 캐싱
  - [ ] 배치 처리 최적화
  - [ ] 코사인 유사도 계산

🟡 **[G-SFR-REL-003]** Product: 사용자 피드백 학습
WHEN 사용자가 컨텍스트 품질에 피드백을 제공하면
THE SYSTEM SHALL 점수 계산 가중치를 조정해야 한다 (SHOULD)
- **수용 기준**:
  - [ ] 명시적 피드백 (좋아요/싫어요)
  - [ ] 암시적 피드백 (선택/무시)
  - [ ] 온라인 학습 지원

### 1.3 토큰 예산 관리 (Token Budget Management)

🟢 **[G-SFR-TOK-001]** MVP: 토큰 카운팅
WHEN 컨텍스트가 조합되면
THE SYSTEM SHALL 총 토큰 수를 계산하여 예산 내로 유지해야 한다 (MUST)
- **수용 기준**:
  - [ ] tiktoken 기준 계산
  - [ ] 모델별 한계 반영
  - [ ] 여유분 10% 확보

🟢 **[G-SFR-TOK-002]** MVP: 우선순위 기반 잘라내기
WHEN 토큰 예산을 초과하면
THE SYSTEM SHALL 낮은 관련성 점수의 파일부터 제외해야 한다 (MUST)
- **수용 기준**:
  - [ ] 점수 기반 정렬
  - [ ] 부분 파일 포함 지원
  - [ ] 필수 파일 보호

🔵 **[G-SFR-TOK-003]** Core: 스마트 요약
WHEN 파일이 너무 길면
THE SYSTEM SHALL 핵심 내용만 요약하여 포함해야 한다 (SHOULD)
- **수용 기준**:
  - [ ] 함수 시그니처 유지
  - [ ] 주요 로직 발췌
  - [ ] 원본 링크 포함

### 1.4 팀 협업 기능 (Team Collaboration)

🟢 **[G-SFR-TEAM-001]** MVP: 컨텍스트 공유
WHEN 팀원이 컨텍스트 세트를 생성하면
THE SYSTEM SHALL 이를 팀 전체가 재사용할 수 있도록 저장해야 한다 (MUST)
- **수용 기준**:
  - [ ] 템플릿 저장/불러오기
  - [ ] 버전 관리
  - [ ] 권한 설정

🔵 **[G-SFR-TEAM-002]** Core: 피드백 루프
WHEN 전문가가 컨텍스트를 검토하면
THE SYSTEM SHALL 수정 제안을 저장하고 학습에 반영해야 한다 (SHOULD)
- **수용 기준**:
  - [ ] diff 기반 수정 제안
  - [ ] 승인 워크플로우
  - [ ] 자동 개선 제안

🟡 **[G-SFR-TEAM-003]** Product: 실시간 협업
WHEN 여러 팀원이 동시 작업하면
THE SYSTEM SHALL 컨텍스트 변경사항을 실시간 동기화해야 한다 (SHOULD)
- **수용 기준**:
  - [ ] WebSocket 기반 동기화
  - [ ] 충돌 해결
  - [ ] 변경 이력 추적

### 1.5 품질 개선 (Quality Improvement)

🔵 **[G-SFR-QA-001]** Core: 컨텍스트 품질 점수
WHEN 컨텍스트가 생성되면
THE SYSTEM SHALL 품질 점수를 계산하고 표시해야 한다 (SHOULD)
- **수용 기준**:
  - [ ] 완전성 점수
  - [ ] 관련성 점수
  - [ ] 최신성 점수

🟡 **[G-SFR-QA-002]** Product: A/B 테스트
WHEN 새로운 컨텍스트 전략을 도입하면
THE SYSTEM SHALL 기존 전략과 비교 테스트를 지원해야 한다 (MAY)
- **수용 기준**:
  - [ ] 자동 분할 테스트
  - [ ] 통계적 유의성 검증
  - [ ] 결과 시각화

---

## 2. 비기능 요구사항 (Non-Functional Requirements)

### 2.1 성능 (G-PER)

🟢 **[G-PER-CTX-001]** MVP: 응답 시간
WHEN 사용자가 컨텍스트 생성을 요청하면
THE SYSTEM SHALL 3초 이내에 결과를 반환해야 한다 (MUST)
- **수용 기준**:
  - [ ] P95 < 3초
  - [ ] P99 < 5초
  - [ ] 타임아웃 처리

🔵 **[G-PER-CTX-002]** Core: 대용량 처리
WHEN 프로젝트가 10,000개 이상의 파일을 포함하면
THE SYSTEM SHALL 인덱싱을 통해 성능을 유지해야 한다 (SHOULD)
- **수용 기준**:
  - [ ] 증분 인덱싱
  - [ ] 병렬 처리
  - [ ] 메모리 효율성

### 2.2 보안 (G-SER)

🟢 **[G-SER-CTX-001]** MVP: 민감 정보 필터링
WHEN 컨텍스트를 수집하면
THE SYSTEM SHALL API 키, 비밀번호 등 민감 정보를 자동으로 마스킹해야 한다 (MUST)
- **수용 기준**:
  - [ ] 정규식 기반 탐지
  - [ ] .env 파일 제외
  - [ ] 로그 마스킹

🟢 **[G-SER-CTX-002]** MVP: 접근 제어
WHEN 팀 컨텍스트에 접근하면
THE SYSTEM SHALL 사용자 권한을 검증해야 한다 (MUST)
- **수용 기준**:
  - [ ] RBAC 지원
  - [ ] 감사 로그
  - [ ] 세션 관리

### 2.3 확장성 (G-QUR)

🔵 **[G-QUR-CTX-001]** Core: 플러그인 아키텍처
WHEN 새로운 컨텍스트 소스가 필요하면
THE SYSTEM SHALL 플러그인을 통해 쉽게 확장 가능해야 한다 (SHOULD)
- **수용 기준**:
  - [ ] 플러그인 API
  - [ ] 동적 로딩
  - [ ] 설정 기반 활성화

---

## 3. 인터페이스 요구사항 (Interface Requirements)

### 3.1 CLI 인터페이스 (G-IIR-CLI)

🟢 **[G-IIR-CLI-001]** MVP: 기본 명령어
WHEN 사용자가 `gido context` 명령을 실행하면
THE SYSTEM SHALL 컨텍스트 관련 서브명령어를 제공해야 한다 (MUST)
- **수용 기준**:
  - [ ] `gido context collect` - 수집
  - [ ] `gido context show` - 표시
  - [ ] `gido context export` - 내보내기

### 3.2 API 인터페이스 (G-BIR-API)

🔵 **[G-BIR-API-001]** Core: REST API
WHEN 외부 시스템이 컨텍스트를 요청하면
THE SYSTEM SHALL RESTful API를 통해 제공해야 한다 (SHOULD)
- **수용 기준**:
  - [ ] GET /api/context - 조회
  - [ ] POST /api/context - 생성
  - [ ] PUT /api/context/:id - 수정

### 3.3 웹 UI (G-UIR)

🟡 **[G-UIR-001]** Product: 대시보드
WHEN 사용자가 웹 대시보드에 접속하면
THE SYSTEM SHALL 컨텍스트 품질 시각화를 제공해야 한다 (MAY)
- **수용 기준**:
  - [ ] 파일 관계 그래프
  - [ ] 토큰 사용량 차트
  - [ ] 품질 점수 트렌드

---

## 4. 제약조건 (Constraints)

### 기술적 제약조건

- Rust 1.70+ 기반 구현
- SQLite 또는 파일 기반 저장소
- 최대 200K 토큰 컨텍스트 지원

### 비즈니스 제약조건

- MVP는 2주 내 완료
- Core 기능은 1개월 내 완료
- 외부 의존성 최소화

---

## 5. 가정사항 (Assumptions)

- 사용자는 기본적인 CLI 사용법을 알고 있음
- 프로젝트는 git으로 버전 관리됨
- 주요 프로그래밍 언어는 Rust, TypeScript, Python

---

## 티어 분류 (Tier Classification)

| 아이콘 | 티어 | RFC 2119 | 설명 | 수량 |
|--------|------|----------|------|------|
| 🟢 | MVP | SHALL | 필수 구현 | 12개 |
| 🔵 | Core | SHALL | 핵심 기능 | 8개 |
| 🟡 | Product | SHOULD | 권장 기능 | 4개 |
| 🔴 | RFP | MAY | 선택 기능 | 0개 |

---

## 변경 이력 (Revision History)

| 버전 | 날짜 | 작성자 | 변경내용 |
|------|------|--------|----------|
| 1.0.0 | 2026-02-15 | GIDO CLI | 팀 대화 기반 초기 초안 |

---

## 관련 문서

- [설계 문서](design.md) - Context Engineering 아키텍처
- [구현 태스크](tasks.md) - Context Engineering 구현 계획
- [인수 조건](acceptance.md) - Context Engineering 검증 시나리오
- [조종 문서](steering.md) - Context Engineering 방향성
