---
name: gido:harness:review
description: GIDO harness 리뷰 - ratio/sponte 패턴으로 반복 이슈·패턴·실험 결과 리뷰
cli_command: gido harness review [scope]
category: harness
arguments:
  - name: scope
    description: 리뷰 범위 (sprint / experiment / all)
    required: false
    type: string
examples:
  - command: gido harness review
    description: 최근 작업 종합 리뷰
  - command: gido harness review experiment
    description: Sponte 실험 결과 리뷰
related:
  - gido:harness:coord
  - gido:sponte:report
---

# GIDO harness 리뷰

## 역할

verify PASS 이후 패턴을 정리하고 muse에 축적하는 마지막 단계다.
패턴 분석은 `Task(ratio)` 에이전트에 위임하고, memory.md 실제 쓰기는 harness-review가 담당한다.
분석 완료 후 구조화된 형식으로 즉시 반환하고 종료한다.

## 실행 규칙

각 단계 사이에 멈추지 않는다.

```
패턴 분석 → muse 업데이트 → 리뷰 결과 반환 (중단 없이)
```

## 분석 소스

```bash
# 이번 사이클 변경 파일
git diff --stat HEAD~1 HEAD 2>/dev/null

# 반복 이슈 이력
grep -i "반복 이슈\|Repeat Issue" .gido/muse/memory.md 2>/dev/null | head -10

# 이전 verify Iteration 횟수 (Evidence Contract 참조)
```

## muse 업데이트 (패턴 발견 시 필수)

패턴을 발견하면 `.gido/muse/memory.md`를 반드시 업데이트한다.
업데이트 없이 "패턴 발견"만 선언하는 것은 금지한다.

Evidence→Learning 연결도 여기서 닫는다:
- `Requirement Coverage`에서 MISSING/FAIL이 반복되면 trace gap으로 기록한다.
- acceptance 없이 구현된 태스크가 발견되면 다음 triage의 `추가 질문 후보`로 남긴다.
- 학습 항목은 다음 사이클의 Decision/Requirement 질문을 개선하는 형태로 작성한다.

## 출력 형식 (반드시 이 구조로)

```
## Review Result

### 트리거
- 사유: post-verify | repeat-iteration | post-experiment
- 이번 사이클 Iteration 횟수: N

### 패턴 분석
- 발견된 패턴: <있으면 구체적 설명, 없으면 "없음">
- 반복 이슈: <이전 사이클과 동일한 문제, 없으면 "없음">

### muse 업데이트
- memory.md 업데이트: YES (line N) | NO (임계값 미달)
- 업데이트 내용: <있으면>

### triage pre-flight 추가 권장
- <반복 이슈가 triage 체크리스트에 추가할 만하면 명시, 없으면 "없음">

### 다음 권장
- <다음 스프린트/작업에 반영할 것, 없으면 "없음">
```
