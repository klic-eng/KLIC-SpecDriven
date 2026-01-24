---
name: quality-trust
description: TRUST 5 품질 프레임워크 검증. Tested, Readable, Unified, Secured, Trackable.
disable-model-invocation: true
argument-hint: "[directory]"
---

# GIDO Quality Trust - TRUST 5 검증

TRUST 5 품질 프레임워크 기반 코드 검증을 수행합니다.

## 사용법

```
/gido:quality-trust src/     # 디렉토리 검증
/gido:quality-trust --fix    # 자동 수정 포함
```

## TRUST 5 체크리스트

### T - Tested (테스트됨)

| 항목 | 기준 |
|------|------|
| 커버리지 | 80% 이상 (목표: 100%) |
| TDD | RED-GREEN-REFACTOR 준수 |
| 품질 | 의미 있는 테스트 |

### R - Readable (가독성)

| 항목 | 기준 |
|------|------|
| 네이밍 | 의도 명확 |
| 함수 크기 | 단일 책임 |
| 파일 크기 | 800줄 이하 |

### U - Unified (통일성)

| 항목 | 기준 |
|------|------|
| 코드 스타일 | 프로젝트 일관성 |
| 패턴 | 동일 문제 동일 해결 |
| 구조 | 예측 가능한 디렉토리 |

### S - Secured (보안)

| 항목 | 기준 |
|------|------|
| 시크릿 | 하드코딩 금지 |
| 입력 검증 | 외부 입력 필수 검증 |
| 의존성 | 취약점 스캔 |

### T - Trackable (추적 가능)

| 항목 | 기준 |
|------|------|
| 커밋 | 의미 있는 메시지 |
| 변경 이력 | 스펙 ↔ 코드 연결 |
| 로깅 | 적절한 로그 레벨 |

## 출력 예시

```
🔍 TRUST 5 검증 결과
────────────────────
✅ Tested:    92% coverage
✅ Readable:  Pass
⚠️ Unified:   2 violations
✅ Secured:   Pass
✅ Trackable: Pass

총점: 4/5 (80%)
```

## 참조

- [quality/TRUST5.md](../quality/TRUST5.md)
