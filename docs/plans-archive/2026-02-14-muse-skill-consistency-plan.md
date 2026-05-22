# MUSE 스킬 일관성 표준화 Implementation Plan

> **Status**: ✅ **COMPLETED** (2026-02-14)

**Goal:** MUSE가 자동 생성한 6개 스킬을 GIDO 공식 스킬과 동일한 형식으로 변환하고, 향후 생성 시 일관성을 보장하는 템플릿을 정의한다.

**Architecture:** 기존 `.gido/muse/skills/` 내 6개 마크다운 파일을 GIDO 표준 frontmatter + 한국어 섹션 구조로 변환. 파일명을 `muse:skill:<domain>.md` 패턴으로 변경. 스킬 생성 템플릿 추가.

**Tech Stack:** Markdown, YAML frontmatter

## Execution Summary

| Task | Description | Status |
|------|-------------|--------|
| 1 | 스킬 생성 템플릿 정의 | ✅ |
| 2 | api-handler 변환 | ✅ |
| 3 | llm-provider 변환 | ✅ |
| 4 | code-analyzer 변환 | ✅ |
| 5 | compliance-checker 변환 | ✅ |
| 6 | react-query-hook 변환 | ✅ |
| 7 | cli-command 변환 | ✅ |
| 8 | memory.md 참조 업데이트 | ✅ |
| 9 | 검증 | ✅ |

**추가 정리:**
- `GIDO/.claude/skills/gido/` 레거시 스킬 10개 삭제
- 깨진 symlink 2개 정리 (main-modules, sub-modules 구조 삭제에 따른 잔여물)

---

### Task 1: 스킬 생성 템플릿 정의

**Files:**
- Create: `.gido/muse/templates/skill.md`

**Step 1: 템플릿 파일 생성**

```markdown
---
name: gido:muse:skill:{{도메인}}
description: {{한국어 설명}}
category: muse
source: auto
domain: {{도메인}}
confidence: {{0.0-1.0}}
occurrences: {{발견 횟수}}
created_at: "{{YYYY-MM-DD}}"
updated_at: "{{YYYY-MM-DD}}"
related:
  - {{관련 스킬/명령어}}
---

# /gido:muse:skill:{{도메인}} - {{한국어 제목}}

## 개요
{{1-2줄 설명}}

## 사용 시점

**사용 경우:**
- {{사용 케이스}}

**사용하지 않는 경우:**
- {{비사용 케이스}}

## 패턴

### 1. {{패턴 이름}}

\```{{language}}
// 코드 예시
\```

## 적용 파일

| 파일 | 발생 횟수 |
|------|----------|
| `{{경로}}` | {{N}}회 |

## 신뢰도
{{N}}% ({{M}}회 발생 기준)

## 관련 명령어

| 명령어 | 용도 |
|--------|------|
| `/gido:{{command}}` | {{설명}} |
```

**Step 2: 디렉토리 확인**

Run: `ls .gido/muse/templates/ 2>/dev/null || echo "directory needs creation"`
Expected: directory needs creation (or existing contents)

**Step 3: Commit**

```bash
git add .gido/muse/templates/skill.md
git commit -m "feat(muse): add MUSE skill generation template with GIDO-compatible frontmatter"
```

---

### Task 2: api-handler 스킬 변환

**Files:**
- Delete: `.gido/muse/skills/api-handler.md`
- Create: `.gido/muse/skills/muse:skill:api-handler.md`

**Step 1: 표준 형식으로 새 파일 작성**

```markdown
---
name: gido:muse:skill:api-handler
description: Axum 비동기 API 핸들러 패턴
category: muse
source: auto
domain: api
confidence: 0.92
occurrences: 132
created_at: "2026-02-10"
updated_at: "2026-02-14"
related:
  - gido:muse:skill:llm-provider
  - gido:code:create
---

# /gido:muse:skill:api-handler - Axum API 핸들러 패턴

## 개요
GIDO 웹 API에서 사용하는 Axum 비동기 핸들러의 표준 구현 패턴입니다.

## 사용 시점

**사용 경우:**
- 새 API 엔드포인트 추가
- RESTful 핸들러 작성
- 웹 서비스 라우트 정의

**사용하지 않는 경우:**
- CLI 명령어 핸들러 (대신 cli-command 스킬 사용)
- 정적 파일 서빙

## 패턴

### 1. 핸들러 구조

\```rust
use axum::{Json, Extension};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct Request {
    pub message: String,
}

pub async fn handler(
    Json(req): Json<Request>,
    // Extension(state): Extension<AppState>,
) -> Result<Json<Response>, ApiError>
{
    // Handler logic
    Ok(Json(Response { result }))
}
\```

### 2. 라우트 등록

\```rust
// src/commands/web/mod.rs
.route("/api/endpoint", axum::routing::post(handler))
\```

### 3. 에러 처리

\```rust
pub enum ApiError {
    BadRequest(String),
    Internal(String),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            ApiError::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg),
            ApiError::Internal(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg),
        };
        (status, Json(json!({ "error": message }))).into_response()
    }
}
\```

## 적용 파일

| 파일 | 발생 횟수 |
|------|----------|
| `src/commands/web/handlers/analysis/*.rs` | 6개 파일 |
| `src/commands/web/handlers/amen.rs` | 2회 |
| `src/commands/web/handlers/assistant.rs` | 6회 |
| `src/commands/web/handlers/autofix.rs` | 8회 |

## 신뢰도
92% (132회 발생 기준)

## 관련 명령어

| 명령어 | 용도 |
|--------|------|
| `/gido:code:create` | 스펙에서 코드 생성 |
| `/gido:muse:analyze` | 패턴 분석 |
```

**Step 2: 구 파일 삭제**

Run: `rm .gido/muse/skills/api-handler.md`

**Step 3: Commit**

```bash
git add .gido/muse/skills/
git commit -m "refactor(muse): convert api-handler skill to GIDO standard format"
```

---

### Task 3: llm-provider 스킬 변환

**Files:**
- Delete: `.gido/muse/skills/llm-provider.md`
- Create: `.gido/muse/skills/muse:skill:llm-provider.md`

**Step 1: 표준 형식으로 새 파일 작성**

frontmatter:
```yaml
---
name: gido:muse:skill:llm-provider
description: LLM 프로바이더 추상화 패턴
category: muse
source: auto
domain: llm
confidence: 0.90
occurrences: 33
created_at: "2026-02-10"
updated_at: "2026-02-14"
related:
  - gido:muse:skill:api-handler
  - gido:code:create
---
```

제목: `# /gido:muse:skill:llm-provider - LLM 프로바이더 추상화 패턴`

섹션 변환:
- `## Domain` → `## 개요` (내용: "GIDO에서 다중 AI 프로바이더를 지원하기 위한 추상화 패턴입니다.")
- `## When to Use` → `## 사용 시점`
- `## Pattern` → `## 패턴` (하위 제목들 한국어화: Provider Trait→프로바이더 트레이트, Provider Implementation→프로바이더 구현, Context Builder→컨텍스트 빌더)
- `## Files Using This Pattern` → `## 적용 파일` (테이블 형식으로)
- `## Confidence` → `## 신뢰도`
- `## Validation` 섹션 제거 (신뢰도에 통합)

코드 블록은 그대로 유지.

**Step 2: 구 파일 삭제, Commit**

```bash
rm .gido/muse/skills/llm-provider.md
git add .gido/muse/skills/
git commit -m "refactor(muse): convert llm-provider skill to GIDO standard format"
```

---

### Task 4: code-analyzer 스킬 변환

**Files:**
- Delete: `.gido/muse/skills/code-analyzer.md`
- Create: `.gido/muse/skills/muse:skill:code-analyzer.md`

**Step 1: 표준 형식으로 새 파일 작성**

frontmatter:
```yaml
---
name: gido:muse:skill:code-analyzer
description: 다중 언어 코드 분석기 트레이트 패턴
category: muse
source: auto
domain: analysis
confidence: 0.88
occurrences: 11
created_at: "2026-02-10"
updated_at: "2026-02-14"
related:
  - gido:muse:skill:compliance-checker
  - gido:analyze:reverse
---
```

제목: `# /gido:muse:skill:code-analyzer - 코드 분석기 트레이트 패턴`

섹션 변환 (Task 3과 동일 패턴):
- 개요: "GIDO에서 다중 프로그래밍 언어를 분석하기 위한 트레이트 기반 파서 패턴입니다."
- 패턴 하위 제목: Analyzer Trait→분석기 트레이트, Tree-sitter Integration→Tree-sitter 통합, Specific Implementations→언어별 구현체

**Step 2: 구 파일 삭제, Commit**

```bash
rm .gido/muse/skills/code-analyzer.md
git add .gido/muse/skills/
git commit -m "refactor(muse): convert code-analyzer skill to GIDO standard format"
```

---

### Task 5: compliance-checker 스킬 변환

**Files:**
- Delete: `.gido/muse/skills/compliance-checker.md`
- Create: `.gido/muse/skills/muse:skill:compliance-checker.md`

**Step 1: 표준 형식으로 새 파일 작성**

frontmatter:
```yaml
---
name: gido:muse:skill:compliance-checker
description: AI 기본법 준수 검사 모듈 패턴
category: muse
source: auto
domain: compliance
confidence: 0.95
occurrences: 28
created_at: "2026-02-14"
updated_at: "2026-02-14"
related:
  - gido:check:compliance
  - gido:check:security
---
```

제목: `# /gido:muse:skill:compliance-checker - AI 기본법 준수 검사 패턴`

섹션 변환:
- 개요: "GIDO에서 한국 AI 기본법(K-LAW) 준수를 검사하는 모듈의 표준 구현 패턴입니다."
- 패턴 하위: Module Structure→모듈 구조, Consistent Error Categories→에러 카테고리 구조, Coordinator→조정자 (mod.rs)

**Step 2: 구 파일 삭제, Commit**

```bash
rm .gido/muse/skills/compliance-checker.md
git add .gido/muse/skills/
git commit -m "refactor(muse): convert compliance-checker skill to GIDO standard format"
```

---

### Task 6: react-query-hook 스킬 변환

**Files:**
- Delete: `.gido/muse/skills/react-query-hook.md`
- Create: `.gido/muse/skills/muse:skill:react-query-hook.md`

**Step 1: 표준 형식으로 새 파일 작성**

frontmatter:
```yaml
---
name: gido:muse:skill:react-query-hook
description: React Query 데이터 페칭 훅 패턴
category: muse
source: auto
domain: frontend
confidence: 0.97
occurrences: 21
created_at: "2026-02-14"
updated_at: "2026-02-14"
related:
  - gido:muse:skill:api-handler
---
```

제목: `# /gido:muse:skill:react-query-hook - React Query 훅 패턴`

섹션 변환:
- 개요: "GIDO 웹 프론트엔드에서 서버 상태 관리를 위한 React Query 기반 데이터 페칭 패턴입니다."
- 패턴 하위: API Client→API 클라이언트, Feature API Module→기능별 API 모듈, Custom Hook→커스텀 훅, Mutation Hook→뮤테이션 훅, Query Key Convention→쿼리 키 컨벤션

**Step 2: 구 파일 삭제, Commit**

```bash
rm .gido/muse/skills/react-query-hook.md
git add .gido/muse/skills/
git commit -m "refactor(muse): convert react-query-hook skill to GIDO standard format"
```

---

### Task 7: cli-command 스킬 변환

**Files:**
- Delete: `.gido/muse/skills/cli-command.md`
- Create: `.gido/muse/skills/muse:skill:cli-command.md`

**Step 1: 표준 형식으로 새 파일 작성**

frontmatter:
```yaml
---
name: gido:muse:skill:cli-command
description: Clap 기반 CLI 명령어 구조 패턴
category: muse
source: auto
domain: cli
confidence: 0.98
occurrences: 14
created_at: "2026-02-14"
updated_at: "2026-02-14"
related:
  - gido:muse:skill:api-handler
---
```

제목: `# /gido:muse:skill:cli-command - CLI 명령어 구조 패턴`

섹션 변환:
- 개요: "GIDO CLI에서 Clap 기반 서브커맨드를 정의하는 표준 구현 패턴입니다."
- 패턴 하위: Command Definition→명령어 정의, Action Enum→액션 enum, Handler Function→핸들러 함수, Naming Conventions→네이밍 컨벤션

**Step 2: 구 파일 삭제, Commit**

```bash
rm .gido/muse/skills/cli-command.md
git add .gido/muse/skills/
git commit -m "refactor(muse): convert cli-command skill to GIDO standard format"
```

---

### Task 8: memory.md 스킬 참조 업데이트

**Files:**
- Modify: `.gido/muse/memory.md` (lines 39, 45, 51, 57, 63, 69)

**Step 1: 파일명 참조 업데이트**

변경할 6개 라인:

| 현재 | 변경 |
|------|------|
| `.gido/muse/skills/api-handler.md` | `.gido/muse/skills/muse:skill:api-handler.md` |
| `.gido/muse/skills/llm-provider.md` | `.gido/muse/skills/muse:skill:llm-provider.md` |
| `.gido/muse/skills/code-analyzer.md` | `.gido/muse/skills/muse:skill:code-analyzer.md` |
| `.gido/muse/skills/compliance-checker.md` | `.gido/muse/skills/muse:skill:compliance-checker.md` |
| `.gido/muse/skills/react-query-hook.md` | `.gido/muse/skills/muse:skill:react-query-hook.md` |
| `.gido/muse/skills/cli-command.md` | `.gido/muse/skills/muse:skill:cli-command.md` |

**Step 2: Commit**

```bash
git add .gido/muse/memory.md
git commit -m "docs(muse): update memory.md skill file references to new naming convention"
```

---

### Task 9: 검증

**Step 1: 모든 MUSE 스킬 파일이 새 네이밍 패턴인지 확인**

Run: `ls .gido/muse/skills/`
Expected: 6개 파일 모두 `muse:skill:*.md` 패턴

**Step 2: 구 파일이 남아있지 않은지 확인**

Run: `ls .gido/muse/skills/ | grep -v "muse:skill:"`
Expected: 출력 없음 (모든 파일이 새 패턴)

**Step 3: 모든 파일에 frontmatter가 있는지 확인**

Run: `head -1 .gido/muse/skills/muse:skill:*.md`
Expected: 모든 파일이 `---`로 시작

**Step 4: 템플릿 파일 존재 확인**

Run: `cat .gido/muse/templates/skill.md | head -5`
Expected: frontmatter 시작
