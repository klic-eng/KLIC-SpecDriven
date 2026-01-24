---
name: phase-1
description: 9-Phase 파이프라인 1단계. Schema/Terminology 정의.
disable-model-invocation: true
---

# GIDO Phase 1 - Schema/Terminology

데이터 스키마와 도메인 용어를 정의합니다.

## 목표

- 도메인 용어 통일
- 데이터 구조 설계
- 엔티티 관계 정의

## 체크리스트

```
□ 핵심 엔티티 식별
□ 속성 정의
□ 관계 매핑 (1:1, 1:N, N:M)
□ 용어 사전 작성
□ ERD 다이어그램 생성
```

## 산출물

```
.specs/{feature}/
├── schema.md          # 데이터 스키마
├── terminology.md     # 용어 사전
└── erd.mermaid        # ERD 다이어그램
```

## PDCA 적용

| 단계 | 활동 |
|------|------|
| Plan | 엔티티 목록 작성 |
| Do | 스키마 정의 |
| Check | 일관성 검증 |
| Act | 피드백 반영 |

## 다음 단계

→ `/gido:phase-2` (Coding Convention)
