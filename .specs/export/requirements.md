# Export - 스펙 내보내기

## 메타데이터

| 항목 | 값 |
|------|-----|
| SPEC ID | export |
| 버전 | 1.0.0 |
| 상태 | Approved |
| 우선순위 | High |
| 생성일 | 2025-12-24 |
| 관련 파일 | `src/core/export/` |

---

## 1. 개요

### 1.1 배경

스펙 문서를 팀원, 이해관계자, 외부 시스템과 공유하기 위해 다양한 형식으로 변환 필요.

### 1.2 목표

- HTML, PDF, JSON 내보내기
- 일괄 내보내기
- 테마 및 템플릿 지원

---

## 2. 기능 요구사항 (G-FUN-*)

### 2.1 HTML 내보내기

**G-FUN-EXPORT-001**: WHEN `--format html` 옵션이 지정되면
THE SYSTEM SHALL 스펙을 단일 HTML 파일로 내보내야 한다 (MUST)

**G-FUN-EXPORT-002**: WHEN HTML로 내보내면
THE SYSTEM SHALL 목차(TOC)를 자동 생성해야 한다 (MUST)

**G-FUN-EXPORT-003**: WHEN 코드 블록이 있으면
THE SYSTEM SHALL 구문 강조를 적용해야 한다 (SHOULD)

**G-FUN-EXPORT-004**: WHEN Mermaid 코드 블록이 있으면
THE SYSTEM SHALL 다이어그램을 렌더링해야 한다 (SHOULD)

### 2.2 PDF 내보내기

**G-FUN-EXPORT-010**: WHEN `--format pdf` 옵션이 지정되면
THE SYSTEM SHALL 스펙을 PDF 파일로 내보내야 한다 (MUST)

**G-FUN-EXPORT-011**: WHEN PDF로 내보내면
THE SYSTEM SHALL 페이지 번호와 헤더/푸터를 포함해야 한다 (SHOULD)

### 2.3 JSON 내보내기

**G-FUN-EXPORT-020**: WHEN `--format json` 옵션이 지정되면
THE SYSTEM SHALL 스펙을 구조화된 JSON으로 내보내야 한다 (MUST)

**G-FUN-EXPORT-021**: WHEN JSON으로 내보내면
THE SYSTEM SHALL 요구사항, 시나리오를 별도 필드로 파싱해야 한다 (MUST)

### 2.4 일괄 내보내기

**G-FUN-EXPORT-030**: WHEN `--all` 옵션이 지정되면
THE SYSTEM SHALL 전체 스펙을 하나의 문서로 병합해야 한다 (MUST)

**G-FUN-EXPORT-031**: WHEN 특정 스펙만 지정되면
THE SYSTEM SHALL 해당 스펙만 내보내야 한다 (SHOULD)

### 2.5 테마/템플릿

**G-FUN-EXPORT-040**: WHEN `--theme dark` 옵션이 지정되면
THE SYSTEM SHALL 다크 테마를 적용해야 한다 (SHOULD)

**G-FUN-EXPORT-041**: WHEN `--template` 옵션이 지정되면
THE SYSTEM SHALL 커스텀 템플릿을 적용할 수 있다 (MAY)

---

## 3. 운영/품질 요구사항 (G-OPS-*)

### 3.1 성능

**G-OPS-PERF-001**: THE SYSTEM SHALL 단일 스펙 HTML 생성을 500ms 이내에 완료해야 한다 (MUST)

**G-OPS-PERF-002**: THE SYSTEM SHALL 10개 스펙 배치 생성을 5초 이내에 완료해야 한다 (SHOULD)

### 3.2 호환성

**G-OPS-COMPAT-001**: THE SYSTEM SHALL Chrome, Firefox, Safari, Edge에서 정상 렌더링되어야 한다 (MUST)

---

## 4. 비즈니스 요구사항 (G-BIZ-*)

### 4.1 브랜딩

**G-BIZ-BRAND-001**: THE SYSTEM SHALL GIDO 브랜딩을 HTML 푸터에 포함해야 한다 (MUST)

---

## 5. 데이터 요구사항 (G-DAT-*)

### 5.1 출력 구조

**G-DAT-HTML-001**: THE SYSTEM SHALL HTML5 DOCTYPE으로 출력해야 한다 (MUST)

**G-DAT-HTML-002**: THE SYSTEM SHALL UTF-8 인코딩을 사용해야 한다 (MUST)

---

## 6. 수락 기준

- [ ] `gido export feature --format html` 실행 시 HTML 생성
- [ ] `gido export --all --format pdf` 실행 시 전체 PDF 생성
- [ ] `gido export feature --format json` 실행 시 JSON 생성
- [ ] Mermaid 다이어그램 렌더링

---

## 변경 이력

| 버전 | 날짜 | 변경 내용 | 작성자 |
|------|------|----------|--------|
| 1.0.0 | 2025-12-24 | SDD 형식에서 GIDO G-* 형식으로 변환 | GIDO |
