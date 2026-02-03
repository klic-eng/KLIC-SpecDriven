# 배포 관리 (DeDeploy)

---
module_id: "ad-deploy"
module_name: "배포 관리"
module_name_en: "Deployment Management"
source_controller: "DeDeployController.java"
status: refined
confidence: 93%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
시스템 배포 및 버전 관리를 수행한다.

### 1.2 주요 기능
- 배포 로그인/메인
- 배포 버전 CRUD
- 배포 파일 업로드/다운로드
- 버전 업데이트

---

## 2. 기능 요구사항 (G-SFR-DE-*)

### 2.1 배포 로그인/메인

🟢 **[G-SFR-DE-001]** MVP _(confidence: 95%)_
WHEN 관리자가 배포 시스템에 로그인하면 (`login`)
THE SYSTEM **MUST** 배포 관리자 인증을 수행해야 한다

🟢 **[G-SFR-DE-002]** MVP _(confidence: 95%)_
WHEN 관리자가 배포 메인에 접근하면 (`main`)
THE SYSTEM **MUST** 배포 현황 대시보드를 표시해야 한다
- 현재 버전 정보
- 배포 이력

### 2.2 배포 버전 관리

🟢 **[G-SFR-DE-010]** MVP _(confidence: 95%)_
WHEN 관리자가 배포 등록 화면에 접근하면 (`insertPage`)
THE SYSTEM **MUST** 배포 등록 폼을 표시해야 한다

🟢 **[G-SFR-DE-011]** MVP _(confidence: 95%)_
WHEN 관리자가 배포를 등록하면 (`insert`)
THE SYSTEM **MUST** 다음 정보를 입력받아야 한다:
- 버전 번호 (필수)
- 배포 설명 (필수)
- 배포 파일 (필수)

🟢 **[G-SFR-DE-012]** MVP _(confidence: 95%)_
WHEN 관리자가 배포 수정 화면에 접근하면 (`updatePage`)
THE SYSTEM **MUST** 배포 수정 폼을 표시해야 한다

🟢 **[G-SFR-DE-013]** MVP _(confidence: 95%)_
WHEN 관리자가 배포를 삭제하면 (`delete`)
THE SYSTEM **MUST** 해당 배포 정보를 삭제해야 한다

### 2.3 배포 파일 관리

🟢 **[G-SFR-DE-020]** MVP _(confidence: 95%)_
WHEN 관리자가 배포 파일을 업로드하면 (`insertDeployFile`)
THE SYSTEM **MUST** 파일을 저장해야 한다

🟢 **[G-SFR-DE-021]** MVP _(confidence: 95%)_
WHEN 관리자가 배포 버전을 업데이트하면 (`updateDeployVer`)
THE SYSTEM **MUST** 버전 정보를 수정해야 한다

🟢 **[G-SFR-DE-022]** MVP _(confidence: 95%)_
WHEN 관리자가 배포 파일을 삭제하면 (`deleteDeployFile`)
THE SYSTEM **MUST** 해당 파일을 삭제해야 한다

🟢 **[G-SFR-DE-023]** MVP _(confidence: 90%)_
WHEN 관리자가 배포 파일 목록을 조회하면 (`fileList`)
THE SYSTEM **MUST** 업로드된 파일 목록을 표시해야 한다

🟢 **[G-SFR-DE-024]** MVP _(confidence: 90%)_
WHEN 관리자가 배포 파일을 다운로드하면 (`fileDownload`)
THE SYSTEM **MUST** 해당 파일을 다운로드해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-DE-*)

🟢 **[G-INR-DE-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| POST | `/deploy/login.do` | 배포 로그인 |
| GET | `/deploy/main.do` | 배포 메인 |
| GET | `/deploy/insertPage.do` | 등록 화면 |
| GET | `/deploy/updatePage.do` | 수정 화면 |
| POST | `/deploy/insert.do` | 배포 등록 |
| POST | `/deploy/delete.do` | 배포 삭제 |
| POST | `/deploy/insertDeployFile.do` | 파일 업로드 |
| POST | `/deploy/updateDeployVer.do` | 버전 업데이트 |
| POST | `/deploy/deleteDeployFile.do` | 파일 삭제 |
| GET | `/deploy/fileList.do` | 파일 목록 |
| GET | `/deploy/fileDownload.do` | 파일 다운로드 |

---

## 4. 데이터 요구사항 (G-DAR-DE-*)

🟢 **[G-DAR-DE-001]** MVP
```yaml
Deploy:
  deploy_id: integer (PK, 배포ID)
  deploy_ver: string (버전번호)
  deploy_dc: text (배포설명)
  deploy_dt: datetime (배포일시)
  deployer_id: string (FK, 배포자ID)
  file_path: string (파일경로)
  creat_dt: datetime (등록일)
```

---

## 5. 보안 요구사항 (G-SER-DE-*)

🟢 **[G-SER-DE-001]** MVP
THE SYSTEM **MUST** 배포 시스템 접근을 인증된 관리자로 제한해야 한다

🟢 **[G-SER-DE-002]** MVP
THE SYSTEM **MUST** 배포 파일 업로드 시 파일 유형을 검증해야 한다

---

## 6. 원본 코드 참조

```
Source: egovframework/nfu/ad/de/DeDeployController.java
Methods: 11
Confidence: 93% (AI refined from 65%)
```
