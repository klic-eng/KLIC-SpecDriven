---
name: help
description: GIDO 도움말. 명령어 목록과 사용법 안내.
---

# GIDO Help - 도움말

GIDO 명령어 목록과 사용법을 안내합니다.

## 사용법

```
/gido:help              # 전체 명령어 목록
/gido:help spec         # 특정 명령어 상세
```

## 핵심 워크플로우

| 명령어 | 설명 |
|--------|------|
| `/gido:start` | 통합 진입점 - 상황별 라우팅 |
| `/gido:plan` | 21개 질문 기반 기획 |
| `/gido:spec` | EARS + RFC 2119 스펙(기도) 작성 |
| `/gido:amen` | TDD 기반 코드 생성 (강림) |
| `/gido:verify` | 스펙 준수 검증 |
| `/gido:review` | 2단계 코드 리뷰 |

## 개발 도구

| 명령어 | 설명 |
|--------|------|
| `/gido:tdd` | TDD 사이클 실행 |
| `/gido:implement` | 구현 실행 |
| `/gido:debug` | 체계적 디버깅 |
| `/gido:fix` | 빌드/린트 오류 수정 |
| `/gido:validate` | 스펙 형식 검증 |
| `/gido:progress` | 진행 상황 추적 |

## 아이디어/기획

| 명령어 | 설명 |
|--------|------|
| `/gido:brainstorm` | 브레인스토밍 |
| `/gido:auto` | 자동 라우팅 |

## UI/UX

| 명령어 | 설명 |
|--------|------|
| `/gido:uiux-design` | UI/UX 설계 |
| `/gido:uiux-review` | UI/UX 리뷰 |

## 브라우저 자동화

| 명령어 | 설명 |
|--------|------|
| `/gido:browser-open` | 브라우저 열기 |
| `/gido:browser-click` | 요소 클릭 |
| `/gido:browser-type` | 텍스트 입력 |
| `/gido:browser-snapshot` | 스크린샷 |
| `/gido:browser-scroll` | 스크롤 |
| `/gido:browser-close` | 브라우저 닫기 |
| `/gido:browser-status` | 상태 확인 |

## 프레임워크 스킬

| 명령어 | 설명 |
|--------|------|
| `/gido:skills-react` | React 개발 |
| `/gido:skills-svelte` | Svelte 개발 |
| `/gido:skills-sveltekit` | SvelteKit 개발 |
| `/gido:skills-web` | 웹 개발 |

## 워크플로우 위임

| 명령어 | 설명 |
|--------|------|
| `/gido:gsd-plan` | GSD 계획 |
| `/gido:gsd-do` | GSD 실행 |
| `/gido:sp-plan` | Superpowers 계획 |
| `/gido:moai-plan` | MoAI 계획 |
| `/gido:moai-auto` | MoAI 자동 |

## G-* 요구사항 ID 체계

| 접두사 | 카테고리 | 색상 |
|--------|----------|------|
| `G-FUN-*` | 기능 요구사항 | 녹색 |
| `G-OPS-*` | 운영/품질 요구사항 | 주황색 |
| `G-BIZ-*` | 비즈니스 요구사항 | 파랑색 |
| `G-DAT-*` | 데이터 요구사항 | 보라색 |

## 워크플로우 순서

```
/gido:start
├── 신규 → /gido:plan → /gido:spec → /gido:amen → /gido:verify
├── 레거시 → /gido:reverse → /gido:spec → /gido:amen
└── 버그픽스 → /gido:debug → /gido:fix → /gido:verify
```

## 용어집

| 용어 | 설명 |
|------|------|
| 기도 (Prayer) | 스펙/요구사항 문서 |
| 아멘 (Amen) | 코드 생성 (강림) |
| G-* ID | GIDO 요구사항 식별자 |
| EARS | Easy Approach to Requirements Syntax |
| RFC 2119 | MUST/SHOULD/MAY 키워드 표준 |
