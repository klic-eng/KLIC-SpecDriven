# 행정표준용어 관리 (DmStdCode)

---
module_id: "dm-stdcode"
module_name: "행정표준용어 관리"
module_name_en: "Administrative Standard Code Management"
source_controller: "DmStdCodeController.java"
status: refined
confidence: 92%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
행정표준용어(한글용어, 영문약어, 용어정의)를 체계적으로 관리하여 시스템 전반의 데이터 명명 일관성을 확보한다.

### 1.2 주요 기능
- 행정표준용어 CRUD (등록/조회/수정/삭제)
- 한글 초성별 검색 (ㄱ~ㅎ)
- 영문 약어 중복 체크
- Excel 일괄 다운로드

### 1.3 사용자 권한
- **총관리자**: 모든 기능 접근 가능
- **일반 사용자**: 접근 불가 (권한 체크 필수)

---

## 2. 기능 요구사항 (G-SFR-DM-*)

### 2.1 용어 목록 조회

🟢 **[G-SFR-DM-001]** MVP _(confidence: 95%)_
WHEN 총관리자가 행정표준용어 목록 페이지에 접근하면
THE SYSTEM **MUST** 등록된 용어 목록을 페이지네이션으로 표시해야 한다
- 기본 페이지 크기: 10건
- 표시 항목: 용어명(한글), 영문약어, 용어정의, 등록일

🟢 **[G-SFR-DM-002]** MVP _(confidence: 95%)_
WHEN 사용자가 검색 유형을 "한글명 검색"으로 선택하면
THE SYSTEM **MUST** 한글 초성(ㄱ~ㅎ)별 필터링을 지원해야 한다
- "가" 선택 시: 가~나 범위의 용어 조회
- "나" 선택 시: 나~다 범위의 용어 조회
- ... (이하 동일 패턴)

🔵 **[G-SFR-DM-003]** Core _(confidence: 90%)_
WHEN 사용자가 검색어를 입력하면
THE SYSTEM **SHOULD** 용어명 또는 영문약어로 검색해야 한다

### 2.2 용어 등록/수정

🟢 **[G-SFR-DM-010]** MVP _(confidence: 95%)_
WHEN 총관리자가 새 용어 등록을 요청하면
THE SYSTEM **MUST** 다음 정보를 입력받아야 한다:
- 한글 용어명 (필수)
- 영문 약어 (필수, 대문자)
- 용어 정의 (필수)

🟢 **[G-SFR-DM-011]** MVP _(confidence: 95%)_
WHEN 용어 등록 요청 시
THE SYSTEM **MUST** 영문 약어의 중복 여부를 검증해야 한다
- 중복 시: 오류 메시지 반환
- 정상 시: 등록 진행

🔵 **[G-SFR-DM-012]** Core _(confidence: 90%)_
WHEN 기존 용어를 수정할 때
THE SYSTEM **SHOULD** 수정 이력을 기록해야 한다

### 2.3 용어 삭제

🟢 **[G-SFR-DM-020]** MVP _(confidence: 95%)_
WHEN 총관리자가 용어 삭제를 요청하면
THE SYSTEM **MUST** 해당 용어를 데이터베이스에서 삭제해야 한다

🔵 **[G-SFR-DM-021]** Core _(confidence: 85%)_
WHEN 삭제 대상 용어가 다른 곳에서 참조 중이면
THE SYSTEM **SHOULD** 경고 메시지를 표시하고 확인을 요청해야 한다

### 2.4 Excel 다운로드

🔵 **[G-SFR-DM-030]** Core _(confidence: 90%)_
WHEN 총관리자가 Excel 다운로드를 요청하면
THE SYSTEM **SHOULD** 현재 검색 결과를 .xls 형식으로 다운로드해야 한다
- 파일명: "행정표준용어_YYYYMMDD.xls"
- 컬럼: 용어명, 영문약어, 용어정의

---

## 3. 인터페이스 요구사항 (G-INR-DM-*)

### 3.1 API 엔드포인트

🟢 **[G-INR-DM-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/dm/StdCode/stdCodeList.do` | 용어 목록 조회 |
| GET | `/apple/dm/StdCode/stdCodeInsert.do` | 등록 화면 |
| GET | `/apple/dm/StdCode/stdCodeUpdate.do` | 수정 화면 |
| POST | `/apple/dm/StdCode/stdCodeInsertUpdateAjax.do` | 등록/수정 처리 |
| POST | `/apple/dm/StdCode/stdCodeDelAjax.do` | 삭제 처리 |
| GET | `/apple/dm/StdCode/stdCodeEngAbrvAjax.do` | 영문약어 중복체크 |
| GET | `/apple/dm/StdCode/stdCodeListExcelDownload.do` | Excel 다운로드 |

---

## 4. 보안 요구사항 (G-SER-DM-*)

🟢 **[G-SER-DM-001]** MVP _(confidence: 95%)_
THE SYSTEM **MUST** 모든 요청에서 총관리자 권한을 검증해야 한다
```java
if (!CommonAuth.hasAdminAuth(userInfo)) {
    return CommonUtil.alertException(response, "접근 권한이 없습니다.");
}
```

🟢 **[G-SER-DM-002]** MVP _(confidence: 90%)_
THE SYSTEM **MUST** SQL Injection 방지를 위해 PreparedStatement를 사용해야 한다

---

## 5. 비기능 요구사항

### 5.1 성능
- 목록 조회: 200ms 이내 (1000건 기준)
- Excel 다운로드: 5초 이내 (10000건 기준)

### 5.2 데이터
- 영문 약어: 최대 50자
- 용어 정의: 최대 500자

---

## 6. 원본 코드 참조

```
Source: egovframework/nfu/ap/dm/web/DmStdCodeController.java
Lines: ~350
Methods: 7
Confidence: 92% (AI refined from 68%)
```
