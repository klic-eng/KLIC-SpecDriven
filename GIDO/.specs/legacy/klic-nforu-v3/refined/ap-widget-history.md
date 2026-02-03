# 위젯 이력 관리 - 관리자 (Widget History - Admin)

---
module_id: "ap-widget-history"
module_name: "위젯 이력 관리"
module_name_en: "Widget History Management (Admin)"
source_controller: "WmWidgHistController.java"
status: refined
confidence: 91%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
관리자가 위젯 설정의 백업, 복구, 초기화를 관리한다.

### 1.2 주요 기능
- 위젯 이력 목록 조회
- 위젯 백업 생성
- 위젯 복구 (백업 데이터로 교체)
- 위젯 일괄 초기화

---

## 2. 기능 요구사항 (G-SFR-WMH-*)

### 2.1 위젯 이력 조회

🟢 **[G-SFR-WMH-001]** MVP _(confidence: 92%)_
WHEN 관리자가 위젯 이력 목록을 조회하면 (`selectWidgHistList`)
THE SYSTEM **MUST** 위젯 백업 이력을 표시해야 한다
- 페이징 처리 (20건)
- 날짜 범위 검색 (기본: 이번 달)
- 홈페이지 관리자 권한 필수

### 2.2 위젯 백업

🟢 **[G-SFR-WMH-010]** MVP _(confidence: 91%)_
WHEN 관리자가 위젯 백업을 생성하면 (`insertWidgHist`)
THE SYSTEM **MUST** 현재 위젯 설정을 백업해야 한다
- 위젯 이력 시퀀스 발급
- 위젯 관리 정보 백업
- 위젯 데이터 백업
- 백업 생성자 정보 기록 (ID, 이름, IP, 시간)
- 백업 대상 없으면 'nData' 반환

### 2.3 위젯 복구

🟢 **[G-SFR-WMH-020]** MVP _(confidence: 91%)_
WHEN 관리자가 위젯을 복구하면 (`updateWidgHist`)
THE SYSTEM **MUST** 백업 데이터로 위젯을 복구해야 한다
1. 이력 상태 변경 (복구 대상: Y, 기타: N)
2. 현재 위젯 데이터 삭제
3. 백업 데이터로 위젯 관리 정보 복원
4. 백업 데이터로 위젯 데이터 복원
5. 시스템 정보 최종 수정일 업데이트

### 2.4 위젯 일괄 초기화

🔵 **[G-SFR-WMH-030]** Core _(confidence: 88%)_
WHEN 관리자가 위젯을 일괄 초기화하면 (`deleteAllWidg`)
THE SYSTEM **SHOULD** 모든 위젯을 초기화해야 한다
- 이력 상태 전체 N 처리
- 위젯 데이터 삭제
- 위젯 관리 정보 삭제
- 초기화 대상 없으면 'nData' 반환

---

## 3. 인터페이스 요구사항 (G-INR-WMH-*)

🟢 **[G-INR-WMH-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/wm/widgHist/selectWidgHistList.do` | 위젯 이력 목록 |
| POST | `/apple/wm/widgHist/insertWidgHist.do` | 위젯 백업 생성 |
| POST | `/apple/wm/widgHist/updateWidgHist.do` | 위젯 복구 |
| POST | `/apple/wm/widgHist/deleteAllWidg.do` | 위젯 일괄 초기화 |

---

## 4. 데이터 요구사항 (G-DAR-WMH-*)

🟢 **[G-DAR-WMH-001]** MVP
```yaml
WidgetHistory:
  hist_sn: integer (PK, 이력순번)
  sys_id: string (FK, 시스템ID)
  hist_at: string (복구상태: Y/N)
  creat_id: string (FK, 생성자ID)
  creat_nm: string (생성자명)
  creat_ip: string (생성자IP)
  creat_dt: datetime (생성일시)

WidgetManageHistory:
  hist_sn: integer (FK, 이력순번)
  widg_sn: integer (위젯순번)
  widg_type: string (위젯유형)
  widg_nm: string (위젯명)
  # ... (위젯 관리 정보 백업)

WidgetDataHistory:
  hist_sn: integer (FK, 이력순번)
  widg_sn: integer (FK, 위젯순번)
  # ... (위젯 데이터 백업)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/ap/wm/web/WmWidgHistController.java
Methods: 4
Confidence: 91% (AI refined from 64%)
```
