# 개인정보/저작권/영상정보 관리 (In)

---
module_id: "ap-privacy"
module_name: "개인정보/저작권/영상정보 관리"
module_name_en: "Privacy & Copyright Management"
source_controller: "InIndvdlController.java, InCpyrhtController.java, InVidoperController.java"
status: refined
confidence: 93%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
개인정보 처리방침, 저작권 정책, 영상정보 처리기기 운영방침을 관리한다.

### 1.2 주요 기능
- 개인정보 처리방침 CRUD
- 저작권 정책 CRUD
- 영상정보 처리기기 운영방침 CRUD
- 제공/위탁/부서 정보 관리

### 1.3 컨트롤러 구성
- **InIndvdlController**: 개인정보 처리방침 관리
- **InCpyrhtController**: 저작권 정책 관리
- **InVidoperController**: 영상정보 처리기기 운영방침 관리

---

## 2. 기능 요구사항 (G-SFR-IN-*)

### 2.1 개인정보 처리방침 관리

🟢 **[G-SFR-IN-001]** MVP _(confidence: 95%)_
WHEN 관리자가 개인정보 처리방침을 조회하면 (`selectIndvdlInfo`)
THE SYSTEM **MUST** 개인정보 처리방침 정보를 표시해야 한다

🟢 **[G-SFR-IN-002]** MVP _(confidence: 90%)_
WHEN 개인정보 처리방침 등록 화면에 접근하면 (`insertIndvdlInfoPage`)
THE SYSTEM **MUST** 등록 폼을 표시해야 한다

🟢 **[G-SFR-IN-003]** MVP _(confidence: 90%)_
WHEN 개인정보 처리방침 건수를 조회하면 (`selectIndvdlCount`)
THE SYSTEM **MUST** 등록된 건수를 반환해야 한다

🟢 **[G-SFR-IN-004]** MVP _(confidence: 95%)_
WHEN 관리자가 개인정보 처리방침을 등록하면 (`insertIndvdlInfo`)
THE SYSTEM **MUST** 처리방침을 저장해야 한다

🟢 **[G-SFR-IN-005]** MVP _(confidence: 95%)_
WHEN 관리자가 개인정보 처리방침을 수정하면 (`updateIndvdlInfo`)
THE SYSTEM **MUST** 수정된 정보를 저장해야 한다

🟢 **[G-SFR-IN-006]** MVP _(confidence: 90%)_
WHEN 관리자가 개인정보 처리방침을 전체 삭제하면 (`deleteAllIndvdlInfo`)
THE SYSTEM **MUST** 모든 처리방침을 삭제해야 한다

### 2.2 개인정보 제공 관리

🔵 **[G-SFR-IN-010]** Core _(confidence: 88%)_
WHEN 관리자가 제공 정보를 등록하면 (`insertProvdInfo`)
THE SYSTEM **SHOULD** 개인정보 제공 정보를 저장해야 한다

🔵 **[G-SFR-IN-011]** Core _(confidence: 88%)_
WHEN 관리자가 제공 정보를 수정하면 (`updateProvdInfo`)
THE SYSTEM **SHOULD** 수정된 정보를 저장해야 한다

🔵 **[G-SFR-IN-012]** Core _(confidence: 88%)_
WHEN 관리자가 제공 정보를 삭제하면 (`deleteProvdInfo`)
THE SYSTEM **SHOULD** 해당 정보를 삭제해야 한다

### 2.3 개인정보 위탁 관리

🔵 **[G-SFR-IN-020]** Core _(confidence: 88%)_
WHEN 관리자가 위탁 정보를 등록하면 (`insertCnsgnInfo`)
THE SYSTEM **SHOULD** 개인정보 위탁 정보를 저장해야 한다

🔵 **[G-SFR-IN-021]** Core _(confidence: 88%)_
WHEN 관리자가 위탁 정보를 수정하면 (`updateCnsgnInfo`)
THE SYSTEM **SHOULD** 수정된 정보를 저장해야 한다

🔵 **[G-SFR-IN-022]** Core _(confidence: 88%)_
WHEN 관리자가 위탁 정보를 삭제하면 (`deleteCnsgnInfo`)
THE SYSTEM **SHOULD** 해당 정보를 삭제해야 한다

### 2.4 개인정보 부서 관리

🔵 **[G-SFR-IN-030]** Core _(confidence: 88%)_
WHEN 관리자가 부서 정보를 등록하면 (`insertIndvdlDeptInfo`)
THE SYSTEM **SHOULD** 개인정보 처리 부서 정보를 저장해야 한다

🔵 **[G-SFR-IN-031]** Core _(confidence: 88%)_
WHEN 관리자가 부서 정보를 수정하면 (`updateIndvdlDeptInfo`)
THE SYSTEM **SHOULD** 수정된 정보를 저장해야 한다

🔵 **[G-SFR-IN-032]** Core _(confidence: 88%)_
WHEN 관리자가 부서 정보를 삭제하면 (`deleteIndvdlDeptInfo`)
THE SYSTEM **SHOULD** 해당 정보를 삭제해야 한다

### 2.5 파일 관리

🔵 **[G-SFR-IN-040]** Core _(confidence: 85%)_
WHEN 관리자가 파일 정보를 등록하면 (`insertIndvdlFileInfo`)
THE SYSTEM **SHOULD** 첨부 파일을 저장해야 한다

🔵 **[G-SFR-IN-041]** Core _(confidence: 85%)_
WHEN 관리자가 파일 정보를 수정하면 (`updateIndvdlFileInfo`)
THE SYSTEM **SHOULD** 파일 정보를 수정해야 한다

🔵 **[G-SFR-IN-042]** Core _(confidence: 85%)_
WHEN 관리자가 파일 정보를 삭제하면 (`deleteIndvdlFileInfo`)
THE SYSTEM **SHOULD** 첨부 파일을 삭제해야 한다

🔵 **[G-SFR-IN-043]** Core _(confidence: 88%)_
WHEN 파일 다운로드를 요청하면 (`downloadIndvdlFile`)
THE SYSTEM **SHOULD** 첨부 파일을 다운로드해야 한다

### 2.6 저작권 정책 관리

🟢 **[G-SFR-IN-050]** MVP _(confidence: 95%)_
WHEN 관리자가 저작권 목록을 조회하면 (`selectCpyrhtList`)
THE SYSTEM **MUST** 저작권 정책 목록을 표시해야 한다

🟢 **[G-SFR-IN-051]** MVP _(confidence: 95%)_
WHEN 관리자가 저작권 정책을 등록하면 (`insertCpyrhtInfo`)
THE SYSTEM **MUST** 저작권 정책을 저장해야 한다

🟢 **[G-SFR-IN-052]** MVP _(confidence: 95%)_
WHEN 관리자가 저작권 정책을 수정하면 (`updateCpyrhtInfo`)
THE SYSTEM **MUST** 수정된 정보를 저장해야 한다

🟢 **[G-SFR-IN-053]** MVP _(confidence: 95%)_
WHEN 관리자가 저작권 정책을 삭제하면 (`deleteCpyrhtInfo`)
THE SYSTEM **MUST** 해당 정책을 삭제해야 한다

### 2.7 영상정보 처리기기 관리

🟢 **[G-SFR-IN-060]** MVP _(confidence: 95%)_
WHEN 관리자가 영상정보 처리기기 정보를 조회하면 (`selectVidoperInfo`)
THE SYSTEM **MUST** 영상정보 처리기기 운영방침을 표시해야 한다

🟢 **[G-SFR-IN-061]** MVP _(confidence: 90%)_
WHEN 영상정보 등록 화면에 접근하면 (`insertVidoperPage`)
THE SYSTEM **MUST** 등록 폼을 표시해야 한다

🟢 **[G-SFR-IN-062]** MVP _(confidence: 90%)_
WHEN 영상정보 건수를 조회하면 (`selectVidoperCount`)
THE SYSTEM **MUST** 등록된 건수를 반환해야 한다

🟢 **[G-SFR-IN-063]** MVP _(confidence: 95%)_
WHEN 관리자가 영상정보 정책을 등록하면 (`insertVidoperInfo`)
THE SYSTEM **MUST** 영상정보 처리기기 운영방침을 저장해야 한다

🟢 **[G-SFR-IN-064]** MVP _(confidence: 95%)_
WHEN 관리자가 영상정보 정책을 수정하면 (`updateVidoperInfo`)
THE SYSTEM **MUST** 수정된 정보를 저장해야 한다

🟢 **[G-SFR-IN-065]** MVP _(confidence: 90%)_
WHEN 관리자가 영상정보 정책을 전체 삭제하면 (`deleteAllVidoperInfo`)
THE SYSTEM **MUST** 모든 정책을 삭제해야 한다

### 2.8 영상정보 설치 관리

🔵 **[G-SFR-IN-070]** Core _(confidence: 88%)_
WHEN 관리자가 설치 정보를 등록하면 (`insertVidoperInstlInfo`)
THE SYSTEM **SHOULD** 영상정보 처리기기 설치 정보를 저장해야 한다

🔵 **[G-SFR-IN-071]** Core _(confidence: 88%)_
WHEN 관리자가 설치 정보를 수정하면 (`updateVidoperInstlInfo`)
THE SYSTEM **SHOULD** 수정된 정보를 저장해야 한다

🔵 **[G-SFR-IN-072]** Core _(confidence: 88%)_
WHEN 관리자가 설치 정보를 삭제하면 (`deleteVidoperInstlInfo`)
THE SYSTEM **SHOULD** 해당 정보를 삭제해야 한다

### 2.9 영상정보 보관 관리

🔵 **[G-SFR-IN-080]** Core _(confidence: 88%)_
WHEN 관리자가 보관 정보를 등록하면 (`insertVidoperCstdyInfo`)
THE SYSTEM **SHOULD** 영상정보 보관 정보를 저장해야 한다

🔵 **[G-SFR-IN-081]** Core _(confidence: 88%)_
WHEN 관리자가 보관 정보를 수정하면 (`updateVidoperCstdyInfo`)
THE SYSTEM **SHOULD** 수정된 정보를 저장해야 한다

🔵 **[G-SFR-IN-082]** Core _(confidence: 88%)_
WHEN 관리자가 보관 정보를 삭제하면 (`deleteVidoperCstdyInfo`)
THE SYSTEM **SHOULD** 해당 정보를 삭제해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-IN-*)

### 3.1 개인정보 API

🟢 **[G-INR-IN-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/in/indvdl/selectIndvdlInfo.do` | 개인정보 조회 |
| GET | `/apple/in/indvdl/insertIndvdlInfoPage.do` | 등록 화면 |
| GET | `/apple/in/indvdl/selectIndvdlCount.do` | 건수 조회 |
| POST | `/apple/in/indvdl/insertIndvdlInfo.do` | 개인정보 등록 |
| POST | `/apple/in/indvdl/updateIndvdlInfo.do` | 개인정보 수정 |
| POST | `/apple/in/indvdl/deleteAllIndvdlInfo.do` | 전체 삭제 |
| POST | `/apple/in/indvdl/insertProvdInfo.do` | 제공정보 등록 |
| POST | `/apple/in/indvdl/updateProvdInfo.do` | 제공정보 수정 |
| POST | `/apple/in/indvdl/deleteProvdInfo.do` | 제공정보 삭제 |
| POST | `/apple/in/indvdl/insertCnsgnInfo.do` | 위탁정보 등록 |
| POST | `/apple/in/indvdl/updateCnsgnInfo.do` | 위탁정보 수정 |
| POST | `/apple/in/indvdl/deleteCnsgnInfo.do` | 위탁정보 삭제 |
| POST | `/apple/in/indvdl/insertIndvdlDeptInfo.do` | 부서정보 등록 |
| POST | `/apple/in/indvdl/updateIndvdlDeptInfo.do` | 부서정보 수정 |
| POST | `/apple/in/indvdl/deleteIndvdlDeptInfo.do` | 부서정보 삭제 |
| POST | `/apple/in/indvdl/insertIndvdlFileInfo.do` | 파일정보 등록 |
| POST | `/apple/in/indvdl/updateIndvdlFileInfo.do` | 파일정보 수정 |
| POST | `/apple/in/indvdl/deleteIndvdlFileInfo.do` | 파일정보 삭제 |
| GET | `/apple/in/indvdl/downloadIndvdlFile.do` | 파일 다운로드 |

### 3.2 저작권 API

🟢 **[G-INR-IN-002]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/in/cpyrht/selectCpyrhtList.do` | 저작권 목록 |
| POST | `/apple/in/cpyrht/insertCpyrhtInfo.do` | 저작권 등록 |
| POST | `/apple/in/cpyrht/updateCpyrhtInfo.do` | 저작권 수정 |
| POST | `/apple/in/cpyrht/deleteCpyrhtInfo.do` | 저작권 삭제 |

### 3.3 영상정보 API

🟢 **[G-INR-IN-003]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/in/vidoper/selectVidoperInfo.do` | 영상정보 조회 |
| GET | `/apple/in/vidoper/insertVidoperPage.do` | 등록 화면 |
| GET | `/apple/in/vidoper/selectVidoperCount.do` | 건수 조회 |
| POST | `/apple/in/vidoper/insertVidoperInfo.do` | 영상정보 등록 |
| POST | `/apple/in/vidoper/updateVidoperInfo.do` | 영상정보 수정 |
| POST | `/apple/in/vidoper/deleteAllVidoperInfo.do` | 전체 삭제 |
| POST | `/apple/in/vidoper/insertVidoperInstlInfo.do` | 설치정보 등록 |
| POST | `/apple/in/vidoper/updateVidoperInstlInfo.do` | 설치정보 수정 |
| POST | `/apple/in/vidoper/deleteVidoperInstlInfo.do` | 설치정보 삭제 |
| POST | `/apple/in/vidoper/insertVidoperCstdyInfo.do` | 보관정보 등록 |
| POST | `/apple/in/vidoper/updateVidoperCstdyInfo.do` | 보관정보 수정 |
| POST | `/apple/in/vidoper/deleteVidoperCstdyInfo.do` | 보관정보 삭제 |

---

## 4. 데이터 요구사항 (G-DAR-IN-*)

### 4.1 개인정보 처리방침 테이블

🟢 **[G-DAR-IN-001]** MVP
```yaml
PrivacyPolicy:
  indvdl_id: integer (PK, 개인정보ID)
  indvdl_cn: text (처리방침 내용)
  apply_de: date (적용일)
  sys_id: string (시스템ID)
  creat_dt: datetime (등록일)
```

### 4.2 저작권 정책 테이블

🟢 **[G-DAR-IN-002]** MVP
```yaml
Copyright:
  cpyrht_id: integer (PK, 저작권ID)
  cpyrht_cn: text (저작권 내용)
  apply_de: date (적용일)
  sys_id: string (시스템ID)
  creat_dt: datetime (등록일)
```

### 4.3 영상정보 처리기기 테이블

🟢 **[G-DAR-IN-003]** MVP
```yaml
VideoEquipment:
  vidoper_id: integer (PK, 영상정보ID)
  vidoper_cn: text (운영방침 내용)
  apply_de: date (적용일)
  sys_id: string (시스템ID)
  creat_dt: datetime (등록일)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/ap/in/web/*.java
Controllers: 3 (InIndvdl, InCpyrht, InVidoper)
Methods: 35
Confidence: 93% (AI refined from 65%)
```
