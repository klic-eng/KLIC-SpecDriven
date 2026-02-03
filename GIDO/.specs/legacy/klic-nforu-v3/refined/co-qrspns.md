# 설문응답 관리 (QrQrspns)

---
module_id: "co-qrspns"
module_name: "설문응답 관리"
module_name_en: "Survey Response Management"
source_controller: "QrQrspnsController.java"
status: refined
confidence: 91%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
설문조사 응답 수집 및 결과 조회를 관리한다.

### 1.2 주요 기능
- 설문응답 목록 조회
- 설문응답 페이지 표시
- 설문응답 등록
- 설문결과 조회
- 설문결과 엑셀 다운로드

---

## 2. 기능 요구사항 (G-SFR-QR-*)

### 2.1 설문응답 목록

🟢 **[G-SFR-QR-001]** MVP _(confidence: 92%)_
WHEN 사용자가 설문응답 목록을 조회하면 (`selectQrspnsList`)
THE SYSTEM **MUST** 참여 가능한 설문 목록을 표시해야 한다
- 표시 항목: 설문제목, 기간, 상태, 참여여부
- 진행중/마감 설문 구분

### 2.2 설문응답 페이지

🟢 **[G-SFR-QR-010]** MVP _(confidence: 93%)_
WHEN 사용자가 설문응답 페이지에 접근하면 (`selectQrspnsPage`)
THE SYSTEM **MUST** 설문 문항을 표시해야 한다
- 문항유형: 단일선택, 다중선택, 점수형, 주관식
- 필수/선택 문항 구분

🔵 **[G-SFR-QR-011]** Core _(confidence: 88%)_
WHEN 비로그인 사용자가 설문에 접근하면
THE SYSTEM **SHOULD** 인증 설정에 따라 접근을 제어해야 한다
- 본인확인: 이름+생년월일 또는 로그인 필수

### 2.3 설문응답 등록

🟢 **[G-SFR-QR-020]** MVP _(confidence: 94%)_
WHEN 사용자가 설문에 응답하면 (`insertQrspnsInfo`)
THE SYSTEM **MUST** 응답을 저장해야 한다
- 단일선택: 하나의 선택항목 저장
- 다중선택: 복수 선택항목 저장
- 점수형: 1-5점 점수 저장
- 주관식: 텍스트 응답 저장

🔵 **[G-SFR-QR-021]** Core _(confidence: 88%)_
WHEN 이미 응답한 사용자가 재응답을 시도하면
THE SYSTEM **SHOULD** 중복 응답을 방지해야 한다
- 설문 설정에 따라 재응답 허용/불허

### 2.4 설문결과 조회

🟢 **[G-SFR-QR-030]** MVP _(confidence: 92%)_
WHEN 설문결과 조회를 요청하면 (`selectQrspnsResult`)
THE SYSTEM **MUST** 설문 통계를 표시해야 한다
- 문항별 응답 분포
- 전체 참여자 수
- 점수형 문항 평균

🔵 **[G-SFR-QR-031]** Core _(confidence: 88%)_
WHEN 설문결과 다운로드를 요청하면 (`downloadResult`)
THE SYSTEM **SHOULD** 엑셀 파일로 제공해야 한다
- 응답자별 상세 데이터
- 통계 요약 시트

---

## 3. 인터페이스 요구사항 (G-INR-QR-*)

🟢 **[G-INR-QR-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/{ctx}/qr/qrspns/selectQrspnsList.do` | 설문 목록 |
| GET | `/{ctx}/qr/qrspns/selectQrspnsPage.do` | 설문 페이지 |
| POST | `/{ctx}/qr/qrspns/insertQrspnsInfo.do` | 응답 등록 |
| GET | `/{ctx}/qr/qrspns/selectQrspnsResult.do` | 결과 조회 |
| GET | `/{ctx}/qr/qrspns/downloadResult.do` | 엑셀 다운로드 |

---

## 4. 데이터 요구사항 (G-DAR-QR-*)

🟢 **[G-DAR-QR-001]** MVP
```yaml
SurveyResponse:
  qrspns_id: integer (PK, 응답ID)
  qestnr_id: string (FK, 설문ID)
  qesitm_id: string (FK, 문항ID)
  itrprte_id: string (FK, 선택항목ID)
  respondent_id: string (FK, 응답자ID)
  respondent_nm: string (응답자명)
  answer_cn: text (주관식응답)
  score: integer (점수)
  creat_dt: datetime (응답일시)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/co/qr/web/QrQrspnsController.java
Methods: 5
Confidence: 91% (AI refined from 62%)
```
