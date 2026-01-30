---
name: chobo
description: Chobo PDCA - Simplified spec workflow for non-developers (PM, planners). Plan-Design-Check-Act methodology with 5-file structure.
allowed-tools: Read, Write, Edit, Glob, Grep
version: 0.1.0
status: active
---

# Chobo: PDCA 기반 간소화 스펙

비개발자(PM, 기획자)를 위한 간소화된 PDCA 워크플로우입니다.

## 개념

```
Chobo (초보) = PDCA 기반 간소화 스펙
   ↓
Convert (변환)
   ↓
GIDO (기도) = EARS + RFC 2119 정식 스펙
```

## PDCA 5파일 구조

```
.gido/specs/chobo/{name}/
├── requirements.md   # (P)lan - 무엇을 할 것인가?
├── design.md         # (D)esign - 어떻게 할 것인가?
├── tasks.md          # (C)heck - 작업 목록
├── acceptance.md     # (A)ct - 수용 기준
└── report.md         # 최종 보고서
```

## Quick Reference

### 커맨드

| 커맨드 | 설명 |
|--------|------|
| `/chobo:new` | 새 스펙 생성 |
| `/chobo:list` | 스펙 목록 |
| `/chobo:status` | 상태 확인 |
| `/chobo:next` | 다음 단계 안내 |
| `/chobo:guide` | PDCA 가이드 |
| `/chobo:validate` | 검증 |
| `/chobo:archive` | 아카이브 |
| `/chobo:convert` | GIDO 변환 |

### 기본 워크플로우

```
1. /chobo:new feature-name
   ↓
2. requirements.md 작성 (Plan)
   ↓
3. design.md 작성 (Design)
   ↓
4. tasks.md 작성 (Check)
   ↓
5. acceptance.md 작성 (Act)
   ↓
6. report.md 작성 (Report)
   ↓
7. /chobo:validate → /chobo:archive
   또는
7. /chobo:convert → GIDO 워크플로우
```

## 파일 템플릿

### requirements.md (Plan)

```markdown
# 요구사항

## 목표
- 이 기능이 해결할 문제

## 범위
- 포함 사항
- 제외 사항

## 요구사항 목록
1. 사용자가 ~할 수 있어야 함
2. 시스템이 ~해야 함
```

### design.md (Design)

```markdown
# 설계

## 화면 구성
- 메인 화면
- 상세 화면

## 프로세스
1. 사용자 입력
2. 검증
3. 저장
4. 결과 표시
```

### tasks.md (Check)

```markdown
# 작업 목록

## 우선순위 높음
- [ ] 작업 1
- [ ] 작업 2

## 일반
- [ ] 작업 3
- [ ] 작업 4
```

### acceptance.md (Act)

```markdown
# 수용 기준

## 기능 테스트
- [ ] 정상 케이스 동작
- [ ] 에러 처리 확인

## 비기능 테스트
- [ ] 응답 시간 체크
- [ ] 접근성 확인
```

## GIDO와의 차이점

| 항목 | Chobo | GIDO |
|------|-------|------|
| 대상 | PM, 기획자 | 개발자 |
| 형식 | PDCA 5파일 | EARS + RFC 2119 |
| 엄격성 | 유연함 | 엄격함 |
| 목적 | 빠른 기획 | 정밀한 구현 |

개발자 인계 시 `/chobo:convert`로 GIDO 형식으로 변환하세요.
