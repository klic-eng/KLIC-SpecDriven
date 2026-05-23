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

**Operator Mode / Developer Mode**:
GIDO 웹의 이중 사용자 모드. Operator는 플랫폼 운영자 관점(집계·KPI·다중 프로젝트 조망), Developer는 개별 작업자 관점(단일 스펙·diff·코드). 동일 IA 위에서 헤더 토글로 즉시 전환되며 위젯 밀도와 표시 정보만 변한다.
_금지_: Admin/User (권한이 아니라 시점의 차이)

**9단계 표준 워크플로우 (9-Stage Workflow)**:
GIDO의 표준 개발 흐름. Brainstorm → Spec New → Validate → Code Create → Analyze Gap → Code Review → Quality Check → Gate Check → Code Ship. Overview 뷰의 중앙 영역에 항상 시각화되며, 각 단계는 클릭 시 드릴다운·호버 시 미니맵을 제공한다.
_금지_: 파이프라인, 빌드 단계 (워크플로우는 스펙 주도 개발 흐름이지 CI 단계가 아님)

**관제센터 (Operations Center) UX**:
한 화면에서 시스템 전체를 조망하는 고밀도 정보 패러다임. KPI · 워크플로우 진행 · AI 엔진 상태 · 프로젝트 분포 · 로그 스트림을 단일 Overview에 통합한다.
_금지_: 일반 대시보드 (관제센터는 실시간 모니터링 + 드릴다운 통합으로 구분)

## 관계

- Operator Mode ↔ 관제센터 UX: Operator 모드의 기본 화면이 관제센터 Overview다
- 9단계 워크플로우 ↔ Workflow 뷰: 9단계가 Workflow 최상위 뷰의 IA 골격이다

## 혼란 기록
