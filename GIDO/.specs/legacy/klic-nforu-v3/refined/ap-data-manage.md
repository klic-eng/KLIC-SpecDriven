# 데이터 복구 관리 (Data Recovery Management)

---
module_id: "ap-data-manage"
module_name: "데이터 복구 관리"
module_name_en: "Data Recovery Management"
source_controller: "SmDataManageController.java"
status: refined
confidence: 91%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
삭제된 게시물 데이터의 백업, 복구, 삭제 기능을 제공한다.

### 1.2 주요 기능
- 백업 데이터 목록 조회
- 복구 대상 데이터 조회
- 삭제 대상 데이터 조회
- 데이터 복구 처리
- 시스템별 데이터 관리

---

## 2. 기능 요구사항 (G-SFR-SDM-*)

### 2.1 데이터 목록 조회

🟢 **[G-SFR-SDM-001]** MVP _(confidence: 92%)_
WHEN 관리자가 백업 데이터 목록을 조회하면 (`selectBackupList`)
THE SYSTEM **MUST** 백업된 게시물 목록을 표시해야 한다
- 페이징 처리 (20건)
- 시스템 선택 가능

🟢 **[G-SFR-SDM-002]** MVP _(confidence: 91%)_
WHEN 관리자가 복구 데이터 목록을 조회하면 (`selectRecovryList`)
THE SYSTEM **MUST** 복구 대상 게시물 목록을 표시해야 한다
- 페이징 처리 (20건)

🟢 **[G-SFR-SDM-003]** MVP _(confidence: 91%)_
WHEN 관리자가 삭제 데이터 목록을 조회하면 (`selectDeleteList`)
THE SYSTEM **MUST** 삭제 대상 게시물 목록을 표시해야 한다
- 페이징 처리 (20건)

🔵 **[G-SFR-SDM-004]** Core _(confidence: 88%)_
WHEN 통합운영자가 시스템별 데이터 목록을 조회하면 (`selectDataManageSysList`)
THE SYSTEM **SHOULD** 전체 시스템 데이터 목록을 표시해야 한다
- 통합운영 권한 필수
- 유형별 조회 (Backup/Recovry/Delete)

### 2.2 데이터 복구

🟢 **[G-SFR-SDM-010]** MVP _(confidence: 92%)_
WHEN 관리자가 데이터를 복구하면 (`updateRecovryInfo`)
THE SYSTEM **MUST** 다음 절차로 데이터를 복구해야 한다:
1. 복구 전 현재 데이터 백업
2. 기존 데이터 삭제
3. 백업 데이터로 복구
4. 복구 상태 업데이트
- 복구자 정보 기록 (ID, 이름, IP)

### 2.3 데이터 상세 조회

🟢 **[G-SFR-SDM-020]** MVP _(confidence: 91%)_
WHEN 관리자가 데이터 상세를 조회하면 (`selectDatamanageInfo`)
THE SYSTEM **MUST** 게시물 상세 정보를 표시해야 한다
- 게시물 내용 (HTML 보안 역변환)
- 권한 검사

---

## 3. 인터페이스 요구사항 (G-INR-SDM-*)

🟢 **[G-INR-SDM-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/sm/datamange/selectBackupSysList.do` | 시스템별 백업 목록 |
| GET | `/apple/sm/datamange/selectRecovryStsList.do` | 시스템별 복구 목록 |
| GET | `/apple/sm/datamange/selectDeleteSysList.do` | 시스템별 삭제 목록 |
| GET | `/apple/sm/datamange/selectBackupList.do` | 백업 목록 |
| GET | `/apple/sm/datamange/selectRecovryList.do` | 복구 목록 |
| GET | `/apple/sm/datamange/selectDeleteList.do` | 삭제 목록 |
| POST | `/apple/sm/datamange/updateRecovryInfo.do` | 데이터 복구 |
| GET | `/apple/sm/datamange/selectDatamanageInfo.do` | 데이터 상세 |

---

## 4. 데이터 요구사항 (G-DAR-SDM-*)

🟢 **[G-DAR-SDM-001]** MVP
```yaml
DataManageHistory:
  hist_sn: integer (PK, 이력순번)
  sys_id: string (FK, 시스템ID)
  ntt_sn: integer (FK, 게시물번호)
  ntt_sj: string (게시물제목)
  ntt_cn: text (게시물내용)
  data_type: string (유형: Backup/Recovry/Delete)
  hist_user_id: string (FK, 처리자ID)
  hist_user_nm: string (처리자명)
  hist_user_ip: string (처리자IP)
  hist_dt: datetime (처리일시)
  recovry_at: string (복구여부: Y/N)
  recovry_dt: datetime (복구일시)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/ap/sm/web/SmDataManageController.java
Methods: 5
Confidence: 91% (AI refined from 64%)
```
