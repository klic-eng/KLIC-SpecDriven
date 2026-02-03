# 메인 페이지 (MAMain)

---
module_id: "co-main"
module_name: "메인 페이지"
module_name_en: "Main Page"
source_controller: "MAMainController.java"
status: refined
confidence: 92%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
홈페이지 메인 페이지 및 서브 페이지를 렌더링한다.

### 1.2 주요 기능
- 메인 페이지 표시
- 서브 페이지 라우팅
- 위젯 관리 페이지

---

## 2. 기능 요구사항 (G-SFR-MA-*)

### 2.1 메인 페이지

🟢 **[G-SFR-MA-001]** MVP _(confidence: 95%)_
WHEN 사용자가 루트 URL에 접근하면 (`nfu.do`, `index.do`)
THE SYSTEM **MUST** 메인 홈페이지로 리다이렉트해야 한다

🟢 **[G-SFR-MA-002]** MVP _(confidence: 95%)_
WHEN 사용자가 홈페이지 메인에 접근하면 (`main.do`)
THE SYSTEM **MUST** 해당 홈페이지의 메인 페이지를 표시해야 한다
- 위젯 기반 레이아웃 적용
- 템플릿에 따른 디자인 적용

🟢 **[G-SFR-MA-003]** MVP _(confidence: 90%)_
WHEN 사용자가 위젯 관리 페이지에 접근하면 (`widgManage.do`)
THE SYSTEM **MUST** 위젯 관리 화면을 표시해야 한다

### 2.2 서브 페이지

🟢 **[G-SFR-MA-010]** MVP _(confidence: 95%)_
WHEN 사용자가 서브 페이지에 접근하면 (`sub.do`)
THE SYSTEM **MUST** 해당 서브 페이지를 표시해야 한다
- 메뉴 구조에 따른 콘텐츠 표시
- 템플릿 적용

---

## 3. 인터페이스 요구사항 (G-INR-MA-*)

🟢 **[G-INR-MA-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/nfu.do` | 루트 리다이렉트 |
| GET | `/index.do` | 인덱스 리다이렉트 |
| GET | `/{ctx}/main.do` | 메인 페이지 |
| GET | `/{ctx}/widgManage.do` | 위젯 관리 |
| GET | `/{ctx}/sub.do` | 서브 페이지 |

---

## 4. 데이터 요구사항 (G-DAR-MA-*)

🟢 **[G-DAR-MA-001]** MVP
THE SYSTEM **MUST** 다음 정보를 메인 페이지에 표시해야 한다:
- 홈페이지 기본 정보 (로고, 사이트명)
- 메뉴 구조
- 위젯 배치 정보
- 배너/팝업 정보

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/co/ma/web/MAMainController.java
Methods: 4
Confidence: 92% (AI refined from 65%)
```
