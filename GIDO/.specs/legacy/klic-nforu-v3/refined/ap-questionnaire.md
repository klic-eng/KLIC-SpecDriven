# 설문조사 관리 (QsQestnr)

---
module_id: "ap-questionnaire"
module_name: "설문조사 관리"
module_name_en: "Questionnaire Management"
source_controller: "QsQestnrController.java, QsQustnrController.java"
status: refined
confidence: 92%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
설문조사를 생성/관리하고, 설문 문항 및 응답을 수집한다.

### 1.2 주요 기능
- 설문지 CRUD
- 설문 문항(질문) 관리
- 문항 항목(선택지) 관리
- 설문 응답 수집
- 설문 결과 조회

### 1.3 설문 구조
```
설문지 (Questionnaire)
├── 문항 1 (Question Item)
│   ├── 항목 1-1 (선택지)
│   ├── 항목 1-2
│   └── 항목 1-3
├── 문항 2
└── 문항 N
```

---

## 2. 기능 요구사항 (G-SFR-QS-*)

### 2.1 설문지 목록 조회

🟢 **[G-SFR-QS-001]** MVP _(confidence: 95%)_
WHEN 관리자가 설문지 목록 페이지에 접근하면 (`selectQestnrList`)
THE SYSTEM **MUST** 등록된 설문지 목록을 표시해야 한다
- 표시 항목: 설문명, 기간, 문항수, 응답수, 상태

🟢 **[G-SFR-QS-002]** MVP _(confidence: 95%)_
WHEN 시스템별 설문지 목록을 조회하면 (`selectQustnrSysList`, `selectQustnrList`)
THE SYSTEM **MUST** 해당 시스템의 설문지만 표시해야 한다

🟢 **[G-SFR-QS-003]** MVP _(confidence: 95%)_
WHEN 설문지 상세 정보를 조회하면 (`selectQestnrInfo`, `selectQustnrInfo`)
THE SYSTEM **MUST** 설문지와 문항 정보를 함께 표시해야 한다

### 2.2 설문지 등록

🟢 **[G-SFR-QS-010]** MVP _(confidence: 95%)_
WHEN 관리자가 설문지 등록을 요청하면 (`insertQestnrInfo`, `insertQustnrInfo`)
THE SYSTEM **MUST** 다음 정보를 입력받아야 한다:
- 설문명 (필수)
- 설문 설명 (선택)
- 시작일 (필수)
- 종료일 (필수)
- 익명 여부 (선택)
- 중복 응답 허용 (선택)

### 2.3 설문지 수정/삭제

🟢 **[G-SFR-QS-020]** MVP _(confidence: 95%)_
WHEN 관리자가 설문지 수정을 요청하면 (`updateQestnrInfo`, `updateQustnrInfo`)
THE SYSTEM **MUST** 수정된 정보를 저장해야 한다

🟢 **[G-SFR-QS-021]** MVP _(confidence: 95%)_
WHEN 관리자가 설문지 삭제를 요청하면 (`deleteQestnrInfo`, `deleteQustnrInfo`)
THE SYSTEM **MUST** 설문지와 관련 문항을 삭제해야 한다

### 2.4 설문 문항 관리

🟢 **[G-SFR-QS-030]** MVP _(confidence: 95%)_
WHEN 관리자가 문항 등록을 요청하면 (`insertQesitmInfo`)
THE SYSTEM **MUST** 다음 정보를 입력받아야 한다:
- 문항 내용 (필수)
- 문항 유형 (단일선택/복수선택/주관식)
- 필수 여부
- 순서

🟢 **[G-SFR-QS-031]** MVP _(confidence: 95%)_
WHEN 관리자가 문항 수정을 요청하면 (`updateQesitmInfo`)
THE SYSTEM **MUST** 문항 정보를 수정해야 한다

🟢 **[G-SFR-QS-032]** MVP _(confidence: 90%)_
WHEN 관리자가 문항 삭제를 요청하면 (`deleteQesitmInfo`)
THE SYSTEM **MUST** 해당 문항과 항목을 삭제해야 한다

🔵 **[G-SFR-QS-033]** Core _(confidence: 88%)_
WHEN 문항 추가 화면을 표시하면 (`addQesitm`)
THE SYSTEM **SHOULD** 동적으로 문항 입력 폼을 추가해야 한다

### 2.5 문항 항목(선택지) 관리

🟢 **[G-SFR-QS-040]** MVP _(confidence: 90%)_
WHEN 문항 항목 목록을 조회하면 (`selectQiemList`)
THE SYSTEM **MUST** 해당 문항의 선택지 목록을 반환해야 한다

🟢 **[G-SFR-QS-041]** MVP _(confidence: 90%)_
WHEN 문항 항목을 등록하면 (`insertQiemInfo`)
THE SYSTEM **MUST** 선택지를 추가해야 한다

🟢 **[G-SFR-QS-042]** MVP _(confidence: 90%)_
WHEN 문항 항목을 수정하면 (`updateQiemInfo`)
THE SYSTEM **MUST** 선택지 정보를 수정해야 한다

🔵 **[G-SFR-QS-043]** Core _(confidence: 88%)_
WHEN 문항 항목을 삭제하면 (`deleteSingleQiemInfo`)
THE SYSTEM **SHOULD** 해당 선택지를 삭제해야 한다

### 2.6 설문 응답 관리

🔵 **[G-SFR-QS-050]** Core _(confidence: 88%)_
WHEN 설문 응답 목록을 조회하면 (`selectQetcList`)
THE SYSTEM **SHOULD** 수집된 응답 데이터를 표시해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-QS-*)

### 3.1 설문지 API (QsQestnr)

🟢 **[G-INR-QS-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/qs/qestnr/selectQestnrList.do` | 설문지 목록 |
| GET | `/apple/qs/qestnr/insertQestnrPage.do` | 등록 화면 |
| POST | `/apple/qs/qestnr/insertQestnrInfo.do` | 설문지 등록 |
| GET | `/apple/qs/qestnr/selectQestnrInfo.do` | 설문지 상세 |
| GET | `/apple/qs/qestnr/updateQestnrPage.do` | 수정 화면 |
| POST | `/apple/qs/qestnr/updateQestnrInfo.do` | 설문지 수정 |
| POST | `/apple/qs/qestnr/deleteQestnrInfo.do` | 설문지 삭제 |

### 3.2 설문 문항 API

🟢 **[G-INR-QS-002]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| POST | `/apple/qs/qestnr/insertQesitmInfo.do` | 문항 등록 |
| GET | `/apple/qs/qestnr/addQesitm.do` | 문항 추가 폼 |
| GET | `/apple/qs/qestnr/selectQiemList.do` | 항목 목록 |
| POST | `/apple/qs/qestnr/updateQesitmInfo.do` | 문항 수정 |
| POST | `/apple/qs/qestnr/updateQiemInfo.do` | 항목 수정 |
| POST | `/apple/qs/qestnr/insertQiemInfo.do` | 항목 등록 |
| POST | `/apple/qs/qestnr/deleteQesitmInfo.do` | 문항 삭제 |
| POST | `/apple/qs/qestnr/deleteSingleQiemInfo.do` | 항목 삭제 |

### 3.3 설문지 관리 API (QsQustnr)

🔵 **[G-INR-QS-003]** Core
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/qs/qustnr/selectQustnrSysList.do` | 시스템별 목록 |
| GET | `/apple/qs/qustnr/selectQustnrList.do` | 설문지 목록 |
| GET | `/apple/qs/qustnr/insertQustnrPage.do` | 등록 화면 |
| POST | `/apple/qs/qustnr/insertQustnrInfo.do` | 설문지 등록 |
| POST | `/apple/qs/qustnr/deleteQustnrInfo.do` | 설문지 삭제 |
| POST | `/apple/qs/qustnr/updateQustnrInfo.do` | 설문지 수정 |
| GET | `/apple/qs/qustnr/selectQustnrInfo.do` | 설문지 상세 |
| GET | `/apple/qs/qustnr/updateQustnrPage.do` | 수정 화면 |
| GET | `/apple/qr/qrspns/selectQetcList.do` | 응답 목록 |

---

## 4. 데이터 요구사항 (G-DAR-QS-*)

### 4.1 설문지 테이블

🟢 **[G-DAR-QS-001]** MVP
```yaml
Questionnaire:
  qestnr_id: integer (PK, 설문ID)
  qestnr_nm: string (설문명)
  qestnr_dc: string (설명)
  begin_dt: datetime (시작일)
  end_dt: datetime (종료일)
  anonym_yn: boolean (익명여부)
  dup_yn: boolean (중복응답여부)
  sys_id: string (시스템ID)
  creat_dt: datetime (등록일)
```

### 4.2 설문 문항 테이블

🟢 **[G-DAR-QS-002]** MVP
```yaml
QuestionItem:
  qesitm_id: integer (PK, 문항ID)
  qestnr_id: integer (FK → Questionnaire)
  qesitm_cn: string (문항 내용)
  qesitm_ty: string (유형: single/multi/text)
  esntl_yn: boolean (필수여부)
  qesitm_ordr: integer (순서)
```

### 4.3 문항 항목 테이블

🟢 **[G-DAR-QS-003]** MVP
```yaml
QuestionItemOption:
  qiem_id: integer (PK, 항목ID)
  qesitm_id: integer (FK → QuestionItem)
  qiem_cn: string (항목 내용)
  qiem_ordr: integer (순서)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/ap/qs/web/*.java
Controllers: 2 (QsQestnr, QsQustnr)
Methods: 24
Confidence: 92% (AI refined from 64%)
```
