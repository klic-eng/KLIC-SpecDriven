# `/gido:spec` namespace

**역할**: 스펙 CRUD·검증·인터뷰

**커맨드 수**: 9

> ⚠️ Auto-generated from `GIDO/marketplace/plugins/gido/commands/spec/*.md`.
> 편집은 소스 파일에서 하고 `python3 GIDO/scripts/gen-namespace-docs.py`를 다시 실행하세요.

## 🗺️ 한눈에 보는 흐름

```mermaid
flowchart LR
    interview([/gido:spec:interview/]) -.->|or| new
    new([/gido:spec:new/]) --> edit([/gido:spec:edit/])
    edit --> validate([/gido:spec:validate/])
    validate -->|approved| status([/gido:spec:status/])
    status --> sync([/gido:spec:sync/])
    validate --> parse([/gido:spec:parse/])
    parse --> export([/gido:spec:export/])
    new -.-> list([/gido:spec:list/])
```

## 🔎 빠른 인덱스

| 커맨드 | 설명 |
|--------|------|
| [`/gido:spec:edit`](#gido-spec-edit) | 스펙 편집 (문서 수정) |
| [`/gido:spec:export`](#gido-spec-export) | 스펙 내보내기 |
| [`/gido:spec:interview`](#gido-spec-interview) | YC 스타일 제품 질문 → EARS 요구사항 스펙 생성 인터뷰 |
| [`/gido:spec:list`](#gido-spec-list) | 스펙 목록 조회 |
| [`/gido:spec:new`](#gido-spec-new) | 새 스펙 생성 (EARS + RFC 2119) |
| [`/gido:spec:parse`](#gido-spec-parse) | 스펙 파싱 (마크다운 → JSON) |
| [`/gido:spec:status`](#gido-spec-status) | 스펙 상태 확인 |
| [`/gido:spec:sync`](#gido-spec-sync) | 출하 후 스펙/문서 동기화 — 코드 변경을 스펙에 반영하고 문서 업데이트 |
| [`/gido:spec:validate`](#gido-spec-validate) | 스펙 검증 (EARS + RFC 2119) |

---

## `/gido:spec:edit`

> 기존 스펙 문서를 편집한다. 요구사항 추가/수정/삭제 후 자동 검증으로 형식 오류를 방지한다.

**CLI**: `gido spec edit <name>`

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `name` | string | ✅ | 기능명 |
| `--file` | string | — | 편집할 문서 (기본: requirements) |
| `--editor` | string | — | 사용할 에디터 (vi, nano, code, auto) |
| `--validate` | boolean | — | 편집 후 자동 검증 |

**예시**:

```bash
# Edit requirements.md
gido spec edit user-auth
# Edit architecture.md
gido spec edit user-auth --file architecture
# Edit in VS Code and validate
gido spec edit user-auth --editor code --validate
```

**연관 커맨드**: `/gido:spec:new` · `/gido:spec:validate`

**워크플로우** — *Spec Edit Workflow*:

`/gido:spec:edit` → `/gido:spec:validate`

---

## `/gido:spec:export`

> 스펙을 다양한 형식으로 내보냅니다.

**CLI**: `gido spec export [name]`

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `name` | string | — | 내보낼 스펙 (없으면 전체) |
| `--format` | string | — | 출력 형식 (json, markdown, html, csv) |
| `--output` | string | — | 출력 파일 |

**예시**:

```bash
# Export spec as markdown
gido spec export user-auth
# Export as JSON
gido spec export user-auth --format json
# Export all specs to HTML
gido spec export --format html --output specs.html
```

**연관 커맨드**: `/gido:spec:list` · `/gido:util:export`

**워크플로우** — *Spec Export Workflow*:

`/gido:spec:export`

---

## `/gido:spec:interview`

> YC 스타일 제품 질문 → EARS 요구사항 스펙 생성 인터뷰

**CLI**: `gido spec interview [options]`

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `--mode` | string | — | Interview mode (startup\|builder\|internal) |
| `--target` | string | — | Target spec name to create after interview |
| `--tier` | string | — | Target tier (mvp\|core\|product\|rfp) |

**예시**:

```bash
# Start interactive product interrogation
gido spec interview
# YC-style startup diagnostic
gido spec interview --mode startup
```

**연관 커맨드**: `/gido:spec` · `/gido:spec:new`

---

## `/gido:spec:list`

> `.gido/specs/` 디렉토리의 모든 스펙 목록을 조회합니다.

**CLI**: `gido spec list`

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `--verbose` | boolean | — | 상세 정보 표시 |
| `--filter` | string | — | 필터 키워드 (스펙명 검색) |

**예시**:

```bash
# List all specs
gido spec list
# List with detailed info
gido spec list --verbose
# Filter specs containing 'auth'
gido spec list --filter auth
```

**연관 커맨드**: `/gido:spec:new` · `/gido:spec:status` · `/gido:project:status`

**워크플로우** — *Spec Overview Workflow*:

`/gido:spec:list` → `/gido:spec:status`

---

## `/gido:spec:new`

> EARS (Easy Approach to Requirements Syntax) + RFC 2119 형식의 새 스펙을 생성합니다.

**CLI**: `gido spec new <name>`

**💡 사용 시점**:

**사용:**
- 새 기능 요구사항 작성 시작
- 프로젝트 초기 스펙 구조 생성
- 템플릿 기반 스펙 작성
**사용하지 않음:**
- 기존 스펙 수정 (use `/gido:spec:edit`)

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `name` | string | ✅ | 기능명 (예: user-auth, post-editor) |
| `--tier` | string | — | 목표 티어 (mvp, core, product, rfp) |
| `--template` | string | — | 템플릿 사용 (api, ui, batch) |
| `--interactive` | boolean | — | 단계별 인터랙티브 모드 |
| `--auto-classify` | boolean | — | 프로젝트 스캔으로 작업 크기 자동 분류 |
| `--scan-path` | string | — | 자동 분류 대상 경로 (기본: src/) |

**예시**:

```bash
# Create new user authentication spec
gido spec new user-auth
# Create spec from API template
gido spec new payment-api --template api
# Create spec with interactive prompts
gido spec new dashboard --interactive
```

**연관 커맨드**: `/gido:spec:edit` · `/gido:spec:validate` · `/gido:check:spec`

**워크플로우** — *Spec Creation Workflow*:

`/gido:spec:new` → `/gido:spec:edit` → `/gido:spec:validate`

---

## `/gido:spec:parse`

> 마크다운 스펙을 JSON으로 파싱합니다.

**CLI**: `gido spec parse [name]`

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `name` | string | — | 특정 스펙만 파싱 (없으면 전체) |
| `--output` | string | — | 출력 디렉토리 (기본: .gido/data) |

**예시**:

```bash
# Parse all specs
gido spec parse
# Parse specific spec
gido spec parse user-auth
# Parse to custom directory
gido spec parse --output ./parsed
```

**연관 커맨드**: `/gido:spec:validate` · `/gido:analyze:mapping`

**워크플로우** — *Spec Parse Workflow*:

`/gido:spec:parse` → `/gido:analyze:mapping`

---

## `/gido:spec:status`

> 특정 스펙의 상세 상태를 확인합니다.

**CLI**: `gido spec status <name>`

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `name` | string | ✅ | 기능명 |

**예시**:

```bash
# Check spec status
gido spec status user-auth
```

**연관 커맨드**: `/gido:spec:list` · `/gido:project:status` · `/gido:analyze:sync`

**워크플로우** — *Spec Status Workflow*:

`/gido:spec:status` → `/gido:analyze:sync`

---

## `/gido:spec:sync`

> 출하 후 스펙/문서 동기화 — 코드 변경을 스펙에 반영하고 문서 업데이트

**CLI**: `gido spec sync [options]`

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `--spec` | string | — | Target spec to sync (default: all changed) |
| `--docs` | boolean | — | Also sync project docs (README, ARCHITECTURE, etc.) |
| `--changelog-polish` | boolean | — | Polish CHANGELOG voice |
| `--todos` | boolean | — | Sync TODOS.md |
| `--auto` | boolean | — | Auto-apply safe changes, ask only for risky ones |

**예시**:

```bash
# Sync all changed specs
gido spec sync
# Full post-ship sync
gido spec sync --docs --changelog-polish --todos --auto
```

**연관 커맨드**: `/gido:code:ship` · `/gido:analyze:gap` · `/gido:analyze:sync`

---

## `/gido:spec:validate`

> EARS + RFC 2119 형식 준수 여부를 검증합니다.

**CLI**: `gido spec validate [name]`

**💡 사용 시점**:

**사용:**
- 스펙 작성 후 품질 확인
- 코드 생성 전 스펙 검증
- CI/CD 파이프라인 통합
**사용하지 않음:**
- 스펙 생성 (use `/gido:spec:new`)

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `name` | string | — | 기능명 (없으면 전체 검증) |
| `--strict` | boolean | — | 엄격 모드 (경고도 오류 처리) |

**예시**:

```bash
# Validate all specs
gido spec validate
# Validate specific spec
gido spec validate user-auth
# Strict validation (warnings as errors)
gido spec validate --strict
```

**연관 커맨드**: `/gido:spec:new` · `/gido:check:spec` · `/gido:check:compliance`

**워크플로우** — *Spec Validation Workflow*:

`/gido:spec:validate` → `/gido:check:spec` → `/gido:check:compliance`

---

**상위 인덱스**: [docs/COMMANDS.md](../COMMANDS.md) · **워크플로우**: [README.md](../../README.md)
