# 학급홈페이지/채널 관리 (CvClasHmpg)

---
module_id: "co-channel"
module_name: "학급홈페이지/채널 관리"
module_name_en: "Class Homepage Channel Management"
source_controllers:
  - "CvChMangeController.java"
  - "CvChViewController.java"
  - "CvChMberController.java"
  - "CvChCntntsController.java"
status: refined
confidence: 92%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
학급홈페이지(채널)의 전체 라이프사이클을 관리한다. 학급 단위의 미니 홈페이지 생성, 회원 관리, 콘텐츠 관리, 템플릿 관리 등을 포함한다.

### 1.2 주요 기능
- 학급홈페이지 개설/조회/수정
- 학급홈페이지 회원 관리 (가입/승인/권한)
- 게시판 관리 (생성/수정/삭제)
- 콘텐츠 관리 (급훈/학급소개/시간표/투표)
- 템플릿/화면 관리

---

## 2. 기능 요구사항 (G-SFR-CV-*)

### 2.1 학급홈페이지 기본 관리

🟢 **[G-SFR-CV-001]** MVP _(confidence: 95%)_
WHEN 사용자가 학급홈페이지 목록을 조회하면 (`selectChViewList`)
THE SYSTEM **MUST** 연도별 학급홈페이지 목록을 표시해야 한다
- 년도별 필터링
- 개설 권한 확인 (교사 이상)

🟢 **[G-SFR-CV-002]** MVP _(confidence: 95%)_
WHEN 사용자가 학급홈페이지 개설을 신청하면 (`insertClasHmpgPage`, `insertCvClasHmpgInfo`)
THE SYSTEM **MUST** 다음 정보를 입력받아야 한다:
- 학년/반 선택 또는 직접입력
- 홈페이지명
- 템플릿 선택
- 홈페이지 타입 (H: 홈페이지, L: 링크)

🟢 **[G-SFR-CV-003]** MVP _(confidence: 95%)_
WHEN 사용자가 학급홈페이지에 접속하면 (`selectCvHmpgInfo`)
THE SYSTEM **MUST** 학급홈페이지 메인을 표시해야 한다
- 세션에 학급홈페이지 정보 저장
- 회원 여부 및 권한 확인
- 미니리스트 게시판 표시

🟢 **[G-SFR-CV-010]** MVP _(confidence: 92%)_
WHEN 관리자가 학급홈페이지 기본정보를 조회하면 (`selectChInfo`)
THE SYSTEM **MUST** 학급홈페이지 정보를 표시해야 한다
- 학년코드, 템플릿 목록 제공

🟢 **[G-SFR-CV-011]** MVP _(confidence: 92%)_
WHEN 관리자가 학급홈페이지 기본정보를 수정하면 (`updateChBaseInfo`)
THE SYSTEM **MUST** 수정된 정보를 저장해야 한다
- 홈페이지 타입별 처리 (링크/홈페이지)
- 학급 직접입력 시 학급관리 등록

### 2.2 학급홈페이지 운영 관리

🔵 **[G-SFR-CV-020]** Core _(confidence: 88%)_
WHEN 관리자가 운영관리 화면에 접근하면 (`selectChOperPage`)
THE SYSTEM **SHOULD** 운영관리 화면을 표시해야 한다

🔵 **[G-SFR-CV-021]** Core _(confidence: 88%)_
WHEN 관리자가 운영여부를 수정하면 (`updateChOperAt`)
THE SYSTEM **SHOULD** 운영 상태를 변경해야 한다
- 운영여부: Y/N/I(초기화)

### 2.3 화면/템플릿 관리

🟢 **[G-SFR-CV-030]** MVP _(confidence: 92%)_
WHEN 관리자가 화면관리를 조회하면 (`selectChScrinInfo`)
THE SYSTEM **MUST** 화면 설정 정보를 표시해야 한다
- 게시판 목록
- 템플릿 목록
- 메인이미지 정보

🔵 **[G-SFR-CV-031]** Core _(confidence: 88%)_
WHEN 관리자가 템플릿을 수정하면 (`updateChTmplatInfo`)
THE SYSTEM **SHOULD** 템플릿을 변경해야 한다

🔵 **[G-SFR-CV-032]** Core _(confidence: 88%)_
WHEN 관리자가 메인이미지를 수정하면 (`updateChImgInfo`)
THE SYSTEM **SHOULD** 메인이미지를 업로드/변경해야 한다

🔵 **[G-SFR-CV-033]** Core _(confidence: 85%)_
WHEN 관리자가 메인이미지를 삭제하면 (`deleteChImgInfo`)
THE SYSTEM **SHOULD** 메인이미지를 삭제해야 한다

🔵 **[G-SFR-CV-034]** Core _(confidence: 85%)_
WHEN 관리자가 게시판 위치를 수정하면 (`updateChBbsLoInfo`)
THE SYSTEM **SHOULD** 미니리스트 위치를 설정해야 한다

---

## 3. 회원 관리 요구사항 (G-SFR-CM-*)

🟢 **[G-SFR-CM-001]** MVP _(confidence: 95%)_
WHEN 관리자가 회원목록을 조회하면 (`selectChMberList`)
THE SYSTEM **MUST** 학급홈페이지 회원 목록을 표시해야 한다
- 페이징 처리
- 승인여부 표시

🟢 **[G-SFR-CM-002]** MVP _(confidence: 92%)_
WHEN 관리자가 회원정보를 조회하면 (`selectChMberInfo`)
THE SYSTEM **MUST** 회원 상세 정보를 표시해야 한다

🟢 **[G-SFR-CM-010]** MVP _(confidence: 95%)_
WHEN 사용자가 가입신청을 하면 (`insertChMberInfo`)
THE SYSTEM **MUST** 가입 신청을 접수해야 한다
- 중복 가입 확인
- 승인여부: N (대기)

🔵 **[G-SFR-CM-011]** Core _(confidence: 88%)_
WHEN 관리자가 학생을 가입시키면 (`insertClasMberInfo`)
THE SYSTEM **SHOULD** 자동 승인 처리해야 한다

🟢 **[G-SFR-CM-020]** MVP _(confidence: 95%)_
WHEN 관리자가 승인여부를 수정하면 (`updateChmConfmAtInfo`)
THE SYSTEM **MUST** 회원 승인 상태를 변경해야 한다

🔵 **[G-SFR-CM-021]** Core _(confidence: 88%)_
WHEN 관리자가 가입을 거부하면 (`deleteChMberInfo`)
THE SYSTEM **SHOULD** 회원 정보를 삭제해야 한다

### 3.1 권한 관리

🔵 **[G-SFR-CM-030]** Core _(confidence: 88%)_
WHEN 관리자가 권한관리를 조회하면 (`selectChAuthorInfo`)
THE SYSTEM **SHOULD** 회원별 권한을 표시해야 한다
- 학급홈페이지 권한 타입 (0: 관리자)

🔵 **[G-SFR-CM-031]** Core _(confidence: 88%)_
WHEN 관리자가 권한을 부여하면 (`updateChAuthorInfo`)
THE SYSTEM **SHOULD** 회원 권한을 변경해야 한다

🔵 **[G-SFR-CM-032]** Core _(confidence: 85%)_
WHEN 관리자 중복을 검사하면 (`selectChAdminInfo`)
THE SYSTEM **SHOULD** 관리자 존재 여부를 반환해야 한다

---

## 4. 게시판 관리 요구사항 (G-SFR-CB-*)

🟢 **[G-SFR-CB-001]** MVP _(confidence: 95%)_
WHEN 관리자가 게시판 목록을 조회하면 (`selectChBbsList`)
THE SYSTEM **MUST** 학급홈페이지 게시판 목록을 표시해야 한다

🟢 **[G-SFR-CB-002]** MVP _(confidence: 92%)_
WHEN 관리자가 게시판을 조회하면 (`selectChBbsInfo`)
THE SYSTEM **MUST** 게시판 상세 정보와 권한을 표시해야 한다

🟢 **[G-SFR-CB-010]** MVP _(confidence: 95%)_
WHEN 관리자가 게시판 등록 화면에 접근하면 (`insertChBbsPage`)
THE SYSTEM **MUST** 게시판 등록 폼을 표시해야 한다

🟢 **[G-SFR-CB-011]** MVP _(confidence: 95%)_
WHEN 관리자가 게시판을 등록하면 (`insertChBbsInfo`)
THE SYSTEM **MUST** 게시판을 생성해야 한다
- 게시판 기본 정보 등록
- 게시판 권한 설정 (쓰기/읽기/답변/비밀/프린트)

🟢 **[G-SFR-CB-020]** MVP _(confidence: 95%)_
WHEN 관리자가 게시판 수정 화면에 접근하면 (`updateChBbsPage`)
THE SYSTEM **MUST** 게시판 수정 폼을 표시해야 한다

🟢 **[G-SFR-CB-021]** MVP _(confidence: 95%)_
WHEN 관리자가 게시판을 수정하면 (`updateChBbsInfo`)
THE SYSTEM **MUST** 게시판 정보를 수정해야 한다

🟢 **[G-SFR-CB-022]** MVP _(confidence: 92%)_
WHEN 관리자가 게시판을 삭제하면 (`deleteChBbsInfo`)
THE SYSTEM **MUST** 게시판을 삭제해야 한다

---

## 5. 콘텐츠 관리 요구사항 (G-SFR-CC-*)

### 5.1 급훈/학급소개

🔵 **[G-SFR-CC-001]** Core _(confidence: 88%)_
WHEN 관리자가 급훈/학급소개를 조회하면 (`selectChIrInfo`)
THE SYSTEM **SHOULD** 급훈과 학급소개를 표시해야 한다

🔵 **[G-SFR-CC-002]** Core _(confidence: 85%)_
WHEN 사용자가 급훈/학급소개 뷰를 조회하면 (`selectChIrView`)
THE SYSTEM **SHOULD** 급훈과 학급소개를 표시해야 한다

🔵 **[G-SFR-CC-003]** Core _(confidence: 88%)_
WHEN 관리자가 급훈/학급소개를 수정하면 (`updateChIrInfo`)
THE SYSTEM **SHOULD** 급훈과 학급소개를 저장해야 한다

### 5.2 시간표

🔵 **[G-SFR-CC-010]** Core _(confidence: 88%)_
WHEN 관리자가 시간표를 조회하면 (`selectChSchdulInfo`)
THE SYSTEM **SHOULD** 시간표 목록을 표시해야 한다

🔵 **[G-SFR-CC-011]** Core _(confidence: 85%)_
WHEN 사용자가 시간표 뷰를 조회하면 (`selectChSchdulView`)
THE SYSTEM **SHOULD** 시간표를 표시해야 한다

🔵 **[G-SFR-CC-012]** Core _(confidence: 88%)_
WHEN 관리자가 시간표를 등록하면 (`insertChSchdulInfo`)
THE SYSTEM **SHOULD** 시간표를 저장해야 한다
- 교시별 시간 및 요일별 과목

🔵 **[G-SFR-CC-013]** Core _(confidence: 88%)_
WHEN 관리자가 시간표를 수정하면 (`updateChSchdulInfo`)
THE SYSTEM **SHOULD** 시간표를 수정해야 한다

🔵 **[G-SFR-CC-014]** Core _(confidence: 88%)_
WHEN 관리자가 시간표를 삭제하면 (`deleteChSchdulInfo`)
THE SYSTEM **SHOULD** 시간표를 삭제해야 한다

### 5.3 투표

🔵 **[G-SFR-CC-020]** Core _(confidence: 88%)_
WHEN 관리자가 투표를 조회하면 (`selectChVoteInfo`)
THE SYSTEM **SHOULD** 투표 정보와 결과를 표시해야 한다

🔵 **[G-SFR-CC-021]** Core _(confidence: 85%)_
WHEN 사용자가 투표 뷰를 조회하면 (`selectChVoteView`)
THE SYSTEM **SHOULD** 투표 현황을 표시해야 한다

🔵 **[G-SFR-CC-022]** Core _(confidence: 88%)_
WHEN 관리자가 투표를 등록/수정하면 (`updateChVote`)
THE SYSTEM **SHOULD** 투표를 저장해야 한다
- 투표 항목 설정

🔵 **[G-SFR-CC-023]** Core _(confidence: 88%)_
WHEN 사용자가 투표하면 (`voteCompt`)
THE SYSTEM **SHOULD** 투표를 처리해야 한다
- 회원 자격 확인
- 중복 투표 방지

---

## 6. 인터페이스 요구사항 (G-INR-CV-*)

🟢 **[G-INR-CV-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/{ctx}/cv/clashmpg/selectChViewList.do` | 목록 조회 |
| GET | `/{ctx}/cv/clashmpg/insertClasHmpgPage.do` | 개설 화면 |
| POST | `/{ctx}/cv/clashmpg/insertCvClasHmpgInfo.do` | 개설 등록 |
| GET | `/{ctx}/cv/clashmpg/selectCvHmpgInfo.do` | 메인 접속 |
| GET | `/{ctx}/cv/clashmpg/selectCvHmpgManage.do` | 관리 화면 |
| GET | `/{ctx}/cv/clashmpg/selectChInfo.do` | 기본정보 조회 |
| POST | `/{ctx}/cv/clashmpg/updateChBaseInfo.do` | 기본정보 수정 |
| GET | `/{ctx}/cv/clashmpg/selectChOperPage.do` | 운영관리 |
| POST | `/{ctx}/cv/clashmpg/updateChOperAt.do` | 운영여부 수정 |
| GET | `/{ctx}/cv/clashmpg/selectChScrinInfo.do` | 화면관리 |
| POST | `/{ctx}/cv/clashmpg/updateChTmplatInfo.do` | 템플릿 수정 |
| POST | `/{ctx}/cv/clashmpg/updateChImgInfo.do` | 이미지 수정 |
| POST | `/{ctx}/cv/clashmpg/deleteChImgInfo.do` | 이미지 삭제 |
| POST | `/{ctx}/cv/clashmpg/updateChBbsLoInfo.do` | 게시판위치 수정 |
| GET | `/{ctx}/cv/clashmpg/selectCvClasAjaxList.do` | 반 목록 |
| GET | `/{ctx}/cv/clashmpg/selectCvTmplatView.do` | 템플릿 미리보기 |

🔵 **[G-INR-CV-002]** Core - 회원관리
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/{ctx}/cv/clashmpg/selectChMberList.do` | 회원 목록 |
| GET | `/{ctx}/cv/clashmpg/selectChMberInfo.do` | 회원 조회 |
| POST | `/{ctx}/cv/clashmpg/insertChMberInfo.do` | 가입 신청 |
| POST | `/{ctx}/cv/clashmpg/insertClasMberInfo.do` | 학생 가입 |
| POST | `/{ctx}/cv/clashmpg/updateChmConfmAtInfo.do` | 승인 처리 |
| POST | `/{ctx}/cv/clashmpg/deleteChMberInfo.do` | 가입 거부 |
| GET | `/{ctx}/cv/clashmpg/selectChAuthorInfo.do` | 권한 조회 |
| POST | `/{ctx}/cv/clashmpg/updateChAuthorInfo.do` | 권한 수정 |
| GET | `/{ctx}/cv/clashmpg/selectSrchMberList.do` | 회원 검색 |
| GET | `/{ctx}/cv/clashmpg/selectChAdminInfo.do` | 관리자 확인 |

🔵 **[G-INR-CV-003]** Core - 게시판관리
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/{ctx}/cv/clashmpg/selectChBbsList.do` | 게시판 목록 |
| GET | `/{ctx}/cv/clashmpg/selectChBbsInfo.do` | 게시판 조회 |
| GET | `/{ctx}/cv/clashmpg/insertChBbsPage.do` | 등록 화면 |
| POST | `/{ctx}/cv/clashmpg/insertChBbsInfo.do` | 게시판 등록 |
| GET | `/{ctx}/cv/clashmpg/updateChBbsPage.do` | 수정 화면 |
| POST | `/{ctx}/cv/clashmpg/updateChBbsInfo.do` | 게시판 수정 |
| POST | `/{ctx}/cv/clashmpg/deleteChBbsInfo.do` | 게시판 삭제 |

🔵 **[G-INR-CV-004]** Core - 콘텐츠관리
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/{ctx}/cv/clashmpg/selectChIrInfo.do` | 급훈/소개 관리 |
| GET | `/{ctx}/cv/clashmpg/selectChIrView.do` | 급훈/소개 뷰 |
| POST | `/{ctx}/cv/clashmpg/updateChIrInfo.do` | 급훈/소개 수정 |
| GET | `/{ctx}/cv/clashmpg/selectChSchdulInfo.do` | 시간표 관리 |
| GET | `/{ctx}/cv/clashmpg/selectChSchdulView.do` | 시간표 뷰 |
| POST | `/{ctx}/cv/clashmpg/insertChSchdulInfo.do` | 시간표 등록 |
| POST | `/{ctx}/cv/clashmpg/updateChSchdulInfo.do` | 시간표 수정 |
| POST | `/{ctx}/cv/clashmpg/deleteChSchdulInfo.do` | 시간표 삭제 |
| GET | `/{ctx}/cv/clashmpg/selectChVoteInfo.do` | 투표 관리 |
| GET | `/{ctx}/cv/clashmpg/selectChVoteView.do` | 투표 뷰 |
| POST | `/{ctx}/cv/clashmpg/updateChVote.do` | 투표 등록/수정 |
| POST | `/{ctx}/cv/clashmpg/voteCompt.do` | 투표 하기 |

---

## 7. 데이터 요구사항 (G-DAR-CV-*)

🟢 **[G-DAR-CV-001]** MVP
```yaml
ClasHmpg:
  clas_hmpg_id: integer (PK, 학급홈페이지ID)
  clas_code: string (FK, 학급코드)
  clas_year: string (년도)
  clas_hmpg_nm: string (홈페이지명)
  clas_hmpg_ty: string (타입: H/L)
  clas_hmpg_link: string (링크URL)
  clas_tmplat_id: string (템플릿ID)
  clas_img_id: string (메인이미지ID)
  clas_oper_at: string (운영여부: Y/N/W/I)
  clas_acces_at: string (비회원접속)
  clas_reprsnt: text (급훈)
  clas_intrcn: text (학급소개)
  clas_grade_code: string (학년코드)
  clas_creat_usid: string (생성자ID)
  clas_confm_usid: string (승인자ID)
  clas_confm_dt: datetime (승인일)
```

🔵 **[G-DAR-CV-002]** Core
```yaml
ClasHmpgMber:
  clas_hmpg_id: integer (FK, 학급홈페이지ID)
  clas_mber_id: string (FK, 회원ID)
  clas_author_ty: integer (권한: 0=관리자)
  clas_confm_at: string (승인여부: Y/N)
  clas_confm_usid: string (승인자ID)
  clas_confm_dt: datetime (승인일)
```

🔵 **[G-DAR-CV-003]** Core
```yaml
ClasHmpgBbs:
  clas_hmpg_id: integer (FK, 학급홈페이지ID)
  bbs_id: string (FK, 게시판ID)
  clas_bbs_lo: string (미니리스트 위치: 1/2/3)
```

🔵 **[G-DAR-CV-004]** Core
```yaml
ClasSchdul:
  clas_hmpg_id: integer (FK, 학급홈페이지ID)
  clas_schdul_pd: integer (교시)
  clas_mon_schdul: string (월요일)
  clas_tues_schdul: string (화요일)
  clas_wed_schdul: string (수요일)
  clas_thur_schdul: string (목요일)
  clas_fri_schdul: string (금요일)
  clas_sat_schdul: string (토요일)
  clas_sun_schdul: string (일요일)
  clas_begin_time: string (시작시간)
  clas_end_time: string (종료시간)
```

---

## 8. 보안 요구사항 (G-SER-CV-*)

🟢 **[G-SER-CV-001]** MVP
THE SYSTEM **MUST** 학급홈페이지 관리 접근 시 권한을 검증해야 한다
- 세션 기반 회원 정보 확인
- 학급홈페이지 관리자/회원 권한 체크

🔵 **[G-SER-CV-002]** Core
THE SYSTEM **SHOULD** 개설 권한을 교사 이상으로 제한해야 한다
- 회원 유형 확인 (학생/학부모 제외)

🔵 **[G-SER-CV-003]** Core
THE SYSTEM **SHOULD** XSS 방지를 위해 급훈/학급소개 입력을 필터링해야 한다

---

## 9. 원본 코드 참조

```
Sources:
- egovframework/nfu/co/cv/web/CvChMangeController.java (10 methods)
- egovframework/nfu/co/cv/web/CvChViewController.java (10 methods)
- egovframework/nfu/co/cv/web/CvChMberController.java (11 methods)
- egovframework/nfu/co/cv/web/CvChCntntsController.java (20 methods)
Total Methods: 51
Confidence: 92% (AI refined from 63%)
```
