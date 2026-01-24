# HTML Export UI Enhancement - 작업 목록

## 작업 개요

| 항목 | 값 |
|------|-----|
| SPEC ID | html-export-ui |
| 총 작업 수 | 15 |
| 예상 복잡도 | Medium |
| 관련 요구사항 | G-FUN-HTML-*, G-OPS-*, G-BIZ-*, G-DAT-* |

---

## Phase 1: 기반 작업 (Primary)

### T-001: pulldown-cmark 의존성 추가
- **상태**: [ ] TODO
- **우선순위**: P0 (필수)
- **관련 요구사항**: G-FUN-HTML-001, G-FUN-HTML-002
- **파일**: `GIDO/Cargo.toml`
- **작업 내용**:
  - `pulldown-cmark = "0.10"` 추가
  - `ENABLE_TABLES`, `ENABLE_STRIKETHROUGH` 옵션 활성화
  - 빌드 테스트

### T-002: 모듈 구조 리팩토링
- **상태**: [ ] TODO
- **우선순위**: P0 (필수)
- **관련 요구사항**: 아키텍처 개선
- **파일**: `GIDO/src/commands/export.rs` → `export/` 디렉토리
- **작업 내용**:
  - `export/mod.rs` 생성
  - `export/html.rs` 분리
  - `export/json.rs` 분리
  - `export/markdown.rs` 분리
  - `export/csv.rs` 분리
  - 기존 `export.rs` 호환성 유지

### T-003: Markdown 파서 교체
- **상태**: [ ] TODO
- **우선순위**: P0 (필수)
- **관련 요구사항**: G-FUN-HTML-001
- **파일**: `GIDO/src/commands/export/html.rs`
- **작업 내용**:
  - `simple_md_to_html()` → `enhanced_md_to_html()` 교체
  - 테이블 렌더링 검증
  - 기존 테스트 통과 확인

---

## Phase 2: Mermaid 지원 (Primary)

### T-004: Mermaid 블록 감지
- **상태**: [ ] TODO
- **우선순위**: P0 (필수)
- **관련 요구사항**: G-FUN-HTML-002
- **파일**: `GIDO/src/commands/export/html.rs`
- **작업 내용**:
  - `detect_mermaid_blocks()` 함수 구현
  - ` ```mermaid ` 패턴 정규식
  - 단위 테스트 작성

### T-005: Mermaid 렌더링 통합
- **상태**: [ ] TODO
- **우선순위**: P0 (필수)
- **관련 요구사항**: G-FUN-HTML-002
- **파일**: `GIDO/src/commands/export/html.rs`
- **작업 내용**:
  - `post_process_mermaid()` 함수 구현
  - `<pre><code class="language-mermaid">` → `<div class="mermaid">` 변환
  - Mermaid CDN 스크립트 조건부 포함
  - 다이어그램 렌더링 테스트 (graph, sequence, erd)

---

## Phase 3: UI/UX 개선 (Primary)

### T-006: TOC 자동 생성
- **상태**: [ ] TODO
- **우선순위**: P1 (높음)
- **관련 요구사항**: G-FUN-HTML-010, G-FUN-HTML-011
- **파일**: `GIDO/src/commands/export/html.rs`
- **작업 내용**:
  - `generate_toc()` 함수 구현
  - `slugify()` 함수 구현 (한글 지원)
  - TOC 네비게이션 HTML 생성
  - 스무스 스크롤 JavaScript 포함

### T-007: CSS 테마 개선
- **상태**: [ ] TODO
- **우선순위**: P1 (높음)
- **관련 요구사항**: G-FUN-HTML-013, G-OPS-COMPAT-003
- **파일**: `GIDO/src/commands/export/html.rs` (인라인 CSS)
- **작업 내용**:
  - CSS 변수 기반 테마 시스템
  - 라이트/다크 테마 완성
  - 반응형 레이아웃 (320px ~ 1920px)
  - 테이블 스타일 개선
  - 코드 블록 스타일 개선

### T-008: 요구사항 카드 개선
- **상태**: [ ] TODO
- **우선순위**: P1 (높음)
- **관련 요구사항**: G-FUN-HTML-020, G-FUN-HTML-021, G-FUN-HTML-022
- **파일**: `GIDO/src/commands/export/html.rs`
- **작업 내용**:
  - `render_requirement_card()` 함수 개선
  - GIDO Style 색상 매핑 (G-FUN, G-OPS, G-BIZ, G-DAT)
  - RFC 2119 키워드 강조 (MUST, SHOULD, MAY)
  - 전체 요구사항 설명 표시 (WHEN-THEN)

---

## Phase 4: 품질 및 호환성 (Secondary)

### T-009: 성능 최적화
- **상태**: [ ] TODO
- **우선순위**: P1 (높음)
- **관련 요구사항**: G-OPS-PERF-001, G-OPS-PERF-002
- **파일**: `GIDO/src/commands/export/html.rs`
- **작업 내용**:
  - 벤치마크 테스트 추가
  - 단일 스펙 < 500ms 검증
  - 배치 처리 최적화

### T-010: 브라우저 호환성 테스트
- **상태**: [ ] TODO
- **우선순위**: P1 (높음)
- **관련 요구사항**: G-OPS-COMPAT-001
- **작업 내용**:
  - Chrome 최신 버전 테스트
  - Firefox 최신 버전 테스트
  - Safari 최신 버전 테스트
  - Edge 최신 버전 테스트
  - 모바일 브라우저 테스트

### T-011: 오프라인 폴백
- **상태**: [ ] TODO
- **우선순위**: P2 (중간)
- **관련 요구사항**: G-OPS-COMPAT-002
- **파일**: `GIDO/src/commands/export/html.rs`
- **작업 내용**:
  - Mermaid CDN 실패 시 플레이스홀더 표시
  - 인라인 CSS 폴백 (외부 스타일시트 없이 동작)
  - 오프라인 테스트

---

## Phase 5: 부가 기능 (Optional)

### T-012: 구문 강조 (Syntax Highlighting)
- **상태**: [ ] TODO
- **우선순위**: P2 (중간)
- **관련 요구사항**: G-FUN-HTML-004
- **파일**: `GIDO/Cargo.toml`, `GIDO/src/commands/export/html.rs`
- **작업 내용**:
  - `syntect` 의존성 추가 (feature flag)
  - 언어별 구문 강조 적용
  - Prism.js CDN 대안 (경량화)

### T-013: 접기/펼치기 기능
- **상태**: [ ] TODO
- **우선순위**: P3 (낮음)
- **관련 요구사항**: G-FUN-HTML-012
- **파일**: `GIDO/src/commands/export/html.rs`
- **작업 내용**:
  - `<details>` / `<summary>` 태그 활용
  - 긴 섹션 자동 접기 (설정 가능)
  - JavaScript 토글 기능

### T-014: 커스텀 헤더/푸터
- **상태**: [ ] TODO
- **우선순위**: P3 (낮음)
- **관련 요구사항**: G-BIZ-BRAND-002
- **파일**: `GIDO/src/commands/export.rs`
- **작업 내용**:
  - `--header` 옵션 추가
  - `--footer` 옵션 추가
  - 템플릿 변수 치환

### T-015: AI Skill 연동 (하이브리드)
- **상태**: [ ] TODO
- **우선순위**: P3 (낮음)
- **관련 요구사항**: G-FUN-HTML-030, G-FUN-HTML-031
- **파일**: `GIDO/src/commands/export.rs`, `.gido-dev/skills/export-html/`
- **작업 내용**:
  - `--ai` 플래그 추가
  - JSON 데이터 출력 모드
  - AI Skill SKILL.md 작성
  - Claude Code 연동 테스트

---

## 의존성 그래프

```mermaid
graph TD
    T001[T-001: pulldown-cmark 추가] --> T003[T-003: Markdown 파서 교체]
    T002[T-002: 모듈 리팩토링] --> T003
    T003 --> T004[T-004: Mermaid 감지]
    T003 --> T006[T-006: TOC 생성]
    T004 --> T005[T-005: Mermaid 렌더링]
    T005 --> T007[T-007: CSS 테마 개선]
    T006 --> T007
    T007 --> T008[T-008: 요구사항 카드 개선]
    T008 --> T009[T-009: 성능 최적화]
    T008 --> T010[T-010: 브라우저 테스트]
    T009 --> T011[T-011: 오프라인 폴백]
    T010 --> T011
    T011 --> T012[T-012: 구문 강조]
    T011 --> T013[T-013: 접기/펼치기]
    T011 --> T014[T-014: 커스텀 헤더/푸터]
    T012 --> T015[T-015: AI Skill 연동]
```

---

## 완료 기준

### Phase 1 완료 조건
- [x] `cargo build` 성공
- [x] 기존 테스트 통과
- [x] Markdown 테이블이 `<table>`로 렌더링

### Phase 2 완료 조건
- [x] Mermaid 다이어그램이 시각적으로 렌더링
- [x] graph, sequence, erd 타입 지원

### Phase 3 완료 조건
- [x] TOC 자동 생성 및 스무스 스크롤 동작
- [x] 다크 모드 일관성 확인
- [x] GIDO Style 색상 구분 명확

### Phase 4 완료 조건
- [x] 성능 벤치마크 통과 (< 500ms)
- [x] 4대 브라우저 테스트 통과
- [x] 오프라인 환경 기본 동작 확인

### Phase 5 완료 조건 (Optional)
- [ ] 구문 강조 feature flag 동작
- [ ] 접기/펼치기 기능 동작
- [ ] AI Skill 연동 동작

---

## 변경 이력

| 버전 | 날짜 | 변경 내용 | 작성자 |
|------|------|----------|--------|
| 1.0.0 | 2026-01-25 | 초안 작성 | GIDO SPEC Builder |
