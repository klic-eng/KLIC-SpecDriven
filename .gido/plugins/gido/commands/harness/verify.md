---
name: gido:harness:verify
description: GIDO harness 검증 - veritas 패턴으로 quality/security/spec/verify 게이트 수행
cli_command: gido harness verify [target]
category: harness
arguments:
  - name: target
    description: 검증 대상 (파일 경로 또는 스펙명)
    required: false
    type: string
examples:
  - command: gido harness verify
    description: 프로젝트 전체 품질 게이트 수행
  - command: gido harness verify "user-auth"
    description: user-auth 스펙 준수 검증
related:
  - gido:harness:coord
  - gido:harness:build
---

# GIDO harness 검증

## 역할

build의 Evidence Contract를 소비하여 quality/security/spec/verify 4개 게이트를 실행한다.
판정 결과를 구조화된 형식으로 즉시 반환하고 종료한다.
코드를 직접 수정하지 않는다. 수정은 build의 역할이다.

## 판정 기준

| 판정 | 조건 |
|------|------|
| **PASS** | Must Fix 없음, Should Fix **3개 이하** |
| **PARTIAL** | Must Fix 없음, Should Fix **4개 이상** |
| **FAIL** | Must Fix **1개 이상** |

> 이 임계값은 이 파일에서 정의되며, coord는 verify의 판정 결과만 소비한다. coord가 임계값을 독자적으로 판단하지 않는다.

판정별 다음 액션 (coord가 실행):

| 판정 | coord 액션 |
|------|-----------|
| PASS | Phase Complete Gate → tasks.md ✅ 마킹 → review |
| PARTIAL | Should-Fix 목록을 build에 전달 → Partial Re-run → 재검증 → PASS 후 ✅ 마킹 |
| FAIL | Must-Fix 파일:라인 목록을 build에 전달 → Partial Re-run (Iteration +1, 최대 3회) |

> **PASS 없이는 tasks.md ✅ 마킹 없다. ✅ 마킹 없이는 다음 Phase 없다.**

## 게이트 (적대적 프로브)

"동작하는지 확인"이 아니라 **"어떻게 부서지는지 찾아내는 것"** 이 목표다.

| 게이트 | 검증 내용 | 실행 커맨드 |
|--------|----------|------------|
| quality | 코드 품질, 복잡도 ≤ 10, 린트 | `cargo clippy -- -D warnings 2>&1` |
| security | OWASP Top 10, 시크릿 노출, unwrap 남용 | `grep -rn "unwrap()" src/` + 하드코딩 검색 |
| spec | EARS + RFC 2119 준수, 구현 vs spec 1:1 대조 | spec 파일과 구현 함수 대조 |
| verify | 테스트 통과, 빌드 성공 | `cargo test -- --nocapture 2>&1` |

모든 지적에는 **`file:line` 또는 터미널 출력 전문**을 첨부한다. 증거 없는 지적은 무효.

이전 Iteration의 Must-Fix가 다시 등장하면 **"반복 이슈"** 태그를 붙여 coord에 에스컬레이션 신호를 보낸다.

## 출력 형식 (반드시 이 구조로)

coord가 이 출력을 파싱하여 Must-Fix 파일:라인을 build에 전달한다.

```
## Verify Result

- Verdict: PASS | PARTIAL | FAIL
- Iteration: N/3

### Must Fix (coord → build Partial Re-run 트리거)
- [quality] `src/auth.rs:87` — 순환 복잡도 14 (임계값 10)
  증거: `cargo clippy 2>&1 | grep "cognitive complexity"` → "complexity of 14/10"
- [verify] `src/auth.rs:142` — test_jwt_expiry FAIL
  증거: `cargo test test_jwt_expiry 2>&1` → "thread panicked at ..."

### Should Fix (PARTIAL 트리거 또는 정보 제공)
- [security] `src/config.rs:23` — API 키 하드코딩 의심
  증거: `grep -n "sk-" src/config.rs` → "sk-prod-..."

### Gate Summary
- quality: PASS | FAIL (N issues)
- security: PASS | FAIL | SKIP (사유)
- spec: PASS | FAIL (N issues)
- verify: PASS | FAIL (N failed tests)

### Requirement Coverage
| Requirement | Acceptance | Task | Evidence | Status |
|-------------|------------|------|----------|--------|
| G-SFR-XXX-001 | AC-001 | Task N.1 | test_name / file:line / command output | PASS/FAIL/MISSING |

### Repeat Issues (이전 Iteration 동일 항목)
- [있으면] `file:line` — N회 반복 → 에스컬레이션 권장
```
