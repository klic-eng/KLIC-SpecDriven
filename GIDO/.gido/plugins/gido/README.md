# GIDO 스펙 주도 개발 플러그인

GIDO(Get It Done with Order)는 EARS + RFC 2119 기반의 스펙 주도 개발 방법론을 Claude Code에서 사용할 수 있게 해주는 플러그인입니다.

## 설치

### 마켓플레이스에서 설치

```bash
claude plugin marketplace add /path/to/gido-marketplace
claude plugin install gido-spec-driven
```

### 직접 설치

```bash
claude plugin install /path/to/gido-spec-driven
```

## 핵심 워크플로우

```
/gido:start -> /gido:spec -> /gido:plan -> /gido:amen -> /gido:verify
   시작          스펙 작성      계획 수립      TDD 구현        검증
```

## 커맨드

| 커맨드 | 설명 |
|--------|------|
| `/gido:start` | 새 기능 개발 시작 |
| `/gido:spec` | EARS + RFC 2119 스펙 작성 |
| `/gido:plan` | 티어 기반 구현 계획 수립 |
| `/gido:amen` | TDD로 스펙을 코드로 변환 |
| `/gido:implement` | 순차적 태스크 구현 |
| `/gido:tdd` | TDD 사이클 실행 |
| `/gido:review` | 스펙 대비 코드 리뷰 |
| `/gido:verify` | 구현 검증 |
| `/gido:fix` | 빌드/타입/런타임 오류 수정 |
| `/gido:debug` | 체계적 디버깅 |
| `/gido:progress` | 진행 현황 대시보드 |

## EARS + RFC 2119 형식

```
WHEN [condition/event] THE SYSTEM SHALL/MUST/SHOULD/MAY [action]
```

| 키워드 | 의미 |
|--------|------|
| MUST/SHALL | 필수 요구사항 |
| SHOULD | 강력 권장 |
| MAY | 선택 사항 |

## 티어 시스템

| 티어 | 우선순위 | 설명 |
|------|----------|------|
| MVP | 1순위 | 최소 기능, 필수 구현 |
| Core | 2순위 | 핵심 기능, 1차 릴리스 |
| Product | 3순위 | 제품 기능, 이후 구현 |
| RFP | 4순위 | 향후 제안 |

## 디렉토리 구조

```
.gido/
├── specs/
│   └── {feature}/
│       ├── requirements.md   # EARS + RFC 2119 스펙
│       ├── design.md         # 설계 문서
│       └── tasks.md          # 구현 태스크
├── templates/                # 스펙 템플릿
└── config/
    └── constitution.toml     # 프로젝트 규칙
```

## 헌법 규칙

| 규칙 | 설명 |
|------|------|
| K-TDD-001 | 프로덕션 코드 전 실패 테스트 작성 |
| K-TDD-002 | 테스트 없이 머지 금지 |
| K-SPEC-001 | 스펙 없이 구현 금지 |
| K-SEC-001 | 하드코딩된 시크릿 금지 |

## GIDO CLI 연동

이 플러그인은 GIDO CLI 도구와 함께 사용할 수 있습니다:

```bash
# GIDO CLI 설치
cargo install gido

# CLI 명령어
gido spec list              # 전체 스펙 목록
gido spec parse <feature>   # 스펙 파일 파싱
gido web start              # 웹 대시보드 시작
```

## 라이선스

MIT License - KLIC Engineering
