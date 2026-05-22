---
name: glossary
type: glossary
consult_when: 스펙 작성, 코드 생성, 코드 리뷰, 브레인스토밍 시
---

# 용어사전

## 용어

<!-- 용어 형식:
**용어명**:
정의.
_금지_: 혼란을 주는 동의어
-->

**이미지 서버 (Image Server)**:
Rust + Axum 백엔드, React + Vite 프론트엔드, MinIO/로컬 파일시스템 스토리지로 구성된 사내 이미지 호스팅 서비스. 업로드, URL 반환, 리사이즈/WebP 변환, 배경제거(rembg), API 키 인증을 제공한다. Docker Compose로 배포.
_금지_: CDN, 오브젝트 스토리지 (MinIO는 스토리지 백엔드일 뿐, 서비스 이름은 이미지 서버)

**API 키 (API Key)**:
관리자가 사용자별로 발급하는 인증 토큰. `X-API-Key` 헤더로 전달. SQLite에 저장.
_금지_: JWT, 토큰 (이 서비스에서 인증은 API 키만 사용)

## 관계

## 혼란 기록
