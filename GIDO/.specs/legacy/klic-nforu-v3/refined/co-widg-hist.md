# 위젯 이력 관리 (WhWidgHist)

---
module_id: "co-widg-hist"
module_name: "위젯 이력 관리"
module_name_en: "Widget History Management"
source_controller: "WhWidgHistController.java"
status: refined
confidence: 91%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
위젯 변경 이력 관리 및 백업 복원 기능을 제공한다.

### 1.2 주요 기능
- 위젯 변경 이력 조회
- 백업 미리보기
- 이전 버전 복원

---

## 2. 기능 요구사항 (G-SFR-WH-*)

### 2.1 이력 조회

🟢 **[G-SFR-WH-001]** MVP _(confidence: 92%)_
WHEN 관리자가 위젯 이력을 조회하면 (`selectWidgHistList`)
THE SYSTEM **MUST** 위젯 변경 이력 목록을 표시해야 한다
- 표시 항목: 변경일시, 변경자, 변경유형
- 페이징 처리
- 날짜 범위 검색

### 2.2 백업 미리보기

🔵 **[G-SFR-WH-010]** Core _(confidence: 88%)_
WHEN 관리자가 백업 미리보기를 요청하면 (`selectWidgBakView`)
THE SYSTEM **SHOULD** 해당 시점의 위젯 구성을 표시해야 한다
- 현재 구성과 비교 표시
- 변경된 항목 하이라이트

### 2.3 백업 복원

🟢 **[G-SFR-WH-020]** MVP _(confidence: 90%)_
WHEN 관리자가 백업 복원을 요청하면 (`changeBakWidgHist`)
THE SYSTEM **MUST** 해당 시점의 위젯 구성으로 복원해야 한다
- 복원 전 확인 메시지
- 현재 구성 자동 백업 후 복원

---

## 3. 인터페이스 요구사항 (G-INR-WH-*)

🟢 **[G-INR-WH-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/wh/widgHist/selectWidgHistList.do` | 이력 목록 |
| GET | `/apple/wh/widgHist/selectWidgBakView.do` | 백업 미리보기 |
| POST | `/apple/wh/widgHist/changeBakWidgHist.do` | 백업 복원 |

---

## 4. 데이터 요구사항 (G-DAR-WH-*)

🟢 **[G-DAR-WH-001]** MVP
```yaml
WidgetHistory:
  hist_id: integer (PK, 이력ID)
  widg_id: string (FK, 위젯ID)
  widg_conf: text (위젯구성JSON)
  change_type: string (변경유형: CREATE/UPDATE/DELETE)
  change_user_id: string (FK, 변경자ID)
  change_dt: datetime (변경일시)
  backup_at: boolean (백업여부)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/co/wh/web/WhWidgHistController.java
Methods: 3
Confidence: 91% (AI refined from 62%)
```
