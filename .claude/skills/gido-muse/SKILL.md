---
description: GIDO MUSE - Spec-Driven Development Memory Assistant
name: gido:muse
version: 1.0.0
author: GIDO Project
tags: [muse, memory, patterns, instincts, tdd, rust]
---

# GIDO MUSE

GIDO 프로젝트의 학습된 패턴, 본능, 영구 기억을 검색하고 활용하는 스킬입니다.

## 사용 시기

- 프로젝트 패턴을 찾을 때
- 이전 에러 해결 방법을 찾을 때
- 코드 스타일을 확인할 때
- 학습된 본능을 활용할 때
- TDD 워크플로우를 따를 때

## 자동 컨텍스트

이 스킬이 활성화되면 자동으로 다음 컨텍스트가 주입됩니다:

1. **SOUL.md** - GIDO 어시스턴트 정체성
2. **MEMORY.md** - 영구 기억에서 관련 내용
3. **관련 패턴** - 현재 작업과 관련된 학습 패턴 (최대 5개)
4. **관련 본능** - 도메인별 학습된 본능

## 슬래시 명령어

### `/gido:muse`

MUSE 대시보드를 표시합니다.

**출력:**
- 총 관찰 수
- 감지된 패턴 수
- 학습된 본능 수
- 수락률
- 활성 도메인 목록

### `/gido:muse patterns [keyword]`

학습된 패턴을 검색합니다.

**인자:**
- `keyword` (선택): 필터링할 키워드

**예시:**
```
/gido:muse patterns
/gido:muse patterns TDD
/gido:muse patterns borrow checker
```

**출력:**
- 패턴 ID
- 패턴 내용
- 신뢰도
- 발생 횟수
- 도메인

### `/gido:muse instincts [domain]`

본능을 도메인별로 확인합니다.

**인자:**
- `domain` (선택): 필터링할 도메인

**도메인 목록:**
- `code-style` - 코드 스타일 패턴
- `testing` - 테스트 관련 패턴
- `git` - Git 워크플로우
- `debugging` - 디버깅 패턴
- `file-org` - 파일 구조
- `tooling` - 도구 사용
- `gido-rules` - GIDO 헌법 준수

**예시:**
```
/gido:muse instincts
/gido:muse instincts code-style
/gido:muse instincts testing
```

**출력:**
- 본능 ID
- 트리거 조건
- 액션
- 신뢰도
- 증거

### `/gido:muse memory [query]`

영구 기억을 검색합니다.

**인자:**
- `query` (선택): 검색어

**예시:**
```
/gido:muse memory
/gido:muse memory "Cargo 실행 위치"
/gido:muse memory "borrow checker"
```

**출력:**
- MEMORY.md 내용
- 검색어와 관련된 섹션

### `/gido:muse search <query> [mode]`

하이브리드 검색을 실행합니다.

**인자:**
- `query` (필수): 검색어
- `mode` (선택): 검색 모드
  - `keyword` (기본): BM25 키워드 검색
  - `semantic`: 벡터 시맨틱 검색
  - `hybrid`: 하이브리드 + 리랭킹 (최고 품질)

**예시:**
```
/gido:muse search "authentication logic"
/gido:muse search "에러 해결" hybrid
/gido:muse search "TDD 패턴" semantic
```

**출력:**
- 검색 결과 목록
- 관련도 점수
- 소스 레이어

### `/gido:muse evolve --domain <domain>`

도메인 본능을 진화시켜 스킬/규칙/훅 제안을 생성합니다.

**인자:**
- `--domain <domain>` (필수): 진화시킬 도메인

**예시:**
```
/gido:muse evolve --domain testing
/gido:muse evolve --domain code-style
```

**출력:**
- 진화 제안 (스킬/규칙/훅)
- 제안 ID
- 신뢰도

## GIDO 프로젝트 규칙

이 스킬은 다음 GIDO 규칙을 준수합니다:

### 헌법 준수 (Constitution)

- **K-TDD-001**: 프로덕션 코드 작성 전 실패하는 테스트를 먼저 작성
- **K-TDD-002**: 테스트 없이 머지하지 않음
- **K-SPEC-001**: requirements.md에 없는 기능은 구현하지 않음
- **K-SPEC-002**: EARS + RFC 2119 표기법 사용
- **K-SEC-001**: 시크릿 하드코딩 금지

### 프로젝트 구조

- **Cargo 실행 위치**: 모든 Cargo 명령은 `GIDO/` 디렉토리에서 실행
- **.gido 위치**: 프로젝트 루트 (`/mnt/d/DEV/KLIC-SpecDriven/.gido/`)
- **경로 접근**: `crate::gido_paths::*` 모듈 사용 (절대 경로 하드코딩 금지)

### 웹 명령어

```bash
# 개발 서버
cd GIDO/web && npm run dev

# 프로덕션 빌드
cd GIDO/web && npm run build

# 전체 빌드
cd GIDO/web && npm run build && cd .. && cargo build --release
```

## TDD 워크플로우

GIDO는 테스트 우선 개발을 엄격히 따릅니다:

1. **RED**: 실패하는 테스트 작성
2. **GREEN**: 테스트 통과하는 최소 코드 작성
3. **REFACTOR**: 코드 개선
4. **커밋**: 테스트 포함 커밋

## 예시 워크플로우

### 상황 1: TDD로 새 기능 구현

```
사용자: "TDD로 인증 함수를 만들어줘"

→ /gido:muse skill 활성화
→ SOUL.md 로드: "TDD 가이드" 페르소나
→ MEMORY.md 로드: "TDD 패턴" 검색
→ muse_patterns("TDD"): 관련 패턴 5개 발견
→ muse_instincts("testing"): TDD 본능 확인

→ Claude가 TDD 패턴에 따라 RED 테스트 작성
→ 사용자 확인 후 GREEN 구현
→ REFACTOR 후 커밋
```

### 상황 2: 에러 해결

```
사용자: "borrow checker 에러가 나"

→ /gido:muse search "borrow checker"
→ 관련 에러 패턴과 해결책 검색
→ muse_errors: "borrow" 관련 에러 학습 내역

→ Claude가 해결 패턴 제시
→ 수정 후 피드백 저장
```

### 상황 3: 코드 스타일 확인

```
사용자: "이 프로젝트의 함수 명명 규칙은?"

→ /gido:muse instincts code-style
→ 함수 명명 관련 본능 출력
→ snake_case, 명시적 이름 등 규칙 제시
```

## MCP 도구

이 스킬은 MCP 서버와 통합하여 다음 도구를 제공합니다:

| 도구 | 설명 |
|------|------|
| `muse_search` | BM25 키워드 검색 |
| `muse_vsearch` | 벡터 시맨틱 검색 |
| `muse_query` | 하이브리드 + 리랭킹 |
| `muse_get` | 문서/패턴/본능 조회 |
| `muse_instincts_list` | 모든 본능 목록 |
| `muse_memory_recall` | 컨텍스트 기억 조회 |
| `muse_patterns` | 패턴 목록 |
| `muse_suggest` | 대기 중 제안 |
| `muse_accept` | 제안 수락 |
| `muse_reject` | 제안 거부 |

## 설정

### Claude Code 설정

`~/.claude/settings.json` 또는 프로젝트 `.claude/settings.json`:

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
  "skills": ["gido:muse"]
}
```

### 프로젝트별 스킬 추천

프로젝트 루트 `.claude/SKILLS.md`:

```markdown
## Recommended Skills

- **gido:muse** - GIDO 프로젝트의 학습된 패턴과 기억을 활용합니다.
```

## 버전

- **SKILL.md**: 1.0.0
- **MUSE**: Phase 11 구현
- **의존**: Phase 8 (6-Layer Context), Phase 9 (MCP Server)

---

## Changelog

### 1.0.0 (2026-02-08)
- 초기 스킬 릴리스
- 6개 슬래시 명령어
- 자동 컨텍스트 주입
- MCP 통합
