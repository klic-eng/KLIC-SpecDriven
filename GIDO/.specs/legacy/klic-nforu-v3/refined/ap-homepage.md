# 홈페이지 정보 관리 (HiHmpgInfo)

---
module_id: "ap-homepage"
module_name: "홈페이지 정보 관리"
module_name_en: "Homepage Info Management"
source_controller: "HiHmpgInfoController.java"
status: refined
confidence: 93%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
홈페이지 기본 정보(사이트명, 로고, 연락처 등)를 관리한다.

### 1.2 주요 기능
- 홈페이지 정보 CRUD
- 사이트 기본 정보 설정
- 로고/파비콘 관리

---

## 2. 기능 요구사항 (G-SFR-HI-*)

### 2.1 홈페이지 정보 조회

🟢 **[G-SFR-HI-001]** MVP _(confidence: 95%)_
WHEN 관리자가 홈페이지 정보 페이지에 접근하면 (`selectHmpgInfo`)
THE SYSTEM **MUST** 현재 설정된 홈페이지 정보를 표시해야 한다
- 표시 항목: 사이트명, 로고, 주소, 연락처, 이메일

### 2.2 홈페이지 정보 등록/수정

🟢 **[G-SFR-HI-010]** MVP _(confidence: 95%)_
WHEN 관리자가 홈페이지 정보 등록을 요청하면 (`insertHmpgInfo`)
THE SYSTEM **MUST** 다음 정보를 입력받아야 한다:
- 사이트명 (필수)
- 로고 이미지 (선택)
- 파비콘 (선택)
- 주소 (선택)
- 전화번호 (선택)
- 이메일 (선택)
- 저작권 문구 (선택)

🟢 **[G-SFR-HI-011]** MVP _(confidence: 95%)_
WHEN 관리자가 홈페이지 정보 수정을 요청하면 (`updateHmpgInfo`)
THE SYSTEM **MUST** 수정된 정보를 저장해야 한다

### 2.3 홈페이지 정보 삭제

🔵 **[G-SFR-HI-020]** Core _(confidence: 88%)_
WHEN 관리자가 홈페이지 정보 삭제를 요청하면 (`deleteHmpgInfo`)
THE SYSTEM **SHOULD** 해당 정보를 삭제해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-HI-*)

🟢 **[G-INR-HI-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/hi/hmpgInfo/selectHmpgInfo.do` | 홈페이지 정보 조회 |
| GET | `/apple/hi/hmpgInfo/insertHmpgInfoPage.do` | 등록 화면 |
| POST | `/apple/hi/hmpgInfo/insertHmpgInfo.do` | 정보 등록 |
| GET | `/apple/hi/hmpgInfo/updateHmpgInfoPage.do` | 수정 화면 |
| POST | `/apple/hi/hmpgInfo/updateHmpgInfo.do` | 정보 수정 |
| POST | `/apple/hi/hmpgInfo/deleteHmpgInfo.do` | 정보 삭제 |

---

## 4. 데이터 요구사항 (G-DAR-HI-*)

🟢 **[G-DAR-HI-001]** MVP
```yaml
HomepageInfo:
  hmpg_info_id: integer (PK, 정보ID)
  site_nm: string (사이트명)
  logo_img: string (로고 이미지 경로)
  favicon: string (파비콘 경로)
  addr: string (주소)
  telno: string (전화번호)
  email: string (이메일)
  cpyrht: string (저작권 문구)
  sys_id: string (시스템ID)
  creat_dt: datetime (등록일)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/ap/hi/web/HiHmpgInfoController.java
Methods: 6
Confidence: 93% (AI refined from 66%)
```
