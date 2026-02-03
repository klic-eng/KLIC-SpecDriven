# 시스템 관리 (SmSys)

---
module_id: "ap-system"
module_name: "시스템 관리"
module_name_en: "System Management"
source_controller: "SmSysController.java, SmSystemInfoController.java, SmDataManageController.java"
status: refined
confidence: 94%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
멀티 시스템(멀티 사이트) 환경에서 각 시스템의 설정과 도메인을 관리한다.

### 1.2 주요 기능
- 시스템(사이트) CRUD
- 도메인 관리
- 시스템 템플릿 설정
- 시스템 정보 조회
- 데이터 복구 관리

### 1.3 시스템 구조
```
통합 관리자 (apple)
├── 시스템 A (sys001)
│   ├── 도메인 1 (www.site-a.kr)
│   └── 도메인 2 (admin.site-a.kr)
├── 시스템 B (sys002)
└── 시스템 C (sys003)
```

---

## 2. 기능 요구사항 (G-SFR-SM-*)

### 2.1 시스템 목록 조회

🟢 **[G-SFR-SM-001]** MVP _(confidence: 95%)_
WHEN 관리자가 시스템 목록 페이지에 접근하면 (`selectSmSysList`, `selectSysList`)
THE SYSTEM **MUST** 등록된 시스템 목록을 표시해야 한다
- 표시 항목: 시스템ID, 시스템명, 도메인, 상태, 등록일

🟢 **[G-SFR-SM-002]** MVP _(confidence: 95%)_
WHEN 관리자가 시스템 상세 정보를 요청하면 (`selectSysInfo`)
THE SYSTEM **MUST** 해당 시스템의 전체 정보를 표시해야 한다

🔵 **[G-SFR-SM-003]** Core _(confidence: 88%)_
WHEN 시스템 정보를 조회하면 (`selectSystemInfo`)
THE SYSTEM **SHOULD** 현재 시스템의 기본 정보를 반환해야 한다

### 2.2 시스템 등록

🟢 **[G-SFR-SM-010]** MVP _(confidence: 95%)_
WHEN 관리자가 시스템 등록을 요청하면 (`insertSysInfo`)
THE SYSTEM **MUST** 다음 정보를 입력받아야 한다:
- 시스템ID (필수, 영문)
- 시스템명 (필수)
- 기본 도메인 (필수)
- 설명 (선택)
- 사용여부 (기본: 사용)

🟢 **[G-SFR-SM-011]** MVP _(confidence: 95%)_
WHEN 시스템 등록 시
THE SYSTEM **MUST** 시스템ID 중복 여부를 검증해야 한다 (`selectSysIdDup`)

🟢 **[G-SFR-SM-012]** MVP _(confidence: 90%)_
WHEN 시스템 등록이 완료되면
THE SYSTEM **MUST** 기본 메뉴, 권한 등 초기 데이터를 생성해야 한다

### 2.3 시스템 수정/삭제

🟢 **[G-SFR-SM-020]** MVP _(confidence: 95%)_
WHEN 관리자가 시스템 정보 수정을 요청하면 (`updateSysInfo`)
THE SYSTEM **MUST** 수정된 정보를 저장해야 한다
- 시스템ID는 수정 불가 (PK)

🟢 **[G-SFR-SM-021]** MVP _(confidence: 95%)_
WHEN 관리자가 시스템 삭제를 요청하면 (`deleteSysInfo`)
THE SYSTEM **MUST** 해당 시스템을 삭제해야 한다

🔵 **[G-SFR-SM-022]** Core _(confidence: 90%)_
WHEN 삭제 대상 시스템에 콘텐츠가 존재하면
THE SYSTEM **SHOULD** 경고 메시지를 표시하고 확인을 요청해야 한다

### 2.4 도메인 관리

🟢 **[G-SFR-SM-030]** MVP _(confidence: 95%)_
WHEN 관리자가 도메인 등록을 요청하면 (`insertSysDomainInfo`)
THE SYSTEM **MUST** 시스템에 도메인을 추가해야 한다
- 하나의 시스템에 여러 도메인 가능

🟢 **[G-SFR-SM-031]** MVP _(confidence: 95%)_
WHEN 관리자가 도메인 수정을 요청하면 (`updateSysDomainInfo`)
THE SYSTEM **MUST** 도메인 정보를 수정해야 한다

🟢 **[G-SFR-SM-032]** MVP _(confidence: 95%)_
WHEN 관리자가 도메인 삭제를 요청하면 (`deleteSysDomainInfo`)
THE SYSTEM **MUST** 해당 도메인을 삭제해야 한다

### 2.5 템플릿 관리

🔵 **[G-SFR-SM-040]** Core _(confidence: 88%)_
WHEN 관리자가 시스템 템플릿을 변경하면 (`updateSysTmplat`)
THE SYSTEM **SHOULD** 시스템의 기본 템플릿을 변경해야 한다
- 레이아웃, 스킨 등

### 2.6 데이터 관리

🔵 **[G-SFR-SM-050]** Core _(confidence: 85%)_
WHEN 관리자가 데이터 관리 목록을 조회하면 (`selectDataSysList`, `selectDataList`)
THE SYSTEM **SHOULD** 시스템별 데이터 현황을 표시해야 한다

🔵 **[G-SFR-SM-051]** Core _(confidence: 85%)_
WHEN 관리자가 데이터 복구를 요청하면 (`updateRecovryInfo`)
THE SYSTEM **SHOULD** 삭제된 데이터를 복구해야 한다

🔵 **[G-SFR-SM-052]** Core _(confidence: 82%)_
WHEN 데이터 관리 상세를 조회하면 (`selectDatamanageInfo`)
THE SYSTEM **SHOULD** 데이터 상세 정보를 표시해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-SM-*)

### 3.1 시스템 관리 API

🟢 **[G-INR-SM-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/sm/sys/selectSmSysList.do` | 시스템 메뉴 목록 |
| GET | `/apple/sm/sys/selectSysList.do` | 시스템 목록 |
| GET | `/apple/sm/sys/selectSysInfo.do` | 시스템 상세 |
| GET | `/apple/sm/sys/insertSysInfoPage.do` | 등록 화면 |
| POST | `/apple/sm/sys/selectSysIdDup.do` | ID 중복 체크 |
| POST | `/apple/sm/sys/insertSysInfo.do` | 시스템 등록 |
| GET | `/apple/sm/sys/updateSysPage.do` | 수정 화면 |
| POST | `/apple/sm/sys/updateSysInfo.do` | 시스템 수정 |
| POST | `/apple/sm/sys/deleteSysInfo.do` | 시스템 삭제 |

### 3.2 도메인 관리 API

🟢 **[G-INR-SM-002]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| POST | `/apple/sm/sys/insertSysDomainInfo.do` | 도메인 등록 |
| POST | `/apple/sm/sys/updateSysDomainInfo.do` | 도메인 수정 |
| POST | `/apple/sm/sys/deleteSysDomainInfo.do` | 도메인 삭제 |
| POST | `/apple/sm/sys/updateSysTmplat.do` | 템플릿 변경 |

### 3.3 시스템 정보/데이터 관리 API

🔵 **[G-INR-SM-003]** Core
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/sm/systemInfo/selectSystemInfo.do` | 시스템 정보 |
| GET | `/apple/sm/datamange/select{type}SysList.do` | 데이터 목록 |
| GET | `/apple/sm/datamange/select{type}List.do` | 데이터 상세 목록 |
| POST | `/apple/sm/datamange/updateRecovryInfo.do` | 데이터 복구 |
| GET | `/apple/sm/datamange/selectDatamanageInfo.do` | 데이터 상세 |

---

## 4. 데이터 요구사항 (G-DAR-SM-*)

### 4.1 시스템 테이블

🟢 **[G-DAR-SM-001]** MVP
```yaml
System:
  sys_id: string (PK, 시스템ID)
  sys_nm: string (시스템명)
  sys_dc: string (설명)
  tmplat_id: string (템플릿ID)
  use_yn: boolean (사용여부)
  creat_dt: datetime (등록일)
```

### 4.2 도메인 테이블

🟢 **[G-DAR-SM-002]** MVP
```yaml
SystemDomain:
  domain_id: integer (PK, 도메인ID)
  sys_id: string (FK → System)
  domain_nm: string (도메인명)
  domain_url: string (도메인 URL)
  ssl_yn: boolean (SSL 여부)
  main_yn: boolean (대표 도메인 여부)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/ap/sm/web/*.java
Controllers: 3 (SmSys, SmSystemInfo, SmDataManage)
Methods: 18
Confidence: 94% (AI refined from 66%)
```
