# 공통코드 관리 (CdCmmncode)

---
module_id: "ap-commoncode"
module_name: "공통코드 관리"
module_name_en: "Common Code Management"
source_controller: "CdCmmncodeController.java"
status: refined
confidence: 93%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
시스템 전반에서 사용되는 공통코드(그룹코드/상세코드)를 관리한다.

### 1.2 주요 기능
- 공통코드 그룹 CRUD
- 상세코드 CRUD
- 코드 중복 검증
- 코드명 중복 검증

### 1.3 코드 구조
```
공통코드 그룹 (cmmncode)
├── 상세코드 1 (cmmnDetailcode)
├── 상세코드 2
└── 상세코드 N
```

---

## 2. 기능 요구사항 (G-SFR-CD-*)

### 2.1 공통코드 그룹 관리

🟢 **[G-SFR-CD-001]** MVP _(confidence: 95%)_
WHEN 관리자가 공통코드 목록 페이지에 접근하면 (`selectCmmncodeList`)
THE SYSTEM **MUST** 등록된 공통코드 그룹 목록을 표시해야 한다
- 표시 항목: 코드ID, 코드명, 설명, 사용여부

🟢 **[G-SFR-CD-002]** MVP _(confidence: 95%)_
WHEN 관리자가 공통코드 상세를 조회하면 (`selectCmmncodeInfo`)
THE SYSTEM **MUST** 해당 코드의 전체 정보를 표시해야 한다

🟢 **[G-SFR-CD-010]** MVP _(confidence: 95%)_
WHEN 관리자가 공통코드 등록을 요청하면 (`insertCmmncodeInfo`)
THE SYSTEM **MUST** 다음 정보를 입력받아야 한다:
- 코드ID (필수, 영문+숫자)
- 코드명 (필수)
- 설명 (선택)
- 사용여부 (기본: 사용)

🟢 **[G-SFR-CD-011]** MVP _(confidence: 95%)_
WHEN 공통코드 등록 시
THE SYSTEM **MUST** 코드ID 중복 여부를 검증해야 한다 (`selectCmmncodeExistYn`)

🟢 **[G-SFR-CD-012]** MVP _(confidence: 90%)_
WHEN 공통코드 등록 시
THE SYSTEM **MUST** 코드명 중복 여부를 검증해야 한다 (`selectCmmncodeNmExistYn`)

🟢 **[G-SFR-CD-020]** MVP _(confidence: 95%)_
WHEN 관리자가 공통코드 수정을 요청하면 (`updateCmmncodeInfo`)
THE SYSTEM **MUST** 수정된 정보를 저장해야 한다
- 코드ID는 수정 불가 (PK)

🟢 **[G-SFR-CD-021]** MVP _(confidence: 95%)_
WHEN 관리자가 공통코드 삭제를 요청하면 (`deleteCmmncodeInfo`)
THE SYSTEM **MUST** 해당 코드를 삭제해야 한다

🔵 **[G-SFR-CD-022]** Core _(confidence: 90%)_
WHEN 삭제 대상 코드에 상세코드가 존재하면
THE SYSTEM **SHOULD** 경고 메시지를 표시하고 확인을 요청해야 한다

### 2.2 상세코드 관리

🟢 **[G-SFR-CD-030]** MVP _(confidence: 95%)_
WHEN 관리자가 상세코드 목록을 조회하면 (`selectCmmnDetailcodeList`)
THE SYSTEM **MUST** 해당 그룹코드의 상세코드 목록을 표시해야 한다

🟢 **[G-SFR-CD-031]** MVP _(confidence: 95%)_
WHEN 관리자가 상세코드 정보를 조회하면 (`selectCmmnDetailcodeInfo`)
THE SYSTEM **MUST** 해당 상세코드의 전체 정보를 표시해야 한다

🟢 **[G-SFR-CD-040]** MVP _(confidence: 95%)_
WHEN 관리자가 상세코드 등록을 요청하면 (`insertCmmnDetailcodeInfo`)
THE SYSTEM **MUST** 다음 정보를 입력받아야 한다:
- 상세코드 (필수)
- 상세코드명 (필수)
- 정렬순서 (선택)
- 사용여부 (기본: 사용)

🟢 **[G-SFR-CD-041]** MVP _(confidence: 95%)_
WHEN 상세코드 등록 시
THE SYSTEM **MUST** 상세코드 중복 여부를 검증해야 한다 (`selectCmmnDetailcodeExistYn`)

🟢 **[G-SFR-CD-042]** MVP _(confidence: 90%)_
WHEN 상세코드 등록 시
THE SYSTEM **MUST** 상세코드명 중복 여부를 검증해야 한다 (`selectCmmnDetailcodeNmExistYn`)

🟢 **[G-SFR-CD-050]** MVP _(confidence: 95%)_
WHEN 관리자가 상세코드 수정을 요청하면 (`updateCmmnDetailcodeInfo`)
THE SYSTEM **MUST** 수정된 정보를 저장해야 한다

🟢 **[G-SFR-CD-051]** MVP _(confidence: 95%)_
WHEN 관리자가 상세코드 삭제를 요청하면 (`deleteCmmnDetailcodeInfo`)
THE SYSTEM **MUST** 해당 상세코드를 삭제해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-CD-*)

### 3.1 공통코드 그룹 API

🟢 **[G-INR-CD-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/cd/cmmncode/selectCmmncodeList.do` | 공통코드 목록 |
| GET | `/apple/cd/cmmncode/selectCmmncodeInfo.do` | 공통코드 상세 |
| GET | `/apple/cd/cmmncode/insertCmmncodePage.do` | 등록 화면 |
| POST | `/apple/cd/cmmncode/selectCmmncodeExistYn.do` | 코드ID 중복 체크 |
| POST | `/apple/cd/cmmncode/selectCmmncodeNmExistYn.do` | 코드명 중복 체크 |
| POST | `/apple/cd/cmmncode/insertCmmncodeInfo.do` | 등록 처리 |
| GET | `/apple/cd/cmmncode/updateCmmncodePage.do` | 수정 화면 |
| POST | `/apple/cd/cmmncode/updateCmmncodeInfo.do` | 수정 처리 |
| POST | `/apple/cd/cmmncode/deleteCmmncodeInfo.do` | 삭제 |

### 3.2 상세코드 API

🟢 **[G-INR-CD-002]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/cd/cmmncode/selectCmmnDetailcodeList.do` | 상세코드 목록 |
| GET | `/apple/cd/cmmncode/selectCmmnDetailcodeInfo.do` | 상세코드 상세 |
| GET | `/apple/cd/cmmncode/insertCmmnDetailcodePage.do` | 등록 화면 |
| POST | `/apple/cd/cmmncode/selectCmmnDetailcodeExistYn.do` | 코드 중복 체크 |
| POST | `/apple/cd/cmmncode/selectCmmnDetailcodeNmExistYn.do` | 코드명 중복 체크 |
| POST | `/apple/cd/cmmncode/insertCmmnDetailcodeInfo.do` | 등록 처리 |
| GET | `/apple/cd/cmmncode/updateCmmnDetailcodePage.do` | 수정 화면 |
| POST | `/apple/cd/cmmncode/updateCmmnDetailcodeInfo.do` | 수정 처리 |
| POST | `/apple/cd/cmmncode/deleteCmmnDetailcodeInfo.do` | 삭제 |

---

## 4. 데이터 요구사항 (G-DAR-CD-*)

### 4.1 공통코드 테이블

🟢 **[G-DAR-CD-001]** MVP
```yaml
CommonCode:
  cmmncode_id: string (PK, 공통코드ID)
  cmmncode_nm: string (코드명)
  cmmncode_dc: string (설명)
  use_yn: boolean (사용여부)
  creat_dt: datetime (등록일)
```

### 4.2 상세코드 테이블

🟢 **[G-DAR-CD-002]** MVP
```yaml
CommonDetailCode:
  cmmncode_id: string (FK → CommonCode)
  detail_code: string (상세코드)
  detail_code_nm: string (상세코드명)
  code_ordr: integer (정렬순서)
  use_yn: boolean (사용여부)
  creat_dt: datetime (등록일)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/ap/cd/web/CdCmmncodeController.java
Methods: 18
Confidence: 93% (AI refined from 65%)
```
