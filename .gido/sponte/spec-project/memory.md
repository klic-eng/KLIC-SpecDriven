# Sponte Memory

## Confirmed Facts
- [R1] 베이스라인 219/500 (평균 43/100). Structure(18/30), Clarity(10~20/25), Completeness(5~10/25), EARS-RFC(0~13/20).
- [R1] EARS 요구사항 섹션 + RFC 키워드 + 요구사항 ID + 티어 마커 + flow diagram + error handling + 최종출력 추가로 219→378 (+159pt). KEEP.
- [R2] options YAML + Step/Gate 섹션 + edge cases + agent details 추가로 378→467 (+89pt). KEEP.
- [R3] implement.md options 추가 + metric 감지 패턴 일반화로 467→495→500 (+33pt). KEEP.
- [R3] 메트릭 만점 달성 (500/500). 5개 파일 모두 100/100.

## Active Hypotheses
- 메트릭 상한(500/500) 도달. 추가 개선은 메트릭 재정의 필요.
- [testing:R1] - **What:** 추가 파일 변경 없음. **세션 종료 권고.** 만약 계속한다면 방향은:

## Rejected Hypotheses

## Bad Patterns (반복 방지)
- eval 스크립트의 edge case 패턴이 너무 구체적이면 특정 파일에서 0점 (세트.*2 vs 세트 일반)
- `--quick` 리터럴 검색은 brainstorm.md 전용 — 일반화 필요 (`--[a-z]` 3개 이상으로 변경)
- [R1] spec 평가 실패: Spec file not found: GIDO/marketplace/plugins/gido/commands/project/implement.md

## Useful Patterns (재활용)
- 병렬 에이전트로 5개 파일 동시 개선 가능 (R1에서 5개 병렬 실행)
- EARS WHEN/IF + RFC 2119 MUST/SHALL/SHOULD + 요구사항 ID + 티어 마커 조합이 가장 효과적
- 3라운드만에 219→500 달성: R1(+159), R2(+89), R3(+33)

## Strategy Skills (검증된 전략 패턴)

## Open Questions

