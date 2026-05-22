---
spec_id: "image-server"
phase: "tasks"
tier: "core"
version: "1.0.0"
created_at: "2026-05-21"
---

# image-server: 구현 태스크

## Phase 1: 프로젝트 셋업

- [ ] **T-001** Rust + Axum 프로젝트 초기화 (`cargo new image-server`)
  - fulfills: G-COR-CONST-001
- [ ] **T-002** Docker Compose 기본 구성 (api + minio + rembg)
  - fulfills: AC-010
- [ ] **T-003** SQLite 스키마 마이그레이션 (`api_keys`, `uploads` 테이블)
  - fulfills: G-SFR-KEY-001
- [ ] **T-004** `StorageBackend` trait + `MinioBackend` / `LocalBackend` 구현
  - fulfills: G-SFR-STOR-001

## Phase 2: 핵심 API

- [ ] **T-005** `POST /upload` 핸들러 + `UploadService` (파일 저장, URL 반환)
  - fulfills: G-SFR-UPL-001, AC-001
- [ ] **T-006** API 키 미들웨어 (`X-API-Key` 헤더 검증, SHA-256 대조)
  - fulfills: G-SFR-UPL-002, G-SNR-SEC-001
- [ ] **T-007** 파일 매직 바이트 MIME 검증
  - fulfills: G-SNR-SEC-002, AC-008
- [ ] **T-008** `GET /:hash` 원본 서빙
  - fulfills: G-SFR-SERVE-001, AC-001
- [ ] **T-009** `GET /:hash?w=&h=` 리사이즈 (`image` crate)
  - fulfills: G-SFR-SERVE-002, AC-002
- [ ] **T-010** WebP 자동 변환 (Accept 헤더 감지)
  - fulfills: G-SFR-SERVE-003, AC-003
- [ ] **T-011** 변환 결과 캐시 (`X-Cache` 헤더)
  - fulfills: G-SFR-SERVE-004, AC-002

## Phase 3: 배경제거

- [ ] **T-012** rembg Python HTTP 서버 컨테이너 구성
  - fulfills: G-SFR-RMBG-001
- [ ] **T-013** `POST /:hash/remove-bg` + `RembgClient` (HTTP 위임)
  - fulfills: G-SFR-RMBG-001, AC-004
- [ ] **T-014** rembg 장애 처리 (HTTP 503 fallback)
  - fulfills: G-SFR-RMBG-003, AC-004

## Phase 4: 관리자 API

- [ ] **T-015** `POST /admin/keys` API 키 발급
  - fulfills: G-SFR-KEY-001, AC-005
- [ ] **T-016** `GET /admin/keys` 목록 (마스킹)
  - fulfills: G-SFR-KEY-002, AC-005
- [ ] **T-017** `DELETE /admin/keys/:id` 비활성화
  - fulfills: G-SFR-KEY-003, AC-005
- [ ] **T-018** `ADMIN_SECRET` 미들웨어
  - fulfills: G-SFR-KEY-004

## Phase 5: 웹 UI

- [ ] **T-019** React + Vite + shadcn/ui + Tailwind v4 프로젝트 셋업
  - fulfills: G-SFR-UI-001
- [ ] **T-020** 드래그&드롭 업로드 컴포넌트 (진행바 포함)
  - fulfills: G-SFR-UI-001, AC-006
- [ ] **T-021** URL 클립보드 복사 + 토스트 알림
  - fulfills: G-SFR-UI-002, AC-006
- [ ] **T-022** 최근 업로드 이력 패널 (썸네일 + 복사 버튼)
  - fulfills: G-SFR-UI-003
- [ ] **T-023** React 빌드 결과 Axum에 정적 파일 서빙으로 임베드
  - fulfills: AC-010

## Phase 6: 윈도우 클라이언트

- [ ] **T-024** Tauri + React 프로젝트 셋업
  - fulfills: G-SFR-WIN-001
- [ ] **T-025** 드롭존 오버레이 윈도우 (화면 하단 고정, AOT, 반투명)
  - fulfills: G-SFR-WIN-002
- [ ] **T-026** 파일 드롭 → 업로드 → 클립보드 복사
  - fulfills: G-SFR-WIN-003, AC-009
- [ ] **T-027** 업로드 완료 시스템 알림 (Windows Toast)
  - fulfills: G-SFR-WIN-004, AC-009
- [ ] **T-028** 시스템 트레이 아이콘 + 오버레이 토글
  - fulfills: G-SFR-WIN-005, AC-009
- [ ] **T-029** 설정 파일 저장/로드 (`%APPDATA%/image-uploader/config.json`)
  - fulfills: G-SFR-WIN-006, AC-009
- [ ] **T-030** 최근 업로드 3건 썸네일 + URL 복사 버튼
  - fulfills: G-SFR-WIN-007
- [ ] **T-031** `.msi` 인스톨러 빌드 (`tauri build`)
  - fulfills: AC-009

## Phase 6b: 인터뷰 반영 수정사항

- [ ] **T-035** `MAX_FILE_SIZE` 환경변수로 업로드 크기 제한 설정화
  - fulfills: G-SFR-UPL-004
- [ ] **T-036** nginx IP 화이트리스트 설정 (사내망 IP 제한, `ALLOWED_CIDR` 환경변수)
  - fulfills: G-SFR-SERVE-001a
- [ ] **T-037** `DELETE /:hash` 소유권 검증 (`key_id` 비교, 403 반환)
  - fulfills: G-SNR-OWN-001
- [ ] **T-038** SQLite WAL 모드 활성화 (`PRAGMA journal_mode=WAL`)
  - fulfills: G-SNR-DB-001
- [ ] **T-039** 업로드 이력 API (`GET /api/uploads`) — API 키별 필터링
  - fulfills: G-SFR-UI-003
- [ ] **T-040** `GET /api/client/version` 엔드포인트 — 최신 클라이언트 버전 반환
  - fulfills: G-SFR-WIN-008
- [ ] **T-041** `GET /downloads/client/latest` 엔드포인트 — `.msi` 파일 서빙
  - fulfills: G-SFR-WIN-009
- [ ] **T-042** Tauri 클라이언트 버전 체크 로직 + 업데이트 알림 UI
  - fulfills: G-SFR-WIN-008

## Phase 7: 검증

- [ ] **T-032** 통합 테스트: 업로드 → 서빙 → 삭제 E2E
  - fulfills: AC-001, AC-007
- [ ] **T-033** 보안 테스트: 경로 탐색, 비이미지 업로드, 인증 우회
  - fulfills: AC-008
- [ ] **T-034** `docker compose up` 배포 검증
  - fulfills: AC-010
