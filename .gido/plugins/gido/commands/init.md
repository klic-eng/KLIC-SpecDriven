---
name: gido:init
description: 새 GIDO 프로젝트를 초기화하거나 스펙 주도 개발을 설정할 때 사용
cli_command: gido init [path] [options]
category: project
arguments:
  - name: path
    description: 초기화할 경로 (기본값: 현재 디렉토리)
    required: false
    type: string
  - name: --name
    description: 프로젝트 이름
    required: false
    type: string
  - name: --global
    description: 전역 설치 (~/.gido/)
    required: false
    type: boolean
  - name: --platform
    description: 플랫폼 대상 (claude, gemini, codex, all)
    required: false
    type: string
  - name: --template
    description: 프로젝트 템플릿 (default, minimal, full)
    required: false
    type: string
examples:
  - command: gido init .
    description: 현재 디렉토리 초기화
  - command: gido init ./my-project --name my-project
    description: 새 프로젝트 초기화
  - command: gido init . --platform claude
    description: Claude Code용 초기화
related:
  - gido:spec
  - gido:project:status
  - gido:help
workflows:
  - name: "초기화 워크플로우"
    steps:
      - gido:init
      - gido:spec new
      - gido:project:plan
      - gido:code:create
---

# /gido:init - 프로젝트 초기화

## 개요

새 GIDO 스펙 주도 개발 프로젝트를 초기화합니다. 스펙 주도 개발을 위한 디렉토리 구조, 설정 파일, 템플릿을 생성합니다.

**핵심 원칙**: 한 번의 명령어로 설정. 합리적인 기본값으로 빠르게 시작하세요.

## 사용 시점

**사용 경우:**
- 새 프로젝트를 시작할 때
- 스펙 주도 개발을 설정할 때
- GIDO 워크스페이스를 생성할 때
- 스펙 주도 워크플로우로 마이그레이션할 때

**사용하지 않는 경우:**
- 프로젝트가 이미 초기화된 경우 (대신 `gido project status` 사용)
- 단순히 스펙을 생성하는 경우 (대신 `gido spec new` 사용)

## CLI 명령어

```bash
gido init [path] [options]
```

## 인자

| 인자 | 타입 | 필수 | 설명 |
|----------|------|----------|-------------|
| `path` | string | 아니오 | 초기화할 경로 (기본값: 현재 디렉토리) |

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|--------|------|-------------|---------|
| `--name` | string | 프로젝트 이름 | 디렉토리 이름 |
| `--global` | flag | ~/.gido/로 전역 설치 | false |
| `--platform` | string | 플랫폼: claude, gemini, codex, all | claude |
| `--template` | string | 템플릿: default, minimal, full | default |
| `--force` | flag | 기존 .gido 덮어쓰기 | false |
| `--skip-hooks` | flag | Claude Code 훅 설정 건너뛰기 | false |

## 프로젝트 구조

```
project/
├── .gido/                           # GIDO 핵심
│   ├── config/                      # 설정
│   │   ├── constitution.toml        # 개발 규칙
│   │   ├── preferences.toml         # 사용자 설정
│   │   └── quality.toml             # 품질 임계값
│   ├── templates/                   # 스펙 템플릿
│   │   ├── spec.md                  # 표준 스펙
│   │   ├── constitution.md          # 헌법 템플릿
│   │   └── tier-{mvp,core,product}/ # 티어별 템플릿
│   ├── specs/                       # 프로젝트 스펙
│   │   └── .gitkeep
│   ├── mappings/                    # 스펙-코드 매핑
│   ├── plugins/                     # GIDO 플러그인
│   ├── data/                        # 프로젝트 데이터
│   └── web.pid                      # 웹 서버 PID
├── .claude/                         # Claude Code 통합
│   └── skills/gido/                 # 심볼릭 링크된 스킬
├── CLAUDE.md                        # 프로젝트 가이드라인
└── .gitignore                       # Git 무시 파일
```

## 사용 예시

### 현재 디렉토리 초기화

```bash
gido init .
```

**출력:**
```markdown
## GIDO 초기화 중...

✓ .gido/config/constitution.toml 생성됨
✓ .gido/config/preferences.toml 생성됨
✓ .gido/templates/ 생성됨
✓ .gido/specs/ 생성됨
✓ .gido/mappings/ 생성됨
✓ CLAUDE.md 생성됨
✓ .gitignore 생성됨

## ✨ GIDO 프로젝트가 초기화되었습니다!

### 다음 단계:
1. 스펙 생성:  gido spec new <name>
2. 계획 수립:    gido project plan <spec>
3. 구현:      gido code create <spec>
4. 검증:         gido verify

### 웹 대시보드:
gido web start → http://localhost:5555
```

### 새 프로젝트 초기화

```bash
gido init ./my-project --name my-project
cd my-project
```

새 프로젝트 디렉토리를 생성합니다.

### 플랫폼 선택

```bash
gido init . --platform claude
```

Claude Code 전용으로 설정합니다.

### 최소 템플릿

```bash
gido init . --template minimal
```

추가 기능 없이 최소 구조를 생성합니다.

### 전역 설치

```bash
gido init . --global
```

~/.gido/에 전역 GIDO 설정을 생성합니다.

## 템플릿

### 기본 템플릿

다음을 포함하는 표준 GIDO 설정:
- 전체 설정
- 모든 템플릿
- Claude Code 통합
- 웹 대시보드

### 최소 템플릿

다음을 포함하는 가벼운 설정:
- 기본 설정
- 핵심 템플릿만
- 웹 대시보드 없음

### 전체 템플릿

다음을 포함하는 완전한 설정:
- 모든 설정
- 모든 템플릿
- 모든 통합
- 예제 및 데모

## 설정 파일

### constitution.toml

```toml
[project]
name = "my-project"
version = "0.1.0"

[development]
# K-TDD-001: 코드 전에 테스트
test_first = true
# K-TDD-002: 테스트 없이 머지 금지
require_tests = true

[quality]
# 최소 테스트 커버리지
min_coverage = 80
# 최대 복잡도
max_complexity = 10
```

### preferences.toml

```toml
[cli]
default_tier = "mvp"
auto_save = true
confirm_destructive = true

[export]
default_format = "html"
output_dir = "docs/"

[editor]
spec_format = "ears"
rfc2119_strict = true
```

## Claude Code 통합

GIDO 스킬에 대한 심볼릭 링크를 자동으로 생성합니다:

```bash
.claude/skills/gido → .gido/plugins/gido/commands/
```

이렇게 하면 모든 GIDO 명령어가 Claude Code에서 `/gido:*` 스킬로 사용 가능합니다.

## 웹 대시보드

초기화는 웹 대시보드를 설정합니다:

```bash
gido web start
```

http://localhost:5555에서 다음을 포함하여 열립니다:
- 스펙 브라우저
- 진행 상황 추적
- 품질 메트릭
- 대화형 편집기

## Git 통합

`.gitignore`를 생성합니다:

```
.gido/web.pid
.gido/data/
.gido/mappings/*.json
.gido/*.pid
```

그리고 다음을 추천합니다:

```
.gido/specs/          # 스펙 추적
.gido/config/          # 설정 추적
.gido/templates/       # 템플릿 추적
```

## 플랫폼별 설정

### Claude Code

```bash
gido init . --platform claude
```

- 스킬 심볼릭 링크 생성
- 훅 설정
- Claude Code용 구성

### Gemini

```bash
gido init . --platform gemini
```

- Gemini별 템플릿
- API 설정
- 모델 설정

### 모든 플랫폼

```bash
gido init . --platform all
```

사용 가능한 모든 플랫폼용으로 설정합니다.

## 사용 워크플로우

```mermaid
graph LR
    A[새 프로젝트] --> B["gido init ."]
    B --> C["gido spec new feature"]
    C --> D["gido project plan feature"]
    D --> E["gido code create feature"]
    E --> F["gido verify"]
```

## 관련 명령어

| 명령어 | 용도 |
|---------|---------|
| `/gido:spec` | 첫 번째 스펙 생성 |
| `/gido:project:status` | 프로젝트 상태 확인 |
| `/gido:help` | 명령어 학습 |

## 팁

- **간단하게 시작**: 대부분의 프로젝트에서 기본 템플릿 사용
- **현재 디렉토리**: `gido init .`이 가장 일반적
- **플랫폼 선택**: Claude Code용 `--platform claude` 사용
- **전역 설정**: 시스템 전체 설정을 위해 `--global` 한 번 사용
- **강제 덮어쓰기**: 기존 프로젝트를 재초기화하려면 `--force` 사용

## 문제 해결

| 문제 | 해결책 |
|-------|----------|
| "이미 초기화됨" | 덮어쓰려면 `--force` 사용 |
| "권한 거부됨" | 디렉토리 쓰기 권한 확인 |
| "플랫폼을 찾을 수 없음" | `--platform all` 또는 사용 가능한 플랫폼 사용 |
| "훅이 생성되지 않음" | Claude Code 설치 확인 |

## 종료 코드

| 코드 | 의미 | 조치 |
|------|---------|--------|
| 0 | 초기화 성공 | 스펙 생성 시작 |
| 1 | 디렉토리를 찾을 수 없음 | 먼저 디렉토리 생성 |
| 2 | 이미 초기화됨 | `--force` 사용 |
| 3 | 쓰기 권한 거부됨 | 권한 확인 |
| 4 | 잘못된 템플릿 | default, minimal, 또는 full 사용 |

## 빠른 시작

초기화 후:

```bash
# 1. 첫 번째 스펙 생성
gido spec new user-auth

# 2. 스펙 편집
# .gido/specs/user-auth/requirements.md 편집

# 3. 검증
gido check spec user-auth

# 4. 구현
gido code create user-auth

# 5. 검증
gido verify
```

## 다음 단계

1. **스펙 생성**: `gido spec new <name>`
2. **계획 수립**: `gido project plan <spec>`
3. **구현**: `gido code create <spec>`
4. **대시보드 시작**: `gido web start`
5. **진행 상황 보기**: `gido project status`
