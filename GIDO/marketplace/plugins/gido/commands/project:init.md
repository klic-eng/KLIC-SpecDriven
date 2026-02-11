---
name: gido:project:init
description: 새 프로젝트나 기능을 시작할 때, 스펙 디렉토리 구조와 초기 파일 생성에 사용
cli_command: gido project init <name>
category: project
arguments:
  - name: name
    description: 기능 또는 프로젝트 이름 (예: user-auth)
    required: true
    type: string
  - name: --from-legacy
    description: 기존 코드베이스에서 스펙 추출
    required: false
    type: boolean
examples:
  - command: gido project init user-auth
    description: 사용자 인증을 위한 새 스펙 구조 생성
  - command: gido project init payment-system --from-legacy
    description: 기존 결제 코드에서 스펙 추출
related:
  - gido:spec
  - gido:chobo new
workflows:
  - name: "새 기능 개발"
    steps:
      - gido:project:init
      - gido:spec
      - gido:project:plan
      - gido:code:create
---

# /gido:project:init - 프로젝트/기능 진입점

## 개요

새 프로젝트나 기능을 위한 초기 GIDO 스펙 디렉토리 구조를 생성합니다. 모든 스펙 주도 개발 작업의 시작점입니다.

**핵심 원칙**: 모든 기능은 명확한 스펙 구조로 시작합니다.

## 사용 시기

**다음 경우에 사용:**
- 새 기능 개발 시작
- 새 프로젝트 생성
- 사용자 스토리 작업 시작
- 레거시 코드에서 스펙 추출 필요

**다음 경우에 사용하지 않음:**
- 스펙이 이미 존재 (대신 `/gido:spec` 사용)
- 비기술적 프로젝트 계획 (대신 `/gido:chobo new` 사용)

## CLI 명령어

```bash
gido project init <name> [options]
```

## 인자

| 인자 | 타입 | 필수 | 설명 |
|----------|------|----------|-------------|
| `name` | string | 예 | 기능/프로젝트 이름 (kebab-case) |

## 옵션

| 옵션 | 타입 | 설명 |
|--------|------|-------------|
| `--from-legacy` | flag | 기존 코드베이스에서 스펙 추출 |

## 생성 항목

```
.gido/specs/{name}/
├── requirements.md   # EARS + RFC 2119 요구사항
├── design.md         # 기술 설계
├── tasks.md          # 구현 작업
└── metadata.json     # 스펙 메타데이터
```

## 사용 예시

### 기본 기능 생성

```bash
gido project init user-auth
```

**출력:**
```
✅ .gido/specs/user-auth/requirements.md 생성됨
✅ .gido/specs/user-auth/design.md 생성됨
✅ .gido/specs/user-auth/tasks.md 생성됨
✅ .gido/specs/user-auth/metadata.json 생성됨

다음 단계:
1. EARS 형식으로 requirements.md 편집
2. 실행: gido spec validate user-auth
3. 구현 계획: gido project workflow plan user-auth
```

### 레거시 코드 추출

```bash
gido project init payment-system --from-legacy
```

기존 코드를 분석하고 초기 스펙 파일을 생성합니다.

### 비기술적 프로젝트

PM, 디자이너, 비개발자를 위한 Chobo 모드 사용:

```bash
gido chobo new marketing-campaign
```

## 템플릿 구조

### requirements.md 템플릿

```markdown
# {NAME} 요구사항

## 개요
- **목적**: [이 기능이 존재하는 이유]
- **범위**: [포함/제외 항목]

## 기능적 요구사항

### [G-SFR-{CATEGORY}-{NNN}] [티어] [기능 이름]
WHEN [조건/이벤트]
THE SYSTEM SHALL [동작] (MUST/SHOULD/MAY)

예시:
WHEN 사용자가 유효한 자격증명 제출
THE SYSTEM SHALL JWT 토큰 발급 (MUST)

## 비기능적 요구사항
### 성능
### 보안
### 신뢰성

## 제약사항
```

## 헌법 준수

요구사항 작성 시 다음 규칙을 따르세요:

| 규칙 | 심각도 | 설명 |
|------|----------|-------------|
| **K-SPEC-001** | CRITICAL | EARS + RFC 2119 표기법 사용 |
| **K-SPEC-002** | HIGH | 명확한 수용 기준 정의 |
| **K-SEC-001** | CRITICAL | 하드코딩된 시크릿 없음 |

## 관련 명령어

| 명령어 | 목적 |
|---------|---------|
| `/gido:spec` | 상세 스펙 내용 작성 |
| `/gido:check:spec` | 스펙 형식 검증 |
| `/gido:project:plan` | 구현 계획 생성 |
| `/gido:chobo new` | 비기술적 프로젝트 설정 |

## 워크플로우 컨텍스트

### 표준 개발 플로우

```mermaid
graph LR
    A["/gido:project:init"] --> B["/gido:spec"]
    B --> C["/gido:project:plan"]
    C --> D["/gido:code:create"]
    D --> E["/gido:code:review"]
    E --> F["/gido:verify"]
```

### 초기화 후

1. **요구사항 작성**: EARS 형식으로 `requirements.md` 편집
2. **검증**: `/gido:check:spec {name}` 실행
3. **계획**: `/gido:project:plan {name}` 실행
4. **구현**: `/gido:code:create {name}` 실행

## 문제 해결

| 문제 | 해결책 |
|-------|----------|
| "스펙이 이미 존재" | 기존 스펙 사용 또는 `.gido/specs/{name}/` 삭제 |
| "잘못된 이름" | kebab-case 사용 (예: `userAuth` 대신 `user-auth`) |
| "템플릿을 찾을 수 없음" | `.gido/templates/` 디렉토리 존재 확인 |

## 팁

- **명명**: 기능 이름에 kebab-case 사용 (`PaymentGateway` 대신 `payment-gateway`)
- **범위**: 스펙을 집중적으로 유지. 하나의 스펙 = 하나의 응집된 기능
- **레거시**: `--from-legacy`는 Rust 코드 (syn 파서)에서 가장 잘 작동, 다른 언어는 부분 지원
