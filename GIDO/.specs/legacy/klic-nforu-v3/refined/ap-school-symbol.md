# 학교상징/교가 관리 (SsSchul)

---
module_id: "ap-school-symbol"
module_name: "학교상징/교가 관리"
module_name_en: "School Symbol & Song Management"
source_controller: "SsSchulSongController.java, SsSchulSymbolController.java"
status: refined
confidence: 92%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
학교의 상징(교표, 교화, 교목 등) 및 교가 정보를 관리한다.

### 1.2 주요 기능
- 학교상징 CRUD (교표, 교화, 교목, 교훈)
- 교가 CRUD (가사, 악보, 음원)
- 파일 업로드/다운로드

### 1.3 컨트롤러 구성
- **SsSchulSongController**: 교가 관리
- **SsSchulSymbolController**: 학교상징 관리

---

## 2. 기능 요구사항 (G-SFR-SS-*)

### 2.1 교가 관리

🟢 **[G-SFR-SS-001]** MVP _(confidence: 95%)_
WHEN 관리자가 교가 정보를 조회하면 (`selectSchulSongInfo`)
THE SYSTEM **MUST** 교가 정보를 표시해야 한다
- 표시 항목: 교가명, 작사/작곡가, 가사, 악보, 음원

🟢 **[G-SFR-SS-002]** MVP _(confidence: 90%)_
WHEN 교가 뷰 화면에 접근하면 (`selectSchulSongView`)
THE SYSTEM **MUST** 교가를 시각적으로 표시해야 한다

🟢 **[G-SFR-SS-003]** MVP _(confidence: 95%)_
WHEN 관리자가 교가 등록 화면에 접근하면 (`insertSchulSongPage`)
THE SYSTEM **MUST** 교가 등록 폼을 표시해야 한다

🟢 **[G-SFR-SS-004]** MVP _(confidence: 95%)_
WHEN 관리자가 교가 수정 화면에 접근하면 (`updateSchulSongPage`)
THE SYSTEM **MUST** 교가 수정 폼을 표시해야 한다

🟢 **[G-SFR-SS-005]** MVP _(confidence: 95%)_
WHEN 관리자가 교가 삭제를 요청하면 (`deleteSchulSong`)
THE SYSTEM **MUST** 해당 교가를 삭제해야 한다

🔵 **[G-SFR-SS-006]** Core _(confidence: 88%)_
WHEN 교가 파일 다운로드를 요청하면 (`downloadSchulSongFile`)
THE SYSTEM **SHOULD** 교가 파일(악보/음원)을 다운로드해야 한다

🔵 **[G-SFR-SS-007]** Core _(confidence: 85%)_
WHEN 관리자가 교가 파일 삭제를 요청하면 (`deleteSchulSongFile`)
THE SYSTEM **SHOULD** 첨부된 파일을 삭제해야 한다

### 2.2 학교상징 관리

🟢 **[G-SFR-SS-010]** MVP _(confidence: 95%)_
WHEN 관리자가 학교상징 등록 화면에 접근하면 (`insertSchulSymbolPage`)
THE SYSTEM **MUST** 상징 등록 폼을 표시해야 한다
- 상징 유형: 교표, 교화, 교목, 교훈

🟢 **[G-SFR-SS-011]** MVP _(confidence: 95%)_
WHEN 관리자가 학교상징 수정 화면에 접근하면 (`updateSchulSymbolPage`)
THE SYSTEM **MUST** 상징 수정 폼을 표시해야 한다

🟢 **[G-SFR-SS-012]** MVP _(confidence: 95%)_
WHEN 관리자가 학교상징 삭제를 요청하면 (`deleteSchulSymbol`)
THE SYSTEM **MUST** 해당 상징을 삭제해야 한다

🔵 **[G-SFR-SS-013]** Core _(confidence: 88%)_
WHEN 학교상징 파일 다운로드를 요청하면 (`downloadSchulSymbolFile`)
THE SYSTEM **SHOULD** 상징 이미지를 다운로드해야 한다

🔵 **[G-SFR-SS-014]** Core _(confidence: 85%)_
WHEN 관리자가 상징 파일 삭제를 요청하면 (`deleteSchulSymbolFile`)
THE SYSTEM **SHOULD** 첨부된 파일을 삭제해야 한다

🔵 **[G-SFR-SS-015]** Core _(confidence: 85%)_
WHEN 상징 템플릿을 조회하면 (`selectSchulSymbolTmplatView`)
THE SYSTEM **SHOULD** 템플릿 미리보기를 표시해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-SS-*)

### 3.1 교가 API

🟢 **[G-INR-SS-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/ss/schulSong/selectSchulSongInfo.do` | 교가 정보 |
| GET | `/{ctx}/ss/schulSong/selectSchulSongView.do` | 교가 뷰 |
| GET | `/apple/ss/schulSong/insertSchulSongPage.do` | 교가 등록 화면 |
| GET | `/apple/ss/schulSong/updateSchulSongPage.do` | 교가 수정 화면 |
| POST | `/apple/ss/schulSong/deleteSchulSong.do` | 교가 삭제 |
| GET | `/{ctx}/ss/schulSong/downloadSchulSongFile.do` | 교가 파일 다운로드 |
| POST | `/apple/ss/schulSong/deleteSchulSongFile.do` | 교가 파일 삭제 |

### 3.2 학교상징 API

🟢 **[G-INR-SS-002]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/ss/schulSymbol/insertSchulSymbolPage.do` | 상징 등록 화면 |
| GET | `/apple/ss/schulSymbol/updateSchulSymbolPage.do` | 상징 수정 화면 |
| POST | `/apple/ss/schulSymbol/deleteSchulSymbol.do` | 상징 삭제 |
| POST | `/apple/ss/schulSymbol/deleteSchulSymbolFile.do` | 상징 파일 삭제 |
| GET | `/apple/ss/schulSymbol/downloadSchulSymbolFile.do` | 상징 파일 다운로드 |
| GET | `/apple/ss/schulSymbol/selectSchulSymbolTmplatView.do` | 템플릿 미리보기 |

---

## 4. 데이터 요구사항 (G-DAR-SS-*)

### 4.1 교가 테이블

🟢 **[G-DAR-SS-001]** MVP
```yaml
SchoolSong:
  schul_song_id: integer (PK, 교가ID)
  song_nm: string (교가명)
  lyricist: string (작사자)
  composer: string (작곡자)
  lyrics: text (가사)
  score_file_id: string (FK, 악보파일ID)
  audio_file_id: string (FK, 음원파일ID)
  sys_id: string (시스템ID)
  creat_dt: datetime (등록일)
```

### 4.2 학교상징 테이블

🟢 **[G-DAR-SS-002]** MVP
```yaml
SchoolSymbol:
  schul_symbol_id: integer (PK, 상징ID)
  symbol_ty: string (상징유형: emblem/flower/tree/motto)
  symbol_nm: string (상징명)
  symbol_dc: text (상징설명)
  symbol_img_id: string (FK, 이미지파일ID)
  sys_id: string (시스템ID)
  creat_dt: datetime (등록일)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/ap/ss/web/*.java
Controllers: 2 (SsSchulSong, SsSchulSymbol)
Methods: 13
Confidence: 92% (AI refined from 63%)
```
