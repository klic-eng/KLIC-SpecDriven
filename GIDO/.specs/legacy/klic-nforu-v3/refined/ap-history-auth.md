# 권한/동의 이력 관리 (AuthAgreHist)

---
module_id: "ap-history-auth"
module_name: "권한/동의 이력 관리"
module_name_en: "Authority & Agreement History Management"
source_controllers:
  - "AhAuthorHistController.java"
  - "AgAgreHistController.java"
status: refined
confidence: 91%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
권한 부여/회수 이력과 개인정보제공 동의 이력을 관리한다.

### 1.2 주요 기능
- 권한 변경 이력 조회 (일반/그룹)
- 개인정보제공 동의 이력 조회
- 시스템별 이력 조회
- 엑셀 다운로드

---

## 2. 기능 요구사항 (G-SFR-AH-*)

### 2.1 권한 이력 조회

🟢 **[G-SFR-AH-001]** MVP _(confidence: 92%)_
WHEN 관리자가 권한 이력 목록을 조회하면 (`selectAuthorHistList`)
THE SYSTEM **MUST** 권한 변경 이력을 표시해야 한다
- 일반 권한 탭 (tabType=A)
- 그룹 권한 탭 (tabType=G)
- 표시 항목: 홈페이지명, 권한명, 권한코드, 분류(부여/회수), 대상자, 변경자, 날짜

🔵 **[G-SFR-AH-002]** Core _(confidence: 88%)_
WHEN 통합운영자가 시스템별 권한 이력을 조회하면 (`selectAuthorHistSmList`)
THE SYSTEM **SHOULD** 전체 시스템 권한 이력을 표시해야 한다
- 마스터/관리자 권한에 따른 조회 범위

🔵 **[G-SFR-AH-003]** Core _(confidence: 88%)_
WHEN 관리자가 권한 이력을 엑셀로 다운로드하면 (`authHistListExcelDown`)
THE SYSTEM **SHOULD** 엑셀 파일을 제공해야 한다
- 일반/그룹 권한별 구분

### 2.2 동의 이력 조회

🟢 **[G-SFR-AH-010]** MVP _(confidence: 92%)_
WHEN 관리자가 개인정보제공 동의 이력을 조회하면 (`selectAgreHistList`)
THE SYSTEM **MUST** 동의 이력을 표시해야 한다
- 표시 항목: 기관, 아이디, 회원명, 회원구분, 동의날짜

🔵 **[G-SFR-AH-011]** Core _(confidence: 88%)_
WHEN 통합운영자가 시스템별 동의 이력을 조회하면 (`selectAgreHistSmList`)
THE SYSTEM **SHOULD** 전체 시스템 동의 이력을 표시해야 한다

🔵 **[G-SFR-AH-012]** Core _(confidence: 88%)_
WHEN 관리자가 동의 이력을 엑셀로 다운로드하면 (`agreHistListExcelDown`)
THE SYSTEM **SHOULD** 엑셀 파일을 제공해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-AH-*)

🟢 **[G-INR-AH-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/ah/authorhist/selectAuthorHistList.do` | 권한이력 목록 |
| GET | `/apple/ah/authorhist/selectAhHeaderInfo.do` | 리스트 헤더 |
| GET | `/apple/ah/authorhist/selectAuthorHistSmList.do` | 시스템별 권한이력 |
| GET | `/apple/ah/authorhist/selectAuthorHistSmListCount.do` | 검색 건수 |
| GET | `/apple/ah/authHist/authHistListExcelDown.do` | 권한이력 엑셀 |
| GET | `/apple/ag/agreHist/selectAgreHistList.do` | 동의이력 목록 |
| GET | `/apple/ag/agreHist/selectAgreHistSmList.do` | 시스템별 동의이력 |
| GET | `/apple/ag/agreHist/selectAgreHistSmListCount.do` | 검색 건수 |
| GET | `/apple/ag/agreHist/agreHistListExcelDown.do` | 동의이력 엑셀 |

---

## 4. 데이터 요구사항 (G-DAR-AH-*)

🟢 **[G-DAR-AH-001]** MVP
```yaml
AuthorHistory:
  hist_id: integer (PK, 이력ID)
  sys_id: string (FK, 시스템ID)
  author_code: string (권한코드)
  author_nm: string (권한명)
  hist_ty: string (이력유형: I/D)
  target_id: string (대상자ID)
  target_group: string (대상그룹)
  hist_user_id: string (FK, 변경자ID)
  hist_user_nm: string (변경자명)
  hist_dt: datetime (변경일시)

AgreementHistory:
  hist_id: integer (PK, 이력ID)
  sys_id: string (FK, 시스템ID)
  instt_code: string (FK, 기관코드)
  mber_id: string (FK, 회원ID)
  mber_nm: string (회원명)
  mber_ty: string (회원구분)
  hist_dt: datetime (동의일시)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/ap/ah/web/AhAuthorHistController.java (5 methods)
        egovframework/nfu/ap/ag/web/AgAgreHistController.java (4 methods)
Methods: 9
Confidence: 91% (AI refined from 65%)
```
