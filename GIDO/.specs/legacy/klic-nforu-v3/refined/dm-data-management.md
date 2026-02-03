# 데이터 표준 관리 (Data Standard Management)

---
module_id: "dm-data-management"
module_name: "데이터 표준 관리"
module_name_en: "Data Standard Management"
source_controllers:
  - "DmConfirmController.java"
  - "DmDomnController.java"
  - "DmSnwdController.java"
  - "DmTableController.java"
status: refined
confidence: 91%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
데이터베이스 표준화를 위한 도메인, 표준용어, 테이블 정의를 관리한다.

### 1.2 주요 기능
- 데이터 표준 준수 여부 확인
- 도메인 코드 관리 (CRUD)
- 표준용어 관리 (CRUD)
- 테이블 정의 조회
- 엑셀 다운로드

---

## 2. 기능 요구사항 (G-SFR-DM-*)

### 2.1 데이터 표준 준수 확인

🟢 **[G-SFR-DM-001]** MVP _(confidence: 92%)_
WHEN 관리자가 데이터 표준 목록을 조회하면 (`dataConfirmList`)
THE SYSTEM **MUST** 테이블별 표준 준수 여부를 표시해야 한다
- 테이블명, 컬럼명, 데이터타입 표시
- 준수/미준수 상태 구분

🔵 **[G-SFR-DM-002]** Core _(confidence: 88%)_
WHEN 관리자가 표준 준수 목록을 엑셀로 다운로드하면 (`confirmListExcelDownload`)
THE SYSTEM **SHOULD** 엑셀 파일을 제공해야 한다

### 2.2 도메인 관리

🟢 **[G-SFR-DM-010]** MVP _(confidence: 92%)_
WHEN 관리자가 도메인 목록을 조회하면 (`domainList`)
THE SYSTEM **MUST** 도메인 목록을 표시해야 한다
- 표시 항목: 도메인명, 영문약어, 데이터타입, 길이

🟢 **[G-SFR-DM-011]** MVP _(confidence: 92%)_
WHEN 관리자가 도메인을 등록하면 (`domnInsertAjax`)
THE SYSTEM **MUST** 다음 정보를 저장해야 한다:
- 도메인명 (필수, 중복검사)
- 영문약어 (필수, 중복검사)
- 데이터타입
- 길이

🟢 **[G-SFR-DM-012]** MVP _(confidence: 92%)_
WHEN 관리자가 도메인 상세를 조회하면 (`domnView`)
THE SYSTEM **MUST** 도메인 상세 정보를 표시해야 한다

🟢 **[G-SFR-DM-013]** MVP _(confidence: 91%)_
WHEN 관리자가 도메인을 수정하면 (`domnUpdate`, `domnInsertAjax`)
THE SYSTEM **MUST** 수정된 정보를 저장해야 한다

🟢 **[G-SFR-DM-014]** MVP _(confidence: 91%)_
WHEN 관리자가 도메인을 삭제하면 (`domnDelAjax`)
THE SYSTEM **MUST** 해당 도메인을 삭제해야 한다

🔵 **[G-SFR-DM-015]** Core _(confidence: 88%)_
WHEN 관리자가 도메인명 중복을 검사하면 (`domnNmAjax`)
THE SYSTEM **SHOULD** 중복 여부를 반환해야 한다

🔵 **[G-SFR-DM-016]** Core _(confidence: 88%)_
WHEN 관리자가 도메인 영문약어 중복을 검사하면 (`domnEngAbrvAjax`)
THE SYSTEM **SHOULD** 중복 여부를 반환해야 한다

🔵 **[G-SFR-DM-017]** Core _(confidence: 88%)_
WHEN 관리자가 도메인 목록을 엑셀로 다운로드하면 (`domnListExcelDownload`)
THE SYSTEM **SHOULD** 엑셀 파일을 제공해야 한다

### 2.3 표준용어 관리

🟢 **[G-SFR-DM-020]** MVP _(confidence: 92%)_
WHEN 관리자가 표준용어 목록을 조회하면 (`snwdList`)
THE SYSTEM **MUST** 표준용어 목록을 표시해야 한다
- 표시 항목: 용어명(한글), 용어명(영문), 도메인, 설명

🟢 **[G-SFR-DM-021]** MVP _(confidence: 92%)_
WHEN 관리자가 표준용어를 등록하면 (`snwdInsertAjax`)
THE SYSTEM **MUST** 다음 정보를 저장해야 한다:
- 용어명(한글) (필수, 중복검사)
- 용어명(영문) (필수, 중복검사)
- 도메인 선택
- 설명

🟢 **[G-SFR-DM-022]** MVP _(confidence: 91%)_
WHEN 관리자가 표준용어 상세를 조회하면 (`snwdView`)
THE SYSTEM **MUST** 표준용어 상세 정보를 표시해야 한다

🟢 **[G-SFR-DM-023]** MVP _(confidence: 91%)_
WHEN 관리자가 표준용어를 삭제하면 (`snwdDelAjax`)
THE SYSTEM **MUST** 해당 표준용어를 삭제해야 한다

🔵 **[G-SFR-DM-024]** Core _(confidence: 88%)_
WHEN 관리자가 표준용어명(한글) 중복을 검사하면 (`snwdNmAjax`)
THE SYSTEM **SHOULD** 중복 여부를 반환해야 한다

🔵 **[G-SFR-DM-025]** Core _(confidence: 88%)_
WHEN 관리자가 표준용어명(영문) 중복을 검사하면 (`snwdEngNmAjax`)
THE SYSTEM **SHOULD** 중복 여부를 반환해야 한다

🔵 **[G-SFR-DM-026]** Core _(confidence: 88%)_
WHEN 관리자가 표준단어를 검색하면 (`selectWordList`)
THE SYSTEM **SHOULD** 일치하는 표준단어 목록을 반환해야 한다

🔵 **[G-SFR-DM-027]** Core _(confidence: 88%)_
WHEN 관리자가 표준용어 목록을 엑셀로 다운로드하면 (`snwdListExcelDownload`)
THE SYSTEM **SHOULD** 엑셀 파일을 제공해야 한다

### 2.4 테이블 정의 조회

🟢 **[G-SFR-DM-030]** MVP _(confidence: 92%)_
WHEN 관리자가 테이블 목록을 조회하면 (`selectTableList`)
THE SYSTEM **MUST** 테이블 목록을 표시해야 한다
- 표시 항목: 테이블명(논리), 테이블명(물리), 컬럼수

🟢 **[G-SFR-DM-031]** MVP _(confidence: 91%)_
WHEN 관리자가 테이블 상세를 조회하면 (`selectTableInfo`)
THE SYSTEM **MUST** 테이블 컬럼 정보를 표시해야 한다
- 컬럼명, 데이터타입, 길이, NULL여부, 기본값

🔵 **[G-SFR-DM-032]** Core _(confidence: 87%)_
WHEN 관리자가 테이블 코드를 조회하면 (`codeViewPopup`)
THE SYSTEM **SHOULD** 팝업으로 코드 정보를 표시해야 한다

🔵 **[G-SFR-DM-033]** Core _(confidence: 88%)_
WHEN 관리자가 테이블 목록을 엑셀로 다운로드하면 (`tblListExcelDownload`)
THE SYSTEM **SHOULD** 엑셀 파일을 제공해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-DM-*)

🟢 **[G-INR-DM-001]** MVP

### 3.1 데이터 표준 확인 API

| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/dm/confirm/dataConfirmList.do` | 표준 준수 목록 |
| GET | `/apple/dm/confirm/confirmListExcelDownload.do` | 표준 준수 엑셀 |

### 3.2 도메인 관리 API

| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/dm/domn/domainList.do` | 도메인 목록 |
| GET | `/apple/dm/domn/domnInsert.do` | 도메인 등록 화면 |
| GET | `/apple/dm/domn/domnView.do` | 도메인 상세 |
| GET | `/apple/dm/domn/domnUpdate.do` | 도메인 수정 화면 |
| POST | `/apple/dm/domn/domnInsertAjax.do` | 도메인 등록/수정 |
| POST | `/apple/dm/domn/domnDelAjax.do` | 도메인 삭제 |
| POST | `/apple/dm/domn/domnNmAjax.do` | 도메인명 중복검사 |
| POST | `/apple/dm/domn/domnEngAbrvAjax.do` | 영문약어 중복검사 |
| GET | `/apple/dm/domn/domnListExcelDownload.do` | 도메인 엑셀 |

### 3.3 표준용어 관리 API

| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/dm/snwd/snwdList.do` | 표준용어 목록 |
| GET | `/apple/dm/snwd/snwdInsert.do` | 표준용어 등록 화면 |
| GET | `/apple/dm/snwd/snwdView.do` | 표준용어 상세 |
| POST | `/apple/dm/snwd/snwdInsertAjax.do` | 표준용어 등록/수정 |
| POST | `/apple/dm/snwd/snwdDelAjax.do` | 표준용어 삭제 |
| POST | `/apple/dm/snwd/snwdNmAjax.do` | 용어명(한글) 중복검사 |
| POST | `/apple/dm/snwd/snwdEngNmAjax.do` | 용어명(영문) 중복검사 |
| GET | `/apple/dm/snwd/selectWordList.do` | 표준단어 검색 |
| GET | `/apple/dm/snwd/snwdListExcelDownload.do` | 표준용어 엑셀 |

### 3.4 테이블 정의 API

| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/dm/tbl/selectTableList.do` | 테이블 목록 |
| GET | `/apple/dm/tbl/selectTableInfo.do` | 테이블 상세 |
| GET | `/apple/dm/tbl/codeViewPopup.do` | 코드 조회 팝업 |
| GET | `/apple/dm/tbl/tblListExcelDownload.do` | 테이블 엑셀 |

---

## 4. 데이터 요구사항 (G-DAR-DM-*)

🟢 **[G-DAR-DM-001]** MVP
```yaml
Domain:
  domn_id: string (PK, 도메인ID)
  domn_nm: string (도메인명)
  domn_eng_abrv: string (영문약어)
  data_ty: string (데이터타입)
  data_lc: integer (길이)
  dc: text (설명)
  use_at: string (사용여부: Y/N)
  creat_dt: datetime (등록일)

StandardWord:
  snwd_id: string (PK, 표준용어ID)
  snwd_nm: string (용어명-한글)
  snwd_eng_nm: string (용어명-영문)
  domn_id: string (FK, 도메인ID)
  dc: text (설명)
  use_at: string (사용여부: Y/N)
  creat_dt: datetime (등록일)

TableDefinition:
  tbl_id: string (PK, 테이블ID)
  tbl_nm: string (테이블명-논리)
  tbl_phys_nm: string (테이블명-물리)
  dc: text (설명)
  col_cnt: integer (컬럼수)

ColumnDefinition:
  col_id: string (PK, 컬럼ID)
  tbl_id: string (FK, 테이블ID)
  col_nm: string (컬럼명-논리)
  col_phys_nm: string (컬럼명-물리)
  data_ty: string (데이터타입)
  data_lc: integer (길이)
  null_at: string (NULL허용: Y/N)
  deflt_val: string (기본값)
  pk_at: string (PK여부: Y/N)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/ap/dm/web/DmConfirmController.java (2 methods)
        egovframework/nfu/ap/dm/web/DmDomnController.java (8 methods)
        egovframework/nfu/ap/dm/web/DmSnwdController.java (10 methods)
        egovframework/nfu/ap/dm/web/DmTableController.java (4 methods)
Methods: 24
Confidence: 91% (AI refined from 63%)
```
