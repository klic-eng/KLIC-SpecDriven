# 영상정보처리기기 관리 (Video Surveillance Policy)

---
module_id: "ap-video-privacy"
module_name: "영상정보처리기기 관리"
module_name_en: "Video Surveillance Privacy Management"
source_controller: "InVidoperController.java"
status: refined
confidence: 91%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
영상정보처리기기(CCTV 등) 운영방침 및 설치/보관 정보를 관리한다.

### 1.2 주요 기능
- 영상정보처리기기 운영방침 CRUD
- 설치관리 정보 CRUD
- 보관관리 정보 CRUD
- 시스템별 운영방침 조회

---

## 2. 기능 요구사항 (G-SFR-VID-*)

### 2.1 영상정보처리기기 운영방침 조회

🟢 **[G-SFR-VID-001]** MVP _(confidence: 92%)_
WHEN 관리자가 영상정보처리기기 정보를 조회하면 (`selectVidoperInfo`)
THE SYSTEM **MUST** 운영방침 정보를 표시해야 한다
- 설치목적
- 설치대수/위치
- 관리책임자
- 위탁업체 정보
- 영상정보 열람/제공 절차

🔵 **[G-SFR-VID-002]** Core _(confidence: 88%)_
WHEN 통합운영자가 시스템별 운영방침을 조회하면 (`selectVidoperSysList`)
THE SYSTEM **SHOULD** 전체 시스템 영상정보처리기기 운영방침을 표시해야 한다

🔵 **[G-SFR-VID-003]** Core _(confidence: 88%)_
WHEN 관리자가 등록 여부를 확인하면 (`selectVidoperCount`)
THE SYSTEM **SHOULD** 등록 여부를 반환해야 한다

### 2.2 영상정보처리기기 등록/수정

🟢 **[G-SFR-VID-010]** MVP _(confidence: 92%)_
WHEN 관리자가 영상정보처리기기 등록 화면에 접근하면 (`insertVidoperPage`)
THE SYSTEM **MUST** 등록/수정 폼을 표시해야 한다
- 수정 시 기존 정보 로드
- 설치관리/보관관리 목록 표시

🟢 **[G-SFR-VID-011]** MVP _(confidence: 91%)_
WHEN 관리자가 영상정보처리기기를 등록하면 (`insertVidoperInfo`)
THE SYSTEM **MUST** 다음 정보를 저장해야 한다:
- 설치목적 (필수)
- 설치대수
- 설치위치
- 촬영범위
- 관리책임자 정보
- 위탁업체 정보
- 열람/제공 절차 (HTML 에디터)

🟢 **[G-SFR-VID-012]** MVP _(confidence: 91%)_
WHEN 관리자가 영상정보처리기기를 수정하면 (`updateVidoperInfo`)
THE SYSTEM **MUST** 수정된 정보를 저장해야 한다

🔵 **[G-SFR-VID-013]** Core _(confidence: 87%)_
WHEN 관리자가 영상정보처리기기를 전체 삭제하면 (`deleteAllVidoperInfo`)
THE SYSTEM **SHOULD** 운영방침 및 설치/보관관리 정보를 모두 삭제해야 한다

### 2.3 설치관리

🟢 **[G-SFR-VID-020]** MVP _(confidence: 91%)_
WHEN 관리자가 설치관리 정보를 추가하면 (`insertVidoperInstlInfo`)
THE SYSTEM **MUST** 다음 정보를 저장해야 한다:
- 설치장소
- 촬영범위
- 설치대수

🟢 **[G-SFR-VID-021]** MVP _(confidence: 91%)_
WHEN 관리자가 설치관리 정보를 수정하면 (`updateVidoperInstlInfo`)
THE SYSTEM **MUST** 수정된 정보를 저장해야 한다

🟢 **[G-SFR-VID-022]** MVP _(confidence: 91%)_
WHEN 관리자가 설치관리 정보를 삭제하면 (`deleteVidoperInstlInfo`)
THE SYSTEM **MUST** 해당 설치관리 정보를 삭제해야 한다

### 2.4 보관관리

🟢 **[G-SFR-VID-030]** MVP _(confidence: 91%)_
WHEN 관리자가 보관관리 정보를 추가하면 (`insertVidoperCstdyInfo`)
THE SYSTEM **MUST** 다음 정보를 저장해야 한다:
- 보관항목
- 보관장소
- 보관기간

🟢 **[G-SFR-VID-031]** MVP _(confidence: 91%)_
WHEN 관리자가 보관관리 정보를 수정하면 (`updateVidoperCstdyInfo`)
THE SYSTEM **MUST** 수정된 정보를 저장해야 한다

🟢 **[G-SFR-VID-032]** MVP _(confidence: 91%)_
WHEN 관리자가 보관관리 정보를 삭제하면 (`deleteVidoperCstdyInfo`)
THE SYSTEM **MUST** 해당 보관관리 정보를 삭제해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-VID-*)

🟢 **[G-INR-VID-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/in/vidoper/selectVidoperSysList.do` | 시스템별 운영방침 |
| GET | `/apple/in/vidoper/selectVidoperInfo.do` | 운영방침 조회 |
| GET | `/apple/in/vidoper/insertVidoperPage.do` | 등록/수정 화면 |
| GET | `/apple/in/vidoper/selectVidoperCount.do` | 등록 여부 확인 |
| POST | `/apple/in/vidoper/insertVidoperInfo.do` | 운영방침 등록 |
| POST | `/apple/in/vidoper/updateVidoperInfo.do` | 운영방침 수정 |
| POST | `/apple/in/vidoper/deleteAllVidoperInfo.do` | 전체 삭제 |
| POST | `/apple/in/vidoper/insertVidoperInstlInfo.do` | 설치관리 추가 |
| POST | `/apple/in/vidoper/updateVidoperInstlInfo.do` | 설치관리 수정 |
| POST | `/apple/in/vidoper/deleteVidoperInstlInfo.do` | 설치관리 삭제 |
| POST | `/apple/in/vidoper/insertVidoperCstdyInfo.do` | 보관관리 추가 |
| POST | `/apple/in/vidoper/updateVidoperCstdyInfo.do` | 보관관리 수정 |
| POST | `/apple/in/vidoper/deleteVidoperCstdyInfo.do` | 보관관리 삭제 |

---

## 4. 데이터 요구사항 (G-DAR-VID-*)

🟢 **[G-DAR-VID-001]** MVP
```yaml
VideoOperationPolicy:
  vidoper_sn: integer (PK, 운영방침순번)
  sys_id: string (FK, 시스템ID)
  instl_purps: text (설치목적)
  instl_co: integer (설치대수)
  instl_lc: text (설치위치)
  photgrph_scope: text (촬영범위)
  mngr_nm: string (관리책임자명)
  mngr_dept: string (관리책임자부서)
  mngr_telno: string (관리책임자전화)
  cnsgnr_nm: string (위탁업체명)
  cnsgnr_telno: string (위탁업체전화)
  cnsgnr_adres: string (위탁업체주소)
  rdng_procd: text (열람절차, HTML)
  prvd_procd: text (제공절차, HTML)
  creat_dt: datetime (등록일)
  updt_dt: datetime (수정일)

VideoInstallation:
  instl_sn: integer (PK, 설치순번)
  vidoper_sn: integer (FK, 운영방침순번)
  instl_place: string (설치장소)
  photgrph_scope: string (촬영범위)
  instl_co: integer (설치대수)

VideoStorage:
  cstdy_sn: integer (PK, 보관순번)
  vidoper_sn: integer (FK, 운영방침순번)
  cstdy_item: string (보관항목)
  cstdy_place: string (보관장소)
  cstdy_pd: string (보관기간)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/ap/in/web/InVidoperController.java
Methods: 15
Confidence: 91% (AI refined from 63%)
```
