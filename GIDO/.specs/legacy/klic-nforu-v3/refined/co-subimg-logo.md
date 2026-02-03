# 서브이미지/로고 관리 (SiSubImgLogo)

---
module_id: "co-subimg-logo"
module_name: "서브이미지/로고 관리"
module_name_en: "Sub Image & Logo Management"
source_controller: "SiSubImgLogoController.java"
status: refined
confidence: 92%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
홈페이지 서브이미지 및 로고 이미지를 관리한다.

### 1.2 주요 기능
- 서브이미지 CRUD
- 로고 CRUD
- 홈페이지 적용

---

## 2. 기능 요구사항 (G-SFR-SI-*)

### 2.1 서브이미지 관리

🟢 **[G-SFR-SI-001]** MVP _(confidence: 93%)_
WHEN 관리자가 서브이미지 목록을 조회하면 (`selectSubImgInfo`)
THE SYSTEM **MUST** 등록된 서브이미지 목록을 표시해야 한다
- 표시 항목: 이미지명, 사용위치, 사용여부
- 미리보기 제공

🟢 **[G-SFR-SI-002]** MVP _(confidence: 92%)_
WHEN 관리자가 서브이미지 등록 화면에 접근하면 (`insertSubImgPage`)
THE SYSTEM **MUST** 서브이미지 등록 폼을 표시해야 한다

🟢 **[G-SFR-SI-003]** MVP _(confidence: 93%)_
WHEN 관리자가 서브이미지를 등록하면 (`insertSubImgInfo`)
THE SYSTEM **MUST** 다음 정보를 입력받아야 한다:
- 이미지 파일 (필수)
- 이미지명 (필수)
- 사용위치 (필수)
- 사용여부 (필수)
- 대체텍스트 (선택)

🟢 **[G-SFR-SI-004]** MVP _(confidence: 92%)_
WHEN 관리자가 서브이미지 수정 화면에 접근하면 (`updateSubImgPage`)
THE SYSTEM **MUST** 서브이미지 수정 폼을 표시해야 한다

🟢 **[G-SFR-SI-005]** MVP _(confidence: 92%)_
WHEN 관리자가 서브이미지를 수정하면 (`updateSubImgInfo`)
THE SYSTEM **MUST** 수정된 정보를 저장해야 한다

🟢 **[G-SFR-SI-006]** MVP _(confidence: 92%)_
WHEN 관리자가 서브이미지를 삭제하면 (`deleteSubImgInfo`)
THE SYSTEM **MUST** 해당 서브이미지를 삭제해야 한다

### 2.2 로고 관리

🟢 **[G-SFR-SI-010]** MVP _(confidence: 93%)_
WHEN 관리자가 로고 목록을 조회하면 (`selectLogoInfo`)
THE SYSTEM **MUST** 등록된 로고 목록을 표시해야 한다
- 표시 항목: 로고명, 유형, 사용여부
- 미리보기 제공

🟢 **[G-SFR-SI-011]** MVP _(confidence: 92%)_
WHEN 관리자가 로고 등록 화면에 접근하면 (`insertLogoPage`)
THE SYSTEM **MUST** 로고 등록 폼을 표시해야 한다

🟢 **[G-SFR-SI-012]** MVP _(confidence: 93%)_
WHEN 관리자가 로고를 등록하면 (`insertLogoInfo`)
THE SYSTEM **MUST** 다음 정보를 입력받아야 한다:
- 로고 파일 (필수)
- 로고명 (필수)
- 로고유형 (필수): 메인로고/서브로고/푸터로고
- 사용여부 (필수)

🟢 **[G-SFR-SI-013]** MVP _(confidence: 92%)_
WHEN 관리자가 로고 수정 화면에 접근하면 (`updateLogoPage`)
THE SYSTEM **MUST** 로고 수정 폼을 표시해야 한다

🟢 **[G-SFR-SI-014]** MVP _(confidence: 92%)_
WHEN 관리자가 로고를 수정하면 (`updateLogoInfo`)
THE SYSTEM **MUST** 수정된 정보를 저장해야 한다

🟢 **[G-SFR-SI-015]** MVP _(confidence: 92%)_
WHEN 관리자가 로고를 삭제하면 (`deleteLogoInfo`)
THE SYSTEM **MUST** 해당 로고를 삭제해야 한다

### 2.3 홈페이지 적용

🟢 **[G-SFR-SI-020]** MVP _(confidence: 91%)_
WHEN 관리자가 홈페이지 적용을 요청하면 (`applyHmpg`)
THE SYSTEM **MUST** 선택된 이미지/로고를 홈페이지에 적용해야 한다
- 즉시 반영
- 이전 설정 백업

---

## 3. 인터페이스 요구사항 (G-INR-SI-*)

🟢 **[G-INR-SI-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/si/subImg/selectSubImgInfo.do` | 서브이미지 목록 |
| GET | `/apple/si/subImg/insertSubImgPage.do` | 서브이미지 등록화면 |
| POST | `/apple/si/subImg/insertSubImgInfo.do` | 서브이미지 등록 |
| GET | `/apple/si/subImg/updateSubImgPage.do` | 서브이미지 수정화면 |
| POST | `/apple/si/subImg/updateSubImgInfo.do` | 서브이미지 수정 |
| POST | `/apple/si/subImg/deleteSubImgInfo.do` | 서브이미지 삭제 |
| GET | `/apple/si/logo/selectLogoInfo.do` | 로고 목록 |
| GET | `/apple/si/logo/insertLogoPage.do` | 로고 등록화면 |
| POST | `/apple/si/logo/insertLogoInfo.do` | 로고 등록 |
| GET | `/apple/si/logo/updateLogoPage.do` | 로고 수정화면 |
| POST | `/apple/si/logo/updateLogoInfo.do` | 로고 수정 |
| POST | `/apple/si/logo/deleteLogoInfo.do` | 로고 삭제 |
| POST | `/apple/si/applyHmpg.do` | 홈페이지 적용 |

---

## 4. 데이터 요구사항 (G-DAR-SI-*)

🟢 **[G-DAR-SI-001]** MVP
```yaml
SubImage:
  sub_img_id: integer (PK, 서브이미지ID)
  sub_img_nm: string (이미지명)
  use_at: boolean (사용여부)
  use_position: string (사용위치)
  alt_text: string (대체텍스트)
  atch_file_id: string (FK, 첨부파일ID)
  sort_ordr: integer (정렬순서)
  creat_dt: datetime (등록일)

Logo:
  logo_id: integer (PK, 로고ID)
  logo_nm: string (로고명)
  logo_ty: string (로고유형: MAIN/SUB/FOOTER)
  use_at: boolean (사용여부)
  atch_file_id: string (FK, 첨부파일ID)
  creat_dt: datetime (등록일)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/co/si/web/SiSubImgLogoController.java
Methods: 13
Confidence: 92% (AI refined from 63%)
```
