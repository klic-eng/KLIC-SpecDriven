# 콘텐츠 파일 관리 (CfCntntsFile)

---
module_id: "co-contents-file"
module_name: "콘텐츠 파일 관리"
module_name_en: "Contents File Management"
source_controller: "CntntsFileManageController.java"
status: refined
confidence: 90%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
콘텐츠에 첨부된 파일을 관리한다.

### 1.2 주요 기능
- 콘텐츠 파일 목록 조회

---

## 2. 기능 요구사항 (G-SFR-CF-*)

🟢 **[G-SFR-CF-001]** MVP _(confidence: 95%)_
WHEN 관리자가 콘텐츠 파일 목록을 조회하면 (`selectCntntsFileList`)
THE SYSTEM **MUST** 콘텐츠별 첨부파일 목록을 표시해야 한다
- 표시 항목: 파일명, 크기, 유형, 등록일

---

## 3. 인터페이스 요구사항 (G-INR-CF-*)

🟢 **[G-INR-CF-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/cf/cntntsFile/selectCntntsFileList.do` | 파일 목록 |

---

## 4. 원본 코드 참조

```
Source: egovframework/nfu/co/cf/web/CntntsFileManageController.java
Methods: 1
Confidence: 90% (AI refined from 60%)
```
