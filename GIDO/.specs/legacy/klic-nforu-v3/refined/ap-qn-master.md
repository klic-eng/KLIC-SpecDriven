# 설문조사 관리 (Questionnaire Master)

---
module_id: "ap-qn-master"
module_name: "설문조사 관리"
module_name_en: "Questionnaire Management"
source_controller: "QNMasterController.java"
status: refined
confidence: 92%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
설문조사 생성, 응답 수집, 결과 분석 기능을 제공한다.

### 1.2 주요 기능
- 설문 마스터 CRUD (제목, 기간, 공개범위)
- 다양한 문항 유형 지원 (단답형, 장문형, 객관식, 체크박스, 드롭다운, 직선단계, 날짜, 시간)
- 설문 응답 수집 및 저장
- 설문 결과 통계 및 분석
- 결과 엑셀 다운로드
- 관리자/사용자 뷰 분리

---

## 2. 기능 요구사항 (G-SFR-QN-*)

### 2.1 설문 관리 (관리자)

🟢 **[G-SFR-QN-001]** MVP _(confidence: 93%)_
WHEN 관리자가 설문 목록을 조회하면 (`list`)
THE SYSTEM **MUST** 설문 목록을 표시해야 한다
- 상태별 필터: 대기(R)/진행(S)/종료(E)
- 날짜별 상태 자동 변경
- 페이징 처리 (10건)
- 등록권한 확인

🟢 **[G-SFR-QN-002]** MVP _(confidence: 93%)_
WHEN 관리자가 설문 등록 화면에 접근하면 (`insertPage`)
THE SYSTEM **MUST** 등록/수정 폼을 표시해야 한다
- 수정 시 기존 설문 정보 로드
- 문항 목록 및 항목 목록 조회
- 첨부파일 정보 표시

🟢 **[G-SFR-QN-003]** MVP _(confidence: 92%)_
WHEN 관리자가 설문을 저장하면 (`save`)
THE SYSTEM **MUST** 설문 마스터 및 문항을 저장해야 한다
- 입력 항목:
  - 설문명 (필수)
  - 설문내용
  - 시작일/종료일
  - 공개범위 (A: 누구나, 기타: 회원만)
  - 중복응답 허용여부
- 이미지/첨부파일 업로드
- 문항별 항목 저장
- 복사등록 지원 (copyAt=Y)
- 문항변경 시 삭제 후 재입력 (changeAt=Y)

🟢 **[G-SFR-QN-004]** MVP _(confidence: 92%)_
WHEN 관리자가 설문 상세를 조회하면 (`view`)
THE SYSTEM **MUST** 설문 상세 정보를 표시해야 한다
- 설문 기본 정보
- 문항 목록 및 항목
- 첨부파일 목록

### 2.2 문항 유형

🟢 **[G-SFR-QN-010]** MVP _(confidence: 93%)_
WHEN 관리자가 문항을 등록하면
THE SYSTEM **MUST** 다음 문항 유형을 지원해야 한다:

| 유형 | 코드 | 설명 |
|------|------|------|
| 단답형 | shortAnswer | 짧은 텍스트 입력 |
| 장문형 | longAnswer | 긴 텍스트 입력 |
| 객관식 | multiChoice | 단일 선택 (라디오) |
| 체크박스 | checkBox | 복수 선택 (최소/최대 제한) |
| 드롭다운 | dropDown | 콤보박스 선택 |
| 직선단계 | lineStep | 범위 선택 (0~10) |
| 날짜 | date | 년/월/일 선택 |
| 시간 | time | 시/분/AM-PM 선택 |

🔵 **[G-SFR-QN-011]** Core _(confidence: 88%)_
WHEN 관리자가 객관식/체크박스/드롭다운 문항에 항목을 추가하면
THE SYSTEM **SHOULD** 기타 입력 옵션을 지원해야 한다
- 항목명이 비어있으면 "기타(직접입력)" 타입

🔵 **[G-SFR-QN-012]** Core _(confidence: 88%)_
WHEN 관리자가 체크박스 문항을 설정하면
THE SYSTEM **SHOULD** 최소/최대 선택 개수를 설정할 수 있어야 한다

### 2.3 설문 응답 (사용자)

🟢 **[G-SFR-QN-020]** MVP _(confidence: 93%)_
WHEN 사용자가 설문 목록을 조회하면 (`userList`)
THE SYSTEM **MUST** 참여 가능한 설문 목록을 표시해야 한다
- 검색어 필터
- 페이징 처리 (10건)
- 설문ID 암호화 (AES)

🟢 **[G-SFR-QN-021]** MVP _(confidence: 92%)_
WHEN 사용자가 설문에 응답하면 (`userView`, `rspns`)
THE SYSTEM **MUST** 응답 폼을 표시해야 한다
- 공개범위 확인:
  - A(누구나): 비로그인 시 IP로 식별
  - 기타: 로그인 필수
- 이전 응답 정보 표시 (임시저장)
- 세션에 설문ID 저장

🟢 **[G-SFR-QN-022]** MVP _(confidence: 92%)_
WHEN 사용자가 응답을 저장하면 (`resSave`)
THE SYSTEM **MUST** 응답을 저장해야 한다
- 중복응답 처리:
  - 중복허용(Y) + 제출완료(R): 이전 응답 삭제 후 저장
  - 중복불허(N) + 제출완료(R): 저장 거부
  - 임시저장(T): 이전 응답 삭제 후 저장
- 문항 유형별 응답 파싱
- 응답자 테이블 상태 업데이트

🔵 **[G-SFR-QN-023]** Core _(confidence: 88%)_
WHEN 사용자가 임시저장하면
THE SYSTEM **SHOULD** 응답을 임시 상태로 저장해야 한다
- tmprSaveAt=Y: 상태=T (임시)
- tmprSaveAt=N: 상태=R (제출완료)

### 2.4 결과 분석

🟢 **[G-SFR-QN-030]** MVP _(confidence: 92%)_
WHEN 관리자/사용자가 설문 결과를 조회하면 (`result`)
THE SYSTEM **MUST** 통계 정보를 표시해야 한다
- 응답자 수
- 문항별 응답 분포
- 객관식: 항목별 선택 수/비율
- 텍스트: 응답 목록
- 직선단계: 0~10 분포
- 날짜/시간: 동일값 카운트

🔵 **[G-SFR-QN-031]** Core _(confidence: 88%)_
WHEN 관리자가 응답자별 결과 목록을 조회하면 (`resultList`)
THE SYSTEM **SHOULD** 응답자별 결과 목록을 표시해야 한다
- 페이징 처리 (10건)

🔵 **[G-SFR-QN-032]** Core _(confidence: 88%)_
WHEN 관리자가 응답자별 상세를 조회하면 (`resultView`)
THE SYSTEM **SHOULD** 개별 응답 상세를 표시해야 한다
- 문항별 응답 내용

### 2.5 엑셀 다운로드

🔵 **[G-SFR-QN-040]** Core _(confidence: 88%)_
WHEN 관리자가 결과를 엑셀로 다운로드하면 (`resultExcel`)
THE SYSTEM **SHOULD** 엑셀 파일을 제공해야 한다
- 설문명 + 응답자수 표시
- 문항별 시트 구성
- 응답자별 행
- 항목별 컬럼
- 브라우저별 파일명 인코딩 처리

### 2.6 인증/세션

🟢 **[G-SFR-QN-050]** MVP _(confidence: 91%)_
WHEN 사용자가 설문 메인에 접근하면 (`main`)
THE SYSTEM **MUST** 로그인 여부를 확인해야 한다
- 미로그인 시 로그인 페이지로 이동

🔵 **[G-SFR-QN-051]** Core _(confidence: 87%)_
WHEN 사용자가 로그아웃하면 (`logout`)
THE SYSTEM **SHOULD** 세션을 종료해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-QN-*)

🟢 **[G-INR-QN-001]** MVP

### 3.1 관리자 API

| Method | URL | 설명 |
|--------|-----|------|
| GET | `/{ctx}/qn/master/list.do` | 설문 목록 (관리자) |
| GET | `/{ctx}/qn/master/insertPage.do` | 설문 등록/수정 화면 |
| POST | `/{ctx}/qn/master/save.do` | 설문 저장 |
| GET | `/{ctx}/qn/master/view.do` | 설문 상세 |
| GET | `/{ctx}/qn/master/result.do` | 설문 결과 (관리자) |
| GET | `/{ctx}/qn/master/resultList.do` | 응답자별 결과 목록 |
| GET | `/{ctx}/qn/master/resultView.do` | 응답자별 상세 |
| GET | `/{ctx}/qn/master/resultExcel.do` | 결과 엑셀 다운로드 |
| GET | `/{ctx}/qn/master/main.do` | 설문 메인 |
| GET | `/{ctx}/qn/master/logout.do` | 로그아웃 |

### 3.2 사용자 API

| Method | URL | 설명 |
|--------|-----|------|
| GET | `/{ctx}/qn/list.do` | 설문 목록 (사용자) |
| GET | `/{ctx}/qn/rspns.do` | 설문 응답 페이지 |
| POST | `/{ctx}/qn/res/save.do` | 응답 저장 |
| GET | `/{ctx}/qn/result.do` | 설문 결과 (사용자) |

---

## 4. 데이터 요구사항 (G-DAR-QN-*)

🟢 **[G-DAR-QN-001]** MVP
```yaml
QuestionnaireMaster:
  qestnar_master_sn: string (PK, 설문마스터번호)
  sys_id: string (FK, 시스템ID)
  qestnar_nm: string (설문명)
  cn: text (설문내용)
  begin_dt: date (시작일)
  end_dt: date (종료일)
  othbc_at: string (공개범위: A=누구나)
  dplct_rspns_at: string (중복응답: Y/N)
  sttus: string (상태: R=대기/S=진행/E=종료)
  file_id: string (FK, 파일ID)
  atchmnfl_id: string (FK, 첨부파일ID)
  creat_user_seq: integer (FK, 등록자)
  creat_ip: string (등록IP)
  creat_dt: datetime (등록일)
  del_at: string (삭제여부: Y/N)

Question:
  qestn_sn: string (PK, 문항번호)
  qestnar_master_sn: string (FK, 설문마스터번호)
  qestn_nm: text (문항명)
  qestn_type: string (문항유형)
  essntl_rspns_at: string (필수응답: Y/N)
  ord: integer (정렬순서)
  min_chk: integer (최소선택, 체크박스)
  max_chk: integer (최대선택, 체크박스)
  file_path: string (이미지경로)
  ori_file_nm: string (원본파일명)

QuestionItem:
  qesiem_sn: string (PK, 항목번호)
  qestn_sn: string (FK, 문항번호)
  qestnar_master_sn: string (FK, 설문마스터번호)
  qesiem_nm: string (항목명, 비어있으면 기타입력)
  ord: integer (정렬순서)
  scope_begin: integer (직선단계 시작)
  scope_end: integer (직선단계 종료)
  qesiem_nm2: string (직선단계 우측명칭)

Respondent:
  qestnar_master_sn: string (FK, 설문마스터번호)
  mber_seq: string (FK, 회원번호/IP)
  sttus: string (상태: N=접근/T=임시/R=완료)
  creat_dt: datetime (등록일)

Response:
  qestnar_master_sn: string (FK, 설문마스터번호)
  qestn_sn: string (FK, 문항번호)
  qesiem_sn: string (FK, 항목번호)
  mber_seq: string (FK, 회원번호)
  answer_cn: text (응답내용)
  tmpr_save_at: string (임시저장: Y/N)
```

---

## 5. 비기능 요구사항 (G-NFR-QN-*)

🟢 **[G-NFR-QN-001]** MVP
THE SYSTEM **MUST** 설문ID를 AES 암호화하여 전송해야 한다
- 사용자 URL에서 설문ID 노출 방지
- CommonUtil.encryptAes/decryptAes 사용

🔵 **[G-NFR-QN-002]** Core
THE SYSTEM **SHOULD** 설문 상태를 날짜에 따라 자동 변경해야 한다
- 시작일 이전: R (대기)
- 시작일~종료일: S (진행)
- 종료일 이후: E (종료)
- updateSttusR/S/E 쿼리 실행

---

## 6. 원본 코드 참조

```
Source: egovframework/nfu/ap/qn/web/QNMasterController.java
Methods: 13
Confidence: 92% (AI refined from 65%)
```
