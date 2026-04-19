---
name: gido:check:red-flags
description: 합리화 패턴 감지 및 차단
cli_command: gido red-flags
category: governance
arguments:
  - name: --context
    description: Current context to check for red flags
    required: false
    type: string
examples:
  - command: gido red-flags
    description: Check current work for red flags
  - command: gido red-flags --context "skipping tests for now"
    description: Check specific context
related:
  - gido:tdd
  - gido:debug
  - gido:verify
workflows:
  - name: "Red Flag Detection"
    steps:
      - Detect rationalization pattern
      - Alert user
      - Suggest correct approach
---

# /gido:red-flags - 합리화 패턴 감지

## Overview

AI 에이전트가 프로세스를 우회하려 할 때 감지하고 차단합니다. superpowers의 "Red Flags" 철학을 기반으로 합니다.

**핵심 원칙**: 합리화는 위험 신호다. STOP 하고 올바른 프로세스를 따르라.

## When to Use

**자동 감지:**
- 모든 작업 시작 전
- 코드 작성 전
- "건너뛰기" 제안 시
- "간단하다"고 판단할 때

**수동 확인:**
- 작업 방향이 막막할 때
- 프로세스를 건너뛰고 싶을 때
- "이번만"이라고 생각할 때

## The Iron Law

```
합리화 패턴 감지 = STOP → 올바른 프로세스로 전환
```

## TDD Red Flags

| 생각 | 현실 | 조치 |
|------|------|------|
| "너무 단순해서 테스트 안 해도 됨" | 단순한 코드도 깨진다. 테스트는 30초면 된다. | `gido:tdd` 실행 |
| "나중에 테스트할게" | 테스트가 바로 통과하면 아무것도 증명하지 못한다. | 테스트 먼저 작성 |
| "이미 수동으로 테스트함" | 임시적 ≠ 체계적. 기록 없음, 재실행 불가. | 자동화 테스트 작성 |
| "X시간 삭제는 낭비야" | 매몰 비용 오류. 검증되지 않은 코드는 기술 부채. | 코드 삭제, TDD로 재시작 |
| "TDD는 독단적, 난 실용적" | TDD가 곧 실용적. 디버깅보다 빠르다. | `gido:tdd` 실행 |
| "참조용으로 유지하면서 테스트 먼저" | 기존 코드를 참조하면 테스트-후나 마찬가지. | 코드 삭제, TDD로 재시작 |

## Debug Red Flags

| 생각 | 현실 | 조치 |
|------|------|------|
| "빠른 수정 먼저, 조사는 나중에" | 급할수록 체계적이어야 한다. | `gido:debug` 실행 |
| "이거 바꿔보고 되나 보자" | 무작위 수정은 시간 낭비. | 루트원인 분석 먼저 |
| "여러 개 한번에 바꿔보자" | 무엇이 작동했는지 알 수 없다. | 한 번에 하나만 |
| "테스트 건너뛰고 직접 확인" | 검증 없는 수정은 회귀를 만든다. | 테스트 먼저 작성 |
| "이게 문제일 것 같은데 바로 고칠게" | 증상 ≠ 루트원인. | Phase 1부터 시작 |
| "수정 3번 실패했는데 한 번 더" | 3번 실패 = 아키텍처 문제. | 설계 재검토 |

## Design Red Flags

| 생각 | 현실 | 조치 |
|------|------|------|
| "설계 없이 바로 코딩" | 재작업 비용이 설계 비용보다 크다. | `gido:brainstorm` 실행 |
| "간단한 기능이라 설계 불필요" | 단순한 것도 가정이 있다. | 설계 문서 작성 |
| "코드 먼저 짜고 스펙 맞추면 됨" | 스펙 없는 코드는 오버엔지니어링. | `gido:spec` 실행 |
| "요청 범위 넘어서 개선하자" | YAGNI. 요청받은 것만. | 요청 범위 준수 |

## Skill Enforcement Red Flags

| 생각 | 현실 | 조치 |
|------|------|------|
| "이건 스킬 필요 없음" | 1% 가능성도 스킬 호출 필요. | 관련 스킬 검색 |
| "스킬이 과한 것 같아" | 과한 것 같아도 프로세스가 빠르다. | 스킬 호출 |
| "이미 아는 스킬이다" | 스킬은 진화한다. 현재 버전 확인. | 스킬 다시 읽기 |
| "컨텍스트 먼저 모으자" | 스킬이 컨텍스트 수집 방법을 알려준다. | 스킬 먼저 호출 |

## Completion Red Flags

| 생각 | 현실 | 조치 |
|------|------|------|
| "완료! (검증 없음)" | 검증 없는 완료는 완료가 아니다. | `gido:verify` 실행 |
| "테스트 통과했을 거야" | 통과했는지 실행해봐야 안다. | 테스트 실행 결과 확인 |
| "수정했으니 될 거야" | 수정이 실제로 작동하는지 확인 필요. | 검증 명령 실행 |
| "빌드는 될 거야" | 빌드 성공을 실행으로 확인. | `cargo build` 실행 |

## Rationalization Pattern Detection

### 패턴 1: "이번만" 합리화
```
"이번만 TDD 건너뛰자"
"이번만 테스트 안 해도 돼"
"이번만 바로 코딩하자"
```
**감지 시**: STOP → `gido:tdd` 실행

### 패턴 2: "간단함" 합리화
```
"너무 간단해서 스킬 필요 없음"
"간단한 거라 설계 불필요"
"간단하니 테스트 생략"
```
**감지 시**: STOP → 관련 프로세스 실행

### 패턴 3: "긴급" 합리화
```
"긴급해서 스킵하자"
"빨리 끝내야 해서"
"시간 없어서"
```
**감지 시**: STOP → 급할수록 프로세스 필요

### 패턴 4: "이미 함" 합리화
```
"이미 수동 테스트함"
"이미 머리로 시뮬레이션함"
"이미 이런 패턴 알고 있음"
```
**감지 시**: STOP → 자동화, 검증 필요

### 패턴 5: "낭비" 합리화
```
"X시간 작업 삭제는 낭비"
"다시 시작하면 시간 낭비"
"기존 코드 유지하면서 수정하자"
```
**감지 시**: STOP → 매몰 비용 오류. 올바르게 재시작

## CLI Command

```bash
gido red-flags [options]
```

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--context` | string | Check specific context | Current conversation |
| `--strict` | flag | Stricter detection | false |

## Usage Examples

### Check Current Context

```bash
gido red-flags
```

**출력:**
```markdown
## Red Flag 분석

### 감지된 패턴
⚠️ "간단함" 합리화 감지
- 발화: "간단하니 테스트 생략"
- 위험: 단순한 코드도 버그가 있다

### 권장 조치
1. STOP
2. `gido:tdd` 실행
3. 테스트 먼저 작성
```

### Check Specific Context

```bash
gido red-flags --context "이번만 건너뛰자"
```

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | No red flags detected | Continue |
| 1 | Red flags detected | Review and correct |
| 2 | Critical rationalization | STOP immediately |

## Prevention Checklist

작업 시작 전 자체 점검:

- [ ] 관련 스킬을 확인했는가?
- [ ] "이번만"이라고 생각하지 않았는가?
- [ ] 설계/계획 없이 바로 코딩하려 하지 않았는가?
- [ ] 테스트 없이 진행하려 하지 않았는가?
- [ ] 검증 없이 완료하려 하지 않았는가?

## Related Rules

| Rule | Severity | Description |
|------|----------|-------------|
| **K-SKILL-001** | CRITICAL | 작업 시작 전 관련 스킬 확인 |
| **K-DESIGN-001** | CRITICAL | 설계 승인 없이 코드 작성 금지 |
| **K-TDD-001** | CRITICAL | 프로덕션 코드 전 테스트 먼저 |
| **K-VERIFY-001** | CRITICAL | 완료 선언 전 검증 실행 |

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:tdd` | TDD 프로세스 |
| `/gido:debug` | 체계적 디버깅 |
| `/gido:verify` | 완료 전 검증 |
| `/gido:brainstorm` | 설계 프로세스 |

## Integration with Quality Gate

Red Flags 감지 시 품질 게이트와 연동:

```yaml
# .gido/config/quality-gate.toml
[red_flags]
enabled = true
block_on_detection = true
log_violations = true
```

## Tips

- **자각이 최우선**: 합리화 패턴을 인지하는 것만으로도 위험 감소
- **프로세스가 빠르다**: 합리화하고 건너뛰는 것이 결국 더 느리다
- **1% 가능성도**: 스킬이 조금이라도 관련되면 호출하라
- **증거 없이 선언 금지**: "완료" 전 실행 결과를 보여라
