---
name: gido:chobo
description: 비개발자(PM, 기획자)용 PDCA 간소화 스펙 워크플로우
---

# Chobo 슬래시 커맨드

비개발자(PM, 기획자)를 위한 간소화된 PDCA 워크플로우입니다.

## 개념

```
Chobo (초보) = PDCA 기반 간소화 스펙
GIDO (기도) = EARS + RFC 2119 정식 스펙

Chobo → Convert → GIDO (개발자 인계)
```

## 커맨드 목록

### 스펙 관리

| 커맨드 | 설명 |
|--------|------|
| [`/chobo:new`](new.md) | 새 Chobo 스펙 생성 (5파일) |
| [`/chobo:list`](list.md) | 스펙 목록 조회 |
| [`/chobo:status`](status.md) | 스펙 상태 확인 |
| [`/chobo:validate`](validate.md) | 스펙 유효성 검증 |

### 워크플로우

| 커맨드 | 설명 |
|--------|------|
| [`/chobo:next`](next.md) | 다음 PDCA 단계 안내 |
| [`/chobo:guide`](guide.md) | PDCA 방법론 가이드 |

### 완료 및 변환

| 커맨드 | 설명 |
|--------|------|
| [`/chobo:archive`](archive.md) | 완료 스펙 아카이브 |
| [`/chobo:convert`](convert.md) | GIDO 스펙으로 변환 |

## PDCA 5파일 구조

```
.gido/specs/chobo/{name}/
├── requirements.md   # (P)lan - 무엇을?
├── design.md         # (D)esign - 어떻게?
├── tasks.md          # (C)heck - 작업목록
├── acceptance.md     # (A)ct - 수용기준
└── report.md         # 최종 보고서
```

## 기본 워크플로우

```bash
# 1. 새 스펙 생성
/chobo:new user-login

# 2. PDCA 순서대로 작성
# requirements.md → design.md → tasks.md → acceptance.md

# 3. 진행 상태 확인
/chobo:status user-login
/chobo:next user-login

# 4. 검증
/chobo:validate user-login

# 5. 완료 후 아카이브 또는 GIDO 변환
/chobo:archive user-login
# 또는
/chobo:convert user-login
```

## GIDO와의 관계

| Chobo | GIDO | 대상 |
|-------|------|------|
| PDCA 5파일 | EARS + RFC 2119 | PM, 기획자 → 개발자 |
| 간소화 | 엄격함 | 빠른 시작 → 정식 개발 |

개발자 인계 시 `/chobo:convert`로 GIDO 형식으로 변환하세요.
