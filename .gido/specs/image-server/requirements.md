---
spec_id: "image-server"
version: "1.0.0"
tier: "core"
status: "draft"
created_at: "2026-05-21"
domain: "IT/Software"
scale: "Small (<10인, 사내)"
architecture: "모놀리식 + Layered (Handler → Service → Repository)"
---

# image-server: 요구사항 명세

> 사내 이미지 호스팅 서비스. 드래그&드롭 업로드, 즉시 URL 반환, 리사이즈/WebP 자동변환, 배경제거(로컬 AI), API 키 인증, 윈도우 드롭존 클라이언트를 제공한다.

## Context

### Current State

- **기존 코드**: 없음 (신규 독립 서비스)
- **인프라**: Docker Compose 기반 사내 서버
- **관련 프로젝트**: GIDO CLI (Rust + Axum 스택 공유)

### Dependencies

- **rembg**: Python 배경제거 컨테이너 (포트 7000)
- **MinIO**: S3 호환 오브젝트 스토리지 (포트 9000/9001)
- **SQLite**: API 키 및 업로드 메타데이터 저장

### Related Files

- `.gido/specs/image-server/design.md` — 아키텍처 상세
- `.gido/specs/image-server/acceptance.md` — 수용 기준
- `.gido/specs/image-server/tasks.md` — 구현 태스크

---

## 결정 근거

| 결정 | 선택 | 근거 |
|------|------|------|
| 백엔드 | Rust + Axum | GIDO 스택 재활용, 단일 바이너리, 외부 런타임 불필요 |
| 스토리지 | MinIO + 로컬 파일시스템 | env var 전환(`STORAGE_BACKEND`), MinIO는 S3 호환 웹 콘솔 포함 |
| 배경제거 | rembg (Python 별도 컨테이너) | 로컬 AI, 외부 API 의존 없음, HTTP로 Rust와 통신 |
| 인증 | API 키 (`X-API-Key` 헤더) | 관리자 수동 발급, SMTP 불필요, SQLite 저장 |
| 프론트엔드 | React + Vite + shadcn/ui + Tailwind v4 | GIDO 웹 대시보드 스택 재활용 |
| 윈도우 클라이언트 | Tauri + React (드롭존 오버레이) | Rust 스택 통일, 바이너리 ~5MB, 클릭 0번 업로드 |
| 용량 제한 | 없음 | 사내 소규모, 디스크 직접 관리 |

---

## 🔵 Core 요구사항

### §1 업로드 (G-SFR-UPL)

**[G-SFR-UPL-001]** 🔵 Core
WHEN 인증된 사용자가 `POST /upload`에 이미지 파일을 전송하면,
시스템은 파일을 스토리지에 저장하고 접근 가능한 URL을 **MUST** 즉시 반환한다.

**[G-SFR-UPL-002]** 🔵 Core
WHEN 업로드 요청에 `X-API-Key` 헤더가 없거나 유효하지 않으면,
시스템은 HTTP 401을 **MUST** 반환한다.

**[G-SFR-UPL-003]** 🔵 Core
시스템은 JPEG, PNG, GIF, WEBP, SVG 형식을 **MUST** 지원한다.

**[G-SFR-UPL-004]** 🔵 Core
시스템은 단일 파일 최대 크기를 `MAX_FILE_SIZE` 환경변수(기본값 100MB)로 **MUST** 제한하며, 초과 시 HTTP 413을 반환한다.

---

### §2 이미지 서빙 (G-SFR-SERVE)

**[G-SFR-SERVE-001]** 🔵 Core
WHEN 사내망 IP에서 `GET /:hash`를 요청하면,
시스템은 원본 이미지를 **MUST** 반환한다. (인증 불필요, 단 사내망 IP 제한)

**[G-SFR-SERVE-001a]** 🔵 Core
WHEN 사내망 외부 IP에서 `GET /:hash`를 요청하면,
시스템은 HTTP 403을 **MUST** 반환한다.

**[G-SFR-SERVE-002]** 🔵 Core
WHEN 사용자가 `GET /:hash?w=<width>&h=<height>`를 요청하면,
시스템은 지정된 크기로 리사이즈된 이미지를 **MUST** 반환한다.

**[G-SFR-SERVE-003]** 🔵 Core
WHEN 요청의 `Accept` 헤더에 `image/webp`가 포함되면,
시스템은 WebP 형식으로 변환하여 **MUST** 반환한다.

**[G-SFR-SERVE-004]** 🔵 Core
시스템은 리사이즈 및 WebP 변환 결과를 캐싱하여 동일 파라미터 재요청 시 변환 없이 **SHOULD** 반환한다.

---

### §3 배경제거 (G-SFR-RMBG)

**[G-SFR-RMBG-001]** 🔵 Core
WHEN 인증된 사용자가 `POST /:hash/remove-bg`를 요청하면,
시스템은 rembg 컨테이너에 처리를 위임하고 배경이 제거된 PNG 이미지의 새 URL을 **MUST** 반환한다.

**[G-SFR-RMBG-002]** 🔵 Core
시스템은 배경제거 처리 중 진행 상태를 HTTP SSE(Server-Sent Events)로 **SHOULD** 전달한다.

**[G-SFR-RMBG-003]** 🔵 Core
WHEN rembg 컨테이너가 응답하지 않으면,
시스템은 HTTP 503과 함께 "배경제거 서비스 일시 중단" 메시지를 **MUST** 반환한다.

---

### §4 API 키 관리 (G-SFR-KEY)

**[G-SFR-KEY-001]** 🔵 Core
WHEN 관리자가 `POST /admin/keys`를 요청하면,
시스템은 사용자 이름과 함께 고유한 API 키를 **MUST** 생성하고 SQLite에 저장한다.

**[G-SFR-KEY-002]** 🔵 Core
시스템은 `GET /admin/keys`로 모든 API 키 목록(키 값 마스킹)을 **MUST** 반환한다.

**[G-SFR-KEY-003]** 🔵 Core
WHEN 관리자가 `DELETE /admin/keys/:id`를 요청하면,
시스템은 해당 API 키를 즉시 비활성화하여 이후 요청이 모두 401을 **MUST** 반환하게 한다.

**[G-SFR-KEY-004]** 🔵 Core
관리자 엔드포인트는 별도 관리자 시크릿(`ADMIN_SECRET` 환경변수)으로 **MUST** 보호된다.

---

### §5 웹 UI (G-SFR-UI)

**[G-SFR-UI-001]** 🔵 Core
시스템은 드래그&드롭 업로드를 지원하는 웹 인터페이스를 **MUST** 제공한다.

**[G-SFR-UI-002]** 🔵 Core
WHEN 업로드가 완료되면,
시스템은 URL을 클립보드에 자동 복사하고 토스트 알림을 **MUST** 표시한다.

**[G-SFR-UI-003]** 🔵 Core
시스템은 API 키별 업로드 이력(URL, 썸네일, 업로드 시각, 복사 버튼)을 **MUST** 표시한다.

---

### §6 윈도우 드롭존 클라이언트 (G-SFR-WIN)

**[G-SFR-WIN-001]** 🔵 Core
시스템은 Windows 10/11에서 동작하는 Tauri 기반 데스크탑 클라이언트를 **MUST** 제공한다.

**[G-SFR-WIN-002]** 🔵 Core
시스템은 화면 하단에 항상 최상위로 표시되는 반투명 드롭존 오버레이를 **MUST** 제공한다.

**[G-SFR-WIN-003]** 🔵 Core
WHEN 사용자가 이미지 파일을 드롭존 오버레이에 드래그&드롭하면,
시스템은 자동으로 업로드하고 URL을 클립보드에 **MUST** 복사한다.

**[G-SFR-WIN-004]** 🔵 Core
WHEN 업로드가 완료되면,
시스템은 윈도우 시스템 알림(Toast Notification)으로 URL을 **MUST** 표시한다.

**[G-SFR-WIN-005]** 🔵 Core
시스템은 시스템 트레이 아이콘을 통해 드롭존 오버레이 표시/숨김을 **MUST** 지원한다.

**[G-SFR-WIN-006]** 🔵 Core
클라이언트는 API 키와 서버 URL을 설정 파일에 **MUST** 저장한다.

**[G-SFR-WIN-007]** 🔵 Core
드롭존 오버레이는 최근 업로드 3건의 썸네일과 URL 복사 버튼을 **SHOULD** 표시한다.

**[G-SFR-WIN-008]** 🔵 Core
WHEN 클라이언트가 시작되면,
시스템은 `GET /api/client/version`으로 최신 버전을 **MUST** 확인하고, 새 버전이 있으면 사용자에게 업데이트 알림을 표시한다.

**[G-SFR-WIN-009]** 🔵 Core
시스템은 `GET /downloads/client/latest` 엔드포인트로 최신 `.msi` 인스톨러를 **MUST** 제공한다.

---

### §7 스토리지 추상화 (G-SFR-STOR)

**[G-SFR-STOR-001]** 🔵 Core
시스템은 `STORAGE_BACKEND=minio` 또는 `STORAGE_BACKEND=local` 환경변수로 스토리지 백엔드를 **MUST** 전환할 수 있다.

**[G-SFR-STOR-002]** 🔵 Core
WHEN `STORAGE_BACKEND=minio`이면,
시스템은 MinIO S3 API를 통해 이미지를 저장하고 서빙한다.

**[G-SFR-STOR-003]** 🔵 Core
WHEN `STORAGE_BACKEND=local`이면,
시스템은 `DATA_DIR` 환경변수가 지정하는 로컬 파일시스템에 이미지를 저장한다.

---

### §8 비기능 요구사항 (G-SNR)

**[G-SNR-OWN-001]** 🔵 Core
WHEN 인증된 사용자가 `DELETE /:hash`를 요청하면,
시스템은 해당 이미지의 `key_id`와 요청자의 API 키가 일치하는지 **MUST** 검증하고, 불일치 시 HTTP 403을 반환한다.

**[G-SNR-DB-001]** 🔵 Core
시스템은 SQLite를 WAL(Write-Ahead Logging) 모드로 **MUST** 운영하여 동시 읽기/쓰기 경합을 방지한다.

**[G-SNR-PERF-001]** 🔵 Core
시스템은 10MB 이하 이미지 업로드에 대해 2초 이내 URL을 **SHOULD** 반환한다.

**[G-SNR-PERF-002]** 🔵 Core
시스템은 원본 이미지 서빙에 대해 500ms 이내 응답을 **SHOULD** 보장한다.

**[G-SNR-SEC-001]** 🔵 Core
API 키는 SHA-256 해시로 SQLite에 **MUST** 저장한다. (평문 저장 금지)

**[G-SNR-SEC-002]** 🔵 Core
시스템은 업로드된 파일의 MIME 타입을 Content-Type 헤더가 아닌 파일 매직 바이트로 **MUST** 검증한다.

---

### §9 헌법 준수 (G-COR-CONST)

**[G-COR-CONST-001]** 🔵 Core
시스템 구현은 K-TDD-001에 따라 프로덕션 코드 전 테스트를 **MUST** 먼저 작성한다.

**[G-COR-CONST-002]** 🔵 Core
시스템은 K-SEC-001에 따라 API 키, 시크릿을 코드에 하드코딩하지 **MUST NOT** 한다.

**[G-COR-CONST-003]** 🔵 Core
시스템은 K-SEC-002에 따라 OWASP Top 10 취약점(경로 탐색, XSS, SQL 인젝션 등)을 **MUST** 방지한다.

---

### §10 GIVEN-WHEN-THEN 시나리오

#### Scenario 1: 이미지 업로드 및 URL 획득

- **Requirement**: [G-SFR-UPL-001]
- **GIVEN**: 유효한 API 키를 보유한 사용자가 있다
- **WHEN**: `POST /upload`에 JPEG 이미지를 전송한다
- **THEN**: HTTP 200과 함께 `{"url": "https://img.example.com/<hash>.jpg"}` 형태의 URL이 즉시 반환된다

#### Scenario 2: 인증 없는 업로드 차단

- **Requirement**: [G-SFR-UPL-002], [G-SNR-SEC-001]
- **GIVEN**: API 키 없이 업로드를 시도하는 사용자가 있다
- **WHEN**: `X-API-Key` 헤더 없이 `POST /upload`를 요청한다
- **THEN**: HTTP 401이 반환되고 파일은 저장되지 않는다

#### Scenario 3: on-demand 리사이즈

- **Requirement**: [G-SFR-SERVE-002]
- **GIVEN**: 이미 업로드된 이미지의 해시 값을 알고 있다
- **WHEN**: `GET /:hash?w=300&h=200`을 요청한다
- **THEN**: 300×200으로 리사이즈된 이미지가 반환된다

#### Scenario 4: 배경제거

- **Requirement**: [G-SFR-RMBG-001]
- **GIVEN**: 유효한 API 키와 업로드된 이미지가 있다
- **WHEN**: `POST /:hash/remove-bg`를 요청한다
- **THEN**: 배경이 제거된 PNG 이미지의 새 URL이 반환된다

#### Scenario 5: 윈도우 클라이언트 드롭 업로드

- **Requirement**: [G-SFR-WIN-003], [G-SFR-WIN-004]
- **GIVEN**: 윈도우 클라이언트가 실행 중이고 API 키가 설정되어 있다
- **WHEN**: 탐색기에서 PNG 파일을 드롭존 오버레이에 드래그&드롭한다
- **THEN**: 자동 업로드 후 URL이 클립보드에 복사되고, 시스템 Toast 알림이 표시된다

#### Scenario 6: rembg 서비스 장애 처리

- **Requirement**: [G-SFR-RMBG-003]
- **GIVEN**: rembg 컨테이너가 중단된 상태다
- **WHEN**: `POST /:hash/remove-bg`를 요청한다
- **THEN**: HTTP 503과 함께 "배경제거 서비스 일시 중단" 메시지가 반환된다
