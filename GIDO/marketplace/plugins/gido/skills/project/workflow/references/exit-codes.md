## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Workflow complete | Review results |
| 1 | Workflow failed | Check error output |
| 2 | Invalid action | Use valid action |
| 3 | Agent error | Check agent configuration |

### Step 1: 입력 검증 및 액션 분기

action 인자를 검증하고 워크플로우 유형을 결정한다.
- `--dry-run` 플래그가 지정되면 실행 없이 계획만 출력 **MUST**
- `--parallel` 값이 1 미만이면 에러를 **MUST** 반환

[Gate: 유효하지 않은 action 시 에러 메시지 + exit code 2]

### Step 2: 에이전트 생성 및 병렬 실행

action에 따라 적절한 에이전트 세트를 생성하고 실행한다.
- `feature` 액션: planner 완료 후 `--parallel` 수만큼 병렬 에이전트 실행
- `bugfix` 액션: 6단계 순차 실행 (reproduce → analyze → hypothesize → verify → fix → test)
- `--agents` 플래그로 커스텀 에이전트 세트를 지정할 수 있다

[Gate: planner 에이전트 실패 시 후속 단계 진행 불가, 즉시 중단]

### Step 3: 결과 통합 및 검증

모든 에이전트 결과를 수집하고 통합 보고서를 생성한다.
- 테스트 실패 시 실패 원인을 **MUST** 보고
- 부분 성공 시 성공/실패 에이전트를 구분하여 **SHALL** 표시

[Gate: verify 단계 미통과 시 워크플로우 완료 처리 금지]

