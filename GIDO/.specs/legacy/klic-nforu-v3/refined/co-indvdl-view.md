# 개인정보/저작권 뷰 (IvIndvdlView)

---
module_id: "co-indvdl-view"
module_name: "개인정보/저작권 뷰"
module_name_en: "Privacy & Copyright View"
source_controller: "IvIndvdlViewController.java"
status: refined
confidence: 91%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
개인정보처리방침, 저작권정책, 이메일무단수집거부 페이지를 표시한다.

### 1.2 주요 기능
- 개인정보처리방침 표시
- 저작권정책 표시
- 저작권 관련 문서 다운로드
- 이메일무단수집거부 표시

---

## 2. 기능 요구사항 (G-SFR-IV-*)

### 2.1 개인정보처리방침

🟢 **[G-SFR-IV-001]** MVP _(confidence: 93%)_
WHEN 사용자가 개인정보처리방침을 조회하면 (`selectIndvdlView`)
THE SYSTEM **MUST** 개인정보처리방침 내용을 표시해야 한다
- 최신 버전 표시
- 이전 버전 이력 조회 가능

### 2.2 저작권정책

🟢 **[G-SFR-IV-010]** MVP _(confidence: 92%)_
WHEN 사용자가 저작권정책을 조회하면 (`selectCpyrhtView`)
THE SYSTEM **MUST** 저작권정책 내용을 표시해야 한다

🔵 **[G-SFR-IV-011]** Core _(confidence: 88%)_
WHEN 사용자가 저작권 상세정보를 조회하면 (`selectCpyrhtSubView`)
THE SYSTEM **SHOULD** 저작권 세부 내용을 표시해야 한다

### 2.3 저작권 문서 다운로드

🔵 **[G-SFR-IV-020]** Core _(confidence: 88%)_
WHEN 사용자가 저작권 문서를 다운로드하면 (`downloadCpyrhtDocFile`)
THE SYSTEM **SHOULD** 저작권 관련 문서를 다운로드해야 한다

🔵 **[G-SFR-IV-021]** Core _(confidence: 88%)_
WHEN 사용자가 저작권법 문서를 다운로드하면 (`downloadCpyrhtLawFile`)
THE SYSTEM **SHOULD** 저작권법 관련 문서를 다운로드해야 한다

### 2.4 이메일무단수집거부

🟢 **[G-SFR-IV-030]** MVP _(confidence: 92%)_
WHEN 사용자가 이메일무단수집거부 페이지를 조회하면 (`selectEmailView`)
THE SYSTEM **MUST** 이메일무단수집거부 안내를 표시해야 한다
- 법적 근거 표시
- 신고 절차 안내

---

## 3. 인터페이스 요구사항 (G-INR-IV-*)

🟢 **[G-INR-IV-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/{ctx}/iv/indvdl/selectIndvdlView.do` | 개인정보처리방침 |
| GET | `/{ctx}/iv/cpyrht/selectCpyrhtView.do` | 저작권정책 |
| GET | `/{ctx}/iv/cpyrht/selectCpyrhtSubView.do` | 저작권 상세 |
| GET | `/{ctx}/iv/cpyrht/downloadCpyrhtDocFile.do` | 문서 다운로드 |
| GET | `/{ctx}/iv/cpyrht/downloadCpyrhtLawFile.do` | 법률문서 다운로드 |
| GET | `/{ctx}/iv/email/selectEmailView.do` | 이메일무단수집거부 |

---

## 4. 원본 코드 참조

```
Source: egovframework/nfu/co/iv/web/IvIndvdlViewController.java
Methods: 6
Confidence: 91% (AI refined from 60%)
```
