# 공통 파일 관리 (Common File Management)

---
module_id: "co-file"
module_name: "공통 파일 관리"
module_name_en: "Common File Management"
source_controller: "CommonFileController.java"
status: refined
confidence: 91%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
시스템 전반에서 사용되는 공통 파일 업로드/다운로드/삭제 기능을 제공한다.

### 1.2 주요 기능
- 멀티 파일 업로드 (Drag & Drop 지원)
- 단일 파일 업로드 (공통 기능용)
- 파일 다운로드
- 파일 삭제

---

## 2. 기능 요구사항 (G-SFR-CF-*)

### 2.1 멀티 파일 업로드

🟢 **[G-SFR-CF-001]** MVP _(confidence: 92%)_
WHEN 사용자가 파일 업로드 화면에 접근하면 (`fileUpload`)
THE SYSTEM **MUST** 파일 업로드 인터페이스를 표시해야 한다
- Drag & Drop 지원
- 복수 파일 첨부 가능
- 기존 파일 목록 표시 (fileGrpKey 존재 시)
- 허용 확장자 검증

### 2.2 단일 파일 업로드

🟢 **[G-SFR-CF-010]** MVP _(confidence: 91%)_
WHEN 사용자가 공통 기능 파일 업로드 화면에 접근하면 (`coFileUpload`)
THE SYSTEM **MUST** 단일 파일 업로드 인터페이스를 표시해야 한다
- 첨부파일 1개 제한
- 이미지 파일 전용 옵션 (fileAllowExt=image)
- 기존 파일 정보 표시

### 2.3 파일 삭제

🟢 **[G-SFR-CF-020]** MVP _(confidence: 91%)_
WHEN 사용자가 파일을 삭제하면 (`fileDelete`)
THE SYSTEM **MUST** 파일을 삭제해야 한다
- 물리 파일 삭제
- 파일 관리 테이블 사용여부 'N' 처리

### 2.4 파일 다운로드

🟢 **[G-SFR-CF-030]** MVP _(confidence: 92%)_
WHEN 사용자가 파일을 다운로드하면 (`fileDownload`)
THE SYSTEM **MUST** 파일을 다운로드해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-CF-*)

🟢 **[G-INR-CF-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/common/fileUpload.do` | 멀티 파일 업로드 화면 |
| GET | `/common/coFileUpload.do` | 단일 파일 업로드 화면 |
| POST | `/common/fileDelete.do` | 파일 삭제 |
| GET | `/common/fileDownload.do` | 파일 다운로드 |

---

## 4. 데이터 요구사항 (G-DAR-CF-*)

🟢 **[G-DAR-CF-001]** MVP
```yaml
CommonFile:
  file_sn: integer (PK, 파일순번)
  file_grp_key: string (파일그룹키)
  file_path: string (저장경로)
  ori_file_nm: string (원본파일명)
  save_file_nm: string (저장파일명)
  file_ext: string (확장자)
  file_size: integer (파일크기)
  use_at: string (사용여부: Y/N)
  creat_dt: datetime (등록일)
```

---

## 5. 비기능 요구사항 (G-NFR-CF-*)

🟢 **[G-NFR-CF-001]** MVP
THE SYSTEM **MUST** 파일 확장자를 검증해야 한다
- 허용 확장자: Globals.fileAllowExt
- 이미지 허용 확장자: Globals.imgAllowExt

---

## 6. 원본 코드 참조

```
Source: egovframework/nfu/com/web/CommonFileController.java
Methods: 4
Confidence: 91% (AI refined from 65%)
```
