# 분류(학급) 관리 (ClClas)

---
module_id: "ap-class"
module_name: "분류(학급) 관리"
module_name_en: "Class Management"
source_controller: "ClClasManageController.java, ClClasHmpgController.java"
status: refined
confidence: 93%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
학교의 학급(반) 및 학급별 홈페이지를 관리한다.

### 1.2 주요 기능
- 학급 CRUD
- 학급 담임 배정
- 학급별 홈페이지 생성/관리
- 학년도 이월 처리
- 학급 홈페이지 템플릿 관리

### 1.3 컨트롤러 구성
- **ClClasManageController**: 학급 기본 정보 관리
- **ClClasHmpgController**: 학급 홈페이지 관리

---

## 2. 기능 요구사항 (G-SFR-CL-*)

### 2.1 학급 목록 조회

🟢 **[G-SFR-CL-001]** MVP _(confidence: 95%)_
WHEN 관리자가 학급 관리 페이지에 접근하면 (`selectClasList`)
THE SYSTEM **MUST** 학급 목록을 표시해야 한다
- 표시 항목: 학년, 반, 담임교사, 학생수, 운영상태

🟢 **[G-SFR-CL-002]** MVP _(confidence: 95%)_
WHEN 학급명 중복을 검사하면 (`selectClasNmChk`)
THE SYSTEM **MUST** 중복 여부를 반환해야 한다

🟢 **[G-SFR-CL-003]** MVP _(confidence: 90%)_
WHEN 담임교사 목록을 조회하면 (`selectTcherList`)
THE SYSTEM **MUST** 배정 가능한 교사 목록을 반환해야 한다

### 2.2 학급 등록/수정/삭제

🟢 **[G-SFR-CL-010]** MVP _(confidence: 95%)_
WHEN 관리자가 학급 등록을 요청하면 (`insertClasInfo`)
THE SYSTEM **MUST** 다음 정보를 입력받아야 한다:
- 학년 (필수)
- 반 (필수)
- 담임교사 (필수)
- 정원 (선택)

🟢 **[G-SFR-CL-011]** MVP _(confidence: 95%)_
WHEN 관리자가 학급 수정을 요청하면 (`updateClasInfo`)
THE SYSTEM **MUST** 수정된 정보를 저장해야 한다

🟢 **[G-SFR-CL-012]** MVP _(confidence: 95%)_
WHEN 관리자가 학급 삭제를 요청하면 (`deleteClasInfo`)
THE SYSTEM **MUST** 해당 학급을 삭제해야 한다

### 2.3 학급 홈페이지 목록

🟢 **[G-SFR-CL-020]** MVP _(confidence: 95%)_
WHEN 관리자가 학급 홈페이지 목록에 접근하면 (`selectClasHmpgList`)
THE SYSTEM **MUST** 학급별 홈페이지 목록을 표시해야 한다
- 표시 항목: 학급명, 홈페이지URL, 운영상태, 담당자

🟢 **[G-SFR-CL-021]** MVP _(confidence: 90%)_
WHEN 학급 홈페이지 상세를 조회하면 (`selectClasHmpgInfo`)
THE SYSTEM **MUST** 홈페이지 상세 정보를 표시해야 한다

🟢 **[G-SFR-CL-022]** MVP _(confidence: 90%)_
WHEN 학급 목록을 AJAX로 조회하면 (`selectClasAjaxList`)
THE SYSTEM **MUST** 학급 데이터를 JSON으로 반환해야 한다

### 2.4 학급 홈페이지 생성

🟢 **[G-SFR-CL-030]** MVP _(confidence: 95%)_
WHEN 관리자가 학급 홈페이지 등록을 요청하면 (`insertClasHmpgInfo`)
THE SYSTEM **MUST** 학급 홈페이지를 생성해야 한다
- 템플릿 선택 필수
- 기본 메뉴 자동 생성

🟢 **[G-SFR-CL-031]** MVP _(confidence: 90%)_
WHEN 관리자가 전체 학급 홈페이지 일괄 생성을 요청하면 (`insertAllClasHmpgInfo`)
THE SYSTEM **MUST** 모든 학급의 홈페이지를 일괄 생성해야 한다

🟢 **[G-SFR-CL-032]** MVP _(confidence: 90%)_
WHEN 홈페이지명 중복을 검사하면 (`selectClasHmpgNmChk`)
THE SYSTEM **MUST** 중복 여부를 반환해야 한다

### 2.5 학급 홈페이지 수정/삭제

🟢 **[G-SFR-CL-040]** MVP _(confidence: 95%)_
WHEN 관리자가 학급 홈페이지 수정을 요청하면 (`updateClasBaseHmpgInfo`)
THE SYSTEM **MUST** 홈페이지 정보를 수정해야 한다

🟢 **[G-SFR-CL-041]** MVP _(confidence: 90%)_
WHEN 관리자가 운영 상태 변경을 요청하면 (`updateClasHmpgOperAt`)
THE SYSTEM **MUST** 홈페이지 운영 상태를 변경해야 한다
- 운영중/운영중지

🟢 **[G-SFR-CL-042]** MVP _(confidence: 90%)_
WHEN 관리자가 학급 홈페이지 삭제를 요청하면 (`deleteClasHmpgInfo`)
THE SYSTEM **MUST** 해당 홈페이지를 삭제해야 한다

### 2.6 학년도 관리

🔵 **[G-SFR-CL-050]** Core _(confidence: 88%)_
WHEN 관리자가 학년도 이월을 요청하면 (`updateClasHmpgYear`)
THE SYSTEM **SHOULD** 학급 홈페이지를 새 학년도로 이월해야 한다
- 이전 학년도 데이터 보존/삭제 선택

### 2.7 학급 회원 관리

🔵 **[G-SFR-CL-060]** Core _(confidence: 88%)_
WHEN 학급 회원 목록을 조회하면 (`selectClMberList`)
THE SYSTEM **SHOULD** 학급에 배정된 회원을 표시해야 한다

🔵 **[G-SFR-CL-061]** Core _(confidence: 85%)_
WHEN 학급 관리자를 변경하면 (`updtClasMngrInfo`)
THE SYSTEM **SHOULD** 학급 관리자 정보를 수정해야 한다

### 2.8 템플릿 미리보기

🔵 **[G-SFR-CL-070]** Core _(confidence: 85%)_
WHEN 관리자가 템플릿 미리보기를 요청하면 (`selectTmplatView`)
THE SYSTEM **SHOULD** 템플릿 미리보기를 표시해야 한다

### 2.9 홈페이지 다운로드

🔵 **[G-SFR-CL-080]** Core _(confidence: 85%)_
WHEN 관리자가 홈페이지 다운로드를 요청하면 (`downClasHmpgInfo`)
THE SYSTEM **SHOULD** 학급 홈페이지를 백업 파일로 제공해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-CL-*)

### 3.1 학급 관리 API

🟢 **[G-INR-CL-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/cl/clas/selectClasList.do` | 학급 목록 |
| POST | `/apple/cl/clas/selectClasNmChk.do` | 학급명 중복 체크 |
| POST | `/apple/cl/clas/insertClasInfo.do` | 학급 등록 |
| GET | `/apple/cl/clas/selectTcherList.do` | 담임교사 목록 |
| POST | `/apple/cl/clas/updateClasInfo.do` | 학급 수정 |
| POST | `/apple/cl/clas/deleteClasInfo.do` | 학급 삭제 |

### 3.2 학급 홈페이지 API

🟢 **[G-INR-CL-002]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/cl/clas/selectClasHmpgList.do` | 홈페이지 목록 |
| GET | `/apple/cl/clas/selectClasHmpgInfo.do` | 홈페이지 상세 |
| GET | `/apple/cl/clas/insertClasHmpgPage.do` | 등록 화면 |
| POST | `/apple/cl/clas/insertClasHmpgInfo.do` | 홈페이지 등록 |
| GET | `/apple/cl/clas/insertAllClasHmpgPage.do` | 일괄 등록 화면 |
| POST | `/apple/cl/clas/insertAllClasHmpgInfo.do` | 일괄 등록 |
| GET | `/apple/cl/clas/updateClasHmpgPage.do` | 수정 화면 |
| POST | `/apple/cl/clas/selectClasHmpgNmChk.do` | 이름 중복 체크 |
| POST | `/apple/cl/clas/updateClasBaseHmpgInfo.do` | 홈페이지 수정 |
| POST | `/apple/cl/clas/updateClasHmpgOperAt.do` | 운영상태 변경 |
| POST | `/apple/cl/clas/updateClasHmpgYear.do` | 학년도 이월 |
| POST | `/apple/cl/clas/deleteClasHmpgInfo.do` | 홈페이지 삭제 |
| GET | `/apple/cl/clas/selectClasAjaxList.do` | 학급 목록 (AJAX) |
| GET | `/apple/cl/clas/selectTmplatView.do` | 템플릿 미리보기 |
| GET | `/apple/cl/clas/selectClMberList.do` | 학급 회원 목록 |
| POST | `/apple/cl/clas/updtClasMngrInfo.do` | 관리자 변경 |
| GET | `/apple/cl/clas/downClasHmpgInfo.do` | 홈페이지 다운로드 |

---

## 4. 데이터 요구사항 (G-DAR-CL-*)

### 4.1 학급 테이블

🟢 **[G-DAR-CL-001]** MVP
```yaml
Class:
  clas_id: integer (PK, 학급ID)
  grade: integer (학년)
  class_no: integer (반)
  tcher_id: string (FK, 담임교사ID)
  capacity: integer (정원)
  sys_id: string (시스템ID)
  yr: string (학년도)
  creat_dt: datetime (등록일)
```

### 4.2 학급 홈페이지 테이블

🟢 **[G-DAR-CL-002]** MVP
```yaml
ClassHomepage:
  clas_hmpg_id: integer (PK, 학급홈페이지ID)
  clas_id: integer (FK, 학급ID)
  hmpg_nm: string (홈페이지명)
  hmpg_url: string (홈페이지URL)
  tmplat_id: integer (FK, 템플릿ID)
  oper_at: boolean (운영상태)
  mngr_id: string (FK, 관리자ID)
  yr: string (학년도)
  creat_dt: datetime (생성일)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/ap/cl/web/*.java
Controllers: 2 (ClClasManage, ClClasHmpg)
Methods: 23
Confidence: 93% (AI refined from 65%)
```
