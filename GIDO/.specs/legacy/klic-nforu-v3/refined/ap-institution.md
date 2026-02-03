# 기관 관리 (ImInstt)

---
module_id: "ap-institution"
module_name: "기관 관리"
module_name_en: "Institution Management"
source_controller: "ImInsttController.java"
status: refined
confidence: 93%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
시스템에 등록된 기관(학교, 부서, 조직)을 관리한다.

### 1.2 주요 기능
- 기관 CRUD (등록/조회/수정/삭제)
- 기관 코드 중복 체크
- 기관별 회원 관리

### 1.3 기관 구조
```
교육청
├── A초등학교 (instt001)
├── B중학교 (instt002)
├── C고등학교 (instt003)
└── 교육지원청 (instt004)
```

---

## 2. 기능 요구사항 (G-SFR-IM-*)

### 2.1 기관 목록 조회

🟢 **[G-SFR-IM-001]** MVP _(confidence: 95%)_
WHEN 관리자가 기관 목록 페이지에 접근하면 (`selectInsttList`)
THE SYSTEM **MUST** 등록된 기관 목록을 표시해야 한다
- 표시 항목: 기관코드, 기관명, 주소, 회원수, 등록일

🔵 **[G-SFR-IM-002]** Core _(confidence: 90%)_
WHEN 기관 목록 카운트를 요청하면 (`selectInsttListCount`)
THE SYSTEM **SHOULD** 기관 총 개수를 반환해야 한다

🟢 **[G-SFR-IM-003]** MVP _(confidence: 95%)_
WHEN 기관 상세 정보를 조회하면 (`selectInsttInfo`)
THE SYSTEM **MUST** 해당 기관의 전체 정보를 표시해야 한다

### 2.2 기관 등록

🟢 **[G-SFR-IM-010]** MVP _(confidence: 95%)_
WHEN 관리자가 기관 등록을 요청하면 (`insertInsttInfo`)
THE SYSTEM **MUST** 다음 정보를 입력받아야 한다:
- 기관코드 (필수, 영문+숫자)
- 기관명 (필수)
- 주소 (선택)
- 전화번호 (선택)
- 대표자명 (선택)
- 사용여부 (기본: 사용)

🟢 **[G-SFR-IM-011]** MVP _(confidence: 95%)_
WHEN 기관 등록 시
THE SYSTEM **MUST** 기관코드 중복 여부를 검증해야 한다 (`selectInsttInfoChk`)

### 2.3 기관 수정/삭제

🟢 **[G-SFR-IM-020]** MVP _(confidence: 95%)_
WHEN 관리자가 기관 정보 수정을 요청하면 (`updateInsttInfo`)
THE SYSTEM **MUST** 수정된 정보를 저장해야 한다
- 기관코드는 수정 불가 (PK)

🟢 **[G-SFR-IM-021]** MVP _(confidence: 95%)_
WHEN 관리자가 기관 삭제를 요청하면 (`deleteInsttInfo`)
THE SYSTEM **MUST** 해당 기관을 삭제해야 한다

🔵 **[G-SFR-IM-022]** Core _(confidence: 90%)_
WHEN 삭제 대상 기관에 회원이 존재하면
THE SYSTEM **SHOULD** 경고 메시지를 표시하고 확인을 요청해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-IM-*)

🟢 **[G-INR-IM-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/im/instt/selectInsttList.do` | 기관 목록 |
| GET | `/apple/im/instt/selectInsttListCount.do` | 기관 카운트 |
| GET | `/apple/im/instt/selectInsttInfo.do` | 기관 상세 |
| GET | `/apple/im/instt/viewInsertInstt.do` | 등록 화면 |
| POST | `/apple/im/instt/selectInsttInfoChk.do` | 코드 중복 체크 |
| POST | `/apple/im/instt/insertInsttInfo.do` | 기관 등록 |
| GET | `/apple/im/instt/viewInsttUpdate.do` | 수정 화면 |
| POST | `/apple/im/instt/updateInsttInfo.do` | 기관 수정 |
| POST | `/apple/im/instt/deleteInsttInfo.do` | 기관 삭제 |

---

## 4. 데이터 요구사항 (G-DAR-IM-*)

🟢 **[G-DAR-IM-001]** MVP
```yaml
Institution:
  instt_code: string (PK, 기관코드)
  instt_nm: string (기관명)
  instt_addr: string (주소)
  instt_telno: string (전화번호)
  rprsntv_nm: string (대표자명)
  instt_ty: string (기관유형)
  use_yn: boolean (사용여부)
  creat_dt: datetime (등록일)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/ap/im/web/ImInsttController.java
Methods: 9
Confidence: 93% (AI refined from 66%)
```
