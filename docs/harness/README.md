# `/gido:harness` namespace

**역할**: 자연어 요청 → 트랙 자동 라우팅

**커맨드 수**: 7

> ⚠️ Auto-generated from `GIDO/marketplace/plugins/gido/commands/harness/*.md`.
> 편집은 소스 파일에서 하고 `python3 GIDO/scripts/gen-namespace-docs.py`를 다시 실행하세요.

## 🗺️ 한눈에 보는 흐름

```mermaid
flowchart TD
    user([🗣️ 사용자 자연어 요청]) --> harness([/gido:harness/])
    harness --> triage([/gido:harness:triage/])
    triage -->|신규 기능| plan([/gido:harness:plan/])
    triage -->|UI 작업| ux([/gido:harness:ux/])
    triage -->|구현 작업| build([/gido:harness:build/])
    triage -->|검증 작업| verify([/gido:harness:verify/])
    triage -->|회고/리뷰| review([/gido:harness:review/])
    plan --> coord([/gido:harness:coord/])
    ux --> coord
    build --> coord
    verify --> coord
    review --> coord
    coord --> done([✅ 완료])
```

## 🔎 빠른 인덱스

| 커맨드 | 설명 |
|--------|------|
| [`/gido:harness:build`](#gido-harness-build) | GIDO harness 구현 - corpus/tdd-implementer 패턴으로 테스트 우선 구현 |
| [`/gido:harness:coord`](#gido-harness-coord) | GIDO harness 조율 - 요청을 triage/plan/build/ux/verify/review로 라우팅 |
| [`/gido:harness:plan`](#gido-harness-plan) | GIDO harness 설계 - contra/radix/astra/lex/summa 패턴으로 설계 선택지 정리 |
| [`/gido:harness:review`](#gido-harness-review) | GIDO harness 리뷰 - ratio/sponte 패턴으로 반복 이슈·패턴·실험 결과 리뷰 |
| [`/gido:harness:triage`](#gido-harness-triage) | GIDO harness 분류 - 사용자 요청을 작업 유형으로 분류 |
| [`/gido:harness:ux`](#gido-harness-ux) | GIDO harness UX - 스펙 기반 UI 구현 설계 및 build 핸드오프 |
| [`/gido:harness:verify`](#gido-harness-verify) | GIDO harness 검증 - veritas 패턴으로 quality/security/spec/verify 게이트 수행 |

---

## `/gido:harness:build`

> GIDO harness 구현 - corpus/tdd-implementer 패턴으로 테스트 우선 구현

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `spec` | string | ✅ | 구현할 스펙명 또는 작업 설명 |

**예시**:

```bash
# user-auth 스펙 기반 TDD 구현
gido harness build "user-auth"
```

**연관 커맨드**: `/gido:harness:coord` · `/gido:harness:plan` · `/gido:harness:verify`

---

## `/gido:harness:coord`

> GIDO harness 조율 - 요청을 triage/plan/build/ux/verify/review로 라우팅

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `request` | string | ✅ | 자연어 작업 요청 |

**예시**:

```bash
# 인증 기능 추가 요청을 자동 라우팅
/gido:harness:coord "인증 기능 추가"
```

**연관 커맨드**: `/gido:harness:triage` · `/gido:harness:plan` · `/gido:harness:build` · `/gido:harness:ux` · `/gido:harness:verify` · `/gido:harness:review`

---

## `/gido:harness:plan`

> GIDO harness 설계 - contra/radix/astra/lex/summa 패턴으로 설계 선택지 정리

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `topic` | string | ✅ | 설계 결정이 필요한 주제 |

**예시**:

```bash
# 다각도 분석으로 설계 선택지 정리
gido harness plan "인증 방식 선택"
```

**연관 커맨드**: `/gido:harness:coord` · `/gido:harness:build`

---

## `/gido:harness:review`

> GIDO harness 리뷰 - ratio/sponte 패턴으로 반복 이슈·패턴·실험 결과 리뷰

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `scope` | string | — | 리뷰 범위 (sprint / experiment / all) |

**예시**:

```bash
# 최근 작업 종합 리뷰
gido harness review
# Sponte 실험 결과 리뷰
gido harness review experiment
```

**연관 커맨드**: `/gido:harness:coord` · `/gido:sponte:report`

---

## `/gido:harness:triage`

> GIDO harness 분류 - 사용자 요청을 작업 유형으로 분류

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `request` | string | ✅ | 자연어 작업 요청 |

**예시**:

```bash
# 자연어 요청을 분류된 작업으로 변환
/gido:harness:triage "인증 기능 추가해줘"
```

**연관 커맨드**: `/gido:harness:coord` · `/gido:harness:plan`

---

## `/gido:harness:ux`

> GIDO harness UX - 스펙 기반 UI 구현 설계 및 build 핸드오프

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `brief` | string | ✅ | UX 작업 요청 또는 스펙명 |

**예시**:

```bash
# 스펙 기반 UI 구현 설계 → build 핸드오프
gido harness ux "hospital-reservation"
```

**연관 커맨드**: `/gido:harness:coord` · `/gido:harness:build`

---

## `/gido:harness:verify`

> GIDO harness 검증 - veritas 패턴으로 quality/security/spec/verify 게이트 수행

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `target` | string | — | 검증 대상 (파일 경로 또는 스펙명) |

**예시**:

```bash
# 프로젝트 전체 품질 게이트 수행
gido harness verify
# user-auth 스펙 준수 검증
gido harness verify "user-auth"
```

**연관 커맨드**: `/gido:harness:coord` · `/gido:harness:build`

---

**상위 인덱스**: [docs/COMMANDS.md](../COMMANDS.md) · **워크플로우**: [README.md](../../README.md)
