---
name: gido:muse:init
description: MUSE 메모리 시스템 초기화 시 사용 (soul.md, memory.md, heartbeat.md)
cli_command: gido muse init [options]
category: muse
arguments: []
options:
  - name: --force
    description: MUSE가 이미 존재해도 강제로 재초기화
    required: false
    type: boolean
  - name: --template
    description: 사용할 템플릿 (default, minimal, full)
    required: false
    type: string
examples:
  - command: gido muse init
    description: MUSE 메모리 시스템 초기화
  - command: gido muse init --force
    description: 강제 재초기화
related:
  - gido:muse:read
  - gido:muse:list
  - gido:muse:write
workflows:
  - name: "MUSE 설정 워크플로우"
    steps:
      - gido:muse:init
      - 초기 엔트리 작성
      - gido:muse:analyze
      - 패턴 지식 구축
---

# /gido:muse:init - MUSE 메모리 초기화

## 개요

MUSE (메타인지적 범용 자기개선 엔진: Meta-cognitive Universal Self-improvement Engine) 메모리 시스템을 초기화합니다. 학습된 패턴, 직관, 스킬, 지식을 저장하기 위한 핵심 Markdown 파일들을 생성합니다.

**핵심 원칙**: 정돈된 메모리로 시작하세요. 적절한 구조는 효과적인 패턴 학습과 지식 보존을 가능하게 합니다.

## 사용 시기

**다음 경우에 사용:**
- MUSE를 처음 설정할 때
- 손상된 MUSE 파일을 재초기화할 때
- 새로운 MUSE 구조를 생성할 때
- MUSE 통합으로 새 프로젝트를 시작할 때

**다음 경우에 사용하지 마세요:**
- MUSE가 이미 초기화된 경우 (`--force`로 재정의 가능)
- MUSE 데이터만 읽을 때 (`/gido:muse:read` 사용)
- 엔트리를 추가할 때 (`/gido:muse:append` 사용)

## CLI 명령어

```bash
gido muse init [options]
```

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|------|------|-------------|---------|
| `--force` | flag | 존재해도 재초기화 | false |
| `--template` | string | 템플릿: default, minimal, full | default |
| `--location` | string | MUSE 디렉토리 | `.gido/muse/` |

## MUSE 파일 구조

초기화 후:

```
.gido/muse/
├── soul.md           # 프로젝트 본질, 비전, 철학
├── memory.md         # 학습된 패턴과 지식
├── heartbeat.md      # 활동 추적 및 상태
├── instincts.jsonl   # 원자적 코딩 패턴 (한 줄당 하나)
├── skills/           # 재사용 가능한 스킬 (Markdown)
├── rules/            # 코딩 규칙 (TOML)
└── hooks/            # 이벤트 훅 (JSON)
```

### 파일 설명

| 파일 | 목적 | 내용 |
|------|---------|---------|
| soul.md | 프로젝트 정체성 | 비전, 철학, 핵심 원칙 |
| memory.md | 학습된 지식 | 코드/세션에서 추출한 패턴 |
| heartbeat.md | 활동 로그 | 학습 이벤트 타임스탬프 |
| instincts.jsonl | 마이크로 패턴 | 줄 단위 패턴 관찰 |
| skills/ | 재사용 스킬 | 패턴이 포함된 명명된 스킬 파일 |
| rules/ | 강제 가능 규칙 | 품질, 보안, 성능 규칙 |
| hooks/ | 이벤트 트리거 | 사전/사후 도구 자동화 |

## 사용 예시

### 기본 초기화

```bash
gido muse init
```

**출력:**
```markdown
✅ MUSE 메모리 시스템 초기화 중...

### 생성된 파일:
  ✅ .gido/muse/soul.md          # 프로젝트 정체성
  ✅ .gido/muse/memory.md        # 학습된 패턴
  ✅ .gido/muse/heartbeat.md     # 활동 추적
  ✅ .gido/muse/instincts.jsonl  # 패턴 관찰
  ✅ .gido/muse/skills/          # 스킬 디렉토리
  ✅ .gido/muse/rules/           # 규칙 디렉토리
  ✅ .gido/muse/hooks/           # 훅 디렉토리

### MUSE 시스템 준비 완료

### 다음 단계:
1. soul.md에 프로젝트 정체성 정의
2. 패턴 학습 시작: gido muse analyze
3. 재사용 스킬 추출: gido muse extract
4. 자동화 훅 설정: gido hooks register

### 빠른 시작:
  cat .gido/muse/soul.md
  # 편집하여 프로젝트의 본질 정의
```

### 강제 재초기화

```bash
gido muse init --force
```

**출력:**
```markdown
⚠️  MUSE 강제 재초기화 중...

### 기존 파일 백업:
  → .gido/muse/soul.md → .gido/muse/soul.md.backup
  → .gido/muse/memory.md → .gido/muse/memory.md.backup
  → .gido/muse/heartbeat.md → .gido/muse/heartbeat.md.backup
  → .gido/muse/instincts.jsonl → .gido/muse/instincts.jsonl.backup

### 새 MUSE 구조 생성 중...
  ✅ 모든 파일 생성 완료

### 필요시 백업 복원:
  mv .gido/muse/soul.md.backup .gido/muse/soul.md
```

### 최소 템플릿

```bash
gido muse init --template minimal
```

필수 파일만 생성:
- soul.md
- memory.md
- heartbeat.md

skills/, rules/, hooks/ 디렉토리는 건너뜁니다.

### 전체 템플릿

```bash
gido muse init --template full
```

예제 파일이 포함된 완전한 구조 생성:
- soul.md (프롬프트 포함)
- memory.md (섹션 포함)
- heartbeat.md (추적 포함)
- instincts.jsonl (예제 포함)
- skills/ (예제 스킬 포함)
- rules/ (품질 규칙 포함)
- hooks/ (예제 훅 포함)

## 파일 템플릿

### soul.md 템플릿

```markdown
# 프로젝트 Soul

## 비전
이 프로젝트가 달성하고자 하는 것은?

## 철학
우리의 핵심 원칙은?

## 정체성
우리는 누구인가? 우리를 독특하게 만드는 것은?

## 가치
우리가 중요하게 생각하는 것은?

## 목표
- 단기 (0-3개월)
- 중기 (3-6개월)
- 장기 (6개월 이상)
```

### memory.md 템플릿

```markdown
# MUSE 메모리

## 학습 기록

### 학습된 패턴
*`gido muse learn`으로 업데이트됨*

### 추출된 스킬
*`gido muse extract`로 업데이트됨*

### 확립된 규칙
*`gido muse validate`로 업데이트됨*

## 도메인 지식

### 인증
### 데이터베이스
### API 설계
### 테스트
### 성능

## 코드 패턴

### Rust 패턴
### TypeScript 패턴
### Python 패턴

## 학습한 교훈

### 세션 2026-02-09
- 패턴: 15분 만료 JWT 인증
- 학습: `?` 연산자로 오류 전파
```

### heartbeat.md 템플릿

```markdown
# MUSE Heartbeat

## 활동 로그

| 날짜 | 이벤트 | 상세 |
|------|-------|---------|
| 2026-02-09 | 초기화 | MUSE 시스템 초기화됨 |
| | | |

## 학습 속도

| 기간 | 학습된 패턴 | 생성된 스킬 |
|--------|----------------|---------------|
| 1주차 | 0 | 0 |
| | | |

## 마일스톤

- [ ] 첫 패턴 학습
- [ ] 첫 스킬 추출
- [ ] 100 패턴 마일스톤
- [ ] 첫 자동화 훅 활성화
```

### instincts.jsonl 템플릿

```json
{"id": "instinct_001", "pattern": "jwt_creation", "trigger": "user_authenticated", "action": "generate_token", "confidence": 0.95, "created_at": "2026-02-09T14:30:00Z", "source": "manual"}
```

## 관련 명령어

| 명령어 | 목적 |
|---------|---------|
| `/gido:muse:read` | MUSE 파일 읽기 |
| `/gido:muse:write` | MUSE 파일 직접 쓰기 |
| `/gido:muse:append` | MUSE 파일에 엔트리 추가 |
| `/gido:muse:analyze` | 학습을 위한 패턴 분석 |
| `/gido:muse:suggest` | 학습된 패턴에서 제안 받기 |

## 팁

- **soul.md로 시작**: 패턴 학습 전 프로젝트 정체성 정의
- **조기 초기화**: 최대 학습을 위해 프로젝트 시작 시 MUSE 설정
- **백업**: `--force`는 주의해서 사용, 기존 파일을 덮어씀
- **템플릿**: 단순 프로젝트에는 `--template minimal` 사용
- **전체 템플릿**: 예제가 포함된 포괄적 설정에는 `--template full` 사용

## 문제 해결

| 문제 | 해결책 |
|-------|----------|
| "이미 존재함" | 재초기화에 `--force` 사용 |
| "디렉토리 쓰기 불가" | `.gido/muse/` 권한 확인 |
| "템플릿을 찾을 수 없음" | 사용 가능한 템플릿 사용: default, minimal, full |
| "부분 초기화" | 파일 권한 확인, `--force`로 재실행 |

## 종료 코드

| 코드 | 의미 | 작업 |
|------|---------|--------|
| 0 | 성공적으로 초기화됨 | MUSE 사용 시작 |
| 1 | 이미 존재 (--force 없음) | `--force` 사용 또는 건너뜀 |
| 2 | 쓰기 오류 | 권한 확인 |
| 3 | 템플릿 오류 | 유효한 템플릿 이름 사용 |

## MUSE 철학

**MUSE** = 메타인지적 범용 자기개선 엔진 (Meta-cognitive Universal Self-improvement Engine)

MUSE 시스템은 다음에서 학습합니다:
1. **코드 패턴** - 반복되는 구현 접근법
2. **세션 패턴** - 성공적인 문제 해결 방법
3. **사용자 선호** - 코딩 스타일과 선택
4. **도메인 지식** - 특정 영역에 대한 모범 사례

**학습 주기:**
```
코드/세션 → 분석 → 추출 → 학습 → 제안 → 더 나은 코드 → (반복)
```

## 초기 설정 체크리스트

`gido muse init` 실행 후:

- [ ] 프로젝트 비전으로 soul.md 편집
- [ ] memory.md 구조 검토
- [ ] 첫 패턴 분석 실행: `gido muse analyze`
- [ ] 첫 재사용 스킬 추출
- [ ] 자동화 훅 설정
- [ ] 정기 학습 일정 구성

## Claude Code와의 통합

MUSE는 Claude Code와 다음을 통해 통합됩니다:

```bash
# Claude Code에 MUSE 컨텍스트 주입
gido claude inject-context

# Claude Code에서 MUSE 제안 사용
gido muse suggest
```

다음이 가능해집니다:
- 패턴 인식 코드 제안
- 일관된 코딩 스타일
- 자동화된 품질 검사
- 학습된 모범 사례
