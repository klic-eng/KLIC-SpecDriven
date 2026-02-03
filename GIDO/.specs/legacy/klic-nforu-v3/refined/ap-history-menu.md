# 메뉴 이력 관리 (MenuHist)

---
module_id: "ap-history-menu"
module_name: "메뉴 이력 관리"
module_name_en: "Menu History Management"
source_controller: "MhMenuHistController.java"
status: refined
confidence: 92%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
메뉴 변경 이력 관리 및 이전 버전 복구 기능을 제공한다.

### 1.2 주요 기능
- 메뉴 변경 이력 조회 (등록/수정/삭제)
- 메뉴 이력 상세 조회
- 수정/삭제된 메뉴 복구
- 시스템별 이력 조회
- 엑셀 다운로드

---

## 2. 기능 요구사항 (G-SFR-MHM-*)

### 2.1 메뉴 이력 조회

🟢 **[G-SFR-MHM-001]** MVP _(confidence: 93%)_
WHEN 관리자가 메뉴 이력을 조회하면 (`selectMhList`)
THE SYSTEM **MUST** 메뉴 변경 이력을 탭별로 표시해야 한다
- 수정 탭 (tabType=U): 메뉴 리스트 트리 형태
- 등록 탭 (tabType=I): 등록 이력 목록
- 삭제 탭 (tabType=D): 삭제 이력 목록
- 날짜 범위 검색 (기본: 이번 달)

🟢 **[G-SFR-MHM-002]** MVP _(confidence: 92%)_
WHEN 관리자가 메뉴별 수정 이력을 조회하면 (`selectMhUpdateList`)
THE SYSTEM **MUST** 해당 메뉴의 수정 이력을 표시해야 한다
- 표시 항목: 수정일, 수정자, 메뉴명, 메뉴타입, 복구여부

🟢 **[G-SFR-MHM-003]** MVP _(confidence: 92%)_
WHEN 관리자가 메뉴 이력 상세를 조회하면 (`selectMhInfo`)
THE SYSTEM **MUST** 이력 상세 정보를 표시해야 한다
- 이력 시점의 메뉴 설정값
- 연결 메뉴 정보

🔵 **[G-SFR-MHM-004]** Core _(confidence: 88%)_
WHEN 통합운영자가 시스템별 메뉴 이력을 조회하면 (`selectMhSmList`)
THE SYSTEM **SHOULD** 전체 시스템 메뉴 이력을 표시해야 한다

### 2.2 메뉴 복구

🟢 **[G-SFR-MHM-010]** MVP _(confidence: 91%)_
WHEN 관리자가 수정된 메뉴를 복구하면 (`updateMenuRecovryInfo`)
THE SYSTEM **MUST** 해당 이력 시점의 메뉴 설정으로 복구해야 한다
- 현재 메뉴 백업 후 복구
- 복구 이력 기록

🟢 **[G-SFR-MHM-011]** MVP _(confidence: 91%)_
WHEN 관리자가 삭제된 메뉴를 복구하면 (`deleteMenuRecovryInfo`)
THE SYSTEM **MUST** 메뉴를 신규 생성해야 한다
- 새 메뉴 ID 발급
- 최상위 메뉴로 복구 (정렬순서 1)
- 기존 메뉴 순서 조정
- 게시판/콘텐츠 존재 여부 확인

### 2.3 엑셀 다운로드

🔵 **[G-SFR-MHM-020]** Core _(confidence: 88%)_
WHEN 관리자가 메뉴 이력을 엑셀로 다운로드하면 (`menuHistExcelDown`)
THE SYSTEM **SHOULD** 엑셀 파일을 제공해야 한다
- 수정/등록/삭제 이력별 구분

---

## 3. 인터페이스 요구사항 (G-INR-MHM-*)

🟢 **[G-INR-MHM-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/mh/menuhist/selectMhList.do` | 메뉴이력 목록 |
| GET | `/apple/mh/menuhist/selectMhHeaderInfo.do` | 헤더 정보 |
| GET | `/apple/mh/menuhist/selectMhSmList.do` | 시스템별 메뉴이력 |
| GET | `/apple/mh/menuhist/selectMhSmListCount.do` | 검색 건수 |
| GET | `/apple/mh/menuhist/selectMhUpdateList.do` | 메뉴 수정이력 |
| GET | `/apple/mh/menuhist/selectMhInfo.do` | 이력 상세 |
| POST | `/apple/mh/menuhist/updateMenuRecovryInfo.do` | 수정 메뉴 복구 |
| POST | `/apple/mh/menuhist/deleteMenuRecovryInfo.do` | 삭제 메뉴 복구 |
| GET | `/apple/mh/menuHist/menuUpdateHistListExcelDown.do` | 수정이력 엑셀 |
| GET | `/apple/mh/menuHist/menuInsertHistListExcelDown.do` | 등록이력 엑셀 |
| GET | `/apple/mh/menuHist/menuDeleteHistListExcelDown.do` | 삭제이력 엑셀 |

---

## 4. 데이터 요구사항 (G-DAR-MHM-*)

🟢 **[G-DAR-MHM-001]** MVP
```yaml
MenuHistory:
  hist_seq: integer (PK, 이력시퀀스)
  hist_group_seq: string (그룹시퀀스)
  menu_id: string (FK, 메뉴ID)
  menu_nm: string (메뉴명)
  menu_ty: string (메뉴타입: BBS/SUB/LINK 등)
  upper_menu_id: string (FK, 상위메뉴ID)
  cnnc_menu_id: string (FK, 연결메뉴ID)
  cntnts_id: string (FK, 콘텐츠ID)
  sort_ordr: integer (정렬순서)
  hist_ty: string (이력유형: I/U/D)
  hist_user_id: string (FK, 변경자ID)
  hist_user_nm: string (변경자명)
  hist_user_ip: string (변경자IP)
  hist_dt: datetime (변경일시)
  recovry_at: string (복구여부: Y/N)
  recovry_dt: datetime (복구일시)
  recovry_nm: string (복구자명)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/ap/mh/web/MhMenuHistController.java
Methods: 12
Confidence: 92% (AI refined from 65%)
```
