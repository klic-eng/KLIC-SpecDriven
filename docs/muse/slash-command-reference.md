# MUSE Claude Skill 슬래시 명령어 레퍼런스

## 개요

GIDO MUSE 스킬은 6개의 슬래시 명령어를 제공합니다.

---

## `/gido:muse`

**설명:** MUSE 대시보드를 표시합니다.

**사용법:**
```
/gido:muse
```

**출력:**
- 총 관찰 수 (Observations)
- 감지된 패턴 수 (Patterns)
- 학습된 본능 수 (Instincts)
- 수락률 (Acceptance Rate)
- 활성 도메인 목록
- 마지막 분석 시간

**예시:**
```
=== GIDO MUSE Dashboard ===

Total Observations: 234
Detected Patterns: 45
Learned Instincts: 12
Pending Suggestions: 3
Acceptance Rate: 87.5%

Active Domains: code-style, testing, git

Last Analysis: 2026-02-08 10:30
```

---

## `/gido:muse patterns [keyword]`

**설명:** 학습된 패턴을 검색합니다.

**인자:**
- `keyword` (선택): 필터링할 키워드

**사용법:**
```
/gido:muse patterns
/gido:muse patterns TDD
/gido:muse patterns "borrow checker"
```

**출력:**
- 패턴 ID
- 패턴 내용
- 신뢰도 (confidence)
- 발생 횟수 (count)
- 도메인

**예시:**
```
/gido:muse patterns TDD

=== MUSE Patterns: TDD ===

[P001] confidence: 0.95, count: 23
"Always write tests before implementation"
Domain: testing

[P002] confidence: 0.88, count: 15
"Test file must mirror src structure"
Domain: testing
...
```

---

## `/gido:muse instincts [domain]`

**설명:** 본능을 도메인별로 확인합니다.

**인자:**
- `domain` (선택): 필터링할 도메인

**도메인 목록:**
| 도메인 | 설명 |
|--------|------|
| `code-style` | 코드 스타일 패턴 |
| `testing` | 테스트 관련 패턴 |
| `git` | Git 워크플로우 |
| `debugging` | 디버깅 패턴 |
| `file-org` | 파일 구조 |
| `tooling` | 도구 사용 |
| `gido-rules` | GIDO 헌법 준수 |

**사용법:**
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
- 증거 (Evidence)
- 도메인

**예시:**
```
/gido:muse instincts testing

=== MUSE Instincts: testing ===

[inst_001] confidence: 0.92
Trigger: "when writing new functions"
Action: "Write test first, then implement"
Evidence: "Observed 23 instances of TDD pattern"
Domain: testing

[inst_002] confidence: 0.85
Trigger: "when test coverage is below 80%"
Action: "Add additional test cases"
Evidence: "Coverage warning triggered 15 times"
Domain: testing
...
```

---

## `/gido:muse memory [query]`

**설명:** 영구 기억을 검색합니다.

**인자:**
- `query` (선택): 검색어

**사용법:**
```
/gido:muse memory
/gido:muse memory "Cargo 실행 위치"
/gido:muse memory "borrow checker"
```

**출력:**
- MEMORY.md 내용
- 검색어와 관련된 섹션

**예시:**
```
/gido:muse memory "Cargo 실행"

=== MUSE Memory ===

## Cargo 실행 위치

모든 Cargo 명령은 `GIDO/` 디렉토리에서 실행해야 합니다.

```bash
cd GIDO
cargo build
cargo test
```
```

---

## `/gido:muse search <query> [mode]`

**설명:** 하이브리드 검색을 실행합니다.

**인자:**
- `query` (필수): 검색어
- `mode` (선택): 검색 모드
  - `keyword` (기본): BM25 키워드 검색
  - `semantic`: 벡터 시맨틱 검색
  - `hybrid`: 하이브리드 + 리랭킹 (최고 품질)

**사용법:**
```
/gido:muse search "authentication logic"
/gido:muse search "에러 해결" hybrid
/gido:muse search "TDD 패턴" semantic
```

**출력:**
- 검색 결과 목록
- 관련도 점수
- 소스 레이어

**예시:**
```
/gido:muse search "borrow checker" hybrid

=== MUSE Search: borrow checker (mode: hybrid) ===

Found 8 results in 15ms

1. [ErrorLearnings] (95%)
Use clone() when ownership is needed instead of moving
Source: .gido/muse/observations/001.jsonl

2. [CodePatterns] (82%)
Prefer &str over String for function parameters
Source: .gido/muse/patterns/042.jsonl

3. [ProjectRules] (75%)
Follow Rust ownership rules strictly
Source: CLAUDE.md
...
```

---

## `/gido:muse evolve --domain <domain>`

**설명:** 도메인 본능을 진화시켜 스킬/규칙/훅 제안을 생성합니다.

**인자:**
- `--domain <domain>` (필수): 진화시킬 도메인

**사용법:**
```
/gido:muse evolve --domain testing
/gido:muse evolve --domain code-style
```

**전제 조건:**
- 해당 도메인에 3개 이상의 본능이 있어야 함

**출력:**
- 진화 제안 타입 (skill/rule/hook)
- 제안 제목
- 제안 설명
- 신뢰도

**예시:**
```
/gido:muse evolve --domain testing

=== Evolution Suggestion for testing ===

Type: skill
Title: Evolve testing domain

Based on 7 instincts in testing domain, consider creating a skill

Confidence: 87%

[제안 생성됨: SKILL.md 파일이 준비되었습니다]
```

---

## CLI에서 직접 실행하기

로컬 터미널에서도 동일한 명령을 실행할 수 있습니다:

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

---

## 관련 자료

- [사용 가이드](claude-skill-guide.md)
- [Phase 11 계획](../plans/2026-02-08-muse-phase11-claude-skills.md)
- [MUSE 아키텍처](muse-architecture.md)
