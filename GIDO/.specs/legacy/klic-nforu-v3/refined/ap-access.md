# 접근제어 관리 (AcAcs)

---
module_id: "ap-access"
module_name: "접근제어 관리"
module_name_en: "Access Control Management"
source_controller: "AcAcsController.java"
status: refined
confidence: 93%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
시스템 리소스(URL, 메뉴)에 대한 접근 권한을 세밀하게 관리한다.

### 1.2 주요 기능
- 접근제어 목록 관리 (ACL)
- URL별 권한 설정
- 일괄 접근권한 설정
- 접근제어 양식 다운로드

### 1.3 접근제어 방식
```
URL 패턴 매칭
├── /apple/** → 관리자 전용
├── /user/** → 로그인 필요
└── /public/** → 모두 접근 가능
```

---

## 2. 기능 요구사항 (G-SFR-AC-*)

### 2.1 접근제어 목록 조회

🟢 **[G-SFR-AC-001]** MVP _(confidence: 95%)_
WHEN 관리자가 접근제어 목록 페이지에 접근하면 (`selectAcsList`)
THE SYSTEM **MUST** 등록된 접근제어 목록을 표시해야 한다
- 표시 항목: URL 패턴, 권한, 설명, 사용여부

### 2.2 접근제어 등록/수정/삭제

🟢 **[G-SFR-AC-010]** MVP _(confidence: 95%)_
WHEN 관리자가 접근제어 등록/수정 화면에 접근하면 (`{action}AcsPage`)
THE SYSTEM **MUST** 접근제어 설정 폼을 표시해야 한다
- action: insert/update

🟢 **[G-SFR-AC-011]** MVP _(confidence: 95%)_
WHEN 관리자가 접근제어 정보를 저장하면 (`{action}AcsInfo`)
THE SYSTEM **MUST** 접근제어 정보를 저장해야 한다
- action: insert/update/delete
- URL 패턴 (필수)
- 접근 권한 (필수)
- 설명 (선택)

### 2.3 일괄 접근제어 설정

🟢 **[G-SFR-AC-020]** MVP _(confidence: 90%)_
WHEN 관리자가 일괄 등록 화면에 접근하면 (`insertAllAcsPage`)
THE SYSTEM **MUST** 일괄 접근제어 설정 폼을 표시해야 한다

🟢 **[G-SFR-AC-021]** MVP _(confidence: 90%)_
WHEN 관리자가 일괄 등록을 실행하면 (`insertAcsAllForm`)
THE SYSTEM **MUST** 여러 URL에 대한 접근제어를 한번에 설정해야 한다
- 엑셀/CSV 업로드 지원

### 2.4 접근제어 양식 다운로드

🔵 **[G-SFR-AC-030]** Core _(confidence: 88%)_
WHEN 관리자가 양식 다운로드를 요청하면 (`dwldAcsForm`)
THE SYSTEM **SHOULD** 일괄 등록용 양식 파일을 다운로드해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-AC-*)

🟢 **[G-INR-AC-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/ac/acs/selectAcsList.do` | 접근제어 목록 |
| GET | `/apple/ac/acs/{action}AcsPage.do` | 등록/수정 화면 |
| POST | `/apple/ac/acs/{action}AcsInfo.do` | 등록/수정/삭제 처리 |
| GET | `/apple/ac/acs/insertAllAcsPage.do` | 일괄 등록 화면 |
| POST | `/apple/ac/acs/insertAcsAllForm.do` | 일괄 등록 처리 |
| GET | `/apple/ac/acs/dwldAcsForm.do` | 양식 다운로드 |

---

## 4. 보안 요구사항 (G-SER-AC-*)

🟢 **[G-SER-AC-001]** MVP _(confidence: 98%)_
THE SYSTEM **MUST** 접근제어 관리 기능은 총관리자만 접근 가능해야 한다

🟢 **[G-SER-AC-002]** MVP _(confidence: 95%)_
THE SYSTEM **MUST** 접근제어 변경 시 즉시 적용되어야 한다

🔵 **[G-SER-AC-003]** Core _(confidence: 90%)_
THE SYSTEM **SHOULD** 접근제어 변경 이력을 감사 로그에 기록해야 한다

---

## 5. 데이터 요구사항 (G-DAR-AC-*)

🟢 **[G-DAR-AC-001]** MVP
```yaml
AccessControl:
  acs_id: integer (PK, 접근제어ID)
  url_pattern: string (URL 패턴)
  author_code: string (FK → Authority)
  acs_dc: string (설명)
  use_yn: boolean (사용여부)
  ordr: integer (적용 순서)
  creat_dt: datetime (등록일)
```

---

## 6. 원본 코드 참조

```
Source: egovframework/nfu/ap/ac/web/AcAcsController.java
Methods: 6
Confidence: 93% (AI refined from 65%)
```
