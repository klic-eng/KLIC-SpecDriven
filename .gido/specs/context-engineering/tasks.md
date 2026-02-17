---
id: context-engineering-tasks
title: "context-engineering 구현 태스크"
version: "1.0.0"
type: tasks
status: pending
created: 2026-02-15
updated: 2026-02-15
spec_id: context-engineering
design_id: context-engineering-design
depends: [context-engineering, context-engineering-design]
platforms:
  claude: { enabled: true, model: sonnet }
  gemini: { enabled: true, model: auto }
  codex: { enabled: true, model: codex }
instructions:
  language: ko
  methodology: tdd
  test_framework: auto
  commit_style: conventional

# TDD 설정
tdd:
  tier: unknown
  level: minimal
  test_first: false
  coverage_target: 0
  recommended_frameworks: []
  ai_assist_level: 미지원

progress:
  total_tasks: 19
  completed: 0
  percentage: 0
tags: [tasks, implementation, context-engineering]
---

> 💡 **최소 TDD (선택적 테스트)** - 알 수 없는 언어. 수동 테스트 권장.

- [ ] 수동 테스트 시나리오 문서화
- [ ] 기본 동작 확인


---
id: "context-engineering-tasks"
title: "Context Engineering 작업 목록"
version: "1.0.0"
type: tasks
status: draft
created: "2026-02-15"
updated: "2026-02-15"
spec_id: "context-engineering"
depends: ["context-engineering"]
platforms:
  claude: { enabled: true, model: sonnet }
  gemini: { enabled: true, model: auto }
  codex: { enabled: true, model: codex }
instructions:
  language: ko
  tdd: true

context_files:
  required:
    - path: "./CLAUDE.md"
      when: "always"
      purpose: "프로젝트 구조, 빌드 명령어, 코딩 규칙"
    - path: "./.gido/specs/context-engineering/requirements.md"
      when: "before_implementation"
      purpose: "요구사항 확인"
  recommended:
    - path: "./.gido/specs/context-engineering/design.md"
      when: "before_implementation"
      purpose: "설계 확인"

ai_instructions: |
  1. 요구사항 매핑: 각 작업을 G-SFR-XXX 요구사항 ID에 연결
  2. TDD 순서: 테스트 작성 → 구현 → 리팩터링 순으로 진행
  3. 티어 준수: MVP → Core → Product → RFP 순서로 구현
  4. 체크리스트: 완료 시 체크박스 업데이트

tags: [tasks, implementation, "context-engineering"]
---

# Context Engineering 작업 목록

> 스펙: context-engineering
> 버전: 1.0.0
> 생성일: 2026-02-15

## 진행 현황 요약

| 티어 | 전체 | 완료 | 진행률 |
|------|-------|------|----------|
| MVP | 11 | 0 | 0% |
| Core | 5 | 0 | 0% |
| Product | 3 | 0 | 0% |
| RFP | 0 | 0 | 0% |
| **합계** | **19** | **0** | **0%** |

---

## MVP 티어

> 최소 기능 제품 - 가장 먼저 출시해야 할 항목 (12개 요구사항)

### 1. 컨텍스트 수집 (G-SFR-CTX-001, 002)

- [ ] **1.1** 파일 시스템 스캐너 구현
  - 요구사항: G-SFR-CTX-001
  - 파일: `GIDO/src/context/scanner.rs`
  - 테스트: `GIDO/tests/context/scanner_test.rs`
  - 예상시간: 4시간
  - 선행작업: 없음

- [ ] **1.2** 메타데이터 추출기
  - 요구사항: G-SFR-CTX-002
  - 파일: `GIDO/src/context/metadata.rs`
  - 기능: tree-sitter AST 파싱, import/export 분석
  - 예상시간: 6시간
  - 선행작업: 1.1

### 2. 관련성 점수 (G-SFR-REL-001)

- [ ] **2.1** TF-IDF 점수 계산기
  - 요구사항: G-SFR-REL-001
  - 파일: `GIDO/src/context/scoring.rs`
  - 기능: 한국어 형태소 분석, 코드 심볼 가중치
  - 예상시간: 4시간
  - 선행작업: 1.2

### 3. 토큰 예산 (G-SFR-TOK-001, 002)

- [ ] **3.1** tiktoken 토큰 카운터
  - 요구사항: G-SFR-TOK-001
  - 파일: `GIDO/src/context/budget.rs`
  - 기능: 모델별 한계, 여유분 10%
  - 예상시간: 2시간
  - 선행작업: 없음

- [ ] **3.2** 우선순위 기반 잘라내기
  - 요구사항: G-SFR-TOK-002
  - 파일: `GIDO/src/context/budget.rs`
  - 기능: 점수 정렬, 필수 파일 보호
  - 예상시간: 3시간
  - 선행작업: 2.1, 3.1

### 4. 팀 협업 (G-SFR-TEAM-001)

- [ ] **4.1** 컨텍스트 템플릿 저장소
  - 요구사항: G-SFR-TEAM-001
  - 파일: `GIDO/src/context/template.rs`
  - 기능: JSON 저장, 버전 관리
  - 예상시간: 3시간
  - 선행작업: 3.2

### 5. CLI 인터페이스 (G-IIR-CLI-001)

- [ ] **5.1** `gido context collect` 명령어
  - 요구사항: G-IIR-CLI-001
  - 파일: `GIDO/src/commands/context/collect.rs`
  - 예상시간: 2시간
  - 선행작업: 1.2

- [ ] **5.2** `gido context show` 명령어
  - 요구사항: G-IIR-CLI-001
  - 파일: `GIDO/src/commands/context/show.rs`
  - 예상시간: 1시간
  - 선행작업: 5.1

- [ ] **5.3** `gido context export` 명령어
  - 요구사항: G-IIR-CLI-001
  - 파일: `GIDO/src/commands/context/export.rs`
  - 예상시간: 1시간
  - 선행작업: 4.1

### 6. 보안 (G-SER-CTX-001, 002)

- [ ] **6.1** 민감 정보 필터링
  - 요구사항: G-SER-CTX-001
  - 파일: `GIDO/src/context/filter.rs`
  - 기능: API 키/비밀번호 정규식, .env 제외
  - 예상시간: 2시간
  - 선행작업: 1.1

- [ ] **6.2** 접근 제어 기본
  - 요구사항: G-SER-CTX-002
  - 파일: `GIDO/src/context/auth.rs`
  - 예상시간: 2시간
  - 선행작업: 없음

---

## Core 티어

> 프로덕션 사용을 위한 필수 기능 (8개 요구사항)

### 7. Git 히스토리 분석 (G-SFR-CTX-003)

- [ ] **7.1** 커밋 히스토리 분석기
  - 요구사항: G-SFR-CTX-003
  - 파일: `GIDO/src/context/git_analyzer.rs`
  - 기능: 최근 10개 커밋, 수정 빈도 가중치
  - 예상시간: 4시간
  - 선행작업: 1.1

### 8. 시맨틱 검색 (G-SFR-REL-002)

- [ ] **8.1** 임베딩 기반 유사도
  - 요구사항: G-SFR-REL-002
  - 파일: `GIDO/src/context/embedding.rs`
  - 기능: 임베딩 캐싱, 코사인 유사도
  - 예상시간: 6시간
  - 선행작업: 2.1

### 9. 스마트 요약 (G-SFR-TOK-003)

- [ ] **9.1** 긴 파일 요약기
  - 요구사항: G-SFR-TOK-003
  - 파일: `GIDO/src/context/summarizer.rs`
  - 기능: 함수 시그니처 유지, 주요 로직 발췌
  - 예상시간: 4시간
  - 선행작업: 1.2

### 10. 피드백 루프 (G-SFR-TEAM-002)

- [ ] **10.1** 컨텍스트 검토 워크플로우
  - 요구사항: G-SFR-TEAM-002
  - 파일: `GIDO/src/context/review.rs`
  - 기능: diff 기반 수정 제안, 승인 프로세스
  - 예상시간: 4시간
  - 선행작업: 4.1

### 11. REST API (G-BIR-API-001)

- [ ] **11.1** Axum API 핸들러
  - 요구사항: G-BIR-API-001
  - 파일: `GIDO/src/commands/web/handlers/context.rs`
  - 기능: GET/POST /api/context
  - 예상시간: 3시간
  - 선행작업: 5.1

---

## Product 티어

> 다듬기 및 사용자 경험 (4개 요구사항)

### 12. 피드백 학습 (G-SFR-REL-003)

- [ ] **12.1** 사용자 피드백 학습
  - 요구사항: G-SFR-REL-003
  - 파일: `GIDO/src/context/learning.rs`
  - 기능: 명시적/암시적 피드백, 가중치 조정
  - 예상시간: 6시간
  - 선행작업: 8.1

### 13. 실시간 협업 (G-SFR-TEAM-003)

- [ ] **13.1** WebSocket 동기화
  - 요구사항: G-SFR-TEAM-003
  - 파일: `GIDO/src/commands/web/handlers/context_ws.rs`
  - 기능: 충돌 해결, 변경 이력
  - 예상시간: 8시간
  - 선행작업: 11.1

### 14. 웹 대시보드 (G-UIR-001)

- [ ] **14.1** React UI 페이지
  - 요구사항: G-UIR-001
  - 파일: `GIDO/web/src/pages/ContextEngineering/index.tsx`
  - 기능: 파일 관계 그래프, 토큰 차트
  - 예상시간: 8시간
  - 선행작업: 11.1

---

## 작업 의존성

```
MVP (Phase 1)
├─ 1.1 스캐너 ──────┬─▶ 1.2 메타데이터 ──▶ 2.1 점수계산 ──▶ 3.2 잘라내기
│                    │                           │
│                    └─▶ 5.1 CLI collect         │
│                                                │
├─ 3.1 토큰카운터 ──┴───────────────────────────┘
│
├─ 6.1 보안필터 ─────▶ (모든 단계 적용)
│
├─ 6.2 접근제어
│
└─ 4.1 템플릿 ────────▶ 5.3 CLI export

Core (Phase 2) - MVP 완료 후
├─ 7.1 Git 분석 (1.1 선행)
├─ 8.1 시맨틱 (2.1 선행)
├─ 9.1 요약 (1.2 선행)
├─ 10.1 피드백 (4.1 선행)
└─ 11.1 API (5.1 선행)

Product (Phase 3) - Core 완료 후
├─ 12.1 학습 (8.1 선행)
├─ 13.1 WebSocket (11.1 선행)
└─ 14.1 UI (11.1 선행)
```

---

## TDD 점검목록

각 구현 작업마다:

1. [ ] requirements.md에서 요구사항 읽기
2. [ ] 실패하는 테스트 작성 (RED)
3. [ ] 테스트 통과를 위한 최소 코드 작성 (GREEN)
4. [ ] 필요시 리팩토링 (REFACTOR)
5. [ ] 작업 상태 업데이트

---

## 차단 요소 및 위험

| 이슈 | 영향 | 완화 대책 | 상태 |
|-------|--------|------------|--------|
| tree-sitter 바인딩 복잡도 | 높음 | `tree-sitter` crate 사용, 예제 코드 참조 | 대기 |
| 토큰 계산 부정확 | 중간 | `tiktoken` 라이브러리 검증 테스트 | 대기 |
| 대용량 프로젝트 성능 | 중간 | 증분 인덱싱, 병렬 처리 | 대기 |
| 임베딩 API 비용 | 낮음 | 캐싱, 배치 처리, 로컬 모델 대안 | 대기 |
| 한국어 형태소 분석 | 중간 | mecab-ko 또는 kiwi 라이브러리 | 대기 |

---

## 작업 로그

| 날짜 | 작업 | 상태 | 비고 |
|------|------|--------|-------|
| 2026-02-15 | 초기 계획 | 🟢 | |

---

## 수정 이력

| 버전 | 날짜 | 작성자 | 변경사항 |
|---------|------|--------|---------|
| 1.0.0 | 2026-02-15 | | 초기 작업 목록 |