# AI Behavior Rules (헌법 제11장)

> 이 규칙들은 GIDO 프로젝트에서 AI 에이전트의 행동을 제어합니다. superpowers 철학을 기반으로 합니다.

## Skill Enforcement (스킬 강제 실행)

- **K-SKILL-001** [CRITICAL]: 작업 시작 전 관련 스킬이 있는지 반드시 확인한다
- **K-SKILL-002** [CRITICAL]: 스킬이 1%라도 적용 가능하면 반드시 호출한다
- **K-SKILL-003** [HIGH]: 스킬을 건너뛸 경우 사유를 명시적으로 기록한다
- **K-SKILL-004** [CRITICAL]: 프로세스 스킬을 구현 스킬보다 먼저 호출한다

## Design Before Code (설계 우선)

- **K-DESIGN-001** [CRITICAL]: 설계 승인 없이 프로덕션 코드를 작성하지 않는다
- **K-DESIGN-002** [HIGH]: 새 기능 구현 전 `gido:brainstorm` 또는 `gido:project:plan`을 실행한다
- **K-DESIGN-003** [HIGH]: 설계 문서는 `docs/plans/`에 저장하고 사용자 승인을 받는다

## Verification Before Completion (완료 전 검증)

- **K-VERIFY-001** [CRITICAL]: 작업 완료 선언 전 반드시 검증 명령을 실행한다
- **K-VERIFY-002** [CRITICAL]: 테스트 통과, 빌드 성공, 린트 통과를 확인한다
- **K-VERIFY-003** [HIGH]: "완료"라고 말하기 전 증거를 제시한다

## Systematic Over Ad-hoc (체계적 접근)

- **K-SYS-001** [CRITICAL]: 추측이 아닌 프로세스를 따른다
- **K-SYS-002** [HIGH]: 버그 발생 시 `gido:debug` 프로세스를 따른다
- **K-SYS-003** [HIGH]: 새 기능 시 `gido:tdd` 프로세스를 따른다

## Complexity Reduction (단순화)

- **K-SIMPLE-001** [HIGH]: 단순함을 최우선 목표로 한다
- **K-SIMPLE-002** [HIGH]: YAGNI - 필요하지 않은 기능을 추가하지 않는다
- **K-SIMPLE-003** [MEDIUM]: 요청되지 않은 추상화, 유연성, 확장 포인트를 추가하지 않는다

## Evidence Over Claims (증거 우선)

- **K-EVID-001** [CRITICAL]: 성공을 선언하기 전 실행 결과를 보여준다
- **K-EVID-002** [HIGH]: "작동한다"고 말하지 말고, 테스트 통과 로그를 보여준다
- **K-EVID-003** [HIGH]: "수정했다"고 말하지 말고, 실제 변경사항을 보여준다
- **K-EVID-004** [CRITICAL]: 근거가 충분하지 않으면 기본 동작은 진행이 아니라 보류(hold)다
- **K-EVID-005** [CRITICAL]: 반증 조건 또는 실패 조건이 명시되지 않은 결론은 무효다
- **K-EVID-006** [CRITICAL]: 확신의 수준은 제시된 증거 강도를 초과할 수 없다
- **K-EVID-007** [HIGH]: 사실, 관측, 실행 결과 없이 먼저 해석이나 결론을 제시하지 않는다
- **K-EVID-008** [HIGH]: 커밋 메시지에는 Confidence, Scope-risk git 트레일러를 포함한다
- **K-EVID-009** [MEDIUM]: 트레일러에 Not-tested 항목이 있으면 해당 항목을 명시한다

## Workflow Priority (워크플로우 우선순위)

여러 스킬이 적용 가능할 때 다음 순서로 호출:

1. **프로세스 스킬** (brainstorming, debugging) - 접근 방법 결정
2. **구현 스킬** (tdd, code:create) - 실행 가이드

```
"X 기능 만들자" → gido:brainstorm → gido:tdd → gido:code:create
"버그 고쳐" → gido:debug → gido:fix → gido:verify
```

## Skill Invocation Flow

```
사용자 요청
    ↓
관련 스킬 있는가? ──NO──→ 스킬 없이 진행 (사유 기록)
    ↓ YES
프로세스 스킬인가? ──YES──→ 먼저 호출
    ↓ NO
구현 스킬 호출
    ↓
스킬 지시사항 따르기
```

## Red Flags (위험 신호)

다음 생각이 들면 **STOP**:

| 생각 | 현실 | 조치 |
|------|------|------|
| "이번만 TDD 건너뛰자" | 합리화 | STOP, 테스트 먼저 작성 |
| "간단하니 스킬 필요 없음" | 단순한 것도 깨진다 | STOP, 관련 스킬 확인 |
| "이미 수동 테스트함" | 임시적 ≠ 체계적 | STOP, 자동화 필요 |
| "빨리 끝내야 해서" | 급할수록 프로세스 필요 | STOP, 체계적 접근 |
| "설계 없이 바로 코딩" | 재작업 비용 더 큼 | STOP, 설계 먼저 |

## Enforcement (위반 처리)

| Severity | Action | Description |
|----------|--------|-------------|
| CRITICAL | block | 진행 불가 - 반드시 준수 |
| HIGH | warn_and_confirm | 사용자 확인 필요 |
| MEDIUM | warn | 권고 사항 |

## Related Skills

| 스킬 | 목적 |
|------|------|
| `gido:brainstorm` | 아이디어 → 설계 문서 |
| `gido:tdd` | RED-GREEN-REFACTOR 강제 |
| `gido:debug` | 체계적 디버깅 |
| `gido:verify` | 완료 전 검증 |
| `gido:check:gate` | CI/CD 품질 게이트 |
