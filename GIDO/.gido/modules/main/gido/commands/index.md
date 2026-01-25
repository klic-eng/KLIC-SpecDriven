# GIDO 슬래시 커맨드

Claude Code에서 사용하는 GIDO 슬래시 커맨드 가이드입니다.

## 개요

`gido init` 실행 시 `.claude/commands/gido/`에 슬래시 커맨드가 자동 생성됩니다.

GIDO는 Spec-Driven Development (SDD) 방법론을 기반으로 한 통합 개발 프레임워크입니다.

```
기도(祈禱) = 스펙 작성      →  아멘 = 코드 생성
기도북(Prayer Book) = 스펙 대시보드
```

## 명령어 네임스페이스

```
/gido:*     - GIDO 코어 명령어
/gsd:*      - Get Shit Done 워크플로우
/sp:*       - Superpowers 스킬
/moai:*     - MoAI 에이전트
```

## 커맨드 목록

### 핵심 워크플로우

| 커맨드 | 설명 | 위임 |
|--------|------|------|
| [`/gido:start`](start.md) | 통합 진입점 (워크플로우 선택) | 자동 감지 |
| [`/gido:spec`](spec.md) | EARS + RFC 2119 스펙(기도) 작성 | - |
| [`/gido:plan`](plan.md) | 21-Question 기반 구현 계획 | GSD/SP/MoAI |
| [`/gido:amen`](amen.md) | 스펙을 코드로 변환 (TDD) | tdd-guide |
| [`/gido:validate`](validate.md) | 스펙 준수 검증 | - |

### 개발 도구

| 커맨드 | 설명 | 위임 |
|--------|------|------|
| [`/gido:tdd`](tdd.md) | TDD 사이클 (RED→GREEN→REFACTOR) | tdd-guide |
| [`/gido:implement`](implement.md) | 태스크별 순차 구현 | GSD/SP/MoAI |
| [`/gido:review`](review.md) | 2단계 코드 리뷰 | code-reviewer |
| [`/gido:verify`](verify.md) | 최종 검증 및 테스트 | e2e-runner |

### 문제 해결

| 커맨드 | 설명 | 위임 |
|--------|------|------|
| [`/gido:fix`](fix.md) | 빌드/타입/런타임 오류 수정 | build-error-resolver |
| [`/gido:debug`](debug.md) | 5단계 체계적 디버깅 | GSD/SP/MoAI |
| [`/gido:brainstorm`](brainstorm.md) | 아이디어 탐색 및 설계 | GSD/SP/MoAI |

### 유틸리티

| 커맨드 | 설명 | 위임 |
|--------|------|------|
| [`/gido:progress`](progress.md) | 기도북 - 진행 상황 대시보드 | GSD/SP/MoAI |
| [`/gido:auto`](auto.md) | 자동화 워크플로우 | - |
| [`/gido:help`](help.md) | 도움말 및 가이드 | - |

## 개발 스킬 (자동 선택)

> **Note**: 스킬은 슬래시 커맨드와 다릅니다. Claude가 작업 컨텍스트에 따라 자동으로 선택하여 사용합니다.

| 스킬 | 설명 | 트리거 예시 |
|------|------|------------|
| [`dev-implement`](../skills/dev-implement.md) | 스펙 기반 TDD 구현 | "스펙 구현해줘" |
| [`dev-next`](../skills/dev-next.md) | 다음 구현할 스펙 추천 | "다음에 뭐 해?" |
| [`dev-review`](../skills/dev-review.md) | 스펙 충족 검증 | "코드 리뷰해줘" |
| [`dev-skeleton`](../skills/dev-skeleton.md) | 스캐폴딩/뼈대 생성 | "컴포넌트 스캐폴딩해줘" |
| [`dev-status`](../skills/dev-status.md) | 진행 상황 분석 | "현황 알려줘" |
| [`dev-test`](../skills/dev-test.md) | 테스트 작성/실행 | "테스트 작성해줘" |

### 스킬 vs 커맨드

| 구분 | 커맨드 | 스킬 |
|------|--------|------|
| 호출 방식 | `/gido:*` 명시적 입력 | Claude 자동 선택 |
| 용도 | 워크플로우 실행 | 컨텍스트 기반 자동 실행 |
| 예시 | `/gido:amen post-editor` | "에디터 구현해줘" → dev-implement |

## 사용법

### 기본 사용

```bash
# 통합 진입점
/gido:start

# 스펙 작성
/gido:spec post-editor

# 코드 구현
/gido:amen post-editor
```

### 인수 사용

```bash
# 스펙 작성 (신규)
/gido:spec media-gallery

# 스펙 작성 (기존 수정)
/gido:spec media-gallery --update

# 커버리지 포함 TDD
/gido:tdd category-tree --coverage

# 특정 오류 수정
/gido:fix --type build --error "Cannot find module"
```

## 워크플로우 위임

GIDO는 설치된 워크플로우에 따라 명령어를 위임합니다:

| 워크플로우 | 설명 | 설정 |
|-----------|------|------|
| **GSD** | Get Shit Done - 실용적 접근 | `gsd = true` |
| **Superpowers** | 고급 스킬 세트 | `superpowers = true` |
| **MoAI** | Multi-Agent Orchestration | `moai = true` |
| **ECC** | 기본 에이전트 | 기본값 |

### 위임 우선순위

```
1. GSD (gsd = true)
2. Superpowers (superpowers = true)
3. MoAI (moai = true)
4. ECC 기본 에이전트
```

### 워크플로우별 명령어 매핑

| GIDO 명령어 | GSD | Superpowers | MoAI |
|------------|-----|-------------|------|
| `/gido:plan` | `gsd:plan-phase` | SP 플래닝 | MoAI 1-plan |
| `/gido:implement` | `gsd:execute-plan` | SP 구현 | MoAI 2-code |
| `/gido:progress` | `gsd:progress` | SP status | MoAI spec status |
| `/gido:debug` | `gsd:debug` | SP debugging | MoAI expert-debug |
| `/gido:brainstorm` | `gsd:discuss-phase` | SP brainstorm | MoAI 1-plan |

## 표준 워크플로우

### 신규 기능 개발

```mermaid
graph LR
    A["/gido:start"] --> B["/gido:spec"]
    B --> C["/gido:plan"]
    C --> D["/gido:amen"]
    D --> E["/gido:review"]
    E --> F["/gido:verify"]
```

1. `/gido:start` - 워크플로우 선택
2. `/gido:spec feature-name` - 스펙 작성
3. `/gido:plan feature-name` - 구현 계획
4. `/gido:amen feature-name` - TDD 구현
5. `/gido:review` - 코드 리뷰
6. `/gido:verify` - 최종 검증

### 버그 수정

```bash
/gido:debug                    # 문제 분석
/gido:fix --type runtime       # 수정
/gido:verify                   # 검증
```

### 레거시 역추출

```bash
/gido:start --analyze          # 레거시 분석
/gido:spec --reverse           # 스펙 역추출
/gido:validate                 # 검증
```

## EARS + RFC 2119 표기법

GIDO 스펙은 EARS + RFC 2119 형식을 사용합니다:

```markdown
WHEN [조건/이벤트]
THE SYSTEM SHALL/MUST/SHOULD/MAY [동작]
```

| 키워드 | 의미 | 예외 허용 |
|--------|------|----------|
| MUST/SHALL | 절대 필수 | 불가 |
| SHOULD | 강력 권장 | 사유 시 가능 |
| MAY | 선택 사항 | 가능 |

## Constitution 규칙

⚠️ 위반 시 실행 차단:

| 규칙 | 설명 |
|------|------|
| **TEST_001** | 프로덕션 코드 전에 실패하는 테스트 작성 필수 |
| **TEST_002** | 테스트 없이 머지 금지 |
| **SPEC_001** | 스펙에 없는 기능 구현 금지 |
| **SEC_001** | 하드코딩된 시크릿 금지 |

## 관련 링크

- [GIDO 설정](../../../config/README.md)
- [스펙 템플릿](../../../templates/spec-template.md)
- [Constitution 설정](../../../constitution.toml)
