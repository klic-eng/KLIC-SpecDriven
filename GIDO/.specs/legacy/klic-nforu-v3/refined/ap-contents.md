# 콘텐츠 관리 (CmCntnts)

---
module_id: "ap-contents"
module_name: "콘텐츠 관리"
module_name_en: "Contents Management"
source_controller: "CmCntntsController.java"
status: refined
confidence: 92%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
CMS 페이지(정적 콘텐츠)를 관리하고, 콘텐츠 히스토리 및 버전 관리를 수행한다.

### 1.2 주요 기능
- 콘텐츠 CRUD (등록/조회/수정/삭제)
- 콘텐츠 히스토리 관리
- 콘텐츠 미리보기
- 콘텐츠 파일 URL 복사
- 콘텐츠 파일 검색
- 히스토리 엑셀 다운로드

### 1.3 콘텐츠 유형
- 일반 페이지 (page)
- 공지사항 (notice)
- 안내 페이지 (guide)

---

## 2. 기능 요구사항 (G-SFR-CM-*)

### 2.1 콘텐츠 목록 조회

🟢 **[G-SFR-CM-001]** MVP _(confidence: 95%)_
WHEN 관리자가 콘텐츠 목록 페이지에 접근하면 (`selectCntntsList`)
THE SYSTEM **MUST** 등록된 콘텐츠 목록을 표시해야 한다
- 표시 항목: 콘텐츠명, 유형, 상태, 수정일, 작성자

🟢 **[G-SFR-CM-002]** MVP _(confidence: 90%)_
WHEN 관리자가 서브메뉴 콘텐츠 목록을 요청하면 (`selectCntntsSmList`)
THE SYSTEM **MUST** 서브메뉴별 콘텐츠 목록을 표시해야 한다

🔵 **[G-SFR-CM-003]** Core _(confidence: 88%)_
WHEN 서브메뉴 콘텐츠 카운트를 요청하면 (`selectCntntsSmListCount`)
THE SYSTEM **SHOULD** 서브메뉴별 콘텐츠 수를 반환해야 한다

### 2.2 콘텐츠 등록/수정

🟢 **[G-SFR-CM-010]** MVP _(confidence: 95%)_
WHEN 관리자가 콘텐츠 등록을 요청하면 (`insertCntntsInfo`)
THE SYSTEM **MUST** 다음 정보를 입력받아야 한다:
- 콘텐츠명 (필수)
- 콘텐츠 내용 (필수, HTML 에디터)
- 콘텐츠 유형 (필수)
- 첨부파일 (선택)

🟢 **[G-SFR-CM-011]** MVP _(confidence: 95%)_
WHEN 관리자가 콘텐츠 수정을 요청하면 (`updateCntntsInfo`)
THE SYSTEM **MUST** 수정된 정보를 저장해야 한다

🟢 **[G-SFR-CM-012]** MVP _(confidence: 95%)_
WHEN 관리자가 콘텐츠 삭제를 요청하면 (`deleteCntntsInfo`)
THE SYSTEM **MUST** 해당 콘텐츠를 삭제해야 한다

🟢 **[G-SFR-CM-013]** MVP _(confidence: 90%)_
WHEN 콘텐츠 등록/수정 시
THE SYSTEM **MUST** 히스토리를 자동으로 기록해야 한다

### 2.3 콘텐츠 상세 조회

🟢 **[G-SFR-CM-020]** MVP _(confidence: 95%)_
WHEN 관리자가 콘텐츠 정보를 조회하면 (`selectCntntsInfo`)
THE SYSTEM **MUST** 해당 콘텐츠의 전체 정보를 표시해야 한다

🟢 **[G-SFR-CM-021]** MVP _(confidence: 95%)_
WHEN 프론트엔드에서 콘텐츠를 표시하면 (`cntntsView`)
THE SYSTEM **MUST** 콘텐츠 내용을 렌더링해야 한다

🔵 **[G-SFR-CM-022]** Core _(confidence: 88%)_
WHEN 콘텐츠 미리보기를 요청하면 (`preview`)
THE SYSTEM **SHOULD** 콘텐츠를 미리보기 형태로 표시해야 한다

### 2.4 히스토리 관리

🟢 **[G-SFR-CM-030]** MVP _(confidence: 90%)_
WHEN 관리자가 콘텐츠 히스토리를 조회하면 (`selectHistSmList`)
THE SYSTEM **MUST** 해당 콘텐츠의 변경 이력을 표시해야 한다
- 표시 항목: 버전, 수정일, 수정자, 상태

🔵 **[G-SFR-CM-031]** Core _(confidence: 85%)_
WHEN 히스토리 카운트를 요청하면 (`selectHistSmListCount`)
THE SYSTEM **SHOULD** 히스토리 총 개수를 반환해야 한다

🔵 **[G-SFR-CM-032]** Core _(confidence: 85%)_
WHEN 히스토리 엑셀 다운로드를 요청하면 (`cntntsHistExcelDown`)
THE SYSTEM **SHOULD** 히스토리 데이터를 엑셀로 다운로드해야 한다

### 2.5 파일 관리

🔵 **[G-SFR-CM-040]** Core _(confidence: 88%)_
WHEN 콘텐츠 파일 URL 복사를 요청하면 (`cntntsFileUrlCopyPage`)
THE SYSTEM **SHOULD** 첨부파일 URL을 클립보드에 복사해야 한다

🔵 **[G-SFR-CM-041]** Core _(confidence: 85%)_
WHEN 콘텐츠 파일 검색을 요청하면 (`cntntsFileSchPage`)
THE SYSTEM **SHOULD** 콘텐츠 관련 파일을 검색해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-CM-*)

🟢 **[G-INR-CM-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/cm/cntnts/select{type}List.do` | 콘텐츠 목록 |
| GET | `/apple/cm/cntnts/selectCntntsSmList.do` | 서브메뉴 목록 |
| GET | `/apple/cm/cntnts/selectCntntsSmListCount.do` | 서브메뉴 카운트 |
| GET | `/apple/cm/cntnts/selectHistSmList.do` | 히스토리 목록 |
| GET | `/apple/cm/cntnts/selectHistSmListCount.do` | 히스토리 카운트 |
| GET | `/{ctx}/cm/cntnts/cntntsView.do` | 콘텐츠 뷰 |
| GET | `/apple/cm/cntnts/selectCntntsInfo.do` | 콘텐츠 상세 |
| GET | `/apple/cm/cntnts/insertCntntsPage.do` | 등록 화면 |
| POST | `/apple/cm/cntnts/{action}CntntsInfo.do` | 콘텐츠 CUD |
| GET | `/apple/cm/cntnts/preview.do` | 미리보기 |
| GET | `/apple/cm/cntnts/cntntsFileUrlCopyPage.do` | 파일 URL 복사 |
| GET | `/apple/cm/cntnts/cntntsFileSchPage.do` | 파일 검색 |
| GET | `/apple/cm/cntntsHist/cntntsHistExcelDown.do` | 히스토리 엑셀 |

---

## 4. 데이터 요구사항 (G-DAR-CM-*)

### 4.1 콘텐츠 테이블

🟢 **[G-DAR-CM-001]** MVP
```yaml
Contents:
  cntnts_id: string (PK, 콘텐츠ID)
  cntnts_nm: string (콘텐츠명)
  cntnts_cn: text (콘텐츠 내용 HTML)
  cntnts_ty: string (유형)
  cntnts_sttus: string (상태)
  sys_id: string (시스템ID)
  creat_dt: datetime (등록일)
  updt_dt: datetime (수정일)
```

### 4.2 콘텐츠 히스토리 테이블

🟢 **[G-DAR-CM-002]** MVP
```yaml
ContentsHistory:
  cntnts_id: string (FK → Contents)
  hist_sn: integer (히스토리 순번)
  cntnts_cn: text (변경 전 내용)
  chg_sttus: string (변경 상태)
  chg_user: string (변경자)
  chg_dt: datetime (변경일)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/ap/cm/web/CmCntntsController.java
Methods: 12
Confidence: 92% (AI refined from 64%)
```
