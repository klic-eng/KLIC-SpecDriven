# Lex: Spec-Code Fidelity Enforcement System

**Date**: 2026-04-01
**Status**: Draft
**Scope**: GIDO internal module (`GIDO/src/lex/`)

---

## 1. Problem Statement

GIDO generates code from specs via multiple entry paths (brainstorm, spec new, code create). Three recurring problems degrade spec-to-code fidelity:

1. **Requirement omission**: spec has `G-SFR-AUTH-003` but generated code lacks the function
2. **Tech stack violations**: forbidden imports used, wrong language, DB used when prohibited
3. **Logical omissions / weak verification**: spec가 요구한 테스트, 경계 조건, 에러 경로를 구현이 충분히 반영하지 못했는데도 기존 regex 검사만으로는 놓치는 경우

GIDO already has constitution rules (K-TDD-001, K-SPEC-001, K-SEC-001...) enforced via `compliance/constitution.rs` using regex-based `ConstitutionViolation` checks. **Lex extends this by adding AST-level verification and language-aware structural checks that the current constitution system cannot perform.**

> **Scope clarification**: Lex는 논리 오류 전체를 증명하는 시스템이 아닙니다. Lex가 직접 강제하는 것은 artifact 존재, 공개 API 기준 overshoot, import 제약, spec-derived 테스트 존재 같은 **구조적/정적 신호**입니다. 경계 조건과 에러 처리의 완전성은 별도 테스트/커버리지 도구가 필요합니다.

> **Note on "LLM inconsistency"**: 동일 스펙을 다른 LLM에 제공해도 구현이 다를 수 있습니다. Lex는 **아티팩트 골격(artifact skeleton)의 일관성**을 보장하지, 구현 디테일의 일관성은 보장하지 않습니다. artifact 타입, 시그니처, 반환 타입이 동일하면 되는 정도이며, 내부 구현 로직은 LLM마다 다를 수 있는 것이 자연스럽습니다.

---

## 2. Core Concept

**Lex** is an extension of the existing `compliance/constitution.rs` module. It adds artifact-level and constraint-level verification that regex-based checks cannot handle.

**What Lex adds** (beyond existing constitution.rs):
- Spec-to-code artifact mapping (requirement ID → code artifact existence check)
- Language-aware constraint scanning (imports, patterns — per-language rules)
- Overshoot detection on the **public surface** (public/exported API not derived from any spec requirement)

**What Lex does NOT replace**: `compliance/constitution.rs` continues to handle regex-based checks (K-SEC-001 secret scanning, K-LAW PII detection). Lex is additive.

---

## 3. Architecture

### 3.1 Module Dependency (acyclic)

```
compliance/constitution.rs     ← 기존 (regex 기반 규칙 검사)
         │
         ▼ Lex가 호출 (secret scanning 위임)
lex/
├── types.rs                ← LexArtifact, LexConstraint, LexTest 등 공유 타입
├── contract.rs            ← LexContract 생성/파싱/직렬화 (TOML)
├── gate.rs                ← LexGate: pre/post/on_commit
├── rules.rs               ← constitution.rs 결과를 Lex 타입으로 브릿지
├── artifacts.rs           ← mapping/scanner.rs 재사용 + syn 기반 Rust 분석
├── constraints.rs         ← 언어별 import 스캔 (secret은 constitution.rs에 위임)
├── report.rs              ← LexReport 생성
└── adapters/
    ├── spec.rs            ← spec validate 시 Contract 확정
    ├── code.rs            ← code create 시 pre/post_generate
    ├── review.rs          ← code review 시 Contract 준수
    └── hook.rs            ← git pre-commit 훅 설치/실행 어댑터
```

**순환 참조 방지**: `lex/`는 `compliance/`, `mapping/`, `analyzers/`에만 의존합니다. `sponte/`는 `lex/`를 호출하지 않습니다. `sponte/`는 기존 방식대로 자체 판정 로직(Veritas)을 유지합니다.

**역할 분리 (constraints.rs vs constitution.rs)**:
- `constraints.rs`: 언어별 **import 문 스캔** (forbidden_imports 검증)
- `constitution.rs`: 기존 **secret/PII regex 검사** (Lex가 호출하여 결과를 LexReport에 병합)

### 3.2 Gate Flow

```
pre_generate (LLM 호출 전)
├─ Contract 로드 (.gido/contracts/에서)
├─ Contract 내용을 ContextBuilder.additional_files에 주입
└─ 스펙에 없는 기능 요청 차단

post_generate (LLM 호출 후)
├─ Step 1: Artifact 존재 확인
├─ Step 2: Import 제약 준수 확인
├─ Step 3: Secret/PII 검사 (constitution.rs 호출)
├─ Step 4: Spec-derived 테스트 존재 확인
└─ Step 5: Overshoot 탐지

on_commit (git commit 전)
└─ 전체 Gate 재실행 + 결과 리포트
```

---

## 4. Lex Contract Schema

### 4.1 Contract 생성 시점

Contract는 **`spec validate` 통과 시 확정**됩니다. 이를 위해 현재의 EARS/RFC 2119 중심 markdown 검증 흐름에 Lex Contract 확정 로직을 함께 추가합니다. `spec new`에서는 템플릿만 생성합니다.

| 시점 | 동작 |
|------|------|
| `spec new` | `.gido/contracts/{spec_id}.lex.toml` 초안 템플릿 생성 |
| `spec edit` | 스펙만 수정. Contract는 갱신하지 않음 |
| `spec validate` | 스펙이 유효하면 Contract를 아티팩트 매핑과 함께 **재생성하여 확정** |
| `code create` | 기존 Contract를 로드하여 검증에만 사용 |

### 4.2 Contract TOML

```toml
# .gido/contracts/user-auth.lex.toml

[meta]
spec_id = "user-auth"
spec_version = "1.0.0"
contract_version = "1.0.0"
tier = "mvp"
languages = ["rust"]                # 복수 — 다중 언어 프로젝트 지원

# 스펙의 각 요구사항 → 코드 아티팩트 매핑
[artifacts]
"G-SFR-AUTH-001" = { type = "endpoint", method = "POST", path = "/auth/login", verified_by = "syn:route" }
"G-SFR-AUTH-002" = { type = "endpoint", method = "POST", path = "/auth/logout", verified_by = "syn:route" }
"G-SFR-AUTH-003" = { type = "function", name = "generate_token", returns = "Result<Token, AuthError>", verified_by = "syn:fn_sig" }
"G-SFR-AUTH-004" = { type = "function", name = "validate_token", returns = "Result<Claims, AuthError>", verified_by = "syn:fn_sig" }
"G-SER-AUTH-001" = { type = "middleware", name = "auth_guard", verified_by = "syn:fn_sig" }
"G-DAR-AUTH-001" = { type = "struct", name = "LoginRequest", verified_by = "syn:item" }    # struct/enum/trait 지원

# 각 아티팩트에 대한 필수 테스트 (스펙에서 파생)
[tests]
"G-SFR-AUTH-001" = { required = true, name = "test_login_success", source = "spec" }
"G-SFR-AUTH-002" = { required = true, name = "test_logout_success", source = "spec" }
"G-SFR-AUTH-003" = { required = true, name = "test_generate_token", source = "spec" }
"G-SFR-AUTH-004" = { required = true, name = "test_validate_token", source = "spec" }

# 헌법에서 파생된 제약조건
[constraints]
forbidden_artifacts = true
max_tier = "mvp"
tests_required = true
no_hardcoded_secrets = true              # → constitution.rs에 위임
forbidden_imports = ["diesel", "sqlx"]     # 언어별 import 문 스캔
required_patterns = ["result_type"]

# Overshoot 탐지 제외 목록 (필수 보일러플레이트/헬퍼)
[overshoot_whitelist]
functions = ["main", "new", "default", "from", "into"]   # 일반적인 생성자/헬퍼
```

### 4.3 Artifact 타입별 검증 방법

| 타입 | 검증 방법 | `verified_by` 값 | 구현 |
|------|---------|----------------|------|
| `endpoint` | 라우트 매핑에서 method+path 조합 검색 | `syn:route` / `ts:regex` / `py:regex` / `go:regex` / `java:regex` | Rust/Axum부터 구현하고 프레임워크별 추출기를 순차 확장 |
| `function` | 함수 이름 + 시그니처 매칭 | `syn:fn_sig` / `ts:treesitter` / `py:treesitter` / `go:treesitter` / `java:treesitter` | `mapping/scanner.rs`는 **후보 함수명 수집 보조**로 재사용, 실제 시그니처 검증은 Lex 전용 로직 구현 |
| `middleware` | 미들웨어 등록/적용 패턴 검색 | `syn:fn_sig` / `ts:treesitter` | 언어별 middleware 체인 분석을 구현하고 프레임워크별로 확장 |
| `struct` | struct 정의 검색 | `syn:item` / `ts:treesitter` / `py:treesitter` / `go:treesitter` / `java:treesitter` | `syn` (Rust), treesitter (다른 언어) |
| `enum` | enum 정의 검색 | `syn:item` / `ts:treesitter` / `py:treesitter` / `go:treesitter` / `java:treesitter` | 동일 |
| `trait` | trait 정의 검색 | `syn:item` / `ts:treesitter` | 동일 |

> **구현 원칙**: `endpoint` 타입 검증은 라우트 매핑(`.route("/auth/login", post(handler))`)을 AST에서 추출해야 하므로 프레임워크별 분석 로직이 필요합니다. Lex는 `function`/`struct`/`enum`/`trait` 검증과 함께 `endpoint` 검증도 포함하되, Axum부터 시작해 Actix-web, Express 순으로 추출기를 확장합니다.

### 4.4 `source = "spec"` 설명

테스트의 `source = "spec"`은 이 테스트가 **스펙의 WHEN/THEN 절에서 파생**되었음을 의미합니다.

```
WHEN 사용자가 유효한 자격증명을 제출하면,
시스템은 JWT 토큰을 MUST 발급한다
```

→ 파생 테스트: `test_login_success` (유효 자격증명 → JWT 토큰 반환 확인)

> **검증 범위**: spec-derived 테스트는 우선 존재 여부를 기준으로 확인하고, 이후 커버리지/케이스 품질 분석과 결합할 수 있도록 확장 가능하게 설계합니다. 첫 단계에서는 스펙 WHEN/THEN에서 파생된 테스트의 존재를 기준으로 구조적 일치를 확인합니다.

### 4.5 다국어 지원

Contract의 `languages` 필드(복수)에 따라 검증 방식이 분기됩니다:

| language | artifact 추출 | import 스캔 | 공개 API 기준 |
|----------|--------------|------------|--------------|
| `rust` | 기본 전략은 `syn` 기반 정밀 검증, 필요 시 기존 scanner를 후보 수집 보조로 활용 | `use` 문 | `pub fn` / `pub async fn` |
| `typescript` | treesitter (지원됨) | `import` 문 | `export function` / `export const` |
| `python` | treesitter (지원됨) | `import` 문 | 모듈 top-level `def` 기준 공개 API 추출 |
| `go` | treesitter (지원됨) | `import` 문 | PascalCase 함수명 |
| `java` | treesitter (지원됨) | `import` 문 | `public` 메서드 |

다중 언어 프로젝트 예:
```toml
languages = ["rust", "typescript"]
```
→ Rust 파일은 `syn`으로 정밀 검증하고, TS 파일은 treesitter로 분석합니다.

**구현 메모**:
- `analyzers/treesitter.rs`는 현재 Python, TypeScript, JavaScript, Go, Java를 지원합니다.
- `mapping/scanner.rs`는 Rust/TS/JS/Python/Go의 tree-sitter 기반 함수명 스캔을 이미 지원하지만, 이는 **후보 이름 수집**에 가깝습니다. Java 후보 수집은 `analyzers/treesitter.rs` 기반으로 별도 처리해야 합니다.
- Lex의 Rust artifact 검증은 `syn`을 기본으로 사용해 시그니처/visibility/item kind를 더 엄격하게 판정합니다.

### 4.6 기존 mapping/types.rs와의 관계

`mapping/types.rs`의 `SpecMapping`:
```rust
struct SpecMapping {
    spec_id: String,
    files: Vec<String>,
    functions: Vec<String>,
    tests: Vec<String>,
    quality_rules: Vec<String>,
}
```

`LexContract`는 `SpecMapping`을 **확장**합니다:
```rust
struct LexContract {
    spec_id: String,              // SpecMapping.spec_id와 동일
    spec_version: String,         // 추가
    contract_version: String,     // 추가
    tier: String,                 // 추가
    languages: Vec<String>,       // 추가
    artifacts: HashMap<String, LexArtifact>,  // SpecMapping.functions의 확장
    tests: HashMap<String, LexTest>,          // SpecMapping.tests의 확장
    constraints: LexConstraints,               // 추가
    overshoot_whitelist: LexWhitelist,          // 추가
}

struct LexArtifact {
    artifact_type: String,        // endpoint, function, middleware, struct, enum, trait
    name: Option<String>,         // function/struct/enum/trait 이름
    method: Option<String>,       // endpoint method (GET/POST/...)
    path: Option<String>,         // endpoint path
    returns: Option<String>,      // function return type
    verified_by: String,          // "syn:fn_sig", "syn:route", "ts:treesitter", etc.
}
```

`lex/contract.rs`는 `mapping/types.rs`의 `SpecMapping` 데이터를 로드하여 `LexContract`로 변환합니다.

---

## 5. Lex Verification Pipeline

### 5.1 pre_generate (코드 생성 전)

1. `.gido/contracts/{spec_id}.lex.toml` 로드
2. Contract 내용을 `ContextBuilder`의 `additional_files` 필드에 주입

   ```rust
   // llm/context_builder.rs의 SpecContext에 이미 존재
   pub struct SpecContext {
       spec_id: String,
       requirements: Option<String>,
       design: Option<String>,
       tasks: Option<String>,
       acceptance: Option<String>,
       additional_files: Vec<FileContent>,  // ← 여기에 Lex Contract 주입
   }
   ```

3. Contract를 generation context에 주입하여 LLM이 요구사항 경계를 따르도록 유도

**ContextBuilder 확장**: `llm/context_builder.rs`의 `SpecContext.additional_files` 필드를 사용합니다. 새 인터페이스 추가가 아니라 **기존 필드 활용**입니다.

> **역할 구분**: pre_generate는 정책 차단기가 아니라 **generation guidance 단계**입니다. 실제 준수 판정과 차단은 post_generate / explicit `lex check` / git hook 단계에서 수행합니다.

### 5.2 post_generate (코드 생성 후)

| Step | Check | Method | verified_by | Cost |
|------|-------|--------|-------------|------|
| **Artifact 존재** | `artifacts`의 모든 항목이 코드에 존재 | artifact.`verified_by`에 따라 분기 | `syn:*` / `ts:treesitter` / `py:treesitter` / `go:treesitter` / `java:treesitter` | $0 |
| **Import 제약** | `forbidden_imports` 위반 없음 | 언어별 import 문 스캔 | — | $0 |
| **Secret/PII** | 시크릿, PII 없음 | `compliance/constitution.rs` 호출 (결과를 LexReport에 병합) | — | $0 |
| **Spec-derived 테스트** | `tests`의 모든 항목 (source=spec)이 테스트 파일에 존재 | requirement ID 또는 테스트 식별자 매칭 | — | $0 |
| **Overshoot 탐지** | Contract에 없는 public API + whitelist 미포함 | 언어별 공개 API 추출 (§4.5 기준) → WARN | — | $0 |
| **Tier 경계 검증** | public artifact 또는 Contract artifact가 `tier <= max_tier` 요구사항에 추적 가능 | requirement ID → artifact trace 검사 | — | $0 |

**verified_by 분기 로직** (`gate.rs`):
```rust
match artifact.verified_by.as_str() {
    "syn:fn_sig"    => verify_with_syn_fn_sig(file, artifact),
    "syn:route"     => verify_with_syn_route(file, artifact),
    "syn:item"      => verify_with_syn_item(file, artifact),
    "ts:treesitter" => verify_with_treesitter(file, artifact, SupportedLanguage::TypeScript),
    "py:treesitter" => verify_with_treesitter(file, artifact, SupportedLanguage::Python),
    "go:treesitter" => verify_with_treesitter(file, artifact, SupportedLanguage::Go),
    "java:treesitter" => verify_with_treesitter(file, artifact, SupportedLanguage::Java),
    "ts:regex"      => verify_with_route_regex(file, artifact, SupportedLanguage::TypeScript),
    "py:regex"      => verify_with_route_regex(file, artifact, SupportedLanguage::Python),
    "go:regex"      => verify_with_route_regex(file, artifact, SupportedLanguage::Go),
    "java:regex"    => verify_with_route_regex(file, artifact, SupportedLanguage::Java),
    _ => verify_generic(file, artifact),
}
```

### 5.3 post_generate Retry 루프

코드 생성 후 post_generate가 실패하면 diagnosis → retry 루프를 실행합니다 (최대 3회):

```
LLM 코드 생성
    ↓
post_generate 검증
    ↓ FAIL
diagnosis (어떤 artifact가 누락/위반되었는지)
    ↓
diagnosis 결과를 ContextBuilder에 추가하여 LLM 재호출
    ↓
post_generate 재검증
    ↓ FAIL (2회)
diagnosis 재생성 + 재호출
    ↓
post_generate 재검증
    ↓ FAIL (3회)
최종 실패 — LexReport 출력 후 차단
```

**diagnosis 포맷** (ContextBuilder에 주입):
```
[LEX DIAGNOSIS - Attempt 1/3]
FAIL: artifact "generate_token" (G-SFR-AUTH-003) not found in src/auth.rs
FAIL: forbidden import "diesel" found at src/auth.rs:42
Fix the above issues. Do NOT add functions not in the Contract.
```

> **비용**: retry 시마다 LLM 호출 발생. `--no-lex-retry` 플래그로 retry 비활성화 가능 (즉시 FAIL).

### 5.4 공개 API 추출 구현

on_commit 검증에서 사용하는 공개 API 추출은 Rust 코드로 실행합니다.

> **공개 API 추출 구현**: `artifacts.rs`에 새 함수 `extract_public_apis(path, language) -> Vec<String>`를 구현합니다. `syn`의 `Item::Fn`에서 `vis == Public` 필터링(Rust), treesitter의 `export` 노드 필터링(TS) 방식입니다. overshoot 판정은 **public surface** 기준으로 수행하며, 정책 매핑도 이에 맞춰 명시합니다.

### 5.5 on_commit (git commit 전)

전체 Gate를 재실행합니다. 기존 `hooks/` 모듈의 훅 실행 메커니즘을 통해 등록합니다:

```bash
# .gido/hooks/pre-commit/lex-gate.sh
# Lex Gate를 pre-commit 훅으로 등록
gido lex check --staged
```

`lex/adapters/hook.rs`는 git pre-commit 훅 설치/실행 경로와 연결됩니다. `hooks/runner.rs`는 Claude Code 이벤트 훅 시스템이므로, Lex의 git pre-commit enforcement와는 직접 동일한 레이어가 아닙니다.

### 5.6 Gate 실패 시 동작

위반 심각도는 **Block / Ask / Allow** 3계층으로 분류합니다:

| Boundary | 동작 | 사용자 무시 | 예시 |
|----------|------|------------|------|
| **Block** | 코드 생성/커밋 차단 | `--skip-lex`로만 무시 가능 (감사 로그 기록) | 필수 artifact 누락, forbidden import, secret/PII |
| **Ask** | 경고 + 사용자 확인 요구 | 확인 시 통과 | Overshoot (public API not in Contract) |
| **Allow** | 정보만 표시, 차단 없음 | 무시 불필요 (항상 통과) | Contract 없는 파일, optional artifact |

**CI 환경**: `CI=true` 시 Ask는 Block으로 승격합니다 (자동 확인 불가). Allow는 그대로 통과합니다.

`--skip-lex` 사용 시 `.gido/data/lex-overrides.log`에 기록 (감사 추적).

CI 환경에서는 `--skip-lex`를 **무시**해야 합니다. 환경변수 `CI=true` 시 `--skip-lex`가 비활성화됩니다.

### 5.7 Lex Report

```
Lex Report: { passed: 10, failed: 2, warnings: 1 }
├─ FAIL: G-SFR-AUTH-003 artifact missing (function "generate_token" not found)
│        → block: code create cannot proceed (--skip-lex to override)
├─ FAIL: src/auth.rs:42 forbidden import "diesel" violates constraint
│        → block: commit rejected (--skip-lex to override)
└─ WARN: public function "health_check" not in Contract artifacts
         → advisory: add to spec or overshoot_whitelist
```

### 5.8 에러 처리

Lex 자체의 에러 처리:

| 상황 | 동작 |
|------|------|
| Contract TOML 파싱 실패 | `spec validate`가 차단. 명확한 에러 메시지 + 라인 번호 |
| 스펙 삭제됨 (고아 Contract) | `lex check` 시 경고: "spec '{id}' not found, contract is orphan" |
| `syn`/treesitter 파싱 실패 | Contract가 대상으로 지정한 파일이면 차단. 비대상 파일이면 경고 후 계속 검증 |
| Contract가 있어야 하는 spec에 Contract 파일 없음 | `code create` 시 경고: "no contract, Lex check skipped" (차단 아님) |

---

## 6. Integration Points

| 경로 | Lex 개입 | 시점 | Adapter |
|------|---------|------|---------|
| `gido spec new` | 빈 Contract 템플릿 생성 | 스펙 생성 | SpecAdapter |
| `gido spec validate` | 아티팩트 매핑 확정 + Contract 저장 | 스펙 검증 | SpecAdapter |
| explicit `gido lex check` | Contract 기반 정적 검증 실행 | 수동 검증 | Core service |
| `/gido:code:create` | pre_generate + post_generate 연동 대상 | 코드 생성 전후 | CodeAdapter |
| `/gido:code:review` | Contract 준수 리뷰 연동 대상 | 코드 검토 | ReviewAdapter |
| `gido check quality` | Lex 리포트 소비 지점 | 품질 검사 | Report consumer |
| `gido analyze gap` | Contract artifacts를 baseline으로 소비 | 갭 분석 | Report consumer |
| git pre-commit hook | on_commit 전체 검증 | 커밋 전 | HookAdapter |

**명시적으로 제외**:
- `sponte run`: Sponte는 자체 Veritas 판정 로직 유지. 순환 참조 방지.
- `brainstorm → FDE`: 스펙 없이 프로토타입 생성. Contract 없음. FDE 결과가 스펙으로 승격된 후 Lex 개입.
- `project plan/implement`: Phase별 구현은 내부적으로 `code create`를 호출하므로 CodeAdapter를 통해 자동 개입.

---

## 7. Module Structure

### 7.1 파일 구조

```
GIDO/src/lex/
├── mod.rs              # pub mod exports
├── types.rs            # LexArtifact, LexConstraint, LexTest, LexWhitelist
├── contract.rs         # LexContract 생성/파싱/직렬화 (TOML)
├── gate.rs             # LexGate: pre_generate, post_generate, on_commit
├── rules.rs            # constitution.rs 결과를 Lex 타입으로 브릿지
├── artifacts.rs        # 아티팩트 추출 (FunctionScanner + syn + 공개 API 추출)
├── constraints.rs      # 언어별 import 스캔 (secret은 constitution.rs에 위임)
├── report.rs           # LexReport 생성
└── adapters/
    ├── spec.rs         # SpecAdapter (spec new/validate 연동)
    ├── code.rs         # CodeAdapter (code create/review/check 연동)
    ├── review.rs       # ReviewAdapter (code review 연동)
    └── hook.rs         # HookAdapter (git pre-commit 훅 설치/실행, hooks/runner.rs와 별개)
```

### 7.2 기존 코드와의 관계

| 기존 모듈 | Lex 관계 | 방식 |
|----------|---------|------|
| `compliance/constitution.rs` | Lex가 호출 | `rules.rs`에서 `ConstitutionResult`를 받아 secret/PII 결과를 LexReport에 병합 |
| `mapping/scanner.rs` | Lex가 부분 재사용 | `artifacts.rs`에서 `FunctionScanner`를 후보 함수명 수집 보조로 활용 (Java 제외) |
| `mapping/types.rs` | Lex가 확장 | `SpecMapping` 데이터를 `LexContract`로 변환 |
| `analyzers/treesitter.rs` | Lex가 재사용 | TS/JS/Python/Go/Java 코드 분석 시 |
| `llm/context_builder.rs` | Lex가 활용 | `SpecContext.additional_files`에 Contract 내용 주입 (기존 필드) |
| git hook 설치 지점 (`commands/quality_gates.rs` 등) | Lex가 등록 | `hook.rs`에서 git pre-commit 실행 경로와 연결 |
| `hooks/runner.rs` | 참고만 | Claude Code 이벤트 훅 시스템이므로 git pre-commit 실행기와는 별도 |
| `gido_paths.rs` | **함수 추가** | `contracts_dir()`, `contract_file()` 추가 |
| Claude Code skill 경로 (`/gido:code:create`) | Lex를 호출 | `CodeAdapter`를 통해 pre/post_generate 호출 |

### 7.3 gido_paths.rs 추가 사항

```rust
// gido_paths.rs에 추가
pub fn contracts_dir() -> PathBuf {
    gido_dir().join("contracts")
}

pub fn contract_file(spec_id: &str) -> PathBuf {
    contracts_dir().join(format!("{spec_id}.lex.toml"))
}
```

---

## 8. Constitution Rule Mapping

### 8.1 Lex가 강제하는 기존 규칙

| Rule | 현재 (constitution.rs) | Lex 추가 사항 |
|------|----------------------|--------------|
| K-TDD-001 "테스트 먼저" | 미지원 | Lex 단독으로는 순서를 증명하지 않으며, spec-derived 테스트 연결 정보와 함께 TDD 워크플로우 증거를 결합하는 연동 지점으로 사용 |
| K-TDD-002 "테스트 없이 머지 금지" | 미지원 | spec-derived 테스트 존재 확인으로 강제 |
| K-SPEC-001 "스펙 외 기능 금지" | 미지원 | public surface 기준 overshoot 탐지 + artifact trace 검증 |
| K-SPEC-003 "티어 범위 제한" | 미지원 | requirement tier → artifact trace 규칙으로 `max_tier` 검증 |
| K-SEC-001 "시크릿 하드코딩 금지" | regex 기반 지원 | 기존 유지. Lex는 `constitution.rs` 호출하여 결과 병합 |

### 8.2 Lex가 구현하는 새 분석 기능

| 기능 | 근거 | 설명 |
|------|------|------|
| **Artifact 매핑** | K-SPEC-001 강제 수단 | 스펙 요구사항 → 코드 아티팩트 존재 확인 |
| **Overshoot 탐지** | K-SPEC-001 강제 수단 | 스펙에 없는 public API 발견 (whitelist로 노이즈 필터) |
| **Spec-derived 테스트** | K-TDD-002 강제 수단 | 스펙 WHEN/THEN 또는 requirement ID와 연결된 테스트 존재 확인 |
| **TDD workflow evidence 연동** | K-TDD-001 연계 수단 | 테스트-우선 순서를 다른 워크플로우 증거와 결합할 수 있는 확장 지점 |
| **공개 API 추출** | 위 기능들의 전제 | 언어별 public symbol 추출 (새 구현) |
| **라우트 매핑 추출** | endpoint artifact 검증 | 프레임워크별 route 등록 패턴 추출 |
| **Tier trace 검증** | K-SPEC-003 강제 수단 | artifact가 연결된 requirement의 tier가 `max_tier` 이하인지 확인 |

### 8.3 Lex 연동 범위

| 항목 | Lex에서의 위치 |
|------|----------------|
| K-QUAL-001 "순환 복잡도 < 10" | 별도 품질 분석기와 조합 가능한 연동 포인트로 유지 |
| K-THINK-001/002 "영어 사고" | 프롬프트/프로세스 계층 규칙으로 유지 |
| K-KAR-001~004 "Karpathy 원칙" | 프로세스 계층 규칙으로 유지 |
| **테스트 커버리지 분석** | spec-derived 테스트 검증 이후 결합 가능한 확장 포인트로 유지 |

---

## 9. Contract Version Management

스펙 버전과 Contract 버전의 동기화:

```
spec_version: 1.0.0 → contract_version: 1.0.0  (최초)

스펙 수정 (요구사항 추가/변경):
  spec_version: 1.1.0 → spec validate → contract_version: 1.1.0 자동 갱신

스펙 수정 없이 Contract만 수동 조정:
  spec_version: 1.1.0 → contract_version: 1.1.1 (수동)
```

**동기화 규칙**:
- `spec validate` 통과 시, Contract의 `spec_version`이 스펙과 다르면 전체 Contract 재생성
- 기존 Contract 기반으로 생성된 코드가 있으면, `post_generate`에서 새 Contract로 재검증
- Contract 변경 이력은 `.gido/contracts/{spec_id}.lex.log`에 기록

### 9.1 Brownian Ratchet (Regression Gate)

**원리** (agentops 패턴): 한번 post_generate를 통과한 검증 항목은 이후에 다시 실패하면 **롤백을 강제**합니다. 나비효과처럼 한 수정이 다른 통과 항목을 망가뜨리는 것을 방지합니다.

**구현**:
```
.gido/contracts/{spec_id}.lex.baseline    ← 마지막으로 통과한 Gate 스냅샷

post_generate 통과 시:
  → baseline 파일 갱신 (현재 artifact 목록 + constraint 상태 저장)

post_generate 실패 시:
  → baseline과 비교하여 regression 탐지
  → 이전에 통과했던 항목이 NOW 실패하면 REGRESSION
```

**baseline 포맷** (JSON):
```json
{
  "contract_version": "1.1.0",
  "timestamp": "2026-04-01T14:30:00Z",
  "passed_artifacts": ["G-SFR-AUTH-001", "G-SFR-AUTH-002", "G-SFR-AUTH-003"],
  "passed_constraints": ["no_hardcoded_secrets", "forbidden_imports"],
  "overshoot_warnings": ["health_check"]
}
```

**REGRESSION 동작** (Block boundary):
```
REGRESSION DETECTED:
  G-SFR-AUTH-003 was passing (baseline v1.1.0) but NOW FAILS
  → Block commit. Fix the regression or explicitly downgrade baseline.
```

**baseline 관리**:
- `spec validate` 통과 시 baseline 초기화 (스펙이 바뀌었으므로 이전 baseline 무의미)
- `--reset-baseline` 플래그로 수동 초기화 가능
- baseline 파일은 `.gido/contracts/` 하위에서 관리하며, CI와 팀 공용 검증 기준을 위해 **git 추적 대상**으로 관리합니다.

### 9.2 고아 Contract 처리

- 스펙 디렉토리가 삭제되었는데 `.gido/contracts/{spec_id}.lex.toml`만 남은 경우 `orphan contract`로 판정합니다.
- 기본 동작은 **WARN + 정리 안내** 입니다. 즉시 차단하지는 않습니다.
- `spec validate` 또는 `lex check --all` 시 orphan 목록을 리포트에 포함합니다.
- `lex contract prune` 같은 정리 명령을 별도 제공하는 것이 바람직합니다.

---

## 10. Testing Strategy

### 10.1 Unit Tests
- Contract TOML 파싱/생성/오류 처리
- Gate의 각 Step 독립 테스트
- 언어별 artifact 추출 (Rust=`syn`, TS/Python/Go/Java=treesitter)
- 언어별 import 스캔
- Spec-derived 테스트 이름 생성 (WHEN/THEN → test name)
- 공개 API 추출 (새 기능)
- Overshoot whitelist 필터링

### 10.2 Integration Tests
- 전체 pre_generate → post_generate 사이클
- Spec → Contract → Code → Verification 흐름
- 각 Adapter (SpecAdapter, CodeAdapter, ReviewAdapter)
- `--skip-lex` 무시 로그 기록
- `CI=true` 환경에서 `--skip-lex` 무시 동작
- 고아 Contract 감지

### 10.3 테스트용 Contract
Phase 3 (CodeAdapter) 테스트를 위해 **수동 테스트 Contract**를 `tests/fixtures/`에 배치합니다:
```toml
# tests/fixtures/test-spec.lex.toml
[meta]
spec_id = "test-spec"
spec_version = "1.0.0"
contract_version = "1.0.0"
tier = "mvp"
languages = ["rust"]

[artifacts]
"G-SFR-TEST-001" = { type = "function", name = "add", returns = "i32", verified_by = "syn:fn_sig" }

[tests]
"G-SFR-TEST-001" = { required = true, name = "test_add", source = "spec" }

[constraints]
forbidden_artifacts = true
tests_required = true
no_hardcoded_secrets = true
forbidden_imports = []
required_patterns = []
```

### 10.4 Coverage Target: 80%+

`lex/` 모듈 자체의 코드 커버리지.

---

## 11. Security Considerations

- Contract 검증 단계 자체는 Rust 코드로 실행되며, static verification에는 추가 API 비용이 없습니다
- Contracts는 `.gido/contracts/`에 로컬 저장 — 외부 전송 없음
- Secret scanning은 기존 `compliance/constitution.rs`의 regex 패턴 재사용
- `--skip-lex` 사용 시 감사 로그 필수 (`.gido/data/lex-overrides.log`)
- CI 환경(`CI=true`)에서는 `--skip-lex` 비활성화

---

## 12. Implementation Priority

| Phase | 내용 | 의존성 | 테스트 |
|-------|------|--------|--------|
| **Phase 1** | Core: types.rs, contract.rs, report.rs, gido_paths.rs 수정 | 없음 | TOML 파싱 |
| **Phase 2** | Engine core: gate.rs, artifacts.rs, constraints.rs, rules.rs, retry 루프, verified_by 분기 | Phase 1 + mapping/scanner.rs + compliance/constitution.rs | Gate Step별 + retry |
| **Phase 3** | SpecAdapter (spec new/validate에서 Contract 생성) | Phase 1+2 | Contract 확정 |
| **Phase 4** | Core gate enforcement 연결: `function`/`struct`/`enum`/`trait` + CodeAdapter (code create/review/check 연동) | Phase 1+2+3 (Contract 필요) | 수동 Contract로 검증 |
| **Phase 5** | Brownian Ratchet baseline + HookAdapter + ReviewAdapter | Phase 4 | regression 탐지 + pre-commit |
| **Phase 6** | Endpoint/middleware 고도화 (Axum 우선, 이후 확장) | Phase 5 | framework-specific tests |

> **Phase 순서 변경**: SpecAdapter(Phase 3)가 CodeAdapter(Phase 4)보다 선행해야 합니다. CodeAdapter가 Contract를 로드하려면 SpecAdapter가 먼저 Contract를 생성할 수 있어야 합니다.

---

## 13. Adjacent Systems and Extension Policy

- **Sponte 연동**: Sponte는 자체 Veritas 판정 로직을 유지하고, 필요 시 Lex 결과를 참조하는 방식으로 확장할 수 있습니다.
- **FDE/brainstorm 연동**: FDE 단계에서는 스펙 승격 이후 Lex Contract를 연결하는 흐름으로 확장합니다.
- **Cyclomatic 복잡도 분석 (K-QUAL-001)**: 품질 분석기와 연동 가능한 별도 검사 축으로 유지합니다.
- **테스트 커버리지 분석**: spec-derived 테스트 존재 검증 이후 커버리지 품질 축을 결합하도록 확장합니다.
- **Rust parsing**: Rust artifact 검증은 `syn` 중심으로 유지하고, 필요 시 보조 스캐너와 조합합니다.
- **LLM 프롬프트 포맷**: `llm/context_builder.rs`의 기존 `additional_files` 필드를 활용해 통합합니다.
