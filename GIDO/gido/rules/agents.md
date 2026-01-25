# GIDO Agent Orchestration

## GIDO 명령어 → 에이전트 매핑

### 핵심 워크플로우

| 명령어 | 에이전트 | 용도 |
|--------|----------|------|
| `/gido:start` | router | 통합 진입점, 상황별 라우팅 |
| `/gido:plan` | planner | 21개 질문 기반 기획 |
| `/gido:spec` | spec-writer | EARS + RFC 2119 스펙 작성 |
| `/gido:amen` | tdd-guide | TDD 기반 코드 생성 (강림) |
| `/gido:verify` | validator | 스펙 준수 검증 |
| `/gido:review` | code-reviewer | 2단계 코드 리뷰 |

### 개발 도구

| 명령어 | 에이전트 | 용도 |
|--------|----------|------|
| `/gido:tdd` | tdd-guide | TDD 사이클 실행 |
| `/gido:implement` | implementer | 구현 실행 |
| `/gido:debug` | debugger | 체계적 디버깅 |
| `/gido:fix` | fixer | 빌드/린트 오류 수정 |

### 품질 관리

| 명령어 | 에이전트 | 용도 |
|--------|----------|------|
| `/gido:validate` | spec-validator | EARS + RFC 2119 형식 검증 |
| `/gido:progress` | progress-tracker | 진행 상황 추적 |

### 아이디어/기획

| 명령어 | 에이전트 | 용도 |
|--------|----------|------|
| `/gido:brainstorm` | ideator | 브레인스토밍 |

### UI/UX

| 명령어 | 에이전트 | 용도 |
|--------|----------|------|
| `/gido:uiux-design` | ui-designer | UI/UX 설계 |
| `/gido:uiux-review` | ui-reviewer | UI/UX 리뷰 |

### 브라우저 자동화

| 명령어 | 에이전트 | 용도 |
|--------|----------|------|
| `/gido:browser-open` | browser-agent | 브라우저 열기 |
| `/gido:browser-click` | browser-agent | 클릭 |
| `/gido:browser-type` | browser-agent | 입력 |
| `/gido:browser-snapshot` | browser-agent | 스크린샷 |

---

## 에이전트 자동 선택 규칙

### 즉시 사용 (사용자 프롬프트 없이)

| 상황 | 에이전트 | 명령어 |
|------|----------|--------|
| 새 기능 요청 | planner → spec-writer | `/gido:plan` → `/gido:spec` |
| 코드 작성 후 | code-reviewer | `/gido:review` |
| 버그 수정 | tdd-guide | `/gido:tdd` |
| 빌드 실패 | fixer | `/gido:fix` |
| 스펙 작성 요청 | spec-writer | `/gido:spec` |
| 구현 요청 | tdd-guide | `/gido:amen` |

### GIDO 워크플로우 순서

```
/gido:start (라우팅)
    ├── 신규 → /gido:plan → /gido:spec → /gido:amen → /gido:verify → /gido:review
    ├── 레거시 → /gido:reverse → /gido:spec → /gido:amen
    └── 버그픽스 → /gido:debug → /gido:fix → /gido:verify
```

---

## 병렬 에이전트 실행

독립적인 작업은 항상 병렬 실행:

```markdown
# GOOD: 병렬 실행
3개 에이전트 동시 실행:
1. security-reviewer: auth.rs 보안 분석
2. code-reviewer: utils.rs 코드 리뷰
3. spec-validator: requirements.md 검증

# BAD: 순차 실행 (불필요)
에이전트1 완료 → 에이전트2 → 에이전트3
```

---

## G-* ID 매핑

에이전트는 G-* ID를 사용하여 요구사항과 코드를 매핑:

```rust
/// 사용자 인증 처리
/// @spec G-FUN-AUTH-001
/// @spec G-FUN-AUTH-002
pub fn authenticate(email: &str, password: &str) -> Result<Token> {
    // ...
}
```

```rust
#[test]
fn test_g_fun_auth_001_login_success() {
    // G-FUN-AUTH-001 요구사항 테스트
}
```

---

## 다중 관점 분석

복잡한 문제는 split role 서브에이전트 사용:

| 역할 | 관점 |
|------|------|
| Factual Reviewer | 사실 검증 |
| Senior Engineer | 시니어 엔지니어 관점 |
| Security Expert | 보안 전문가 관점 |
| Spec Validator | 스펙 준수 검증 |
| Performance Analyst | 성능 분석 |

---

## 워크플로우 위임 설정

`.gido/preferences.toml`:

```toml
[workflow]
delegation = true  # false면 모든 위임 OFF

# 활성화된 워크플로우만 위임
gsd = false        # Get-Shit-Done
superpowers = false  # Superpowers
moai = false       # MoAI
```

| 워크플로우 | 위임 명령어 |
|-----------|------------|
| GSD | `/gido:gsd-plan`, `/gido:gsd-do` |
| Superpowers | `/gido:sp-plan` |
| MoAI | `/gido:moai-plan`, `/gido:moai-auto` |
