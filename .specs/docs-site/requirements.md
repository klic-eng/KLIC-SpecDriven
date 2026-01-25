# Docs Site - 문서 사이트

## 메타데이터

| 항목 | 값 |
|------|-----|
| SPEC ID | docs-site |
| 버전 | 1.0.0 |
| 상태 | Approved |
| 우선순위 | Medium |
| 생성일 | 2025-12-24 |
| 관련 파일 | `docs/` |
| 의존성 | cicd |

---

## 1. 개요

### 1.1 배경

GIDO CLI의 사용법, 가이드, API 레퍼런스를 제공하는 공식 문서 사이트 필요.

### 1.2 목표

- Nextra 기반 정적 사이트
- 한국어 기본, 영어 지원
- 검색 기능

---

## 2. 기능 요구사항 (G-FUN-*)

### 2.1 문서 구조

**G-FUN-DOCS-001**: THE SYSTEM SHALL 시작하기(Getting Started) 가이드를 제공해야 한다 (MUST)

**G-FUN-DOCS-002**: THE SYSTEM SHALL CLI 명령어 레퍼런스를 제공해야 한다 (MUST)

**G-FUN-DOCS-003**: THE SYSTEM SHALL 슬래시 커맨드(/gido:*) 가이드를 제공해야 한다 (MUST)

**G-FUN-DOCS-004**: THE SYSTEM SHALL 스펙 작성 가이드(EARS + RFC 2119)를 제공해야 한다 (MUST)

**G-FUN-DOCS-005**: THE SYSTEM SHALL API 레퍼런스를 제공해야 한다 (SHOULD)

### 2.2 검색 기능

**G-FUN-SEARCH-001**: THE SYSTEM SHALL 전문 검색을 지원해야 한다 (MUST)

**G-FUN-SEARCH-002**: THE SYSTEM SHALL 한국어 검색을 지원해야 한다 (MUST)

### 2.3 다국어 지원

**G-FUN-I18N-001**: THE SYSTEM SHALL 한국어를 기본 언어로 지원해야 한다 (MUST)

**G-FUN-I18N-002**: THE SYSTEM SHALL 영어 문서를 제공해야 한다 (SHOULD)

### 2.4 테마

**G-FUN-THEME-001**: THE SYSTEM SHALL 다크/라이트 모드를 지원해야 한다 (MUST)

**G-FUN-THEME-002**: THE SYSTEM SHALL 반응형 디자인을 제공해야 한다 (MUST)

---

## 3. 운영/품질 요구사항 (G-OPS-*)

### 3.1 배포

**G-OPS-DEPLOY-001**: THE SYSTEM SHALL GitHub Pages에 배포되어야 한다 (MUST)

**G-OPS-DEPLOY-002**: THE SYSTEM SHALL 커스텀 도메인을 지원할 수 있다 (MAY)

### 3.2 성능

**G-OPS-PERF-001**: THE SYSTEM SHALL 페이지 로드를 3초 이내에 완료해야 한다 (SHOULD)

---

## 4. 비즈니스 요구사항 (G-BIZ-*)

### 4.1 브랜딩

**G-BIZ-BRAND-001**: THE SYSTEM SHALL GIDO 로고를 표시해야 한다 (MUST)

**G-BIZ-BRAND-002**: THE SYSTEM SHALL "기도(祈禱)" 컨셉을 반영해야 한다 (SHOULD)

---

## 5. 데이터 요구사항 (G-DAT-*)

### 5.1 문서 구조

**G-DAT-STRUCT-001**: THE SYSTEM SHALL 다음 구조로 문서를 구성해야 한다 (MUST):
```
docs/
├── index.md             # 홈페이지
├── guide/
│   ├── getting-started.md
│   ├── installation.md
│   └── workflow.md
├── cli/
│   ├── init.md
│   ├── spec.md
│   ├── amen.md
│   └── export.md
├── commands/
│   ├── gido-spec.md
│   ├── gido-amen.md
│   └── gido-verify.md
└── spec-writing/
    ├── ears.md
    └── rfc2119.md
```

---

## 6. 수락 기준

- [ ] 시작하기 가이드 페이지 존재
- [ ] CLI 명령어 레퍼런스 완성
- [ ] 한국어 검색 동작
- [ ] 다크/라이트 모드 전환
- [ ] GitHub Pages 배포 완료

---

## 변경 이력

| 버전 | 날짜 | 변경 내용 | 작성자 |
|------|------|----------|--------|
| 1.0.0 | 2025-12-24 | SDD 형식에서 GIDO G-* 형식으로 변환 | GIDO |
