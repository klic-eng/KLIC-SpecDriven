# 배너 관리 (BaBanner)

---
module_id: "ap-banner"
module_name: "배너 관리"
module_name_en: "Banner Management"
source_controller: "BaBannerController.java"
status: refined
confidence: 92%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
시스템의 배너 이미지를 관리하고, 표시 기간/위치/순서를 설정한다.

### 1.2 주요 기능
- 배너 CRUD (등록/조회/수정/삭제)
- 배너 표시 순서 관리
- 코너(위치)별 배너 관리
- 기관별 배너 조회
- 배너 파일 다운로드

### 1.3 배너 유형
- 이미지 배너
- 슬라이드 배너
- 링크 배너

---

## 2. 기능 요구사항 (G-SFR-BA-*)

### 2.1 배너 목록 조회

🟢 **[G-SFR-BA-001]** MVP _(confidence: 95%)_
WHEN 관리자가 배너 목록 페이지에 접근하면 (`selectBannerList`)
THE SYSTEM **MUST** 등록된 배너 목록을 표시해야 한다
- 표시 항목: 배너명, 이미지, 표시기간, 상태, 등록일

🟢 **[G-SFR-BA-002]** MVP _(confidence: 95%)_
WHEN 관리자가 시스템별 배너 목록을 요청하면 (`selectBannerSysList`)
THE SYSTEM **MUST** 해당 시스템의 배너만 표시해야 한다

🔵 **[G-SFR-BA-003]** Core _(confidence: 90%)_
WHEN 배너 탭 정보를 조회하면 (`selectBannerTab`)
THE SYSTEM **SHOULD** 배너 유형별 탭 정보를 반환해야 한다

### 2.2 배너 등록

🟢 **[G-SFR-BA-010]** MVP _(confidence: 95%)_
WHEN 관리자가 배너 등록을 요청하면 (`insertBannerInfo`)
THE SYSTEM **MUST** 다음 정보를 입력받아야 한다:
- 배너명 (필수)
- 배너 이미지 (필수)
- 링크 URL (선택)
- 표시 시작일 (필수)
- 표시 종료일 (필수)
- 새 창 여부 (선택)

🟢 **[G-SFR-BA-011]** MVP _(confidence: 90%)_
WHEN 배너 등록 시 이미지 파일이 있으면
THE SYSTEM **MUST** 이미지를 업로드하고 경로를 저장해야 한다

### 2.3 배너 수정/삭제

🟢 **[G-SFR-BA-020]** MVP _(confidence: 95%)_
WHEN 관리자가 배너 정보를 조회하면 (`selectBannerInfo`)
THE SYSTEM **MUST** 해당 배너의 전체 정보를 표시해야 한다

🟢 **[G-SFR-BA-021]** MVP _(confidence: 95%)_
WHEN 관리자가 배너 수정을 요청하면 (`updateBannerInfo`)
THE SYSTEM **MUST** 수정된 정보를 저장해야 한다

🟢 **[G-SFR-BA-022]** MVP _(confidence: 95%)_
WHEN 관리자가 배너 삭제를 요청하면 (`deleteBannerInfo`)
THE SYSTEM **MUST** 해당 배너를 삭제해야 한다

### 2.4 배너 순서 관리

🟢 **[G-SFR-BA-030]** MVP _(confidence: 90%)_
WHEN 관리자가 배너 순서 변경을 요청하면 (`updateBannerOrdr`)
THE SYSTEM **MUST** 배너 표시 순서를 변경해야 한다

🔵 **[G-SFR-BA-031]** Core _(confidence: 85%)_
WHEN 배너 순서 변경 화면에서 (`updateBannerOrdrPage`)
THE SYSTEM **SHOULD** Drag & Drop으로 순서를 변경할 수 있어야 한다

### 2.5 코너별 배너 관리

🔵 **[G-SFR-BA-040]** Core _(confidence: 88%)_
WHEN 관리자가 코너별 배너 목록을 조회하면 (`selectBannerCnrsList`)
THE SYSTEM **SHOULD** 위치(코너)별 배너 목록을 반환해야 한다

🔵 **[G-SFR-BA-041]** Core _(confidence: 88%)_
WHEN 관리자가 코너에 배너를 등록하면 (`insertCnrsBannerInfo`)
THE SYSTEM **SHOULD** 해당 코너에 배너를 배치해야 한다

🔵 **[G-SFR-BA-042]** Core _(confidence: 85%)_
WHEN 기관별 배너 목록을 조회하면 (`selectBanInsttList`)
THE SYSTEM **SHOULD** 기관에 할당된 배너 목록을 반환해야 한다

### 2.6 배너 파일 관리

🟢 **[G-SFR-BA-050]** MVP _(confidence: 90%)_
WHEN 배너 파일 다운로드를 요청하면 (`downloadBannerFile`)
THE SYSTEM **MUST** 배너 이미지 파일을 다운로드해야 한다

🔵 **[G-SFR-BA-051]** Core _(confidence: 85%)_
WHEN 프론트엔드에서 배너 컬렉션을 요청하면 (`selectBannerColl`)
THE SYSTEM **SHOULD** 현재 활성화된 배너 목록을 JSON으로 반환해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-BA-*)

🟢 **[G-INR-BA-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/ba/banner/selectBannerSysList.do` | 시스템별 배너 목록 |
| GET | `/apple/ba/banner/selectBannerList.do` | 배너 목록 |
| GET | `/apple/ba/banner/selectBannerTab.do` | 배너 탭 정보 |
| GET | `/apple/ba/banner/insertBannerPage.do` | 배너 등록 화면 |
| POST | `/apple/ba/banner/insertBannerInfo.do` | 배너 등록 처리 |
| GET | `/apple/ba/banner/selectBannerInfo.do` | 배너 상세 |
| GET | `/apple/ba/banner/updateBannerPage.do` | 배너 수정 화면 |
| POST | `/apple/ba/banner/updateBannerInfo.do` | 배너 수정 처리 |
| GET | `/apple/ba/banner/updateBannerOrdrPage.do` | 순서 변경 화면 |
| POST | `/apple/ba/banner/updateBannerOrdr.do` | 순서 변경 처리 |
| POST | `/apple/ba/banner/deleteBannerInfo.do` | 배너 삭제 |
| GET | `/apple/ba/banner/selectBannerCnrsList.do` | 코너별 배너 목록 |
| GET | `/apple/ba/banner/insertCnrsBannerPage.do` | 코너 배너 등록 화면 |
| POST | `/apple/ba/banner/insertCnrsBannerInfo.do` | 코너 배너 등록 |
| GET | `/apple/ba/banner/selectBanInsttList.do` | 기관별 배너 목록 |
| GET | `/apple/ba/banner/downloadBannerFile.do` | 배너 파일 다운로드 |
| GET | `/{ctx}/ba/banner/selectBannerColl.do` | 배너 컬렉션 (API) |

---

## 4. 데이터 요구사항 (G-DAR-BA-*)

🟢 **[G-DAR-BA-001]** MVP
```yaml
Banner:
  banner_id: integer (PK, 배너ID)
  banner_nm: string (배너명)
  banner_img: string (이미지 경로)
  link_url: string (링크 URL)
  new_win_yn: boolean (새 창 여부)
  ntce_begin_dt: datetime (표시 시작일)
  ntce_end_dt: datetime (표시 종료일)
  banner_ordr: integer (표시 순서)
  use_yn: boolean (사용여부)
  sys_id: string (시스템ID)
  creat_dt: datetime (등록일)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/ap/ba/web/BaBannerController.java
Methods: 17
Confidence: 92% (AI refined from 63%)
```
