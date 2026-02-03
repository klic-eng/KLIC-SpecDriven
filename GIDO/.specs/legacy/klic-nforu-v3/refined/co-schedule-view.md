# 일정 뷰 (SvSchedulView)

---
module_id: "co-schedule-view"
module_name: "일정 뷰"
module_name_en: "Schedule View"
source_controller: "SvSchedulViewController.java"
status: refined
confidence: 92%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
학교 일정 정보를 사용자에게 표시한다.

### 1.2 주요 기능
- 일정 캘린더 표시
- 일정 목록 조회
- 위젯용 일정 목록
- 일정 상세 조회

---

## 2. 기능 요구사항 (G-SFR-SV-*)

### 2.1 일정 캘린더

🟢 **[G-SFR-SV-001]** MVP _(confidence: 94%)_
WHEN 사용자가 일정 캘린더를 조회하면 (`schdulCalendarView`)
THE SYSTEM **MUST** 월간 일정 캘린더를 표시해야 한다
- 월/주간/일간 뷰 전환
- 일정 유형별 색상 구분
- 공휴일/휴일 표시

### 2.2 일정 목록

🟢 **[G-SFR-SV-010]** MVP _(confidence: 93%)_
WHEN 사용자가 일정 목록을 조회하면 (`selectSvList`)
THE SYSTEM **MUST** 일정 목록을 표시해야 한다
- 표시 항목: 일자, 일정명, 장소, 시간
- 공휴일 정보 포함
- 날짜 범위 검색
- 일정 유형별 필터

🔵 **[G-SFR-SV-011]** Core _(confidence: 88%)_
WHEN 위젯에서 일정 목록을 요청하면 (`selectWidgSvList`)
THE SYSTEM **SHOULD** 간략한 일정 목록을 반환해야 한다
- 오늘 기준 향후 일정
- 최대 5-10개 표시

🔵 **[G-SFR-SV-012]** Core _(confidence: 87%)_
WHEN 단순 일정 목록을 요청하면 (`selectSimpleSvList`)
THE SYSTEM **SHOULD** 간소화된 일정 목록을 반환해야 한다
- API 연동용 경량 데이터

### 2.3 일정 상세

🟢 **[G-SFR-SV-020]** MVP _(confidence: 93%)_
WHEN 사용자가 일정 상세를 조회하면 (`schdulDetailView`)
THE SYSTEM **MUST** 일정 상세 정보를 표시해야 한다
- 일정명, 일시, 장소
- 상세 내용
- 첨부파일 목록

---

## 3. 인터페이스 요구사항 (G-INR-SV-*)

🟢 **[G-INR-SV-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/{ctx}/sv/schdul/schdulCalendarView.do` | 일정 캘린더 |
| GET | `/{ctx}/sv/schdul/selectSvList.do` | 일정 목록 |
| GET | `/{ctx}/sv/schdul/selectWidgSvList.do` | 위젯 일정 |
| GET | `/{ctx}/sv/schdul/selectSimpleSvList.do` | 단순 목록 |
| GET | `/{ctx}/sv/schdul/schdulDetailView.do` | 일정 상세 |

---

## 4. 데이터 요구사항 (G-DAR-SV-*)

🟢 **[G-DAR-SV-001]** MVP
```yaml
ScheduleView:
  schdul_id: integer (PK, 일정ID)
  schdul_nm: string (일정명)
  schdul_cn: text (일정내용)
  schdul_ty: string (일정유형)
  schdul_bgng_de: date (시작일)
  schdul_end_de: date (종료일)
  schdul_place: string (장소)
  all_day_at: boolean (종일여부)
  atch_file_id: string (FK, 첨부파일ID)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/co/sv/web/SvSchedulViewController.java
Methods: 5
Confidence: 92% (AI refined from 65%)
```
