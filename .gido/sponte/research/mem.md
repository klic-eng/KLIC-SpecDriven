# Sponte Memory — research track

## 대상
gido:research:deep 스킬 (DuMate 재귀 딥리서치). markdown 스킬.
- 파일: GIDO/marketplace/plugins/gido/skills/research/deep/SKILL.md + commands/research/deep.md
- dogfood 1회 실행 (.gido/research/gido-project-audit/report.md)

## Confirmed Facts
- 스킬 동작 (dogfood로 GIDO 자체 감사 → report.md 산출, 루브릭 30/30)
- 7 에이전트 dispatch 전부 실존 (contra/radix/astra/lex/summa/ratio/veritas)
- 네이티브 (cmux/python 의존 0, grep 검증)

## Active Hypotheses

## Rejected Hypotheses

## Bad Patterns

## Useful Patterns

## Strategy Skills

## Open Questions
- markdown 스킬의 metric = 검증스위트(grep/drift/agent-ref/build 통과) + Veritas 정성판정

## [r1 KEEP] 2026-06-21
- HYPOTHESIS: Phase 0 topic-type 라우팅 (internal→Grep+Read path:line / external→WebSearch URL)
- VERDICT: KEEP (검증스위트 PASS, drift NONE, dogfood 교훈 구조화)
- confirmed fact: 내부 codebase 주제엔 Grep+Read 가 WebSearch 보다 우월 (dogfood report.md 메타+루브릭 #6/#9 입증)
- Strategy Skill [S2] topic-type routing: 주제 유형 감지(사용자 1회 확인) → 툴루프 분기. SHA pinning 으로 path:line 검증가능성 보존.
- Modus 교훈: Grep 툴루프에 횟수 cap(≤15) 없으면 대규모 repo 에서 폭발 → 예산 게이트 필수
- commit: topic-type routing 적용
