# GIDO MUSE Claude Code Skill 사용 가이드

## 개요

GIDO MUSE 스킬은 Claude Code에서 GIDO 프로젝트의 학습된 패턴과 기억을 활용할 수 있게 해줍니다.

## 설치

### 1. 스킬 파일 배치

스킬 파일은 이미 프로젝트에 포함되어 있습니다:
```
.claude/SKILLS/gido-muse/SKILL.md
```

### 2. Claude Code 설정

`~/.claude/settings.json`에 추가:

```json
{
  "mcpServers": {
    "gido-muse": {
      "command": "gido",
      "args": ["muse", "mcp"]
    }
  },
  "skills": ["gido:muse"]
}
```

### 3. Claude Code 재시작

설정 후 Claude Code를 재시작합니다.

## 사용법

### 기본 사용

Claude Code 대화에서 스킬이 자동으로 활성화됩니다:

```
You: TDD로 인증 함수를 만들어줘

Claude: [gido:muse 스킬 활성화]
알겠습니다. GIDO의 TDD 패턴에 따라 인증 함수를 만들겠습니다...

[RED 테스트 작성 → GREEN 구현 → REFACTOR]
```

### 슬래시 명령어

```
/gido:muse                    # 대시보드
/gido:muse patterns TDD       # 패턴 검색
/gido:muse instincts testing  # 본능 목록
/gido:muse memory "Cargo"     # 메모리 검색
/gido:muse search "borrow"    # 하이브리드 검색
/gido:muse evolve --domain testing  # 진화
```

## 자동 컨텍스트

스킬이 활성화되면 다음이 자동으로 주입됩니다:

1. **SOUL.md** - GIDO 어시스턴트 페르소나
2. **MEMORY.md** - 영구 기억
3. **관련 패턴** - 현재 질문과 관련된 패턴
4. **관련 본능** - 도메인별 학습된 행동

## 예시

### 예시 1: TDD로 기능 구현

```
You: TDD로 사용자 로그인 기능을 만들어줘

Claude: [컨텍스트 주입됨]
- SOUL: TDD 가이드 페르소나
- MEMORY: TDD 워크플로우
- Patterns: "테스트 먼저 작성" (95% 신뢰도)
- Instincts: testing 도메인

[코드 생성]
```

### 예시 2: 에러 해결

```
You: borrow checker 에러가 났어

Claude: [muse_search "borrow checker"]
관련 에러 패턴 3개 발견:

1. "Use clone() when ownership needed" (91%)
2. "Use references instead of moving" (78%)
3. "Consider Rc/Arc for shared ownership" (72%)

[해결 제안]
```

### 예시 3: 코드 스타일 확인

```
You: 이 프로젝트의 함수 명명 규칙은?

Claude: [muse_instincts code-style]
관련 본능 3개 발견:

1. snake_case 사용 (88% 신뢰도)
2. 명시적 동사 사용 (82%)
3. 암시적 반환 피하기 (75% 신뢰도)

[스타일 가이드 제시]
```

## CLI 명령어

로컬에서도 MUSE 명령어를 실행할 수 있습니다:

```bash
# 대시보드
gido claude muse ""

# 패턴 검색
gido claude muse patterns TDD

# 본능 목록
gido claude muse instincts testing

# 메모리 검색
gido claude muse memory "Cargo 실행"

# 하이브리드 검색
gido claude muse search "borrow checker"

# 진화
gido claude muse evolve --domain testing

# 컨텍스트 주입
gido claude inject-context --query TDD
```

## 문제 해결

### 스킬이 활성화되지 않음

1. `~/.claude/settings.json` 확인
2. GIDO binary가 PATH에 있는지 확인
3. `gido claude muse ""`로 MUSE 상태 확인

### 컨텍스트가 주입되지 않음

1. `.gido/muse/soul.md` 존재 확인
2. `.gido/muse/memory.md` 존재 확인
3. `gido claude muse memory`로 내용 확인

### MCP 도구가 작동하지 않음

1. QMD 실행 확인: `docker ps | grep qmd`
2. MCP 서버 테스트: `gido muse mcp`
3. `~/.claude/settings.json`의 mcpServers 설정 확인

## 도메인 목록

본능은 다음 도메인으로 조직됩니다:

| 도메인 | 설명 | 예시 |
|--------|------|------|
| `code-style` | 코드 스타일 패턴 | 함수 명명, 구조체 크기 |
| `testing` | 테스트 관련 패턴 | TDD, 테스트 구조 |
| `git` | Git 워크플로우 | 커밋 메시지, 브랜치 |
| `debugging` | 디버깅 패턴 | 에러 해결, 로깅 |
| `file-org` | 파일 구조 | 모듈 조직, 디렉토리 |
| `tooling` | 도구 사용 | Cargo, 빌드 스크립트 |
| `gido-rules` | GIDO 헌법 준수 | TDD, 스펙 기반 개발 |

## 진화 (Evolution)

도메인에 3개 이상의 본능이 축적되면 진화가능합니다:

```
/gido:muse evolve --domain testing
```

진화 제안:
- **Skill** - 새로운 스킬 생성 제안
- **Rule** - CLAUDE.md 규칙 생성 제안
- **Hook** - PreToolUse 훅 생성 제안

## 설정 옵션

### Claude Code 설정

```json
{
  "mcpServers": {
    "gido-muse": {
      "command": "gido",
      "args": ["muse", "mcp"],
      "env": {
        "GIDO_MUSE_LOG": "false"
      }
    }
  },
  "skills": ["gido:muse"],
  "autoApproveEnabled": false
}
```

### 환경 변수

| 변수 | 설명 | 기본값 |
|------|------|--------|
| `GIDO_MUSE_LOG` | MUSE 로깅 활성화 | `false` |
| `GIDO_MUSE_PATH` | MUSE 데이터 경로 | `.gido/muse` |

## 추가 자료

- [MUSE Architecture](../muse-architecture.md)
- [Phase 11 Plan](../plans/2026-02-08-muse-phase11-claude-skills.md)
- [GIDO Constitution](../constitution.md)
