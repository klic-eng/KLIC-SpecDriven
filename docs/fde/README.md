# `/gido:fde` namespace

**역할**: UI 프로토타입 생성·검증

**커맨드 수**: 6

> ⚠️ Auto-generated from `GIDO/marketplace/plugins/gido/commands/fde/*.md`.
> 편집은 소스 파일에서 하고 `python3 GIDO/scripts/gen-namespace-docs.py`를 다시 실행하세요.

## 🗺️ 한눈에 보는 흐름

```mermaid
flowchart LR
    brainstorm([/gido:fde:brainstorm/]) --> generate([/gido:fde:generate/])
    generate --> verify([/gido:fde:verify/])
    verify --> serve([/gido:fde:serve/])
    serve --> list([/gido:fde:list/])
    list --> export([/gido:fde:export/])
    export -.->|스펙으로 역추출| reverse([analyze:reverse])
```

## 🔎 빠른 인덱스

| 커맨드 | 설명 |
|--------|------|
| [`/gido:fde:brainstorm`](#gido-fde-brainstorm) | FDE 프로토타입 브레인스토밍 - 서비스 분류 + UX/UI 전략 설계 |
| [`/gido:fde:export`](#gido-fde-export) | FDE 프로토타입 ZIP 내보내기 - 고객 전달용 압축 파일 생성 |
| [`/gido:fde:generate`](#gido-fde-generate) | FDE 프로토타입 생성 - Design Brief를 기반으로 HTML/CSS/JS 목업 UI 생성 |
| [`/gido:fde:list`](#gido-fde-list) | FDE 프로토타입 목록 및 상태 조회 |
| [`/gido:fde:serve`](#gido-fde-serve) | FDE 프로토타입 로컬 프리뷰 서버 - 브라우저에서 바로 확인 |
| [`/gido:fde:verify`](#gido-fde-verify) | FDE 프로토타입 BRIEF 준수·가이드 위반 검증 |

---

## `/gido:fde:brainstorm`

> FDE 프로토타입 브레인스토밍 - 서비스 분류 + UX/UI 전략 설계

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `concept` | string | ✅ | 프로젝트/시스템 개요 (자연어, 예: '병원 예약관리 시스템') |

**예시**:

```bash
# 1세트 기본 brainstorm
/gido:fde:brainstorm "병원 예약관리 시스템"
# 2세트 - 완전히 다른 2가지 디자인 방향
/gido:fde:brainstorm "금융 대시보드" --sets 2 --audience C-level
# 3개 트랙별 완전히 다른 UI
/gido:fde:brainstorm "물류 관제 시스템" --sets 3
# 빠른 모드 - Gate 4만 유지
/gido:fde:brainstorm "WMS 물류센터" --quick
```

**연관 커맨드**: `/gido:fde:generate` · `/gido:fde:serve` · `/gido:fde:export`

**워크플로우** — *FDE Creation Workflow*:

`/gido:fde:brainstorm` → `/Approve documentation mode` → `/Review Design Brief` → `/gido:fde:generate` → `/gido:fde:serve`

---

## `/gido:fde:export`

> FDE 프로토타입 ZIP 내보내기 - 고객 전달용 압축 파일 생성

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `name` | string | — | 프로토타입 이름 (예: hospital-reservation) |

**예시**:

```bash
# Export entire prototype (including all variants)
/gido:fde:export hospital-reservation
# Export Variant A only
/gido:fde:export hospital-reservation --variant A
# Export each variant as separate ZIP
/gido:fde:export hospital-reservation --all
```

**연관 커맨드**: `/gido:fde:list` · `/gido:fde:generate` · `/gido:fde:serve`

**워크플로우** — *FDE Delivery Workflow*:

`/gido:fde:list` → `/gido:fde:export` → `/Deliver ZIP to client`

---

## `/gido:fde:generate`

> FDE 프로토타입 생성 - Design Brief를 기반으로 HTML/CSS/JS 목업 UI 생성

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `brief` | string | — | Design Brief 내용 또는 '이전 brainstorm 결과 사용' |

**예시**:

```bash
# 1세트 생성 (BRIEF.md 사용)
/gido:fde:generate --name hospital-reservation
# Variant A만 생성 (BRIEF-A.md 사용)
/gido:fde:generate --name hospital-reservation --variant A
# 모든 Variant 순차 생성
/gido:fde:generate --name hospital-reservation --all
```

**연관 커맨드**: `/gido:fde:brainstorm` · `/gido:fde:serve` · `/gido:fde:export`

**워크플로우** — *FDE Creation Workflow*:

`/gido:fde:brainstorm` → `/gido:fde:generate` → `/gido:fde:serve` → `/gido:fde:export`

---

## `/gido:fde:list`

> FDE 프로토타입 목록 및 상태 조회

**예시**:

```bash
# List all FDE prototypes
/gido:fde:list
```

**연관 커맨드**: `/gido:fde:brainstorm` · `/gido:fde:generate` · `/gido:fde:serve` · `/gido:fde:export`

**워크플로우** — *FDE Discovery Workflow*:

`/gido:fde:list` → `/Select prototype` → `/gido:fde:serve`

---

## `/gido:fde:serve`

> FDE 프로토타입 로컬 프리뷰 서버 - 브라우저에서 바로 확인

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `name` | string | — | 프로토타입 이름 (예: hospital-reservation) |

**예시**:

```bash
# Serve single-set prototype on port 9010
/gido:fde:serve hospital-reservation
# Serve Variant A on port 9010
/gido:fde:serve hospital-reservation --variant A
# Serve all variants simultaneously (A=9010, B=9020, C=9030)
/gido:fde:serve hospital-reservation --all
```

**연관 커맨드**: `/gido:fde:list` · `/gido:fde:generate` · `/gido:fde:export`

**워크플로우** — *FDE Preview Workflow*:

`/gido:fde:list` → `/gido:fde:serve` → `/Review in browser`

---

## `/gido:fde:verify`

> FDE 프로토타입 BRIEF 준수·가이드 위반 검증

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `target` | string | — | 프로토타입 이름 또는 variant 경로 |

**예시**:

```bash
# 최신 BRIEF와 variant-a 산출물을 기준으로 전체 검증
/gido:fde:verify --name korean-trade-investment-dashboard
# Variant A만 검증
/gido:fde:verify --name korean-trade-investment-dashboard --variant A
```

**연관 커맨드**: `/gido:fde:brainstorm` · `/gido:fde:generate` · `/gido:check:quality` · `/gido:check:security`

---

**상위 인덱스**: [docs/COMMANDS.md](../COMMANDS.md) · **워크플로우**: [README.md](../../README.md)
