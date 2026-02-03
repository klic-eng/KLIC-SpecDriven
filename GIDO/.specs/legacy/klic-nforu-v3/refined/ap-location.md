# 위치/지도 관리 (LmLocation)

---
module_id: "ap-location"
module_name: "위치/지도 관리"
module_name_en: "Location Map Management"
source_controller: "lmLocationController.java"
status: refined
confidence: 92%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
기관/시설의 위치 정보를 관리하고 지도에 표시한다.

### 1.2 주요 기능
- 위치 정보 CRUD
- 지도 뷰 표시
- 좌표 관리 (위도/경도)

---

## 2. 기능 요구사항 (G-SFR-LM-*)

### 2.1 위치 목록 조회

🟢 **[G-SFR-LM-001]** MVP _(confidence: 95%)_
WHEN 관리자가 위치 목록에 접근하면 (`selectLocationList`)
THE SYSTEM **MUST** 등록된 위치 목록을 표시해야 한다
- 표시 항목: 위치명, 주소, 좌표, 등록일

🟢 **[G-SFR-LM-002]** MVP _(confidence: 95%)_
WHEN 위치 상세 정보를 조회하면 (`selectLocationInfo`)
THE SYSTEM **MUST** 해당 위치의 전체 정보를 표시해야 한다

🟢 **[G-SFR-LM-003]** MVP _(confidence: 90%)_
WHEN 지도 뷰 화면에 접근하면 (`locationMapView`)
THE SYSTEM **MUST** 위치를 지도에 표시해야 한다

### 2.2 위치 등록

🟢 **[G-SFR-LM-010]** MVP _(confidence: 95%)_
WHEN 관리자가 위치 등록을 요청하면 (`insertLocation`)
THE SYSTEM **MUST** 다음 정보를 입력받아야 한다:
- 위치명 (필수)
- 주소 (필수)
- 위도 (필수)
- 경도 (필수)
- 설명 (선택)
- 전화번호 (선택)

### 2.3 위치 수정/삭제

🟢 **[G-SFR-LM-020]** MVP _(confidence: 95%)_
WHEN 관리자가 위치 수정을 요청하면 (`updateLocation`)
THE SYSTEM **MUST** 수정된 정보를 저장해야 한다

🟢 **[G-SFR-LM-021]** MVP _(confidence: 95%)_
WHEN 관리자가 위치 삭제를 요청하면 (`deleteLocation`)
THE SYSTEM **MUST** 해당 위치를 삭제해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-LM-*)

🟢 **[G-INR-LM-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/lm/location/selectLocationList.do` | 위치 목록 |
| GET | `/{ctx}/lm/location/locationMapView.do` | 지도 뷰 |
| GET | `/apple/lm/location/selectLocationInfo.do` | 위치 상세 |
| GET | `/apple/lm/location/insertLocationPage.do` | 등록 화면 |
| POST | `/apple/lm/location/insertLocation.do` | 위치 등록 |
| GET | `/apple/lm/location/updateLocationPage.do` | 수정 화면 |
| POST | `/apple/lm/location/updateLocation.do` | 위치 수정 |
| POST | `/apple/lm/location/deleteLocation.do` | 위치 삭제 |

---

## 4. 데이터 요구사항 (G-DAR-LM-*)

🟢 **[G-DAR-LM-001]** MVP
```yaml
Location:
  location_id: integer (PK, 위치ID)
  location_nm: string (위치명)
  addr: string (주소)
  lat: decimal (위도)
  lng: decimal (경도)
  location_dc: text (설명)
  telno: string (전화번호)
  sys_id: string (시스템ID)
  creat_dt: datetime (등록일)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/ap/lm/web/lmLocationController.java
Methods: 8
Confidence: 92% (AI refined from 64%)
```
