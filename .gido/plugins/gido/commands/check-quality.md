---
description: 코드 품질 검사 (new hierarchical command)
---

## /gido:check-quality

코드 품질을 검사하고 개선 제안을 제공합니다.

### 사용법
```
/gido:check-quality <path> [options]
```

### 옵션
- `--max-complexity <n>`: 최대 복잡도 (기본: 10)
- `--verbose`: 상세 출력
- `--fix`: 자동 수정 (experimental)

### 검사 항목
- **K-QUAL-001**: 순환 복잡도 (CC > 10)
- **K-QUAL-002**: 코드 중복 (DRY 위반)
- **K-SEC-001**: 하드코딩된 시크릿
- **K-SEC-002**: SQL Injection 취약점
- **K-SEC-003**: XSS 취약점

### 예시
```
/gido:check-quality src/
/gido:check-quality src/auth.rs --max-complexity 5
/gido:check-quality . --verbose
```

### 참고
- **이전 명령어**: `/gido:quality` (deprecated, 0.3.0에서 제거 예정)
- **관련 명령어**: `/gido:check-compliance`, `/gido:check-security`
- **헌법**: `.gido/config/constitution.toml`

### CLI 명령어
```bash
gido check quality <path> [options]
```
