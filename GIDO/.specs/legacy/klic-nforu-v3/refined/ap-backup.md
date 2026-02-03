# 백업/복원 관리 (BuBackup)

---
module_id: "ap-backup"
module_name: "백업/복원 관리"
module_name_en: "Backup & Restore Management"
source_controller: "BuBackupController.java, BuSkllListController.java"
status: refined
confidence: 91%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
시스템 데이터 백업 및 복원을 관리하고, 백업 스케줄을 설정한다.

### 1.2 주요 기능
- 전체 백업/복원
- 테이블별 백업/복원
- 백업 스케줄 관리
- 백업 파일 다운로드

### 1.3 백업 유형
- 전체 백업 (total)
- 테이블별 백업 (table)
- 증분 백업 (incremental)

---

## 2. 기능 요구사항 (G-SFR-BU-*)

### 2.1 백업 목록 조회

🟢 **[G-SFR-BU-001]** MVP _(confidence: 95%)_
WHEN 관리자가 백업 목록 페이지에 접근하면 (`selectBackupList`)
THE SYSTEM **MUST** 생성된 백업 파일 목록을 표시해야 한다
- 표시 항목: 백업명, 유형, 크기, 생성일

🟢 **[G-SFR-BU-002]** MVP _(confidence: 90%)_
WHEN 백업 상세 정보를 조회하면 (`selectBackupInfo`, `selectTotalBackupInfo`)
THE SYSTEM **MUST** 백업 파일의 상세 정보를 표시해야 한다

### 2.2 백업 실행

🟢 **[G-SFR-BU-010]** MVP _(confidence: 95%)_
WHEN 관리자가 전체 백업을 요청하면 (`totalBackup`)
THE SYSTEM **MUST** 모든 데이터를 백업해야 한다

🟢 **[G-SFR-BU-011]** MVP _(confidence: 90%)_
WHEN 관리자가 테이블별 백업을 요청하면 (`backup`)
THE SYSTEM **MUST** 선택된 테이블만 백업해야 한다

🔵 **[G-SFR-BU-012]** Core _(confidence: 85%)_
WHEN 백업 파일 다운로드를 요청하면 (`backupDown`)
THE SYSTEM **SHOULD** 백업 파일을 다운로드해야 한다

### 2.3 복원 실행

🟢 **[G-SFR-BU-020]** MVP _(confidence: 95%)_
WHEN 관리자가 전체 복원을 요청하면 (`totalRestore`)
THE SYSTEM **MUST** 백업 파일에서 전체 데이터를 복원해야 한다

🟢 **[G-SFR-BU-021]** MVP _(confidence: 90%)_
WHEN 관리자가 테이블별 복원을 요청하면 (`restore`)
THE SYSTEM **MUST** 선택된 테이블만 복원해야 한다

🔵 **[G-SFR-BU-022]** Core _(confidence: 88%)_
WHEN 복원 파일 유효성을 검사하면 (`selectRestoreFileChk`)
THE SYSTEM **SHOULD** 파일 무결성을 검증해야 한다

### 2.4 백업 스케줄 관리

🟢 **[G-SFR-BU-030]** MVP _(confidence: 90%)_
WHEN 관리자가 스케줄 목록을 조회하면 (`selectSkllList`)
THE SYSTEM **MUST** 설정된 백업 스케줄을 표시해야 한다

🟢 **[G-SFR-BU-031]** MVP _(confidence: 90%)_
WHEN 관리자가 스케줄을 등록하면 (`insertSkll`)
THE SYSTEM **MUST** 백업 스케줄을 생성해야 한다
- 백업명, 실행 주기, 대상 테이블

🟢 **[G-SFR-BU-032]** MVP _(confidence: 90%)_
WHEN 스케줄명 중복을 검사하면 (`selectSkllNmChk`)
THE SYSTEM **MUST** 중복 여부를 반환해야 한다

🟢 **[G-SFR-BU-033]** MVP _(confidence: 90%)_
WHEN 관리자가 스케줄을 수정/삭제하면 (`updateSkll`, `deleteSkll`)
THE SYSTEM **MUST** 스케줄 정보를 변경해야 한다

### 2.5 스케줄 테이블 관리

🔵 **[G-SFR-BU-040]** Core _(confidence: 88%)_
WHEN 스케줄에 포함된 테이블 목록을 조회하면 (`selectSkllTbList`)
THE SYSTEM **SHOULD** 백업 대상 테이블을 표시해야 한다

🔵 **[G-SFR-BU-041]** Core _(confidence: 85%)_
WHEN 스케줄 테이블을 추가/수정/삭제하면 (`insertSkllTb`, `updateSkllTb`, `deleteSkllTb`)
THE SYSTEM **SHOULD** 백업 대상 테이블을 관리해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-BU-*)

### 3.1 백업/복원 API

🟢 **[G-INR-BU-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/bu/backup/selectBackupList.do` | 백업 목록 |
| GET | `/apple/bu/backup/selectBackupSmList.do` | 서브메뉴 목록 |
| GET | `/apple/bu/backup/selectBackupInfo.do` | 백업 상세 |
| GET | `/apple/bu/backup/selectTotalBackupInfo.do` | 전체 백업 상세 |
| POST | `/apple/bu/backup/totalBackup.do` | 전체 백업 |
| POST | `/apple/bu/backup/backup.do` | 테이블 백업 |
| GET | `/apple/bu/backup/restorePage.do` | 복원 화면 |
| POST | `/apple/bu/backup/totalRestore.do` | 전체 복원 |
| POST | `/apple/bu/backup/restore.do` | 테이블 복원 |
| POST | `/apple/bu/backup/selectRestoreFileChk.do` | 파일 검증 |
| GET | `/apple/bu/backup/backupDown.do` | 백업 다운로드 |

### 3.2 스케줄 관리 API

🟢 **[G-INR-BU-002]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/bu/skll/selectSkllList.do` | 스케줄 목록 |
| GET | `/apple/bu/skll/insertSkllPage.do` | 등록 화면 |
| POST | `/apple/bu/skll/selectSkllNmChk.do` | 이름 중복 체크 |
| POST | `/apple/bu/skll/insertSkll.do` | 스케줄 등록 |
| GET | `/apple/bu/skll/updateSkllPage.do` | 수정 화면 |
| POST | `/apple/bu/skll/updateSkll.do` | 스케줄 수정 |
| POST | `/apple/bu/skll/deleteSkll.do` | 스케줄 삭제 |
| GET | `/apple/bu/skll/selectSkllTbList.do` | 테이블 목록 |
| GET | `/apple/bu/skll/selectSkllTbInfo.do` | 테이블 상세 |
| POST | `/apple/bu/skll/selectSkllTbChk.do` | 테이블 체크 |
| POST | `/apple/bu/skll/insertSkllTb.do` | 테이블 추가 |
| POST | `/apple/bu/skll/updateSkllTb.do` | 테이블 수정 |
| POST | `/apple/bu/skll/deleteSkllTb.do` | 테이블 삭제 |

---

## 4. 데이터 요구사항 (G-DAR-BU-*)

### 4.1 백업 테이블

🟢 **[G-DAR-BU-001]** MVP
```yaml
Backup:
  backup_id: integer (PK, 백업ID)
  backup_nm: string (백업명)
  backup_ty: string (유형: total/table/incremental)
  file_path: string (파일 경로)
  file_size: bigint (파일 크기)
  backup_dt: datetime (백업일시)
  sys_id: string (시스템ID)
```

### 4.2 백업 스케줄 테이블

🟢 **[G-DAR-BU-002]** MVP
```yaml
BackupSchedule:
  skll_id: integer (PK, 스케줄ID)
  skll_nm: string (스케줄명)
  cron_expr: string (Cron 표현식)
  use_yn: boolean (사용여부)
  last_exec_dt: datetime (마지막 실행일)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/ap/bu/web/*.java
Controllers: 2 (BuBackup, BuSkllList)
Methods: 27
Confidence: 91% (AI refined from 63%)
```
