---
name: dev-review
description: 2단계 코드 리뷰. 스펙 준수 검사 후 코드 품질 검사.
disable-model-invocation: true
argument-hint: "[file|directory]"
---

# GIDO Dev Review - 2단계 코드 리뷰

Subagent-Driven Development 방식의 2단계 코드 리뷰를 수행합니다.

## 사용법

```
/gido:dev-review src/auth/    # 디렉토리 리뷰
/gido:dev-review --staged     # 스테이징된 파일만
```

## 2단계 리뷰 프로세스

### Stage 1: 스펙 준수 검사

| 체크 항목 | 설명 |
|-----------|------|
| 요구사항 매핑 | 코드가 스펙의 모든 요구사항을 구현했는가? |
| MUST 항목 | 필수 요구사항 누락 없는가? |
| 범위 초과 | 스펙에 없는 기능이 추가되지 않았는가? |

### Stage 2: 코드 품질 검사

| 체크 항목 | 설명 |
|-----------|------|
| 테스트 커버리지 | 80% 이상 |
| 보안 취약점 | 하드코딩된 시크릿, SQL 인젝션 등 |
| 코드 스타일 | 프로젝트 컨벤션 준수 |
| 가독성 | 명확한 네이밍, 적절한 주석 |

## 참조

- [superpowers/subagent-driven-development/](../superpowers/subagent-driven-development/)
