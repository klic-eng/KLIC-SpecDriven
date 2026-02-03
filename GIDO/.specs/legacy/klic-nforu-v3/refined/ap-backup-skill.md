# 백업 기능 테이블 관리 (Backup Skill/Table Management)

---
module_id: "ap-backup-skill"
module_name: "백업 기능 테이블 관리"
module_name_en: "Backup Skill and Table Management"
source_controller: "BuSkllListController.java"
status: refined
confidence: 91%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
백업 대상 기능(모듈) 및 테이블 정보를 관리한다.

### 1.2 주요 기능
- 백업 기능 CRUD
- 백업 테이블 CRUD
- 기능명/테이블명 중복 검사
- 테이블 상세 정보 조회 (PK/FK 포함)

---

## 2. 기능 요구사항 (G-SFR-BUS-*)

### 2.1 백업 기능 관리

🟢 **[G-SFR-BUS-001]** MVP _(confidence: 92%)_
WHEN 총관리자가 백업 기능 목록을 조회하면 (`selectSkllList`)
THE SYSTEM **MUST** 백업 기능 목록을 표시해야 한다
- 페이징 처리 (20건)
- 총관리자/운영자 권한 필수

🟢 **[G-SFR-BUS-002]** MVP _(confidence: 91%)_
WHEN 총관리자가 백업 기능 등록 화면에 접근하면 (`insertSkllPage`)
THE SYSTEM **MUST** 등록 폼을 표시해야 한다

🟢 **[G-SFR-BUS-003]** MVP _(confidence: 91%)_
WHEN 총관리자가 백업 기능을 등록하면 (`insertSkll`)
THE SYSTEM **MUST** 기능 정보를 저장해야 한다
- 기능명 (필수, 중복검사)

🟢 **[G-SFR-BUS-004]** MVP _(confidence: 91%)_
WHEN 총관리자가 백업 기능 수정 화면에 접근하면 (`updateSkllPage`)
THE SYSTEM **MUST** 수정 폼을 기존 정보와 함께 표시해야 한다

🟢 **[G-SFR-BUS-005]** MVP _(confidence: 91%)_
WHEN 총관리자가 백업 기능을 수정하면 (`updateSkll`)
THE SYSTEM **MUST** 수정된 정보를 저장해야 한다

🟢 **[G-SFR-BUS-006]** MVP _(confidence: 91%)_
WHEN 총관리자가 백업 기능을 삭제하면 (`deleteSkll`)
THE SYSTEM **MUST** 해당 기능을 삭제해야 한다

🔵 **[G-SFR-BUS-007]** Core _(confidence: 88%)_
WHEN 총관리자가 기능명 중복을 검사하면 (`selectSkllNmChk`)
THE SYSTEM **SHOULD** 중복 여부를 반환해야 한다

### 2.2 백업 테이블 관리

🟢 **[G-SFR-BUS-010]** MVP _(confidence: 91%)_
WHEN 총관리자가 백업 테이블 목록을 조회하면 (`selectSkllTbList`)
THE SYSTEM **MUST** 해당 기능의 테이블 목록을 표시해야 한다

🟢 **[G-SFR-BUS-011]** MVP _(confidence: 91%)_
WHEN 총관리자가 테이블 등록 화면에 접근하면 (`insertSkllTbPage`)
THE SYSTEM **MUST** 등록 폼을 표시해야 한다

🟢 **[G-SFR-BUS-012]** MVP _(confidence: 91%)_
WHEN 총관리자가 테이블을 등록하면 (`insertSkllTb`)
THE SYSTEM **MUST** 테이블 정보를 저장해야 한다
- 테이블명 (필수, 존재 여부 검증)

🟢 **[G-SFR-BUS-013]** MVP _(confidence: 91%)_
WHEN 총관리자가 테이블 수정 화면에 접근하면 (`updateSkllTbPage`)
THE SYSTEM **MUST** 수정 폼을 기존 정보와 함께 표시해야 한다

🟢 **[G-SFR-BUS-014]** MVP _(confidence: 91%)_
WHEN 총관리자가 테이블을 수정하면 (`updateSkllTb`)
THE SYSTEM **MUST** 수정된 정보를 저장해야 한다

🟢 **[G-SFR-BUS-015]** MVP _(confidence: 91%)_
WHEN 총관리자가 테이블을 삭제하면 (`deleteSkllTb`)
THE SYSTEM **MUST** 해당 테이블 정보를 삭제해야 한다

🔵 **[G-SFR-BUS-016]** Core _(confidence: 88%)_
WHEN 총관리자가 테이블 존재 여부를 검사하면 (`selectSkllTbChk`)
THE SYSTEM **SHOULD** DB에 해당 테이블 존재 여부를 반환해야 한다

### 2.3 테이블 상세 정보

🟢 **[G-SFR-BUS-020]** MVP _(confidence: 92%)_
WHEN 총관리자가 테이블 상세를 조회하면 (`selectSkllTbInfo`)
THE SYSTEM **MUST** 테이블 컬럼 정보를 표시해야 한다
- 컬럼 목록
- PK 정보
- FK 정보

---

## 3. 인터페이스 요구사항 (G-INR-BUS-*)

🟢 **[G-INR-BUS-001]** MVP

### 3.1 기능 관리 API

| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/bu/skll/selectSkllList.do` | 기능 목록 |
| GET | `/apple/bu/skll/insertSkllPage.do` | 기능 등록 화면 |
| POST | `/apple/bu/skll/insertSkll.do` | 기능 등록 |
| POST | `/apple/bu/skll/selectSkllNmChk.do` | 기능명 중복검사 |
| GET | `/apple/bu/skll/updateSkllPage.do` | 기능 수정 화면 |
| POST | `/apple/bu/skll/updateSkll.do` | 기능 수정 |
| POST | `/apple/bu/skll/deleteSkll.do` | 기능 삭제 |

### 3.2 테이블 관리 API

| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/bu/skll/selectSkllTbList.do` | 테이블 목록 |
| GET | `/apple/bu/skll/insertSkllTbPage.do` | 테이블 등록 화면 |
| POST | `/apple/bu/skll/insertSkllTb.do` | 테이블 등록 |
| POST | `/apple/bu/skll/selectSkllTbChk.do` | 테이블 존재 검사 |
| GET | `/apple/bu/skll/updateSkllTbPage.do` | 테이블 수정 화면 |
| POST | `/apple/bu/skll/updateSkllTb.do` | 테이블 수정 |
| POST | `/apple/bu/skll/deleteSkllTb.do` | 테이블 삭제 |
| GET | `/apple/bu/skll/selectSkllTbInfo.do` | 테이블 상세 |

---

## 4. 데이터 요구사항 (G-DAR-BUS-*)

🟢 **[G-DAR-BUS-001]** MVP
```yaml
BackupSkill:
  skll_sn: integer (PK, 기능순번)
  skll_nm: string (기능명)
  dc: text (설명)
  use_at: string (사용여부: Y/N)
  creat_dt: datetime (등록일)

BackupTable:
  skll_tb_sn: integer (PK, 테이블순번)
  skll_sn: integer (FK, 기능순번)
  table_nm: string (테이블명-물리)
  dc: text (설명)
  ord: integer (정렬순서)
  use_at: string (사용여부: Y/N)
  creat_dt: datetime (등록일)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/ap/bu/web/BuSkllListController.java
Methods: 17
Confidence: 91% (AI refined from 63%)
```
