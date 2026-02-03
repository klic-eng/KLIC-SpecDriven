# 권한 관리 (AuAuthor)

---
module_id: "ap-authority"
module_name: "권한 관리"
module_name_en: "Authority Management"
source_controller: "AuAuthorController.java"
status: refined
confidence: 94%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
시스템 접근 권한(Role)을 관리하고, 사용자에게 권한을 할당/해제한다.

### 1.2 주요 기능
- 권한(Role) CRUD
- 권한-회원 매핑 관리
- 권한별 회원 목록 조회
- 권한명 중복 체크

### 1.3 권한 체계
```
총관리자 (ROLE_ADMIN)
├── 시스템관리자 (ROLE_SYSTEM)
├── 콘텐츠관리자 (ROLE_CONTENT)
└── 일반사용자 (ROLE_USER)
```

---

## 2. 기능 요구사항 (G-SFR-AU-*)

### 2.1 권한 목록 조회

🟢 **[G-SFR-AU-001]** MVP _(confidence: 95%)_
WHEN 관리자가 권한 목록 페이지에 접근하면
THE SYSTEM **MUST** 등록된 권한 목록을 표시해야 한다
- 표시 항목: 권한코드, 권한명, 설명, 등록일, 회원수

🟢 **[G-SFR-AU-002]** MVP _(confidence: 90%)_
WHEN 권한 목록 조회 시
THE SYSTEM **MUST** 각 권한에 할당된 회원 수를 함께 표시해야 한다

🔵 **[G-SFR-AU-003]** Core _(confidence: 85%)_
WHEN 서브메뉴 목록 조회 시 (`selectAuthorSmList`)
THE SYSTEM **SHOULD** 권한별 접근 가능한 메뉴를 표시해야 한다

### 2.2 권한 등록

🟢 **[G-SFR-AU-010]** MVP _(confidence: 95%)_
WHEN 관리자가 새 권한 등록을 요청하면
THE SYSTEM **MUST** 다음 정보를 입력받아야 한다:
- 권한코드 (필수, 영문 대문자 + 숫자)
- 권한명 (필수)
- 권한 설명 (선택)

🟢 **[G-SFR-AU-011]** MVP _(confidence: 95%)_
WHEN 권한 등록 시
THE SYSTEM **MUST** 권한명 중복 여부를 검증해야 한다 (`selectAuthorNmInfo`)
- 중복 시: 오류 메시지 반환
- 정상 시: 등록 진행

### 2.3 권한 수정/삭제

🟢 **[G-SFR-AU-020]** MVP _(confidence: 95%)_
WHEN 관리자가 권한 정보 수정을 요청하면
THE SYSTEM **MUST** 권한명, 설명을 수정할 수 있어야 한다
- 권한코드는 수정 불가 (PK)

🟢 **[G-SFR-AU-021]** MVP _(confidence: 95%)_
WHEN 관리자가 권한 삭제를 요청하면
THE SYSTEM **MUST** 해당 권한을 삭제해야 한다

🔵 **[G-SFR-AU-022]** Core _(confidence: 90%)_
WHEN 삭제 대상 권한에 회원이 할당되어 있으면
THE SYSTEM **SHOULD** 경고 메시지를 표시하고 확인을 요청해야 한다

### 2.4 권한-회원 매핑

🟢 **[G-SFR-AU-030]** MVP _(confidence: 95%)_
WHEN 관리자가 권한에 회원 추가를 요청하면 (`insertAuthorMberPage`)
THE SYSTEM **MUST** 선택된 회원에게 해당 권한을 부여해야 한다

🟢 **[G-SFR-AU-031]** MVP _(confidence: 95%)_
WHEN 관리자가 권한에서 회원 제거를 요청하면 (`deleteAuthorMberPage`)
THE SYSTEM **MUST** 해당 회원의 권한을 회수해야 한다

🟢 **[G-SFR-AU-032]** MVP _(confidence: 90%)_
WHEN 권한별 회원 목록 조회를 요청하면 (`selectYAuthorMbrlist`)
THE SYSTEM **MUST** 해당 권한이 부여된 회원 목록을 반환해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-AU-*)

### 3.1 API 엔드포인트

🟢 **[G-INR-AU-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/au/author/selectAuthorList.do` | 권한 목록 |
| GET | `/apple/au/author/selectAuthorSmList.do` | 서브메뉴 권한 목록 |
| GET | `/apple/au/author/selectAuthorSmListCount.do` | 권한 수 조회 |
| GET | `/apple/au/author/insertAuthorPage.do` | 권한 등록 화면 |
| GET | `/apple/au/author/selectAuthorInfo.do` | 권한 상세 조회 |
| POST | `/apple/au/author/selectAuthorNmInfo.do` | 권한명 중복 체크 |
| POST | `/apple/au/author/insertAuthorInfo.do` | 권한 등록 처리 |
| GET | `/apple/au/author/selectAuthorUpdate.do` | 권한 수정 화면 |
| POST | `/apple/au/author/updateAuthorInfo.do` | 권한 수정 처리 |
| POST | `/apple/au/author/deleteAuthorInfo.do` | 권한 삭제 |
| GET | `/apple/au/author/insertAuthorMberPage.do` | 회원 추가 화면 |
| POST | `/apple/au/author/deleteAuthorMberPage.do` | 회원 권한 제거 |
| GET | `/apple/au/author/selectYAuthorMbrlist.do` | 권한별 회원 목록 |

---

## 4. 보안 요구사항 (G-SER-AU-*)

🟢 **[G-SER-AU-001]** MVP _(confidence: 98%)_
THE SYSTEM **MUST** 권한 관리 기능은 총관리자만 접근 가능해야 한다

🟢 **[G-SER-AU-002]** MVP _(confidence: 95%)_
THE SYSTEM **MUST** 자기 자신의 권한은 삭제/변경할 수 없어야 한다

🔵 **[G-SER-AU-003]** Core _(confidence: 90%)_
THE SYSTEM **SHOULD** 권한 변경 이력을 감사 로그에 기록해야 한다

---

## 5. 데이터 요구사항 (G-DAR-AU-*)

### 5.1 권한 테이블

🟢 **[G-DAR-AU-001]** MVP
```yaml
Authority:
  author_code: string (PK, 권한코드)
  author_nm: string (권한명)
  author_dc: string (권한 설명)
  creat_dt: datetime (등록일)
  updt_dt: datetime (수정일)
```

### 5.2 권한-회원 매핑 테이블

🟢 **[G-DAR-AU-002]** MVP
```yaml
AuthorityMember:
  author_code: string (FK → Authority)
  mber_id: string (FK → Member)
  grant_dt: datetime (부여일)
  grant_user: string (부여자)
```

---

## 6. 원본 코드 참조

```
Source: egovframework/nfu/ap/au/web/AuAuthorController.java
Methods: 13
Confidence: 94% (AI refined from 66%)
```
