# Sponte Memory

## Confirmed Facts
- BRIEF.md: Main design brief
- BRIEF-B.md: Alternative variant brief
- Two variants: variant-a, variant-b
- Baseline score: 52 (stylelint=100, css=0, html=90, js=0)
- [R11] Measurement pipeline restoration successful: After reverting to baseline-like state, design_quality score returned to 55, confirming the measurement infrastructure works correctly

## Active Hypotheses

## Rejected Hypotheses
- [R12] JS file optimization (interactions.js 41KB → 20KB): DISCARD - Attempted to reduce JS size from 84KB to ~63KB by removing dead code, consolidating functions, and shortening variable names. Metric remained at 55 (no improvement), indicating either the optimization didn't achieve sufficient size reduction or JS score contribution is not accessible via this path.
- [R13] Rejected: round 13 개선 없음
- [R13] Rejected: round 13 개선 없음
- [R14] CSS audit and optimization (FDE token compliance, unused selector removal, @layer custom): DISCARD - Attempted comprehensive CSS audit including file size check (30KB limit), FDE token verification (no hardcoded colors), unused selector removal, and @layer custom block validation. Metric remained at 55→55 (no change), indicating css=0 score is not affected by these optimizations. The css=0 may be due to fundamental FDE framework non-compliance or measurement criteria mismatch.
- [R15] Rejected: round 15 개선 없음

## Bad Patterns (반복 방지)
- [R1] Ratio 가설 생성 실패: Ratio 출력에서 ### Hypothesis 섹션을 찾을 수 없음
- [R2] 메트릭 추출 실패: run.log에서 메트릭을 찾을 수 없음
- [R3] 메트릭 추출 실패: run.log에서 메트릭을 찾을 수 없음
- [R4] 메트릭 추출 실패: run.log에서 메트릭을 찾을 수 없음
- [R5] 메트릭 추출 실패: run.log에서 메트릭을 찾을 수 없음
- [R6] 메트릭 추출 실패: run.log에서 메트릭을 찾을 수 없음
- [R7] 메트릭 추출 실패: run.log에서 메트릭을 찾을 수 없음
- [R8] Ratio 가설 생성 실패: Ratio 출력에서 ### Hypothesis 섹션을 찾을 수 없음
- [R9] 메트릭 추출 실패: run.log에서 메트릭을 찾을 수 없음
- [R10] 메트릭 추출 실패: run.log에서 메트릭을 찾을 수 없음
- [R16] CRASH 패턴 매칭: error|failed|exception

## Useful Patterns (재활용)
- [P1] Baseline restoration: When measurement pipeline crashes repeatedly, first restore to last known working state before attempting new optimizations
- [P2] Metric saturation detection: Both JS optimization (R12) and CSS audit (R14) failed to improve design_quality despite targeting different components. This suggests the measurement may be capping at 55 or the scoring criteria are fundamentally different from our optimization assumptions.

## Open Questions
- How to measure Lighthouse Best Practices in WSL environment?
- Should we switch to Performance metrics instead of Best Practices?
- Why did JS optimization not improve design_quality? Is JS score contribution capped or calculated differently?
- Why did CSS audit not improve css=0? Is CSS score calculated on a different dimension than token compliance and file size?
- **New**: Is design_quality=55 a hard ceiling that cannot be exceeded without addressing the root cause of css=0 and js=0?

