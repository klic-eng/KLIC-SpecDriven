---
name: 기도:유틸:목록
description: 스펙, 도구, 도메인 또는 기타 프로젝트 리소스를 나열할 때 사용
cli_command: gido util list <target> [options]
category: util
arguments:
  - name: target
    description: 나열 대상 (specs, tools, domains, tiers, categories)
    required: true
    type: string
  - name: --status
    description: 상태로 필터링 (draft, review, approved, implemented)
    required: false
    type: string
  - name: --tier
    description: 티어로 필터링 (mvp, core, product, rfp)
    required: false
    type: string
  - name: --format
    description: 출력 형식 (text, json, markdown)
    required: false
    type: string
  - name: --sort
    description: 정렬 순서 (name, date, status, tier)
    required: false
    type: string
examples:
  - command: gido util list specs
    description: 모든 스펙 나열
  - command: gido util list specs --status implemented
    description: 구현된 스펙만 나열
  - command: gido util list tools
    description: 사용 가능한 도구 나열
related:
  - gido:util:search
  - gido:spec
  - gido:project:status
workflows:
  - name: "목록 워크플로우"
    steps:
      - gido:util:list
      - 항목 선택
      - 상세 보기 또는 편집
---

# /gido:util:list - 리소스 나열

## 개요

필터링 및 정렬 옵션과 함께 스펙, 도구, 도메인 및 기타 프로젝트 리소스를 나열합니다.

**핵심 원칙**: 자신이 가진 것을 알아야 합니다. 가시성은 계획을 가능하게 합니다.

## 사용 시점

**다음 경우에 사용:**
- 모든 스펙 검색 시
- 상태별 스펙 찾기 시
- 사용 가능한 도구 확인 시
- 도메인 또는 카테고리 나열 시
- 프로젝트 인벤토리 시

**다음 경우에는 사용하지 않음:**
- 특정 요구사항 찾기 (대신 `/gido:util:search` 사용)
- 스펙 상세 보기 (대신 `/gido:spec` 사용)
- 빠른 상태 확인 (대신 `/gido:project:status` 사용)

## CLI 명령어

```bash
gido util list <target> [options]
```

## 인자

| 인자 | 타입 | 필수 | 설명 |
|----------|------|----------|-------------|
| `target` | string | 예 | 나열할 대상: specs, tools, domains, tiers, categories |

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|--------|------|-------------|---------|
| `--status` | string | 상태로 필터링 | 모두 |
| `--tier` | string | 티어로 필터링 | 모두 |
| `--format` | string | 출력: text, json, markdown | text |
| `--sort` | string | 정렬 기준: name, date, status, tier | name |
| `--reverse` | flag | 역순 정렬 | false |
| `--verbose` | flag | 상세 정보 | false |

## 나열 대상

### 1. 스펙 (`specs`)

모든 사양서 나열:

```bash
gido util list specs
```

**출력:**
```markdown
## Specs (12 total)

| Name | Tier | Status | Requirements | Progress |
|------|------|--------|--------------|----------|
| user-auth | MVP | ✅ Implemented | 8/8 | 100% |
| database | MVP | ✅ Implemented | 5/5 | 100% |
| api-core | MVP | 🔄 In Review | 12/15 | 80% |
| payment | Core | 📝 Draft | 0/8 | 0% |
| admin-panel | Core | 📝 Draft | 0/10 | 0% |
| notifications | Product | 📋 Planned | 0/6 | 0% |
| analytics | Product | 📋 Planned | 0/4 | 0% |

### Summary
- **Total**: 12 specs
- **Implemented**: 2 (17%)
- **In Progress**: 1 (8%)
- **Pending**: 9 (75%)
```

### 2. 도구 (`tools`)

사용 가능한 GIDO 도구 나열:

```bash
gido util list tools
```

**출력:**
```markdown
## Available Tools

| Tool | Category | Description | Status |
|------|----------|-------------|--------|
| tree-sitter | Analyzer | Multi-language AST parsing | ✅ Installed |
| syn | Analyzer | Rust native parsing | ✅ Installed |
| goblin | Analyzer | Binary analysis | ✅ Installed |
| cargo | Build | Rust build tool | ✅ Available |
| pytest | Test | Python testing | ✅ Available |
| playwright | Test | E2E testing | ✅ Available |
| prettier | Format | Code formatting | ✅ Available |
```

### 3. 도메인 (`domains`)

모든 프로젝트 도메인 나열:

```bash
gido util list domains
```

**출력:**
```markdown
## Domains

| Domain | Specs | Requirements | Status |
|--------|-------|--------------|--------|
| authentication | 2 | 15 | ✅ Complete |
| database | 1 | 8 | ✅ Complete |
| api | 3 | 35 | 🔄 In Progress |
| payment | 1 | 12 | 📝 Draft |
| notification | 1 | 6 | 📋 Planned |
```

### 4. 티어 (`tiers`)

티어별 요구사항 나열:

```bash
gido util list tiers
```

**출력:**
```markdown
## Requirements by Tier

| Tier | Icon | Count | Implemented | Progress |
|------|------|-------|-------------|----------|
| MVP | ✅ | 28 | 28 | 100% |
| Core | 🔵 | 45 | 12 | 27% |
| Product | 🟡 | 22 | 0 | 0% |
| RFP | 🔴 | 8 | 0 | 0% |

### Total: 103 requirements
```

### 5. 카테고리 (`categories`)

요구사항 카테고리별 나열:

```bash
gido util list categories
```

**출력:**
```markdown
## Requirements by Category

| Category | Description | Count | Implemented |
|----------|-------------|-------|-------------|
| G-SFR | Functional Requirements | 52 | 28 |
| G-DAR | Data Requirements | 18 | 10 |
| G-SER | Security Requirements | 15 | 8 |
| G-PER | Performance Requirements | 10 | 2 |
| G-TER | Test Requirements | 8 | 4 |
```

## 필터링

### 상태 필터

```bash
gido util list specs --status implemented
```

| 상태 | 아이콘 | 설명 |
|--------|------|-------------|
| `draft` | 📝 | 작성 중 |
| `review` | 👀 | 검토 중 |
| `approved` | ✅ | 구현 승인됨 |
| `implemented` | ✅ | 완전히 구현됨 |

### 티어 필터

```bash
gido util list specs --tier mvp
```

MVP 스펙만 나열합니다.

### 복합 필터

```bash
gido util list specs --tier core --status review
```

현재 검토 중인 코어 스펙을 나열합니다.

## 정렬

```bash
# 상태별 정렬
gido util list specs --sort status

# 티어별 정렬
gido util list specs --sort tier

# 역순
gido util list specs --sort date --reverse
```

## 출력 형식

### JSON 형식

```bash
gido util list specs --format json
```

**출력:**
```json
{
  "target": "specs",
  "total": 12,
  "items": [
    {
      "name": "user-auth",
      "tier": "mvp",
      "status": "implemented",
      "requirements": 8,
      "implemented": 8,
      "progress": 100
    }
  ]
}
```

### Markdown 형식

```bash
gido util list specs --format markdown --output SPECS.md
```

문서 테이블 생성.

## 사용 예시

### 빠른 개요

```bash
gido util list specs
```

모든 스펙을 한눈에 확인.

### 다음 작업 찾기

```bash
gido util list specs --status draft --tier mvp
```

시작해야 할 MVP 스펙 표시.

### 진행률 보고서

```bash
gido util list tiers --sort tier
```

티어별 완료 상태 표시.

### 인벤토리

```bash
gido util list tools --verbose
```

상세 정보와 함께 모든 사용 가능한 도구 표시.

## 관련 명령어

| 명령어 | 목적 |
|---------|---------|
| `/gido:util:search` | 특정 항목 검색 |
| `/gido:spec` | 스펙 보기/편집 |
| `/gido:project:status` | 프로젝트 상태 요약 |
| `/gido:progress` | 진행률 대시보드 |

## 워크플로우 컨텍스트

```mermaid
graph LR
    A["/gido:util:list"] --> B{Find Item}
    B --> C["View Details"]
    B --> D["Edit"]
    B --> E["Implement"]
    C --> F["/gido:spec"]
    D --> F
    E --> G["/gido:code:create"]
```

## 팁

- **상태 우선**: 관련 항목에 집중하기 위해 `--status` 사용
- **스마트 정렬**: 주의가 필요한 항목을 보기 위해 상태별 정렬
- **목록 저장**: 문서화를 위해 `--format markdown --output` 사용
- **필터 결합**: 정밀도를 위해 `--tier mvp --status draft`
- **상세 모드**: 더 많은 정보를 위해 `--verbose` 사용

## 문제 해결

| 문제 | 해결책 |
|-------|----------|
| "Unknown target" | 사용: specs, tools, domains, tiers, categories |
| "Invalid status" | 사용: draft, review, approved, implemented |
| "Invalid tier" | 사용: mvp, core, product, rfp |
| "Empty list" | 필터와 일치하는 항목 없음, 더 넓은 기준 시도 |

## 종료 코드

| 코드 | 의미 | 조치 |
|------|---------|--------|
| 0 | 목록 생성됨 | 결과 검토 |
| 1 | 잘못된 대상 | 대상 이름 확인 |
| 2 | 필터 오류 | status/tier 값 확인 |
| 3 | 읽기 오류 | 파일 권한 확인 |

## 목록 템플릿

### 스펙 인벤토리 템플릿

```bash
gido util list specs --format markdown --output SPEC_INVENTORY.md
```

스펙 인벤토리 문서 생성.

### 진행률 보고서 템플릿

```bash
gido util list tiers --sort tier --format json > progress.json
```

보고 대시보드용 JSON 데이터.

### 작업 대기열 템플릿

```bash
gido util list specs --status draft --tier mvp --sort name
```

시작할 작업 표시.
