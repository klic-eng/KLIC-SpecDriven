# MUSE 스킬 일관성 표준화 디자인

**날짜**: 2026-02-14
**상태**: implemented
**범위**: `.gido/muse/skills/` 내 스킬 파일 표준화

---

## 문제 정의

MUSE가 자동 생성한 스킬 파일이 GIDO 공식 스킬과 다음 측면에서 불일치:

1. **Frontmatter 부재** - GIDO 스킬은 YAML frontmatter 필수, MUSE 스킬은 없음
2. **파일명 컨벤션 불일치** - GIDO: `code:create.md` (콜론), MUSE: `api-handler.md` (케밥)
3. **제목 형식 불일치** - GIDO: `# /gido:command - 한국어 제목`, MUSE: `# SKILL: English Title`
4. **섹션 구조 불일치** - GIDO: 한국어 섹션명, MUSE: 영어 섹션명
5. **언어 혼재** - GIDO: 한국어 중심, MUSE: 영어 중심

## 접근 방식

**생성 시점 표준화** (접근 A)

- MUSE 스킬 생성 시 GIDO 표준 형식으로 출력
- 기존 6개 스킬 일괄 변환
- 스킬 템플릿 정의하여 향후 일관성 보장

## 상세 설계

### 1. 파일명 컨벤션

```
현재:  api-handler.md
변경:  muse:skill:api-handler.md
```

GIDO 기존 스킬(`code:create.md`, `muse:analyze.md`)과 동일한 콜론 구분자 사용.

네임스페이스: `muse:skill:<domain>`

### 2. Frontmatter 스키마

```yaml
---
name: gido:muse:skill:<domain>
description: <한국어 설명>
category: muse
source: auto                    # auto | manual
domain: <도메인>                 # api, compliance, frontend, cli 등
confidence: 0.92                # 0.0-1.0
occurrences: 132                # 코드베이스 내 발견 횟수
created_at: "YYYY-MM-DD"
updated_at: "YYYY-MM-DD"
related:
  - gido:muse:skill:<other>
  - gido:<command>
---
```

**GIDO 호환 필드**: `name`, `description`, `category`, `related`
**MUSE 확장 필드**: `source`, `domain`, `confidence`, `occurrences`, `created_at`, `updated_at`

### 3. 본문 섹션 구조

```markdown
# /gido:muse:skill:<domain> - <한국어 제목>

## 개요
<1-2줄 설명>

## 사용 시점
**사용 경우:**
- ...

**사용하지 않는 경우:**
- ...

## 패턴

### 1. <패턴 이름>

\```<language>
// 코드 예시
\```

### 2. <패턴 이름>
...

## 적용 파일

| 파일 | 발생 횟수 |
|------|----------|
| `src/...` | N회 |

## 신뢰도
N% (M회 발생 기준)

## 관련 명령어

| 명령어 | 용도 |
|--------|------|
| `/gido:...` | ... |
```

### 4. 파일명 매핑 (기존 → 신규)

| 현재 파일명 | 변경 파일명 |
|------------|-----------|
| `api-handler.md` | `muse:skill:api-handler.md` |
| `llm-provider.md` | `muse:skill:llm-provider.md` |
| `code-analyzer.md` | `muse:skill:code-analyzer.md` |
| `compliance-checker.md` | `muse:skill:compliance-checker.md` |
| `react-query-hook.md` | `muse:skill:react-query-hook.md` |
| `cli-command.md` | `muse:skill:cli-command.md` |

### 5. 변경 범위

| 작업 | 파일 | 설명 |
|------|------|------|
| 기존 스킬 변환 | `.gido/muse/skills/` 6개 | frontmatter 추가 + 파일명 변경 + 섹션 한국어화 |
| 템플릿 생성 | `.gido/muse/templates/skill.md` | 새 스킬 생성 시 참조 템플릿 |
| muse:analyze 업데이트 | 스킬 문서 | 스킬 생성 시 표준 형식 사용 지시 추가 |
| memory.md 업데이트 | `.gido/muse/memory.md` | 스킬 목록 파일명 반영 |

### 6. 비변경 사항

- `instincts.jsonl` 형식 유지 (JSONL은 별도 도메인)
- `rules/gido-coding.toml` 형식 유지 (TOML 규칙 파일은 별도)
- `memory.md` 구조는 현행 유지 (파일명 참조만 업데이트)
- GIDO 공식 스킬 (`~/.claude/skills/gido/`) 변경 없음

## 성공 기준

1. ~~모든 MUSE 스킬에 YAML frontmatter 존재~~ ✅ 완료
2. ~~파일명이 `muse:skill:<domain>.md` 패턴 준수~~ ✅ 완료
3. ~~본문 섹션이 한국어 표준 구조 준수~~ ✅ 완료
4. ~~`name` 필드가 `gido:muse:skill:<domain>` 패턴 준수~~ ✅ 완료
5. 향후 `/gido:muse:analyze`가 생성하는 스킬도 동일 형식 (템플릿 준비됨)

## 추가 정리 (2026-02-14)

- ✅ `GIDO/.claude/skills/gido/` 레거시 스킬 10개 삭제 (v0.2.0 구버전)
- ✅ 깨진 symlink 정리: `core` → `.gido/main-modules/gido`, `ecc` → `.gido/sub-modules/...`
- `GIDO/.claude/skills/ecc/` (everything-claude-code) 유지
