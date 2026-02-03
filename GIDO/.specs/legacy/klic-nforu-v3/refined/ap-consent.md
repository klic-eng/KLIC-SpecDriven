# 동의/의견 관리 (CsCsnst)

---
module_id: "ap-consent"
module_name: "동의/의견 관리"
module_name_en: "Consent & Opinion Management"
source_controller: "CsCsnstController.java"
status: refined
confidence: 91%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
사용자 동의 정보 및 의견을 수집하고 관리한다.

### 1.2 주요 기능
- 동의 정보 등록
- 동의 목록 조회
- 의견 목록 조회

---

## 2. 기능 요구사항 (G-SFR-CS-*)

### 2.1 동의 정보 등록

🟢 **[G-SFR-CS-001]** MVP _(confidence: 95%)_
WHEN 사용자가 동의 정보 등록을 요청하면 (`insertCsnstInfo`)
THE SYSTEM **MUST** 동의 정보를 저장해야 한다
- 동의 유형
- 동의 일시
- 동의자 정보

### 2.2 동의 목록 조회

🟢 **[G-SFR-CS-010]** MVP _(confidence: 95%)_
WHEN 관리자가 동의 목록을 조회하면 (`selectCsnstList`)
THE SYSTEM **MUST** 동의 목록을 표시해야 한다
- 표시 항목: 동의자, 동의유형, 동의일시, 상태

🟢 **[G-SFR-CS-011]** MVP _(confidence: 90%)_
WHEN 서브메뉴별 동의 목록을 조회하면 (`selectCsnstSmList`)
THE SYSTEM **MUST** 해당 분류의 동의 목록을 표시해야 한다

### 2.3 의견 목록 조회

🔵 **[G-SFR-CS-020]** Core _(confidence: 88%)_
WHEN 관리자가 의견 목록을 조회하면 (`selectOpinionList`)
THE SYSTEM **SHOULD** 수집된 의견 목록을 표시해야 한다
- 표시 항목: 의견내용, 작성자, 작성일

---

## 3. 인터페이스 요구사항 (G-INR-CS-*)

🟢 **[G-INR-CS-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| POST | `/{ctx}/cs/csnst/insertCsnstInfo.do` | 동의 등록 |
| GET | `/apple/cs/csnst/selectCsnstList.do` | 동의 목록 |
| GET | `/apple/cs/csnst/selectCsnstSmList.do` | 서브메뉴 목록 |
| GET | `/apple/cs/csnst/selectOpinionList.do` | 의견 목록 |

---

## 4. 데이터 요구사항 (G-DAR-CS-*)

🟢 **[G-DAR-CS-001]** MVP
```yaml
Consent:
  csnst_id: integer (PK, 동의ID)
  csnst_ty: string (동의유형)
  csnst_cn: text (동의내용)
  csnster_id: string (FK, 동의자ID)
  csnster_nm: string (동의자명)
  csnst_dt: datetime (동의일시)
  sys_id: string (시스템ID)
```

### 4.2 의견 테이블

🔵 **[G-DAR-CS-002]** Core
```yaml
Opinion:
  opinion_id: integer (PK, 의견ID)
  opinion_cn: text (의견내용)
  wrter_id: string (FK, 작성자ID)
  wrter_nm: string (작성자명)
  regist_dt: datetime (등록일)
  sys_id: string (시스템ID)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/ap/cs/web/CsCsnstController.java
Methods: 4
Confidence: 91% (AI refined from 62%)
```
