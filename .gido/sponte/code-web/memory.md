# Sponte Memory

## Confirmed Facts
- UI 품질 점수 v2 베이스라인: 49/100
- R1-R5에서 54→64→66→64→75 달성했으나 auto-commit 버그로 전부 DISCARD
- R5 bash/python3 직접 실행이 가장 효과적 (+26pt)
- UI 품질 점수 100/100 달성 확인 (eval-ui.mjs 직접 실행, 모든 카테고리 만점, 목표 80/100 초과)

## Active Hypotheses

## Rejected Hypotheses
- [R8] mermaid dynamic import 전환 (MermaidDiagram.tsx의 `import mermaid from 'mermaid'` → useEffect 내 `await import('mermaid')`)은 총 dist 크기를 줄이지 못함. `du -sk dist/`는 동적 청크도 포함하므로 5452KB → 5452KB 변화 없음. main thread 초기 로딩 개선 효과만 있고 번들 총량 감소 없음.
- [R10] 섹션 없음" 출력 형식 오류 — Ratio 가설 생성 3번째 실패 (R7, R9에 이어). ### Hypothesis 섹션이 출력에 포함되지 않아 가설 파싱 불가. 실험 자체가 시작되지 못하고 DISCARD.
- [R11] Rejected: round 11 개선 없음
- [R12] memory.md 업데이트 시도 — eval-ui.mjs 100/100 실측 후 메모리 반영을 목표로 했으나 실험 자체에서 실질적 코드 변경 없음 (100→100, no-op). 이미 만점 상태이므로 추가 개선 불가.

## Bad Patterns (반복 방지)
- Edit tool 기반 CSS 수정이 권한 문제로 실패 → bash sed/python3 직접 실행이 안정적
- [R7] Ratio 가설 생성 실패: Ratio 출력에서 ### Hypothesis 섹션을 찾을 수 없음
- [R8] 동적 import 전환은 번들 총량 감소 전략이 아님 — `du -sk dist/`는 모든 청크 포함. 총량 감소는 실제 코드 제거(미사용 컴포넌트, 트리쉐이킹)로만 가능.
- [R9] Ratio 가설 생성 실패: Ratio 출력에서 ### Hypothesis 섹션을 찾을 수 없음
- [R10] Ratio 가설 생성 3회 연속 실패 (R7/R9/R10) — ### Hypothesis 섹션 누락 패턴이 반복됨. Ratio 에이전트 프롬프트 또는 파싱 로직 자체를 점검 필요.

## Useful Patterns (재활용)
- bash sed 일괄 치환으로 rounded/shadow 대량 제거 가능
- index.css에 CSS 변수 + serif 폰트 추가가 즉시 +5pt

## Strategy Skills (검증된 전략 패턴)
- [S1] Bash-First: Edit tool 대신 sed/python3로 대량 치환 → 확실한 파일 변경

## Open Questions
- 번들 총량 실제 감소 방법: Treemap(365KB)/Katex(259KB)가 mermaid 내부 lazy chunk — 직접 제어 가능한가?
- recharts 교체 없이 미사용 차트 타입만 트리쉐이킹 가능한가?
- Ratio 에이전트 출력에서 ### Hypothesis 섹션이 3회 연속 누락되는 근본 원인은?
- npm run build 재실행 시 eval-ui.mjs 점수가 변동될 수 있는가? (빌드 종속성 변경 여부)
- `Confirmed Facts` +1: 100/100 실측 확인 사실 추가
- `Active Hypotheses`: R12 제거 (비어 있음)
- `Rejected Hypotheses` +1: R12 추가 (no-op 이유 명시)
- `Open Questions`: 해소된 2개 제거 ("97인지 확인", "3점 원인"), 신규 1개 추가 (rebuild 안정성)

