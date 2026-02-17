---
# 지식 그래프 시각화 및 인사이트 대시보드

# 기본 식별 정보
id: knowledge-graph-dashboard
title: "지식 그래프 시각화 및 인사이트 대시보드"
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
  - "src/commands/web/handlers/knowledge.rs"
  - "web/src/pages/KnowledgeGraph.tsx"
  - "web/src/components/knowledge/GraphView.tsx"

# 자동 분류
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

tags: [knowledge-graph, visualization, dashboard, llm-context, insight]
refs:
  - conversation: "팀 대화 (2026-02-15) - 지식 그래프 시각화 논의"
  - inspiration: "Obsidian Graph View, Grafana, Palantir"

---

# 지식 그래프 시각화 및 인사이트 대시보드

> 스펙: knowledge-graph-dashboard
> 버전: 1.0.0
> 작성일: 2026-02-15
> 상태: 초안
> 출처: 팀 대화 기반 요구사항 추출

## 배경 (Context)

### 문제 정의

팀 대화에서 식별된 핵심 문제들:

1. **TUI의 한계**: 터미널 UI는 개발자용으로 제한적, 기획자/디자이너 친화적이지 않음
2. **시각화의 허상**: Obsidian 스타일 그래프는 "보여주기용" - 실제 인사이트 제공 부족
3. **할루시네이션 문제**: LLM이 맥락을 이해하지 못해 잘못된 출력 생성
4. **Human-in-the-Loop 불가피**: 지식 구조화에 여전히 인간 전처리 필요

### 목표

> "시각화는 수단이고, 목적은 LLM 출력 품질 향상" - 킹크랩

그래프 관계도를 넘어서 **실질적인 인사이트**를 제공하는 대시보드 구축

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

### 1.1 지식 그래프 시각화 (G-SFR-GRAPH)

🟢 **[G-SFR-GRAPH-001]** MVP - 노드 관계도 표시
WHEN 사용자가 지식 베이스를 조회하면
THE SYSTEM SHALL 문서 간 연결 관계를 그래프 형태로 시각화해야 한다 (MUST)
- **수용 기준**:
  - [ ] 노드는 문서/노트를 나타낸다
  - [ ] 엣지는 참조/링크 관계를 나타낸다
  - [ ] 최소 100개 노드까지 렌더링 가능해야 한다

🟢 **[G-SFR-GRAPH-002]** MVP - 인터랙티브 탐색
WHEN 사용자가 노드를 클릭하면
THE SYSTEM SHALL 해당 노드의 상세 정보를 사이드패널에 표시해야 한다 (MUST)
- **수용 기준**:
  - [ ] 문서 제목, 요약, 연결된 노드 목록 표시
  - [ ] 더블클릭 시 원본 문서로 이동

🔵 **[G-SFR-GRAPH-003]** Core - 클러스터링
WHEN 사용자가 관련 노드들을 선택하면
THE SYSTEM SHALL 선택된 노드들을 클러스터로 그룹화할 수 있어야 한다 (MUST)
- **출처**: "우클릭하면 노트끼리 묶어서 AI로 보낼 수 있어요" - 박기범

🔵 **[G-SFR-GRAPH-004]** Core - 줌/팬
WHEN 사용자가 그래프를 탐색하면
THE SYSTEM SHALL 줌인/줌아웃 및 패닝을 지원해야 한다 (MUST)
- **수용 기준**:
  - [ ] 마우스 휠로 줌
  - [ ] 드래그로 패닝
  - [ ] 미니맵 표시

### 1.2 AI 인사이트 생성 (G-SFR-AI)

🔵 **[G-SFR-AI-001]** Core - 클러스터 분석
WHEN 사용자가 클러스터를 AI에 전송하면
THE SYSTEM SHALL 선택된 노드들에 대한 인사이트를 생성해야 한다 (MUST)
- **수용 기준**:
  - [ ] 주제 요약
  - [ ] 숨겨진 연결 관계 발견
  - [ ] 추가 탐색 제안
- **출처**: "거기서 나온 인사이트나 해설은 다시 메모가 되어 저장" - 박기범

🟡 **[G-SFR-AI-002]** Product - 자동 관계 추천
WHEN 새 문서가 추가되면
THE SYSTEM SHOULD 기존 문서와의 잠재적 연결 관계를 추천해야 한다 (SHOULD)
- **출처**: "내가 지금 모은 지식이 어느 부분에 집중되어 있고 어떻게 사슬처럼 연결되어 있는지" - 코딩러

🟡 **[G-SFR-AI-003]** Product - 할루시네이션 감소
WHEN LLM이 컨텍스트를 조회하면
THE SYSTEM SHOULD 그래프 관계를 기반으로 관련성 높은 컨텍스트만 전달해야 한다 (SHOULD)
- **출처**: "할루시네이션 없애려고 저거하는건데" - 킹크랩

### 1.3 대시보드 (G-SFR-DASH)

🟢 **[G-SFR-DASH-001]** MVP - 웹 기반 UI
WHEN 비개발자가 대시보드에 접근하면
THE SYSTEM SHALL 별도 설치 없이 웹 브라우저에서 접근 가능해야 한다 (MUST)
- **출처**: "저는 팀내에 기획자나 디자이너도 보기 좋게" - 트롤

🔵 **[G-SFR-DASH-002]** Core - 지식 밀도 시각화
WHEN 대시보드가 로드되면
THE SYSTEM SHALL 어느 영역에 지식이 집중되어 있는지 히트맵으로 표시해야 한다 (MUST)
- **출처**: "이런 부분과 이렇게 연결되어 있으면 앞으로는 이 부분을 좀 파봐야겠네" - 코딩러

🔵 **[G-SFR-DASH-003]** Core - 품질 지표
WHEN 지식 베이스 상태를 조회하면
THE SYSTEM SHALL 다음 지표를 표시해야 한다 (MUST)
- 연결되지 않은 고립 노드 수
- 평균 연결도
- 최근 활동 트렌드
- **출처**: "관계도일뿐이고 저걸 이용해서 출력물을 고도화" - 킹크랩

### 1.4 외부 통합 (G-SFR-INT)

🟡 **[G-SFR-INT-001]** Product - NotebookLM 연동
WHERE NotebookLM 연동이 설정된 경우
THE SYSTEM SHALL NotebookLM 소스를 그래프에 통합할 수 있어야 한다 (MAY)
- **출처**: "노트북lm mcp 등이랑 다 엮이면 뭔가 편할거 같은 느낌" - 코딩러

🟡 **[G-SFR-INT-002]** Product - Notion 연동
WHERE Notion 연동이 설정된 경우
THE SYSTEM SHALL Notion 데이터베이스를 지식 소스로 사용할 수 있어야 한다 (MAY)
- **출처**: "노션으로 아직 만족하기는 하는데" - 코딩러

🔴 **[G-SFR-INT-003]** RFP - n8n 워크플로우 통합
WHERE n8n 연동이 설정된 경우
THE SYSTEM MAY n8n 대시보드 플로우와 지식 그래프를 통합할 수 있다 (MAY)
- **출처**: "n8n에 구현된 대시보드 flow 들이 지식쪽과 합체되어야함" - 킹크랩

---

## 2. 비기능 요구사항 (Non-Functional Requirements)

### 2.1 성능 (G-SNR-PERF)

🟢 **[G-SNR-PERF-001]** MVP
WHEN 사용자가 그래프를 로드하면
THE SYSTEM SHALL 1000개 노드까지 2초 이내에 렌더링해야 한다 (MUST)

🔵 **[G-SNR-PERF-002]** Core
WHILE 그래프가 표시 중일 때
THE SYSTEM SHALL 60fps 이상의 부드러운 인터랙션을 유지해야 한다 (MUST)

### 2.2 사용성 (G-SNR-UX)

🟢 **[G-SNR-UX-001]** MVP
WHEN 비개발자가 대시보드를 사용하면
THE SYSTEM SHALL 별도 교육 없이 직관적으로 사용할 수 있어야 한다 (MUST)
- **출처**: "노인네들 원하는게 이런거라 github 쳐다도 안봄" - 킹크랩

🔵 **[G-SNR-UX-002]** Core
WHEN 그래프가 복잡해지면
THE SYSTEM SHALL 현기증 나지 않도록 적절한 레이아웃 알고리즘을 적용해야 한다 (MUST)
- **출처**: "전 옵시디언 그래프로 보이는거보면 현기증나서 꺼버림" - 킹크랩

### 2.3 신뢰성 (G-SNR-REL)

🔵 **[G-SNR-REL-001]** Core
WHEN AI 인사이트 생성이 실패하면
THE SYSTEM SHALL 사용자에게 명확한 에러 메시지와 재시도 옵션을 제공해야 한다 (MUST)

---

## 3. 인터페이스 요구사항 (Interface Requirements)

### 3.1 UI 요구사항 (G-UIR)

🟢 **[G-UIR-001]** MVP
WHEN 대시보드가 렌더링되면
THE SYSTEM SHALL 1280px ~ 2560px 화면 너비를 지원해야 한다 (MUST)
- 대형 모니터/프로젝터 지원

🔵 **[G-UIR-002]** Core
WHERE 다크모드가 설정된 경우
THE SYSTEM SHALL 다크 테마를 제공해야 한다 (MUST)

### 3.2 API 요구사항 (G-BIR-API)

🟢 **[G-BIR-API-001]** MVP
WHEN 그래프 데이터를 요청하면
THE SYSTEM SHALL 노드/엣지 목록을 JSON 형식으로 반환해야 한다 (MUST)

🟢 **[G-BIR-API-002]** MVP
WHEN AI 인사이트를 요청하면
THE SYSTEM SHALL 선택된 노드 ID 배열을 받아 인사이트를 반환해야 한다 (MUST)

---

## 4. 제약조건 (Constraints)

### 기술적 제약조건

- **TUI 포기**: 개발자 편의용 TUI는 제외, 웹 대시보드에 집중
- **그래프 복잡도**: 10,000개 노드 이상은 별도 최적화 필요
- **AI 모델**: Claude/GPT API 사용, 온프레미스 모델은 Product 티어

### 비즈니스 제약조건

- MVP는 개발자 + 기획자 사용 가능 수준
- 외부 통합은 Product 티어부터

---

## 5. 가정사항 (Assumptions)

- 지식 베이스는 마크다운 파일 또는 데이터베이스 형태로 존재
- 사용자는 기본적인 그래프 개념(노드, 엣지)을 이해
- AI API 키는 사용자가 직접 제공

---

## 티어 분류 (Tier Classification)

| 아이콘 | 티어 | 범위 | 설명 |
|--------|------|------|------|
| 🟢 | MVP | 그래프 시각화 + 기본 UI | 개발자/기획자 사용 가능 |
| 🔵 | Core | 클러스터링 + AI 인사이트 | 실질적 가치 제공 |
| 🟡 | Product | 외부 통합 + 자동 추천 | NotebookLM/Notion 연동 |
| 🔴 | RFP | n8n 통합 + 온프레미스 | 엔터프라이즈 |

---

## 변경 이력 (Revision History)

| 버전 | 날짜 | 작성자 | 변경내용 |
|---------|------|--------|---------|
| 1.0.0 | 2026-02-15 | Claude | 팀 대화 기반 초기 요구사항 작성 |

---

## 대화 출처 요약

| 발언자 | 핵심 인사이트 |
|--------|--------------|
| 킹크랩 | "시각화는 수단, LLM 품질 향상이 목적", "TUI는 개발자용", "n8n 통합 필요" |
| 트롤 | "기획자/디자이너도 보기 좋게", "TUI 포기" |
| 키바 | "그래프만으로는 인사이트 부족", "구체화 필요" |
| 코딩러 | "지식 집중 영역 파악", "NotebookLM+Notion+MCP 통합" |
| 박기범 | "클러스터링 → AI 분석 → 메모 저장 워크플로우" |

---

## 관련 문서

- [설계 문서](design.md) - 지식 그래프 아키텍처
- [구현 태스크](tasks.md) - 구현 계획
- [인수 조건](acceptance.md) - 검증 시나리오
