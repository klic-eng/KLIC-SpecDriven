---
description: 스펙 검증 (new hierarchical command)
---

## /gido:check-spec

EARS + RFC 2119 표기법을 사용한 스펙을 검증합니다.

### 사용법
```
/gido:check-spec [spec-name] [options]
```

### 옵션
- `--strict`: 엄격 모드 (경고도 에러 처리)
- `--fix`: 자동 수정 (experimental)

### 검사 항목
- **K-SPEC-002**: EARS + RFC 2119 표기법 사용
- **K-SPEC-003**: 구현 범위 티어 준수
- **EARS 패턴**: WHEN/THE SYSTEM SHALL, WHERE 등
- **RFC 2119**: MUST, SHOULD, MAY, REQUIRED 등

### 예시
```
/gido:check-spec
/gido:check-spec user-auth
/gido:check-spec --strict
```

### 참고
- **이전 명령어**: `/gido:validate` (deprecated, 0.3.0에서 제거 예정)
- **관련 명령어**: `/gido:spec-new`, `/gido:check-quality`
- **EARS 가이드**: [EARS Guide](https://github.com/klic-sdd/gido/docs/ears.md)

### CLI 명령어
```bash
gido check spec [name] [options]
```
