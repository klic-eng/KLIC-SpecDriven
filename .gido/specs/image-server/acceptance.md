---
spec_id: "image-server"
phase: "acceptance"
tier: "core"
version: "1.0.0"
created_at: "2026-05-21"
---

# image-server: 수용 기준 (Acceptance Criteria)

## 완료 정의 (Definition of Done)

> API 키로 이미지를 업로드하면 즉시 URL이 반환되고, 브라우저에서 리사이즈/WebP/배경제거 URL로 직접 접근 가능하다. 관리자 페이지에서 API 키 발급/삭제가 된다. 윈도우 드롭존 클라이언트에서 이미지를 드롭하면 URL이 클립보드에 복사된다.

---

## AC-001: 기본 업로드 및 서빙
**fulfills:** G-SFR-UPL-001, G-SFR-SERVE-001

- [ ] `curl -H "X-API-Key: <key>" -F "file=@test.jpg" http://localhost:3000/upload` 실행 시 `{"url": "http://.../<hash>"}` 반환
- [ ] 반환된 URL로 브라우저 접근 시 원본 이미지 표시
- [ ] 인증 없이 업로드 시 HTTP 401 반환

## AC-002: 리사이즈
**fulfills:** G-SFR-SERVE-002

- [ ] `GET /:hash?w=300` 요청 시 너비 300px 이미지 반환
- [ ] `GET /:hash?w=300&h=200` 요청 시 300×200 이미지 반환
- [ ] 동일 파라미터 2회 요청 시 두 번째는 캐시에서 반환 (응답 헤더 `X-Cache: HIT`)

## AC-003: WebP 자동 변환
**fulfills:** G-SFR-SERVE-003

- [ ] `Accept: image/webp` 헤더 포함 요청 시 `Content-Type: image/webp` 응답
- [ ] Accept 헤더 없으면 원본 포맷 그대로 반환

## AC-004: 배경제거
**fulfills:** G-SFR-RMBG-001, G-SFR-RMBG-003

- [ ] `POST /:hash/remove-bg` 호출 시 배경 없는 PNG URL 반환
- [ ] rembg 컨테이너 중단 상태에서 요청 시 HTTP 503 반환

## AC-005: API 키 관리
**fulfills:** G-SFR-KEY-001, G-SFR-KEY-002, G-SFR-KEY-003

- [ ] `POST /admin/keys` → API 키 생성 및 반환
- [ ] `GET /admin/keys` → 키 목록 반환 (키 값은 마스킹: `sk-****...****`)
- [ ] `DELETE /admin/keys/:id` 후 해당 키로 업로드 시 HTTP 401

## AC-006: 웹 UI
**fulfills:** G-SFR-UI-001, G-SFR-UI-002

- [ ] 브라우저에서 이미지 파일 드래그&드롭 시 업로드 진행 표시
- [ ] 업로드 완료 후 URL 클립보드 자동 복사 + 토스트 알림 표시

## AC-007: 스토리지 전환
**fulfills:** G-SFR-STOR-001

- [ ] `STORAGE_BACKEND=local`로 실행 시 `DATA_DIR` 하위에 파일 저장
- [ ] `STORAGE_BACKEND=minio`로 실행 시 MinIO 버킷에 파일 저장
- [ ] 두 경우 모두 동일한 URL 포맷으로 접근 가능

## AC-008: 보안
**fulfills:** G-SNR-SEC-001, G-SNR-SEC-002

- [ ] SQLite에 API 키 평문 없음 (SHA-256 해시만 존재)
- [ ] `.php`, `.exe` 등 비이미지 파일 업로드 시 HTTP 415 반환 (매직 바이트 검증)
- [ ] 경로 탐색 공격 (`../../etc/passwd`) 시 HTTP 400 반환

## AC-009: 윈도우 클라이언트
**fulfills:** G-SFR-WIN-001 ~ G-SFR-WIN-006

- [ ] Windows 10/11에서 `.msi` 인스톨러로 설치 가능
- [ ] 설치 후 시스템 트레이 아이콘 표시
- [ ] 트레이 아이콘 클릭 시 드롭존 오버레이 화면 하단에 표시
- [ ] 이미지 파일 드롭 → 업로드 완료 → URL 클립보드 복사 + 시스템 알림
- [ ] 설정 파일에 API 키 / 서버 URL 저장 및 로드

## AC-010: Docker Compose 배포
- [ ] `docker compose up` 단일 명령으로 api + minio + rembg 기동
- [ ] `docker compose up` 후 `http://localhost:3000` 접근 가능
