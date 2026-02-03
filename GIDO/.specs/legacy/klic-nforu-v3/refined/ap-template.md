# 템플릿 관리 (TmTmplat)

---
module_id: "ap-template"
module_name: "템플릿 관리"
module_name_en: "Template Management"
source_controller: "TmTmplatController.java"
status: refined
confidence: 92%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
시스템의 레이아웃 템플릿(스킨)을 관리하고, 사이트별 적용한다.

### 1.2 주요 기능
- 템플릿 CRUD (등록/조회/수정/삭제)
- 템플릿 미리보기
- 템플릿 이미지 다운로드
- 서브 템플릿 관리

### 1.3 템플릿 구조
```
템플릿
├── 헤더 영역
├── 콘텐츠 영역
│   ├── LNB (좌측메뉴)
│   └── 본문
└── 푸터 영역
```

---

## 2. 기능 요구사항 (G-SFR-TM-*)

### 2.1 템플릿 목록 조회

🟢 **[G-SFR-TM-001]** MVP _(confidence: 95%)_
WHEN 관리자가 템플릿 목록 페이지에 접근하면 (`selectTmplatList`)
THE SYSTEM **MUST** 등록된 템플릿 목록을 표시해야 한다
- 표시 항목: 템플릿ID, 템플릿명, 미리보기, 상태, 등록일

🔵 **[G-SFR-TM-002]** Core _(confidence: 88%)_
WHEN 템플릿 목록 AJAX 조회를 요청하면 (`selectTmplatListAjax`)
THE SYSTEM **SHOULD** 템플릿 목록을 JSON으로 반환해야 한다

### 2.2 템플릿 등록/수정/삭제

🟢 **[G-SFR-TM-010]** MVP _(confidence: 95%)_
WHEN 관리자가 템플릿 등록/수정 화면에 접근하면 (`{type}TmplatPage`)
THE SYSTEM **MUST** 템플릿 설정 폼을 표시해야 한다
- type: insert/update/select

🟢 **[G-SFR-TM-011]** MVP _(confidence: 95%)_
WHEN 관리자가 템플릿 정보를 저장하면 (`{type}TmplatInfo`)
THE SYSTEM **MUST** 템플릿 정보를 저장해야 한다
- type: insert/update/delete
- 템플릿명 (필수)
- 템플릿 코드 (필수)
- 헤더/푸터 HTML (선택)
- 미리보기 이미지 (선택)

🟢 **[G-SFR-TM-012]** MVP _(confidence: 90%)_
WHEN 템플릿 등록 시 미리보기 이미지가 있으면
THE SYSTEM **MUST** 이미지를 업로드하고 경로를 저장해야 한다

### 2.3 템플릿 미리보기

🟢 **[G-SFR-TM-020]** MVP _(confidence: 90%)_
WHEN 관리자가 템플릿 미리보기를 요청하면 (`previewTmplat`)
THE SYSTEM **MUST** 템플릿이 적용된 샘플 페이지를 표시해야 한다

🔵 **[G-SFR-TM-021]** Core _(confidence: 88%)_
WHEN 서브 템플릿 미리보기를 요청하면 (`previewSubTmplat`)
THE SYSTEM **SHOULD** 서브 템플릿이 적용된 샘플 페이지를 표시해야 한다

### 2.4 템플릿 파일 관리

🔵 **[G-SFR-TM-030]** Core _(confidence: 85%)_
WHEN 템플릿 이미지 다운로드를 요청하면 (`downloadTmpImg`)
THE SYSTEM **SHOULD** 템플릿 미리보기 이미지를 다운로드해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-TM-*)

🟢 **[G-INR-TM-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/tm/tmplat/selectTmplatList.do` | 템플릿 목록 |
| GET | `/apple/tm/tmplat/{type}TmplatPage.do` | 등록/수정/조회 화면 |
| POST | `/apple/tm/tmplat/{type}TmplatInfo.do` | 등록/수정/삭제 처리 |
| GET | `/apple/tm/tmplat/selectTmplatListAjax.do` | 목록 AJAX |
| GET | `/apple/tm/tmplat/downloadTmpImg.do` | 이미지 다운로드 |
| GET | `/apple/tm/tmplat/previewTmplat.do` | 미리보기 |
| GET | `/apple/tm/tmplat/previewSubTmplat.do` | 서브 템플릿 미리보기 |

---

## 4. 데이터 요구사항 (G-DAR-TM-*)

🟢 **[G-DAR-TM-001]** MVP
```yaml
Template:
  tmplat_id: string (PK, 템플릿ID)
  tmplat_nm: string (템플릿명)
  tmplat_code: string (템플릿 코드)
  header_html: text (헤더 HTML)
  footer_html: text (푸터 HTML)
  preview_img: string (미리보기 이미지 경로)
  use_yn: boolean (사용여부)
  creat_dt: datetime (등록일)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/ap/tm/web/TmTmplatController.java
Methods: 7
Confidence: 92% (AI refined from 63%)
```
