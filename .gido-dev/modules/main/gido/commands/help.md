---
name: gido:help
description: GIDO 통합 명령어 도움말
arguments:
  - name: command
    description: 특정 명령어 상세 도움말 (예: spec, amen)
    required: false
---

# /gido:help - GIDO 도움말

GIDO 스펙 기반 개발 도구의 통합 명령어 도움말입니다.

## 핵심 개념

```
기도 (Prayer) = 스펙/요구사항  →  /gido:spec
아멘 (Amen)   = 코드 구현      →  /gido:amen
기도북        = 스펙 대시보드   →  /gido:progress
```

## 명령어 목록

### 스펙 관련

| 명령어 | 설명 |
|--------|------|
| `/gido:spec` | 스펙 작성 (EARS + RFC 2119) |
| `/gido:validate` | 스펙 검증 |
| `/gido:start` | 새 기능 시작 (대화형) |

### 계획 및 구현

| 명령어 | 설명 |
|--------|------|
| `/gido:plan` | 구현 계획 수립 |
| `/gido:amen` | TDD 기반 구현 |
| `/gido:implement` | 순차적 구현 실행 |
| `/gido:tdd` | TDD 사이클 실행 |

### 검증 및 리뷰

| 명령어 | 설명 |
|--------|------|
| `/gido:verify` | 작업 검증 |
| `/gido:review` | 코드 리뷰 |

### 자동화

| 명령어 | 설명 |
|--------|------|
| `/gido:auto` | 완전 자동 실행 |

### 디버깅 및 수정

| 명령어 | 설명 |
|--------|------|
| `/gido:fix` | 빌드/오류 수정 |
| `/gido:debug` | 디버깅 |

### 기타

| 명령어 | 설명 |
|--------|------|
| `/gido:progress` | 진행 상황 확인 |
| `/gido:brainstorm` | 브레인스토밍 |
| `/gido:help` | 이 도움말 |

## 워크플로우 설정

활성 워크플로우는 `.gido/plugins.toml`에서 설정합니다:

```toml
[meta]
version = "1.0"
primary_workflow = "gsd"  # 다중 활성화 시 우선순위

[workflows]
gsd = true          # 빠른 반복 개발
superpowers = false # 서브에이전트 TDD
moai = false        # 완전 자동화
```

## 위임 로직

GIDO 통합 명령어는 활성화된 워크플로우에 따라 내부적으로 위임됩니다:

- **gsd**: GSD (get-shit-done) 명령어로 위임
- **superpowers**: Superpowers 명령어/스킬로 위임
- **moai**: MoAI-ADK 명령어로 위임
- **기본**: GIDO 기본 TDD 로직 실행

## 기본 워크플로우

```
1. /gido:spec post-editor   # 스펙 작성
2. /gido:validate           # 스펙 검증
3. /gido:plan               # 구현 계획
4. /gido:amen               # TDD 구현
5. /gido:verify             # 검증
6. /gido:review             # 코드 리뷰
```

## 관련 파일

- `CLAUDE.md` - 프로젝트 가이드라인
- `.gido/constitution.toml` - 절대 규칙
- `.gido/plugins.toml` - 워크플로우 설정
- `.specs/` - 스펙 문서

## 사용 예시

```bash
# 전체 도움말
/gido:help

# 특정 명령어 상세 도움말
/gido:help spec
/gido:help amen
```
