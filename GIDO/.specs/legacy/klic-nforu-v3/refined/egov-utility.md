# eGov 공통 유틸리티 (eGov Common Utility)

---
module_id: "egov-utility"
module_name: "eGov 공통 유틸리티"
module_name_en: "eGov Common Utility"
source_controller: "EgovComUtlController.java"
status: refined
confidence: 90%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
eGovFrame 기반 공통 유틸리티 기능을 제공한다.

### 1.2 주요 기능
- JSP 페이지 링크 처리
- 클라이언트 사이드 Validation 규칙 제공

---

## 2. 기능 요구사항 (G-SFR-EGV-*)

### 2.1 페이지 링크

🟢 **[G-SFR-EGV-001]** MVP _(confidence: 92%)_
WHEN 시스템이 페이지 링크를 요청하면 (`/EgovPageLink.do`)
THE SYSTEM **MUST** 지정된 JSP 페이지로 이동해야 한다
- 파라미터: link (대상 JSP 경로)
- 파라미터: menuNo (선택, 메뉴 번호)
- 빈 링크 시 에러 페이지 반환
- 메뉴 번호 세션 저장

🟢 **[G-SFR-EGV-002]** MVP _(confidence: 91%)_
WHEN 시스템이 페이지 링크를 요청하면 (`/EgovPageLink.action`)
THE SYSTEM **MUST** 지정된 JSP 페이지로 이동해야 한다
- 파라미터: link (대상 JSP 경로)
- 빈 링크 시 에러 페이지 반환

### 2.2 Validation

🔵 **[G-SFR-EGV-010]** Core _(confidence: 88%)_
WHEN 클라이언트가 Validation 규칙을 요청하면 (`/validator.do`)
THE SYSTEM **SHOULD** Validation JavaScript를 제공해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-EGV-*)

🟢 **[G-INR-EGV-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/EgovPageLink.do` | 페이지 링크 (메뉴 포함) |
| GET | `/EgovPageLink.action` | 페이지 링크 |
| GET | `/validator.do` | Validation 규칙 |

---

## 4. 비기능 요구사항 (G-NFR-EGV-*)

🔵 **[G-NFR-EGV-001]** Core
THE SYSTEM **SHOULD** eGovFrame 표준 패턴을 준수해야 한다
- 공통 서비스 개발팀 표준
- 경량환경 템플릿 버전

---

## 5. 원본 코드 참조

```
Source: egovframework/com/cmm/web/EgovComUtlController.java
Methods: 3
Confidence: 90% (AI refined from 70%)
Note: eGovFrame 기본 유틸리티 컨트롤러
```
