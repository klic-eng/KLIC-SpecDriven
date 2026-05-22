---
spec_id: "image-server"
phase: "design"
version: "1.0.0"
created_at: "2026-05-21"
---

# image-server: Technical Design

## Tech Stack

- Backend: Rust + Axum
- Frontend: React + Vite
- CSS Framework: shadcn/ui + Tailwind CSS v4
- Database: SQLite (API 키/메타데이터)
- Storage: MinIO (기본) / 로컬 파일시스템 (env var 전환)
- Background Removal: rembg (Python, 별도 Docker 컨테이너)
- Windows Client: Tauri + React
- Architecture: 모놀리식 + Layered (Handler → Service → Repository)

## 아키텍처 개요

```
[브라우저 / React + Vite]
         │ HTTP
         ▼
[Axum API 서버 :3000]
  ├─ Handler Layer (routes/)
  ├─ Service Layer (services/)
  │   ├─ UploadService
  │   ├─ ImageService (리사이즈/WebP via `image` crate)
  │   ├─ RembgClient (HTTP → rembg 컨테이너)
  │   └─ ApiKeyService
  └─ Repository Layer (repositories/)
      ├─ StorageBackend trait
      │   ├─ MinioBackend
      │   └─ LocalBackend
      └─ SqliteRepo (api_keys, uploads)

[MinIO :9000/:9001]   [rembg :7000]   [SQLite]
```

## Docker Compose 구성

```yaml
services:
  api:     # Rust + Axum (포트 3000)
  minio:   # MinIO (포트 9000 API / 9001 웹 콘솔)
  rembg:   # Python rembg HTTP 서버 (포트 7000)
```

## API 엔드포인트

| Method | Path | 인증 | 설명 |
|--------|------|------|------|
| POST | /upload | API 키 | 이미지 업로드 → URL 반환 |
| GET | /:hash | 없음 | 원본 이미지 서빙 |
| GET | /:hash?w=&h= | 없음 | 리사이즈 서빙 |
| POST | /:hash/remove-bg | API 키 | 배경제거 → 새 URL 반환 |
| DELETE | /:hash | API 키 | 이미지 삭제 |
| POST | /admin/keys | ADMIN_SECRET | API 키 발급 |
| GET | /admin/keys | ADMIN_SECRET | API 키 목록 |
| DELETE | /admin/keys/:id | ADMIN_SECRET | API 키 삭제 |

## SQLite 스키마

```sql
CREATE TABLE api_keys (
  id       TEXT PRIMARY KEY,
  name     TEXT NOT NULL,
  key_hash TEXT NOT NULL UNIQUE,  -- SHA-256
  created_at INTEGER NOT NULL,
  is_active INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE uploads (
  id         TEXT PRIMARY KEY,  -- 파일 해시 (SHA-256)
  filename   TEXT NOT NULL,
  mime_type  TEXT NOT NULL,
  size_bytes INTEGER NOT NULL,
  key_id     TEXT REFERENCES api_keys(id),
  created_at INTEGER NOT NULL
);
```

## 환경변수

| 변수 | 기본값 | 설명 |
|------|--------|------|
| `STORAGE_BACKEND` | `minio` | `minio` 또는 `local` |
| `MINIO_ENDPOINT` | `http://minio:9000` | MinIO 엔드포인트 |
| `MINIO_BUCKET` | `images` | 버킷 이름 |
| `MINIO_ACCESS_KEY` | — | MinIO 접근 키 |
| `MINIO_SECRET_KEY` | — | MinIO 시크릿 |
| `DATA_DIR` | `/data/images` | 로컬 스토리지 경로 |
| `REMBG_URL` | `http://rembg:7000` | rembg 서비스 URL |
| `ADMIN_SECRET` | — | 관리자 엔드포인트 시크릿 |
| `DATABASE_URL` | `sqlite:///data/db.sqlite` | SQLite 경로 |
| `PUBLIC_URL` | — | 반환 URL 베이스 (예: `https://img.example.com`) |

## 윈도우 클라이언트 (Tauri)

```
[시스템 트레이 아이콘]
         │ 클릭
         ▼
[드롭존 오버레이 - 화면 하단 고정]
┌──────────────────────────────┐
│  🖼️  이미지를 여기에 드롭    │  ← 반투명, 항상 최상위(AOT)
│  ─────────────────────────   │
│  [썸네일] url... 📋          │  ← 최근 업로드 3건
│  [썸네일] url... 📋          │
│  [썸네일] url... 📋          │
└──────────────────────────────┘
```

**설정 파일** (`%APPDATA%/image-uploader/config.json`):
```json
{
  "server_url": "https://img.example.com",
  "api_key": "sk-...",
  "overlay_opacity": 0.85
}
```

## StorageBackend trait

```rust
#[async_trait]
pub trait StorageBackend: Send + Sync {
    async fn put(&self, hash: &str, data: Bytes, mime: &str) -> Result<String>;
    async fn get(&self, hash: &str) -> Result<Bytes>;
    async fn delete(&self, hash: &str) -> Result<()>;
    fn public_url(&self, hash: &str) -> String;
}
```
