# 교가 관리 (School Song)

---
module_id: "ss-school-song"
module_name: "교가 관리"
module_name_en: "School Song Management"
source_controller: "SsSchulSongController.java"
status: refined
confidence: 92%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
학교 교가(가사, 악보 이미지, 음원 파일)를 관리한다.

### 1.2 주요 기능
- 교가 CRUD (가사, 이미지, 음원)
- 교가 파일 업로드/다운로드
- 시스템별 교가 조회
- 사용자 뷰 제공

---

## 2. 기능 요구사항 (G-SFR-SS-*)

### 2.1 교가 조회

🟢 **[G-SFR-SS-001]** MVP _(confidence: 93%)_
WHEN 관리자가 교가 목록을 조회하면 (`selectSchulSongList`)
THE SYSTEM **MUST** 교가 목록을 표시해야 한다
- 표시 항목: 학교명, 교가제목, 등록일

🟢 **[G-SFR-SS-002]** MVP _(confidence: 92%)_
WHEN 관리자가 교가 상세를 조회하면 (`selectSchulSongInfo`)
THE SYSTEM **MUST** 교가 상세 정보를 표시해야 한다
- 교가 제목
- 작사/작곡자
- 가사
- 악보 이미지
- 음원 파일

🟢 **[G-SFR-SS-003]** MVP _(confidence: 92%)_
WHEN 사용자가 교가를 조회하면 (`selectSchulSongView`)
THE SYSTEM **MUST** 교가 정보를 표시해야 한다
- 사용자용 뷰 (읽기 전용)

🔵 **[G-SFR-SS-004]** Core _(confidence: 88%)_
WHEN 통합운영자가 시스템별 교가를 조회하면 (`selectSchulSongSmList`)
THE SYSTEM **SHOULD** 전체 시스템 교가 목록을 표시해야 한다

🔵 **[G-SFR-SS-005]** Core _(confidence: 88%)_
WHEN 통합운영자가 검색 건수를 조회하면 (`selectSchulSongSmListCount`)
THE SYSTEM **SHOULD** 검색 조건에 맞는 총 건수를 반환해야 한다

### 2.2 교가 등록

🟢 **[G-SFR-SS-010]** MVP _(confidence: 92%)_
WHEN 관리자가 교가 등록 화면에 접근하면 (`insertSchulSongPage`)
THE SYSTEM **MUST** 등록 폼을 표시해야 한다

🟢 **[G-SFR-SS-011]** MVP _(confidence: 92%)_
WHEN 관리자가 교가를 등록하면 (`insertSchulSong`)
THE SYSTEM **MUST** 다음 정보를 저장해야 한다:
- 교가 제목 (필수)
- 작사자
- 작곡자
- 가사 (텍스트)
- 악보 이미지 파일 (jpg, png, gif)
- 음원 파일 (mp3, wav)

### 2.3 교가 수정/삭제

🟢 **[G-SFR-SS-020]** MVP _(confidence: 92%)_
WHEN 관리자가 교가 수정 화면에 접근하면 (`updateSchulSongPage`)
THE SYSTEM **MUST** 수정 폼을 기존 정보와 함께 표시해야 한다

🟢 **[G-SFR-SS-021]** MVP _(confidence: 91%)_
WHEN 관리자가 교가를 수정하면 (`updateSchulSong`)
THE SYSTEM **MUST** 수정된 정보를 저장해야 한다
- 파일 교체 시 기존 파일 삭제

🟢 **[G-SFR-SS-022]** MVP _(confidence: 91%)_
WHEN 관리자가 교가를 삭제하면 (`deleteSchulSong`)
THE SYSTEM **MUST** 해당 교가와 관련 파일을 삭제해야 한다

### 2.4 파일 관리

🟢 **[G-SFR-SS-030]** MVP _(confidence: 92%)_
WHEN 사용자가 교가 파일을 다운로드하면 (`downloadSchulSongFile`)
THE SYSTEM **MUST** 파일을 다운로드해야 한다
- 악보 이미지 또는 음원 파일

🔵 **[G-SFR-SS-031]** Core _(confidence: 88%)_
WHEN 관리자가 교가 파일을 삭제하면 (`deleteSchulSongFile`)
THE SYSTEM **SHOULD** 해당 파일만 삭제해야 한다
- 교가 정보는 유지

---

## 3. 인터페이스 요구사항 (G-INR-SS-*)

🟢 **[G-INR-SS-001]** MVP

### 3.1 관리자 API

| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/ss/schulsong/selectSchulSongList.do` | 교가 목록 |
| GET | `/apple/ss/schulsong/selectSchulSongSmList.do` | 시스템별 교가 |
| GET | `/apple/ss/schulsong/selectSchulSongSmListCount.do` | 검색 건수 |
| GET | `/apple/ss/schulsong/selectSchulSongInfo.do` | 교가 상세 (관리자) |
| GET | `/apple/ss/schulsong/insertSchulSongPage.do` | 교가 등록 화면 |
| POST | `/apple/ss/schulsong/insertSchulSong.do` | 교가 등록 |
| GET | `/apple/ss/schulsong/updateSchulSongPage.do` | 교가 수정 화면 |
| POST | `/apple/ss/schulsong/updateSchulSong.do` | 교가 수정 |
| POST | `/apple/ss/schulsong/deleteSchulSong.do` | 교가 삭제 |
| POST | `/apple/ss/schulsong/deleteSchulSongFile.do` | 파일 삭제 |

### 3.2 사용자 API

| Method | URL | 설명 |
|--------|-----|------|
| GET | `/{ctx}/ss/schulsong/selectSchulSongView.do` | 교가 조회 (사용자) |
| GET | `/{ctx}/ss/schulsong/downloadSchulSongFile.do` | 파일 다운로드 |

---

## 4. 데이터 요구사항 (G-DAR-SS-*)

🟢 **[G-DAR-SS-001]** MVP
```yaml
SchoolSong:
  schul_song_sn: integer (PK, 교가순번)
  sys_id: string (FK, 시스템ID)
  schul_song_nm: string (교가제목)
  lyricist: string (작사자)
  composer: string (작곡자)
  lyrics: text (가사)
  img_file_path: string (악보이미지경로)
  img_ori_file_nm: string (악보이미지원본파일명)
  img_file_nm: string (악보이미지저장파일명)
  sound_file_path: string (음원파일경로)
  sound_ori_file_nm: string (음원원본파일명)
  sound_file_nm: string (음원저장파일명)
  creat_user_id: string (FK, 등록자ID)
  creat_dt: datetime (등록일)
  updt_user_id: string (FK, 수정자ID)
  updt_dt: datetime (수정일)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/ap/ss/web/SsSchulSongController.java
Methods: 13
Confidence: 92% (AI refined from 64%)
```
