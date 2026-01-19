# 1. 개요

## 1.1 목적

5개 기존 스킬의 장점을 통합하고, Kiro IDE의 Spec-Driven 방식을 적용하여 일관된 개발 워크플로우를 제공한다.

## 1.2 GIDO 테마

| 항목 | 내용 |
|------|------|
| **프리픽스** | `gido`, `gido-*` |
| **컨셉** | Creative, Indie |
| **설치** | `cargo install gido` |

## 1.3 통합 대상 스킬

| # | 스킬 | 핵심 기능 |
|---|------|----------|
| 1 | Socrates | 21개 질문 기반 기획 |
| 2 | SDD-Tool | 레거시 역공학 |
| 3 | Bootstrap | 풀스택 프로젝트 초기화 |
| 4 | Superpowers | TDD, 디버깅, 2단계 리뷰 |
| 5 | TRUST 5 | 품질 프레임워크 |

## 1.4 핵심 특징

### EARS + RFC 2119 표기법

```
WHEN [조건] THE SYSTEM SHALL/MUST/SHOULD/MAY [동작]
```

- **EARS**: 조건-동작 구조화 (WHEN, WHILE, WHERE 등)
- **RFC 2119**: 강제 수준 명시 (MUST/SHOULD/MAY)

### 3파일 구조

```
.specs/{feature}/
├── requirements.md  # EARS + RFC 2119 형식
├── design.md        # 아키텍처
└── tasks.md         # 체크리스트
```

### All-in-One

하나만 설치하면 모든 기능 사용:

- 스펙 작성 및 검증
- 역공학 (코드 → 스펙)
- TDD, 디버깅, 리뷰
- Git/CI/CD 연동

### Rust 기반

- 단일 바이너리
- 크로스 플랫폼
- 빠른 실행

## 1.5 기도(Prayer) 철학

| 용어 | 기술적 의미 |
|------|------------|
| **기도 (Prayer)** | Spec / 요구사항 |
| **아멘 (Amen)** | 코드 생성 (기도의 응답 확신) |
| **기도북 (Prayer Book)** | 스펙 대시보드 |
| **응답 (Answer)** | 구현 완료 |
| **강림 (Descend)** | 코드 생성 |
| **올림 (Push)** | PR 생성 |
| **헌법 (Constitution)** | 프로젝트 절대 규칙 |

---

[← 목차](../SKILL-DESIGN.md) | [진입점 매트릭스 →](./02-entry-points.md)
