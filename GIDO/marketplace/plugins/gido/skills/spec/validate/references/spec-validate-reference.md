## 개요

EARS + RFC 2119 형식 준수 여부를 검증합니다.

## 사용 시점

**사용:**
- 스펙 작성 후 품질 확인
- 코드 생성 전 스펙 검증
- CI/CD 파이프라인 통합

**사용하지 않음:**
- 스펙 생성 (use `/gido:spec:new`)
- 코드 품질 검사 (use `/gido:check:quality`)

## 인자

| 인자 | 타입 | 필수 | 설명 |
|------|------|------|------|
| `name` | string | No | 기능명 (없으면 전체) |

## 검증 항목

### EARS 패턴

| 패턴 | 형식 | 예시 |
|------|------|------|
| Ubiquitous | SHALL | 시스템은 **SHALL** 로깅한다 |
| Event-Driven | WHEN...SHALL | WHEN 오류 발생, 시스템은 **SHALL** 알림한다 |
| State-Driven | WHILE...SHALL | WHILE 활성 상태, 시스템은 **SHALL** 모니터링한다 |
| Optional | WHERE...SHALL | WHERE 설정 활성화, 시스템은 **SHALL** 처리한다 |

### RFC 2119 키워드

| 키워드 | 의미 |
|--------|------|
| **MUST** | 절대 요구사항 |
| **MUST NOT** | 절대 금지 |
| **SHALL** | 요구사항 |
| **SHALL NOT** | 금지 |
| **SHOULD** | 권장 |
| **SHOULD NOT** | 비권장 |
| **MAY** | 선택사항 |

## 출력 예시

```markdown
## 스펙 검증 결과

### user-auth ✅
- EARS 패턴: 8/8 준수
- RFC 2119: 12/12 올바름
- 헌법 준수: G-COR-CONST 포함

### payment-api ⚠️
- EARS 패턴: 6/8 준수
  - G-SFR-PAY-003: WHEN 패턴 누락
  - G-SFR-PAY-007: SHALL 키워드 누락
- RFC 2119: 10/10 올바름

### data-sync ❌
- EARS 패턴: 3/8 준수
  - G-SFR-SYNC-001: 패턴 미식별
  - ...
```

## 헌법 준수

| 규칙 | 심각도 | 설명 |
|------|--------|------|
| **K-SPEC-002** | HIGH | EARS + RFC 2119 표기법 사용 |

