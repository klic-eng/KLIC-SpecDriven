---
name: gido:help
description: GIDO 명령어 도움말 보기, 사용 가능한 명령어 탐색 시 사용
cli_command: gido help [command]
category: help
arguments:
  - name: command
    description: 상세 도움말을 볼 특정 명령어
    required: false
    type: string
  - name: --category
    description: 카테고리별 도움말 표시
    required: false
    type: string
  - name: --examples
    description: 사용 예시 표시
    required: false
    type: boolean
examples:
  - command: gido help
    description: 일반 도움말 표시
  - command: gido help spec
    description: spec 명령어 상세 도움말 표시
  - command: gido help --category analyze
    description: 모든 분석 명령어 표시
related:
  - gido:index
  - gido:spec
workflows:
  - name: "도움말 워크플로우"
    steps:
      - gido:help
      - 명령어 발견
      - 자신감 있게 실행
---

# /gido:help - GIDO 명령어 도움말

## 개요

GIDO CLI 명령어에 대한 포괄적인 도움말을 표시합니다. 사용 예시, 인자, 관련 명령어를 포함합니다.

**핵심 원칙**: 도움말은 도움이 되어야 합니다. 발견 가능성이 학습 곡선을 줄입니다.

## 사용 시점

**다음 경우에 사용:**
- GIDO 명령어 학습
- 명령어 문법 확인
- 관련 명령어 찾기
- 명령어 옵션 이해
- 새로운 기능 발견

**다음 경우에는 사용하지 마세요:**
- 명령어 실행 (직접 명령어 실행)
- 빠른 참조 (명령어 개요는 `/gido:index` 사용)

## CLI 명령어

```bash
gido help [command] [options]
```

## 인자

| 인자 | 타입 | 필수 | 설명 |
|----------|------|----------|-------------|
| `command` | string | 아니오 | 상세 도움말을 볼 특정 명령어 |

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|--------|------|-------------|---------|
| `--category` | string | 카테고리로 필터링 | 전체 |
| `--examples` | flag | 사용 예시 표시 | false |
| `--verbose` | flag | 상세 도움말 출력 | false |

## 핵심 개념

```
기도 (Prayer) = 스펙/요구사항  →  gido spec
아멘 (Amen)   = 코드 구현      →  gido code create
기도북        = 스펙 대시보드   →  gido project status
```

## 명령어 카테고리

### 스펙 관리

| 명령어 | 설명 |
|---------|-------------|
| `gido spec new <name>` | 새 스펙 생성 |
| `gido spec validate` | 스펙 형식 검증 |
| `gido spec edit <name>` | 기존 스펙 편집 |
| `gido spec delete <name>` | 스펙 삭제 |

### 코드 관리

| 명령어 | 설명 |
|---------|-------------|
| `gido code create <spec>` | 스펙에서 구현 (TDD) |
| `gido code review [target]` | 코드 검토 |
| `gido code fix [name]` | 문제 자동 수정 |
| `gido code analyze <path>` | 코드 구조 분석 |

### 품질 및 준수

| 명령어 | 설명 |
|---------|-------------|
| `gido check compliance <file>` | AI 기본법 준수 검사 |
| `gido check quality <path>` | 코드 품질 분석 |
| `gido check security <path>` | 보안 취약점 스캔 |
| `gido check spec [name]` | 스펙 검증 |
| `gido check gate` | CI/CD 품질 게이트 |

### 분석

| 명령어 | 설명 |
|---------|-------------|
| `gido analyze gap <spec>` | 스펙 vs 구현 갭 분석 |
| `gido analyze impact <target>` | 변경 영향 분석 |
| `gido analyze sync [spec]` | 스펙-코드 동기화 상태 |
| `gido analyze diff <spec>` | Git 기반 스펙 비교 |
| `gido analyze mapping` | 스펙-코드 매핑 |
| `gido analyze reverse <path>` | 레거시 코드 → 스펙 |
| `gido analyze muse` | MUSE 패턴 분석 |

### 유틸리티

| 명령어 | 설명 |
|---------|-------------|
| `gido util search <query>` | 스펙/코드 검색 |
| `gido util list <target>` | 리소스 목록 |
| `gido util export <format>` | 스펙 내보내기 |

### 프로젝트 관리

| 명령어 | 설명 |
|---------|-------------|
| `gido project init <name>` | 프로젝트 초기화 |
| `gido project status` | 프로젝트 상태 |
| `gido project workflow <action>` | 워크플로우 관리 |
| `gido project plan <spec>` | 구현 계획 생성 |

## 사용 예시

### 일반 도움말

```bash
gido help
```

**출력:**
```markdown
# GIDO - 스펙 주도 개발 CLI

## 빠른 시작
1. gido project init my-project    # 초기화
2. gido spec new user-auth         # 스펙 생성
3. gido code create user-auth      # 구현 (TDD)
4. gido verify                     # 검증

## 명령어 카테고리
- spec: 스펙 관리
- code: 코드 관리
- check: 품질 및 준수
- analyze: 분석 도구
- util: 유틸리티
- project: 프로젝트 관리

## 도움말
gido help <command>    # 상세 명령어 도움말
gido help --examples   # 예시 표시
```

### 명령어별 도움말

```bash
gido help spec
```

**출력:**
```markdown
# gido spec - 스펙 관리

## 사용법
gido spec <action> [arguments]

## 동작
- new <name>     새 스펙 생성
- validate       스펙 검증
- edit <name>    스펙 편집
- delete <name>  스펙 삭제
- list           모든 스펙 목록

## 예시
gido spec new user-auth
gido spec validate user-auth
gido spec edit user-auth

## 관련
- gido check spec - 스펙 형식 검증
- gido code create - 스펙에서 구현
```

### 카테고리 도움말

```bash
gido help --category analyze
```

모든 분석 명령어를 표시합니다.

### 예시 모드

```bash
gido help --examples
```

모든 명령어의 사용 예시를 표시합니다.

## EARS + RFC 2119 참조

### EARS 형식

```
WHEN [조건/이벤트] THE SYSTEM SHALL [동작] (MUST/SHOULD/MAY)
```

### RFC 2119 키워드

| 키워드 | 의미 | 예외 |
|---------|---------|------------|
| MUST/SHALL | 절대 요구사항 | 허용되지 않음 |
| SHOULD | 강력하게 권장 | 건너뛸 타당한 이유 |
| MAY | 선택사항 | - |

## 티어 시스템

| 아이콘 | 티어 | 우선순위 |
|------|------|----------|
| ✅ | MVP | 1순위 - 필수 |
| 🔵 | Core | 2순위 - 있어야 함 |
| 🟡 | Product | 3순위 - 있으면 좋음 |
| 🔴 | RFP | 4순위 - 미래 |

## 헌법 규칙

| 규칙 | 설명 | 심각도 |
|------|-------------|----------|
| K-TDD-001 | 코드 전 테스트 | CRITICAL |
| K-TDD-002 | 테스트 없이 머지 금지 | CRITICAL |
| K-SPEC-001 | 스펙 기능만 구현 | CRITICAL |
| K-SEC-001 | 시크릿 하드코딩 금지 | CRITICAL |

## 관련 명령어

| 명령어 | 용도 |
|---------|---------|
| `/gido:index` | 명령어 인덱스 |
| `/gido:spec` | 스펙 관리 |
| `/gido:code:create` | 코드 구현 |

## 팁

- **예시부터 시작**: 실용적인 도움말을 위해 `--examples` 플래그 사용
- **카테고리 탐색**: 관련 명령어 발견을 위해 `--category` 사용
- **점진적 학습**: `gido help`부터 시작한 다음 `gido help <command>` 실행
- **관련 명령어**: 도움말 출력에 탐색을 위한 관련 명령어 표시

## 문제 해결

| 문제 | 해결책 |
|-------|----------|
| "알 수 없는 명령어" | 명령어 이름 확인 또는 목록은 `gido help` 사용 |
| "예시를 찾을 수 없음" | 일부 명령어는 아직 예시가 없을 수 있음 |
| "출력이 너무 많음" | 필터링에 `--category` 사용 |

## 종료 코드

| 코드 | 의미 |
|------|---------|
| 0 | 도움말 표시됨 |
| 1 | 명령어를 찾을 수 없음 |
| 2 | 잘못된 카테고리 |

## 학습 경로

### 초급

```bash
# 1. 개요
gido help

# 2. 첫 번째 스펙 생성
gido help spec new

# 3. 구현
gido help code create

# 4. 검증
gido help verify
```

### 중급

```bash
# 1. 분석
gido help --category analyze

# 2. 품질
gido help --category check

# 3. 워크플로우
gido help project workflow
```

### 고급

```bash
# 1. 모든 명령어
gido help --verbose

# 2. 특정 도움말
gido help analyze reverse

# 3. 통합
gido help util export
```
