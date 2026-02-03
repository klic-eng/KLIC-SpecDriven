# 그룹 관리 (GrGroup)

---
module_id: "ap-group"
module_name: "그룹 관리"
module_name_en: "Group Management"
source_controller: "GrGroupController.java"
status: refined
confidence: 93%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
사용자 그룹을 관리하고, 그룹별 권한 및 회원을 할당한다.

### 1.2 주요 기능
- 그룹 CRUD (등록/조회/수정/삭제)
- 그룹-회원 매핑 관리
- 그룹-권한 매핑 관리
- 그룹명 중복 체크

### 1.3 그룹 구조
```
시스템
├── 그룹 A (교직원)
│   ├── 회원 1, 2, 3
│   └── 권한: ROLE_STAFF
├── 그룹 B (학부모)
│   ├── 회원 4, 5
│   └── 권한: ROLE_PARENT
└── 그룹 C (학생)
```

---

## 2. 기능 요구사항 (G-SFR-GR-*)

### 2.1 그룹 목록 조회

🟢 **[G-SFR-GR-001]** MVP _(confidence: 95%)_
WHEN 관리자가 그룹 목록 페이지에 접근하면 (`selectGroupList`)
THE SYSTEM **MUST** 등록된 그룹 목록을 표시해야 한다
- 표시 항목: 그룹ID, 그룹명, 회원수, 권한, 등록일

🟢 **[G-SFR-GR-002]** MVP _(confidence: 90%)_
WHEN 그룹 서브메뉴 목록을 조회하면 (`selectGroupSmList`)
THE SYSTEM **MUST** 그룹 관리 서브메뉴를 표시해야 한다

🟢 **[G-SFR-GR-003]** MVP _(confidence: 95%)_
WHEN 그룹 상세 정보를 조회하면 (`selectGroupInfo`)
THE SYSTEM **MUST** 해당 그룹의 전체 정보를 표시해야 한다

### 2.2 그룹 등록

🟢 **[G-SFR-GR-010]** MVP _(confidence: 95%)_
WHEN 관리자가 그룹 등록을 요청하면 (`insertGroupInfo`)
THE SYSTEM **MUST** 다음 정보를 입력받아야 한다:
- 그룹명 (필수)
- 설명 (선택)
- 사용여부 (기본: 사용)

🟢 **[G-SFR-GR-011]** MVP _(confidence: 95%)_
WHEN 그룹 등록 시
THE SYSTEM **MUST** 그룹명 중복 여부를 검증해야 한다 (`selectGroupNmInfo`)

### 2.3 그룹 수정/삭제

🟢 **[G-SFR-GR-020]** MVP _(confidence: 95%)_
WHEN 관리자가 그룹 정보 수정을 요청하면 (`updateGroupInfo`)
THE SYSTEM **MUST** 수정된 정보를 저장해야 한다

🟢 **[G-SFR-GR-021]** MVP _(confidence: 95%)_
WHEN 관리자가 그룹 삭제를 요청하면 (`deleteGroupInfo`)
THE SYSTEM **MUST** 해당 그룹을 삭제해야 한다

🔵 **[G-SFR-GR-022]** Core _(confidence: 90%)_
WHEN 삭제 대상 그룹에 회원이 존재하면
THE SYSTEM **SHOULD** 경고 메시지를 표시하고 확인을 요청해야 한다

### 2.4 그룹-회원 관리

🟢 **[G-SFR-GR-030]** MVP _(confidence: 95%)_
WHEN 관리자가 그룹별 회원 목록을 조회하면 (`selectMberGrplist`)
THE SYSTEM **MUST** 해당 그룹에 속한 회원 목록을 반환해야 한다

🟢 **[G-SFR-GR-031]** MVP _(confidence: 90%)_
WHEN 그룹에 미배정된 회원 목록을 조회하면 (`selectNGrpMberlist`)
THE SYSTEM **MUST** 해당 그룹에 속하지 않은 회원 목록을 반환해야 한다

🟢 **[G-SFR-GR-032]** MVP _(confidence: 95%)_
WHEN 관리자가 그룹에 회원을 추가하면 (`insertMberGrpInfo`)
THE SYSTEM **MUST** 선택된 회원을 그룹에 추가해야 한다

🟢 **[G-SFR-GR-033]** MVP _(confidence: 95%)_
WHEN 관리자가 그룹에서 회원을 제거하면 (`deleteMberGrpInfo`)
THE SYSTEM **MUST** 해당 회원을 그룹에서 제거해야 한다

🔵 **[G-SFR-GR-034]** Core _(confidence: 88%)_
WHEN 그룹 가입 화면에 접근하면 (`groupJoinPage`)
THE SYSTEM **SHOULD** 그룹 가입 폼을 표시해야 한다

### 2.5 그룹-권한 관리

🟢 **[G-SFR-GR-040]** MVP _(confidence: 90%)_
WHEN 관리자가 그룹별 권한 목록을 조회하면 (`selectAuthorGrplist`)
THE SYSTEM **MUST** 해당 그룹에 부여된 권한 목록을 반환해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-GR-*)

🟢 **[G-INR-GR-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/gr/group/selectGroupList.do` | 그룹 목록 |
| GET | `/apple/gr/group/selectGroupSmList.do` | 서브메뉴 목록 |
| GET | `/apple/gr/group/selectGroupSmListCount.do` | 서브메뉴 카운트 |
| GET | `/apple/gr/group/insertGroupPage.do` | 등록 화면 |
| GET | `/apple/gr/group/selectGroupInfo.do` | 그룹 상세 |
| POST | `/apple/gr/group/selectGroupNmInfo.do` | 그룹명 중복 체크 |
| POST | `/apple/gr/group/insertGroupInfo.do` | 그룹 등록 |
| POST | `/apple/gr/group/updateGroupInfo.do` | 그룹 수정 |
| POST | `/apple/gr/group/deleteGroupInfo.do` | 그룹 삭제 |
| GET | `/apple/gr/group/groupJoinPage.do` | 그룹 가입 화면 |
| GET | `/apple/gr/group/selectMberGrplist.do` | 그룹별 회원 목록 |
| GET | `/apple/gr/group/selectAuthorGrplist.do` | 그룹별 권한 목록 |
| GET | `/apple/gr/group/selectNGrpMberlist.do` | 미배정 회원 목록 |
| POST | `/apple/gr/group/insertMberGrpInfo.do` | 회원 추가 |
| POST | `/apple/gr/group/deleteMberGrpInfo.do` | 회원 제거 |

---

## 4. 데이터 요구사항 (G-DAR-GR-*)

### 4.1 그룹 테이블

🟢 **[G-DAR-GR-001]** MVP
```yaml
Group:
  group_id: string (PK, 그룹ID)
  group_nm: string (그룹명)
  group_dc: string (설명)
  use_yn: boolean (사용여부)
  creat_dt: datetime (등록일)
```

### 4.2 그룹-회원 매핑 테이블

🟢 **[G-DAR-GR-002]** MVP
```yaml
GroupMember:
  group_id: string (FK → Group)
  mber_id: string (FK → Member)
  join_dt: datetime (가입일)
```

### 4.3 그룹-권한 매핑 테이블

🟢 **[G-DAR-GR-003]** MVP
```yaml
GroupAuthority:
  group_id: string (FK → Group)
  author_code: string (FK → Authority)
  grant_dt: datetime (부여일)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/ap/gr/web/GrGroupController.java
Methods: 15
Confidence: 93% (AI refined from 64%)
```
