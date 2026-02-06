# Phase 4: 관리/운영 시스템

---
spec_id: "edu-homepage-platform/phase-4-admin"
version: "1.0.0"
title: "관리/운영 시스템"
title_en: "Administration & Operation System"
status: draft
priority: high
tier: Core
created_at: "2026-01-27"
updated_at: "2026-01-27"
parent_spec: "edu-homepage-platform"
phase: 4
duration: "2주"

# 자동화용 요구사항 테이블
requirements:
  functional:
    # 시스템 관리
    - { id: G-SFR-SM-001, tier: Core, priority: SHOULD, status: pending, desc: "시스템 목록 조회" }
    - { id: G-SFR-SM-002, tier: Core, priority: SHOULD, status: pending, desc: "시스템 상세 조회" }
    - { id: G-SFR-SM-003, tier: Core, priority: SHOULD, status: pending, desc: "시스템 정보 조회" }
    - { id: G-SFR-SM-010, tier: Core, priority: SHOULD, status: pending, desc: "시스템 등록" }
    - { id: G-SFR-SM-011, tier: Core, priority: SHOULD, status: pending, desc: "시스템 ID 중복 체크" }
    - { id: G-SFR-SM-012, tier: Core, priority: SHOULD, status: pending, desc: "초기 데이터 생성" }
    - { id: G-SFR-SM-020, tier: Core, priority: SHOULD, status: pending, desc: "시스템 수정" }
    - { id: G-SFR-SM-021, tier: Core, priority: SHOULD, status: pending, desc: "시스템 삭제" }
    - { id: G-SFR-SM-030, tier: Core, priority: SHOULD, status: pending, desc: "도메인 등록" }
    - { id: G-SFR-SM-031, tier: Core, priority: SHOULD, status: pending, desc: "도메인 수정" }
    - { id: G-SFR-SM-032, tier: Core, priority: SHOULD, status: pending, desc: "도메인 삭제" }
    - { id: G-SFR-SM-040, tier: Product, priority: MAY, status: pending, desc: "템플릿 변경" }
    # 백업/복원 관리
    - { id: G-SFR-BU-001, tier: Core, priority: SHOULD, status: pending, desc: "백업 목록 조회" }
    - { id: G-SFR-BU-002, tier: Core, priority: SHOULD, status: pending, desc: "백업 상세 조회" }
    - { id: G-SFR-BU-010, tier: Core, priority: SHOULD, status: pending, desc: "전체 백업" }
    - { id: G-SFR-BU-011, tier: Core, priority: SHOULD, status: pending, desc: "테이블별 백업" }
    - { id: G-SFR-BU-012, tier: Core, priority: SHOULD, status: pending, desc: "백업 다운로드" }
    - { id: G-SFR-BU-020, tier: Core, priority: SHOULD, status: pending, desc: "전체 복원" }
    - { id: G-SFR-BU-021, tier: Core, priority: SHOULD, status: pending, desc: "테이블별 복원" }
    - { id: G-SFR-BU-022, tier: Core, priority: SHOULD, status: pending, desc: "복원 파일 검증" }
    - { id: G-SFR-BU-030, tier: Core, priority: SHOULD, status: pending, desc: "스케줄 목록 조회" }
    - { id: G-SFR-BU-031, tier: Core, priority: SHOULD, status: pending, desc: "백업 스케줄 등록" }
    - { id: G-SFR-BU-032, tier: Core, priority: SHOULD, status: pending, desc: "스케줄명 중복 체크" }
    - { id: G-SFR-BU-033, tier: Core, priority: SHOULD, status: pending, desc: "스케줄 수정/삭제" }
    - { id: G-SFR-BU-040, tier: Core, priority: SHOULD, status: pending, desc: "스케줄 테이블 관리" }
    - { id: G-SFR-BU-041, tier: Core, priority: SHOULD, status: pending, desc: "스케줄 테이블 추가/수정/삭제" }
    # 관리자 메인
    - { id: G-SFR-AM-001, tier: Core, priority: SHOULD, status: pending, desc: "관리자 로그인 화면" }
    - { id: G-SFR-AM-002, tier: Core, priority: SHOULD, status: pending, desc: "시스템별 로그인" }
    - { id: G-SFR-AM-003, tier: Core, priority: SHOULD, status: pending, desc: "관리자 인증" }
    - { id: G-SFR-AM-004, tier: Core, priority: SHOULD, status: pending, desc: "관리자 로그아웃" }
    - { id: G-SFR-AM-010, tier: Core, priority: SHOULD, status: pending, desc: "관리 목록 조회" }
    - { id: G-SFR-AM-020, tier: Core, priority: SHOULD, status: pending, desc: "공지사항 목록 조회" }
    - { id: G-SFR-AM-021, tier: Core, priority: SHOULD, status: pending, desc: "공지사항 상세 조회" }
    - { id: G-SFR-AM-022, tier: Core, priority: SHOULD, status: pending, desc: "공지사항 등록" }
    - { id: G-SFR-AM-023, tier: Core, priority: SHOULD, status: pending, desc: "공지사항 수정" }
    - { id: G-SFR-AM-024, tier: Core, priority: SHOULD, status: pending, desc: "공지사항 삭제" }
    - { id: G-SFR-AM-025, tier: Core, priority: SHOULD, status: pending, desc: "공지 기간 설정" }
    # 관리자 대시보드
    - { id: G-SFR-AD-001, tier: Core, priority: SHOULD, status: pending, desc: "대시보드 요약 정보" }
    - { id: G-SFR-AD-002, tier: Core, priority: SHOULD, status: pending, desc: "승인 대기 회원 수" }
    - id: G-SFR-AD-003, tier: Core, priority: SHOULD, status: pending, desc: "최근 게시글 수" }
    - { id: G-SFR-AD-004, tier: Core, priority: SHOULD, status: pending, desc: "방문자 통계" }
  interface:
    - { id: G-INR-001, tier: Core, priority: SHOULD, status: pending, desc: "시스템관리 REST API" }
    - { id: G-INR-002, tier: Core, priority: SHOULD, status: pending, desc: "백업관리 REST API" }
    - { id: G-INR-003, tier: Core, priority: SHOULD, status: pending, desc: "관리자메인 REST API" }
    - { id: G-INR-004, tier: Core, priority: SHOULD, status: pending, desc: "React 관리자 메인 UI" }
    - { id: G-INR-005, tier: Core, priority: SHOULD, status: pending, desc: "React 대시보드 UI" }
    - { id: G-INR-006, tier: Product, priority: MAY, status: pending, desc: "React 시스템 관리 UI" }
  data:
    - { id: G-DAR-001, tier: Core, priority: SHOULD, status: pending, desc: "시스템 테이블" }
    - { id: G-DAR-002, tier: Core, priority: SHOULD, status: pending, desc: "도메인 테이블" }
    - { id: G-DAR-003, tier: Core, priority: SHOULD, status: pending, desc: "백업 테이블" }
    - { id: G-DAR-004, tier: Core, priority: SHOULD, status: pending, desc: "백업 스케줄 테이블" }
    - { id: G-DAR-005, tier: Core, priority: SHOULD, status: pending, desc: "관리자 공지사항 테이블" }
  security:
    - { id: G-SER-001, tier: Core, priority: SHOULD, status: pending, desc: "관리자만 시스템/백업 관리" }
    - { id: G-SER-002, tier: Core, priority: SHOULD, status: pending, desc: "백업 파일 암호화" }
    - { id: G-SER-003, tier: Core, priority: SHOULD, status: pending, desc: "복구 권한 검증" }
  constitution:
    - { id: G-COR-CONST-001, tier: Core, priority: SHOULD, status: pending, desc: "TDD 준수" }
    - { id: G-COR-CONST-002, tier: Core, priority: SHOULD, status: pending, desc: "시크릿 하드코딩 금지" }

tags: [system, backup, admin, operation, phase-4]
estimation:
  complexity: "high"
  scope: "medium"
quality_gates:
  test_coverage: 80
  lint_pass: true
related_files:
  - "src/main/java/egovframework/edu/system/"
  - "src/main/java/egovframework/edu/backup/"
  - "src/main/java/egovframework/edu/admin/"
  - "frontend/src/pages/admin/"
dependencies:
  - "edu-homepage-platform/phase-1-auth"
  - "edu-homepage-platform/phase-2-content"
legacy_refs:
  - ".specs/legacy/klic-nforu-v3/refined/ap-system.md"
  - ".specs/legacy/klic-nforu-v3/refined/ap-backup.md"
  - ".specs/legacy/klic-nforu-v3/refined/ap-admin-main.md"
---

## 1. 개요

### 1.1 목적

교육기관 홈페이지 관리/운영 시스템을 구축한다.
- 레거시 KLIC nForU v3.3의 ap-system, ap-backup, ap-admin-main 모듈 마이그레이션
- 멀티 시스템(멀티 사이트) 지원
- 백업/복원 자동화
- 관리자 전용 대시보드

### 1.2 범위

| 모듈 | 레거시 | 신규 | 기능 |
|------|--------|------|------|
| 시스템 관리 | ap-system | system-service | 시스템/도메인 CRUD, 템플릿 |
| 백업/복원 | ap-backup | backup-service | 백업/복원, 스케줄링 |
| 관리자 메인 | ap-admin-main | admin-main-service | 로그인, 대시보드, 공지사항 |

### 1.3 기술 스택

- **Backend**: eGovFramework 5.0.0 + Spring Boot 3.x
- **Frontend**: React 19 + Recharts (대시보드)
- **Database**: PostgreSQL 15+ / Tibero 7
- **Scheduler**: Spring Scheduler (백업 스케줄)

---

## 2. 기능 요구사항

### 2.1 시스템 관리 (G-SFR-SM-*)

#### 2.1.1 시스템 CRUD

🔵 **[G-SFR-SM-001]** Core
WHEN 관리자가 시스템 목록 페이지에 접근하면
THE SYSTEM **SHOULD** 등록된 시스템 목록을 표시해야 한다

| 필드 | 설명 | 검색 | 정렬 |
|------|------|------|------|
| SYS_ID | 시스템 ID | - | - |
| SYS_NM | 시스템명 | ✅ | ✅ |
| DOMAIN_COUNT | 도메인 수 | - | ✅ |
| USE_AT | 사용여부 | ✅ (필터) | - |
| CREAT_DT | 등록일 | ✅ (범위) | ✅ |

🔵 **[G-SFR-SM-002]** Core
WHEN 관리자가 시스템 상세 정보를 요청하면
THE SYSTEM **SHOULD** 해당 시스템의 전체 정보를 표시해야 한다

🔵 **[G-SFR-SM-003]** Core
WHEN 시스템 정보를 조회하면
THE SYSTEM **SHOULD** 현재 시스템의 기본 정보를 반환해야 한다

#### 2.1.2 시스템 등록

🔵 **[G-SFR-SM-010]** Core
WHEN 관리자가 시스템 등록을 요청하면
THE SYSTEM **SHOULD** 다음 정보를 입력받아야 한다

| 필드 | 필수 | 검증 |
|------|------|------|
| SYS_ID | ✅ | 영문, 3~20자, 중복불가 |
| SYS_NM | ✅ | 2~100자 |
| SYS_DC | - | 최대 500자 |
| TMPLAT_ID | ✅ | 템플릿 ID |
| USE_AT | ✅ | Y/N |

🔵 **[G-SFR-SM-011]** Core
WHEN 시스템 등록 시
THE SYSTEM **SHOULD** 시스템ID 중복 여부를 검증해야 한다

🔵 **[G-SFR-SM-012]** Core
WHEN 시스템 등록이 완료되면
THE SYSTEM **SHOULD** 기본 메뉴, 권한 등 초기 데이터를 생성해야 한다

#### 2.1.3 시스템 수정/삭제

🔵 **[G-SFR-SM-020]** Core
WHEN 관리자가 시스템 정보 수정을 요청하면
THE SYSTEM **SHOULD** 수정된 정보를 저장해야 한다
- 시스템ID는 수정 불가

🔵 **[G-SM-021]** Core
WHEN 관리자가 시스템 삭제를 요청하면
THE SYSTEM **SHOULD** 해당 시스템을 삭제해야 한다

#### 2.1.4 도메인 관리

🔵 **[G-SFR-SM-030]** Core
WHEN 관리자가 도메인 등록을 요청하면
THE SYSTEM **SHOULD** 시스템에 도메인을 추가해야 한다
- 하나의 시스템에 여러 도메인 가능

🔵 **[G-SFR-SM-031]** Core
WHEN 관리자가 도메인 수정을 요청하면
THE SYSTEM **SHOULD** 도메인 정보를 수정해야 한다

🔵 **[G-SFR-SM-032]** Core
WHEN 관리자가 도메인 삭제를 요청하면
THE SYSTEM **SHOULD** 해당 도메인을 삭제해야 한다

#### 2.1.5 템플릿 관리

🟡 **[G-SFR-SM-040]** Product
WHEN 관리자가 시스템 템플릿을 변경하면
THE SYSTEM **MAY** 시스템의 기본 템플릿을 변경해야 한다
- 레이아웃, 스킨 등

---

### 2.2 백업/복원 관리 (G-SFR-BU-*)

#### 2.2.1 백업 목록 조회

🔵 **[G-SFR-BU-001]** Core
WHEN 관리자가 백업 목록 페이지에 접근하면
THE SYSTEM **SHOULD** 생성된 백업 파일 목록을 표시해야 한다

| 필드 | 설명 | 검색 | 정렬 |
|------|------|------|------|
| BACKUP_ID | 백업 ID | - | - |
| BACKUP_NM | 백업명 | ✅ | ✅ |
| BACKUP_TY | 유형 | ✅ (필터) | - |
| FILE_SIZE | 파일 크기 | - | - |
| BACKUP_DT | 백업일시 | ✅ (범위) | ✅ |
| SYS_ID | 시스템 ID | - | - |

🔵 **[G-SFR-BU-002]** Core
WHEN 백업 상세 정보를 조회하면
THE SYSTEM **SHOULD** 백업 파일의 상세 정보를 표시해야 한다
- 포함 테이블 목록
- 백업 크기
- 소요 시간

#### 2.2.2 백업 실행

🔵 **[G-SFR-BU-010]** Core
WHEN 관리자가 전체 백업을 요청하면
THE SYSTEM **SHOULD** 모든 데이터를 백업해야 한다

🔵 **[G-SFR-BU-011]** Core
WHEN 관리자가 테이블별 백업을 요청하면
THE SYSTEM **SHOULD** 선택된 테이블만 백업해야 한다

🔵 **[G-SFR-BU-012]** Core
WHEN 백업 파일 다운로드를 요청하면
THE SYSTEM **SHOULD** 백업 파일을 다운로드해야 한다

#### 2.2.3 복원 실행

🔵 **[G-SFR-BU-020]** Core
WHEN 관리자가 전체 복원을 요청하면
THE SYSTEM **SHOULD** 백업 파일에서 전체 데이터를 복원해야 한다

🔵 **[G-SFR-BU-021]** Core
WHEN 관리자가 테이블별 복원을 요청하면
THE SYSTEM **SHOULD** 선택된 테이블만 복원해야 한다
- 기존 데이터는 백업 테이블로 이동

🔵 **[G-SFR-BU-022]** Core
WHEN 복원 파일 유효성을 검사하면
THE SYSTEM **SHOULD** 파일 무결성을 검증해야 한다
- 체크섬
- 파일 크기 검증

#### 2.2.4 백업 스케줄 관리

🔵 **[G-SFR-BU-030]** Core
WHEN 관리자가 스케줄 목록을 조회하면
THE SYSTEM **SHOULD** 설정된 백업 스케줄을 표시해야 한다

🔵 **[G-SFR-BU-031]** Core
WHEN 관리자가 스케줄을 등록하면
THE SYSTEM **SHOULD** 백업 스케줄을 생성해야 한다
- 백업명
- 실행 주기 (Cron 표현식)
- 대상 테이블

🔵 **[G-SFR-BU-032]** Core
WHEN 스케줄명 중복을 검사하면
THE SYSTEM **SHOULD** 중복 여부를 반환해야 한다

🔵 **[G-SFR-BU-033]** Core
WHEN 관리자가 스케줄을 수정/삭제하면
THE SYSTEM **SHOULD** 스케줄 정보를 변경해야 한다

#### 2.2.5 스케줄 테이블 관리

🔵 **[G-SFR-BU-040]** Core
WHEN 스케줄에 포함된 테이블 목록을 조회하면
THE SYSTEM **SHOULD** 백업 대상 테이블을 표시해야 한다

🔵 **[G-SFR-BU-041]** Core
WHEN 스케줄 테이블을 추가/수정/삭제하면
THE SYSTEM **SHOULD** 백업 대상 테이블을 관리해야 한다

---

### 2.3 관리자 메인 (G-SFR-AM-*)

#### 2.3.1 관리자 로그인

🔵 **[G-SFR-AM-001]** Core
WHEN 관리자가 로그인 화면에 접근하면
THE SYSTEM **SHOULD** 관리자 로그인 폼을 표시해야 한다

🔵 **[G-SFR-AM-002]** Core
WHEN 관리자가 시스템 로그인을 요청하면
THE SYSTEM **SHOULD** 시스템별 로그인을 처리해야 한다

🔵 **[G-SFR-AM-003]** Core
WHEN 관리자가 로그인을 요청하면
THE SYSTEM **SHOULD** 인증 후 관리자 세션을 생성해야 한다

🔵 **[G-SFR-AM-004]** Core
WHEN 관리자가 로그아웃을 요청하면
THE SYSTEM **SHOULD** 세션을 종료해야 한다

#### 2.3.2 관리 목록

🔵 **[G-SFR-AM-010]** Core
WHEN 관리자가 관리 목록에 접근하면
THE SYSTEM **SHOULD** 관리 가능한 시스템/기능 목록을 표시해야 한다
- 시스템별 권한에 따라 표시

#### 2.3.3 관리자 공지사항

🔵 **[G-SFR-AM-020]** Core
WHEN 관리자가 공지사항 목록을 조회하면
THE SYSTEM **SHOULD** 관리자 공지사항 목록을 표시해야 한다

🔵 **[G-SFR-AM-021]** Core
WHEN 관리자가 공지사항 상세를 조회하면
THE SYSTEM **SHOULD** 공지사항 전체 내용을 표시해야 한다

🔵 **[G-SFR-AM-022]** Core
WHEN 관리자가 공지사항 등록 화면에 접근하면
THE SYSTEM **SHOULD** 공지사항 등록 폼을 표시해야 한다

🔵 **[G-SFR-AM-023]** Core
WHEN 관리자가 공지사항을 등록하면
THE SYSTEM **SHOULD** 다음 정보를 입력받아야 한다
- 제목 (필수)
- 내용 (필수)
- 첨부파일 (선택)
- 공지 기간 (선택)

🔵 **[G-SFR-AM-024]** Core
WHEN 관리자가 공지사항 수정 화면에 접근하면
THE SYSTEM **SHOULD** 공지사항 수정 폼을 표시해야 한다

🔵 **[GFR-AM-025]** Core
WHEN 관리자가 공지사항을 수정하면
THE SYSTEM **SHOULD** 수정된 정보를 저장해야 한다

🔵 **[G-SFR-AM-026]** Core
WHEN 관리자가 공지사항을 삭제하면
THE SYSTEM **SHOULD** 해당 공지사항을 삭제해야 한다

---

### 2.4 관리자 대시보드 (G-SFR-AD-*)

🔵 **[G-SFR-AD-001]** Core
THE SYSTEM **SHOULD** 대시보드 요약 정보를 제공할 수 있다
- 승인 대기 회원 수
- 최근 게시글 수
- 방문자 통계

🔵 **[G-SFR-AD-002]** Core
THE SYSTEM **SHOULD** 승인 대기 회원 수를 표시할 수 있다

🔵 **[G-SFR-AD-003]** Core
THE SYSTEM **SHOULD** 최근 게시글 수를 표시할 수 있다

🔵 **[G-SFR-AD-004]** Core
THE SYSTEM **SHOULD** 방문자 통계를 표시할 수 있다
- 일별 방문자 추이
- 실시간 접속자 수

---

## 3. 인터페이스 요구사항

### 3.1 시스템관리 API (G-INR-001)

🔵 **[G-INR-001]** Core

| Method | Endpoint | 설명 | 권한 |
|--------|----------|------|------|
| GET | `/api/v1/system/selectSystemList.do` | 시스템 목록 | SUPER_ADMIN |
| GET | `/api/v1/system/selectSystem.do` | 시스템 상세 | SUPER_ADMIN |
| POST | `/api/v1/system/insertSystem.do` | 시스템 등록 | SUPER_ADMIN |
| PUT | `/api/v1/system/updateSystem.do` | 시스템 수정 | SUPER_ADMIN |
| DELETE | `/api/v1/system/deleteSystem.do` | 시스템 삭제 | SUPER_ADMIN |
| GET | `/api/v1/system/selectSystemIdDup.do` | ID 중복 체크 | SUPER_ADMIN |
| GET | `/api/v1/system/selectSystemInfo.do` | 시스템 정보 | - |
| POST | `/api/v1/system/insertDomain.do` | 도메인 등록 | SUPER_ADMIN |
| PUT | `/api/v1/system/updateDomain.do` | 도메인 수정 | SUPER_ADMIN |
| DELETE | `/api/v1/system/deleteDomain.do` | 도메인 삭제 | SUPER_ADMIN |
| PUT | `/api/v1/system/updateTemplate.do` | 템플릿 변경 | SUPER_ADMIN |

### 3.2 백업관리 API (G-INR-002)

🔵 **[G-INR-002]** Core

| Method | Endpoint | 설명 | 권한 |
|--------|----------|------|------|
| GET | `/api/v1/backup/selectBackupList.do` | 백업 목록 | ADMIN |
| GET | `/api/v1/backup/selectBackupInfo.do` | 백업 상세 | ADMIN |
| POST | `/api/v1/backup/totalBackup.do` | 전체 백업 | ADMIN |
| POST | `/api/v1/backup/tableBackup.do` | 테이블 백업 | ADMIN |
| GET | `/api/v1/backup/downloadBackup.do` | 백업 다운로드 | ADMIN |
| POST | `/api/v1/backup/totalRestore.do` | 전체 복원 | ADMIN |
| POST | `/api/v1/backup/tableRestore.do` | 테이블 복원 | ADMIN |
| POST | `/api/v1/backup/validateBackup.do` | 파일 검증 | ADMIN |
| GET | `/api/v1/backup/selectScheduleList.do` | 스케줄 목록 | ADMIN |
| POST | `/api/v1/backup/insertSchedule.do` | 스케줄 등록 | ADMIN |
| PUT | `/api/v1/backup/updateSchedule.do` | 스케줄 수정 | ADMIN |
| DELETE | `/api/v1/backup/deleteSchedule.do` | 스케줄 삭제 | ADMIN |
| GET | `/api/v1/backup/selectScheduleTableList.do` | 스케줄 테이블 목록 | ADMIN |
| POST | `/api/v1/backup/insertScheduleTable.do` | 테이블 추가 | ADMIN |
| POST | `/api/v1/backup/deleteScheduleTable.do` | 테이블 삭제 | ADMIN |

### 3.3 관리자메인 API (G-INR-003)

🔵 **[G-INR-003]** Core

| Method | Endpoint | 설명 | 권한 |
|--------|----------|------|------|
| GET | `/api/v1/admin/loginPage.do` | 로그인 화면 | - |
| POST | `/api/v1/admin/login.do` | 시스템 로그인 | - |
| POST | `/api/v1/admin/logout.do` | 로그아웃 | AUTHENTICATED |
| GET | `/api/v1/admin/selectManageList.do` | 관리 목록 | ADMIN |
| GET | `/api/v1/admin/dashboard.do` | 대시보드 요약 | ADMIN |
| GET | `/api/v1/admin/selectNoticeList.do` | 공지사항 목록 | ADMIN |
| GET | `/api/v1/admin/selectNoticeInfo.do` | 공지사항 상세 | ADMIN |
| POST | `/api/v1/admin/insertNotice.do` | 공지사항 등록 | ADMIN |
| PUT | `/api/v1/admin/updateNotice.do` | 공지사항 수정 | ADMIN |
| DELETE | `/api/v1/admin/deleteNotice.do` | 공지사항 삭제 | ADMIN |

### 3.4 React UI (G-INR-004, G-INR-005, G-INR-006)

🔵 **[G-INR-004]** Core - 관리자 메인 UI

```
frontend/src/
├── pages/
│   └── admin/
│       ├── AdminMainPage.tsx       # 관리자 메인
│       ├── DashboardPage.tsx      # 대시보드
│       └── SystemListPage.tsx     # 시스템 관리
├── components/
│   └── admin/
│       ├── SystemForm.tsx        # 시스템 등록/수정 폼
│       ├── DomainList.tsx         # 도메인 목록
│       └── AdminNoticeList.tsx    # 관리자 공지사항
```

🔵 **[G-INR-005]** Core - 대시보드 UI

```
frontend/src/
├── pages/
│   └── admin/
│       └── dashboard/
│           └── DashboardPage.tsx
└── components/
    └── charts/
        ├── SummaryCard.tsx        # 요약 카드
        ├── ApprovalChart.tsx     # 승인 대기 차트
        ├── PostChart.tsx         # 게시글 차트
        └── VisitorChart.tsx      # 방문자 차트
```

---

## 4. 데이터 요구사항

### 4.1 시스템 테이블 (G-DAR-001)

🔵 **[G-DAR-001]** Core

```sql
CREATE TABLE COMTN_SYSTEM (
    SYS_ID          VARCHAR(20)     PRIMARY KEY,
    SYS_NM          VARCHAR(100)    NOT NULL,
    SYS_DC          VARCHAR(500),
    TMPLAT_ID       VARCHAR(20),
    USE_AT          CHAR(1)         NOT NULL DEFAULT 'Y',
    CREAT_DT        TIMESTAMP       NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE UNIQUE INDEX IDX_SYSTEM_ID ON COMTN_SYSTEM(SYS_ID);
CREATE INDEX IDX_SYSTEM_USE ON COMTN_SYSTEM(USE_AT);
```

### 4.2 도메인 테이블 (G-DAR-002)

🔵 **[G-DAR-002]** Core

```sql
CREATE TABLE COMTN_SYSTEM_DOMAIN (
    DOMAIN_ID       INT             GENERATED BY DEFAULT AS IDENTITY PRIMARY KEY,
    SYS_ID          VARCHAR(20)     NOT NULL,
    DOMAIN_NM      VARCHAR(100)    NOT NULL,
    DOMAIN_URL      VARCHAR(500)    NOT NULL,
    SSL_YN          CHAR(1)         DEFAULT 'N',
    MAIN_YN         CHAR(1)         DEFAULT 'N',
    CONSTRAINT FK_DOMAIN_SYS FOREIGN KEY (SYS_ID) REFERENCES COMTN_SYSTEM(SYS_ID) ON DELETE CASCADE
);

CREATE INDEX IDX_DOMAIN_SYS ON COMTN_SYSTEM_DOMAIN(SYS_ID);
CREATE UNIQUE INDEX IDX_DOMAIN_URL ON COMTN_SYSTEM_DOMAIN(DOMAIN_URL);
```

### 4.3 백업 테이블 (G-DAR-003)

🔵 **[G-DAR-003]** Core

```sql
CREATE TABLE COMTN_BACKUP (
    BACKUP_ID       BIGSERIAL       PRIMARY KEY,
    BACKUP_NM       VARCHAR(100)    NOT NULL,
    BACKUP_TY       VARCHAR(10)     NOT NULL,  -- total/table/incremental
    FILE_PATH       VARCHAR(500),
    FILE_SIZE       BIGINT,
    TABLE_LIST      TEXT,                       -- 백업 테이블 목록 (JSON)
    BACKUP_DT       TIMESTAMP       NOT NULL,
    SYS_ID          VARCHAR(20)
);

CREATE INDEX IDX_BACKUP_SYS ON COMTN_BACKUP(SYS_ID);
CREATE INDEX IDX_BACKUP_DT ON COMTN_BACKUP(BACKUP_DT DESC);
```

### 4.4 백업 스케줄 테이블 (G-DAR-004)

🔵 **[G-DAR-004]** Core

```sql
CREATE TABLE COMTN_BACKUP_SCHEDULE (
    SKLL_ID         BIGSERIAL       PRIMARY KEY,
    SKLL_NM         VARCHAR(100)    NOT NULL,
    CRON_EXPR        VARCHAR(100)    NOT NULL,  -- Cron 표현식
    USE_YN          CHAR(1)         NOT NULL DEFAULT 'Y',
    LAST_EXEC_DT    TIMESTAMP,
    CREATED_DT      TIMESTAMP       NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IDX_SKLL_USE ON COMTN_BACKUP_SCHEDULE(USE_YN);
```

```sql
CREATE TABLE COMTN_BACKUP_SCHEDULE_TABLE (
    SKLL_ID         BIGINT          NOT NULL,
    TABLE_NM        VARCHAR(50)     NOT NULL,
    CONSTRAINT FK_SKLL_TABLE FOREIGN KEY (SKLL_ID) REFERENCES COMTN_BACKUP_SCHEDULE(SKLL_ID) ON DELETE CASCADE,
    PRIMARY KEY (SKLL_ID, TABLE_NM)
);
```

### 4.5 관리자 공지사항 테이블 (G-DAR-005)

🔵 **[G-DAR-005]** Core

```sql
CREATE TABLE COMTN_ADMIN_NOTICE (
    NTT_ID          BIGSERIAL       PRIMARY KEY,
    NTT_SJ          VARCHAR(200)    NOT NULL,
    NTT_CN          TEXT            NOT NULL,
    WRTER_ID        VARCHAR(20),
    WRTER_NM        VARCHAR(50),
    RDCNT           INT             NOT NULL DEFAULT 0,
    NOTICE_BEGIN_DE DATE,
    NOTICE_END_DE   DATE,
    ATCH_FILE_ID    VARCHAR(20),
    CREAT_DT        TIMESTAMP       NOT NULL DEFAULT CURRENT_TIMESTAMP,
    UPDT_DT        TIMESTAMP
);

CREATE INDEX IDX_NOTICE_DATE ON COMTN_ADMIN_NOTICE(NOTICE_BEGIN_DE, NOTICE_END_DE);
CREATE INDEX IDX_NOTICE_WRITER ON COMTN_ADMIN_NOTICE(WRTER_ID);
```

---

## 5. 보안 요구사항

### 5.1 관리자 권한 (G-SER-001)

🔵 **[G-SER-001]** Core
THE SYSTEM **SHOULD** 시스템/백업 관리는 총관리자만 접근 가능해야 한다
- SUPER_ADMIN 권한 검증
- 시스템 관리: SUPER_ADMIN 전용
- 백업/복원: SUPER_ADMIN or ADMIN

### 5.2 백업 파일 암호화 (G-SER-002)

🔵 **[G-SER-002]** Core
THE SYSTEM **SHOULD** 백업 파일을 암호화해야 한다
- AES-256 암호화
- 암호화 키는 환경변수

### 5.3 복구 권한 검증 (G-SER-003)

🔵 **[G-SER-003]** Core
THE SYSTEM **SHOULD** 복구 작업 전 권한을 검증해야 한다
- 복구는 ADMIN 권한 이상만 가능
- 총관리자 승인 필요

---

## 6. 헌법 준수 요구사항

🔵 **[G-COR-CONST-001]** Core
THE SYSTEM **SHOULD** TDD 원칙을 준수해야 한다
- 모든 Service 메서드에 대해 테스트 코드 선작성
- 테스트 커버리지 80% 이상

🔵 **[G-COR-CONST-002]** Core
THE SYSTEM **SHOULD** 시크릿을 하드코딩하지 않아야 한다
- 백업 파일 암호화 키: 환경변수
- DB 연결 정보: 환경변수

---

## 7. 테스트 계획

### 7.1 단위 테스트

```
test/
├── java/egovframework/edu/
│   ├── system/
│   │   └── SystemServiceTest.java
│   ├── backup/
│   │   ├── BackupServiceTest.java
│   │   └── ScheduleServiceTest.java
│   └── admin/
│       ├── AdminServiceTest.java
│       └── NoticeServiceTest.java
```

### 7.2 통합 테스트

- 시스템 등록 → 도메인 연동 → 초기 데이터 생성
- 백업 스케줄 등록 → 자동 백업 실행
- 백업 파일 업로드 → 복원 실행

### 7.3 E2E 테스트

- Playwright 또는 Cypress
- 시스템 관리 시나리오
- 백업/복원 시나리오

---

## 8. 레거시 참조

| 신규 | 레거시 파일 | 신뢰도 |
|------|-------------|--------|
| system-service | ap-system.md | 94% |
| backup-service | ap-backup.md | 91% |
| admin-main-service | ap-admin-main.md | 94% |

상세 스펙: `.specs/legacy/klic-nforu-v3/refined/`
