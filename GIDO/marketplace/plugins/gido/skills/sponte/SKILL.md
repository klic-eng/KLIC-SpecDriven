---
name: sponte
description: >
  Karpathy autoresearch + AgentIR 추론 기반 자율 실험 루프 엔진.
  spec 트랙(요구사항 품질 최적화)과 code 트랙(코드 메트릭 최적화)을 지원한다.

  트리거:
  - "자율 실험 루프", "autoresearch", "sponte"
  - "스펙 품질 개선", "코드 최적화 루프"
  - "밤새 돌려줘", "keep/revert 루프"
  - "자동으로 개선해줘"
context: fork
---

# Sponte -- 자율 실험 루프 엔진

> Karpathy autoresearch의 3파일 원칙(eval + target + program.md)과
> AgentIR의 Retrieval Reasoning을 결합한 **학습하는 실험 루프**.

## 2트랙 아키텍처

| 트랙 | 수정 대상 | Veritas 판정 기준 |
|------|----------|------------------|
| **spec** | `.gido/specs/*.md` (요구사항 문서) | TRUST+ 복합 점수 |
| **code** | 프로젝트 소스 코드 | metric_definition.toml의 사용자 메트릭 |

## Quick Start

```bash
# 1. 셋업 (인터뷰 -> .gido/sponte/ 생성)
gido sponte setup --track spec
gido sponte setup --track code

# 2. 실험 시작 (NEVER STOP)
gido sponte run --track spec
gido sponte run --track code

# 3. 전략 사이클 (수동)
gido sponte strategy --track code

# 4. 세션 이어받기
gido sponte resume --track spec

# 5. 상태 확인 / 보고서
gido sponte status
gido sponte report --track code
```

## 6 Agents

| Agent | Role | Execution |
|-------|------|-----------|
| **ratio** | Retrieval Reasoning + 가설 생성 + Belief Update | LLM |
| **corpus** | 가설 구현 (유일한 파일 수정자) | LLM |
| **veritas** | KEEP/DISCARD/CRASH 판정 | Rust |
| **contra** | 전략 의심 + lateral thinking | LLM |
| **radix** | 전략 재설계 | LLM |
| **axis** | 오케스트레이션 | Rust |

## Core Rules

1. 3파일 원칙: eval(고정) + 프로젝트 파일(수정) + program.md(디렉티브)
2. 한 번에 하나의 가설만 테스트
3. 모든 실험을 기록한다 (실패 포함)
4. git이 메모리다 -- 모든 변경은 commit/reset으로 추적
5. NEVER STOP -- 사용자가 중단할 때까지 자율 실행
6. 실험 전 Retrieval Reasoning 필수
7. mem.md Belief Update 필수
8. Bad Patterns 최우선 참조 -- 같은 실수 반복 금지
9. 메트릭 측정 코드를 에이전트가 수정하는 것은 금지
