# 1. 개요

## 1.1 목적

5개 기존 스킬의 장점을 통합하고, Kiro IDE의 Spec-Driven 방식을 적용하여 일관된 개발 워크플로우를 제공한다.

## 1.2 두 가지 테마

| 테마 | 프리픽스 | 컨셉 | 설치 |
|------|----------|------|------|
| **KLIC** | `klic`, `klic-*` | Professional, Enterprise | `cargo install klic` |
| **GIDO** | `gido`, `gido-*` | Creative, Indie | `cargo install gido` |

> 두 테마는 동일한 기능을 제공하며, 선호하는 스타일에 따라 선택할 수 있습니다.

## 1.3 통합 대상 스킬

| # | 스킬 | 출처 | 핵심 기능 |
|---|------|------|----------|
| 1 | Socrates | Skills-Chobo | 21개 질문 기반 기획 |
| 2 | SDD-Tool | SDD-Tool | 레거시 역공학 |
| 3 | Project-Bootstrap | Skills-Chobo | 풀스택 프로젝트 초기화 |
| 4 | Superpowers | Superpowers | TDD, 디버깅, 2단계 리뷰 |
| 5 | TRUST 5 | MoAI-ADK | 품질 프레임워크 |

## 1.4 Kiro에서 가져온 장점

| # | 장점 | 적용 |
|---|------|------|
| 1 | EARS 표기법 | 요구사항 명확화 |
| 2 | 3파일 구조 | requirements.md, design.md, tasks.md |
| 3 | Requirements 연결 | tasks.md에 `_Requirements: X.X_` |
| 4 | Agent Hooks | 이벤트 기반 자동화 |

---

[← 목차](../SKILL-DESIGN.md) | [진입점 매트릭스 →](./02-entry-points.md)
