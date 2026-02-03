---
name: chobo:new
description: 새 Chobo 스펙 생성 (비개발자용 PDCA 5파일)
arguments:
  - name: spec-name
    description: 스펙 이름
    required: true
  - name: --template
    description: 템플릿 이름
    required: false
---

# /chobo:new - 새 Chobo 스펙 생성

비개발자(PM, 기획자)를 위한 간소화된 PDCA 스펙을 생성합니다.

## 생성되는 5파일 구조

```
.gido/specs/chobo/{spec-name}/
├── requirements.md    # (P)lan - 요구사항
├── design.md          # (D)esign - 설계
├── tasks.md           # (C)heck - 작업목록
├── acceptance.md      # (A)ct - 수용기준
└── report.md          # 최종 보고서
```

## PDCA 워크플로우

```
Plan → Design → Check → Act → Report
 (P)     (D)     (C)     (A)    최종
```

## 사용 예시

```bash
# 기본 생성
/chobo:new user-login

# 템플릿 사용
/chobo:new payment-flow --template ecommerce
```

## 다음 단계

1. `/chobo:guide` - PDCA 가이드
2. `/chobo:next` - 다음 단계 안내
